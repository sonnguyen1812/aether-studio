use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;
const CYANOTYPE: [f32; 3] = [0.35, 0.62, 0.78];
const SAGE: [f32; 3] = [0.58, 0.72, 0.55];
const COPPER: [f32; 3] = [0.84, 0.55, 0.30];
const TERRACOTTA: [f32; 3] = [0.80, 0.40, 0.29];
const PARCHMENT: [f32; 3] = [0.92, 0.87, 0.75];
const MIN_SPEED_RATIO: f64 = 0.35;
const POINTER_RADIUS: f64 = 180.0;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("count", "Boids", 40.0, 600.0, 10.0, 300.0),
    ParamSpec::range("separation", "Separation", 0.0, 3.0, 0.05, 1.4),
    ParamSpec::range("alignment", "Alignment", 0.0, 3.0, 0.05, 1.5),
    ParamSpec::range("cohesion", "Cohesion", 0.0, 3.0, 0.05, 1.0),
    ParamSpec::range_unit("vision_radius", "Vision Radius", 20.0, 160.0, 5.0, 75.0, "px"),
    ParamSpec::range_unit("max_speed", "Max Speed", 20.0, 300.0, 5.0, 150.0, "px/s"),
    ParamSpec::range("trail_length", "Trail Length", 0.0, 24.0, 1.0, 10.0),
    ParamSpec::toggle("wrap", "Wrap Edges", true),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "murmuration", name: "Murmuration" },
    PresetSpec { id: "vortex", name: "Vortex" },
    PresetSpec { id: "predator", name: "Predator / Attractor" },
    PresetSpec { id: "split", name: "Split Flock" },
    PresetSpec { id: "swarm", name: "Tight Swarm" },
];
struct Boid { x: f64, y: f64, vx: f64, vy: f64, trail: Vec<(f32, f32)> }
pub struct BoidsSim {
    width: f64, height: f64, seed: u64, preset: String,
    count: usize, separation: f64, alignment: f64, cohesion: f64,
    vision_radius: f64, max_speed: f64, trail_length: usize, wrap: bool,
    boids: Vec<Boid>,
    pointer_x: f64, pointer_y: f64, pointer_active: bool, pointer_repel: bool, pointer_strength: f64,
    order: f64, mean_speed: f64, avg_neighbors: f64,
}
impl BoidsSim {
    pub const META: SimMeta = SimMeta {
        id: "boids", name: "Boids Flocking", category: "Emergence",
        description: "Reynolds flocking with separation, alignment, cohesion, and interactive attractor/repeller.",
        equation: "v' = w_s S + w_a A + w_c C,  φ = |Σ v̂_i| / N",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64) as f64, height: height.max(64) as f64, seed,
            preset: "murmuration".into(),
            count: 300, separation: 1.4, alignment: 1.5, cohesion: 1.0,
            vision_radius: 75.0, max_speed: 150.0, trail_length: 10, wrap: true,
            boids: Vec::new(),
            pointer_x: 0.0, pointer_y: 0.0, pointer_active: false, pointer_repel: false, pointer_strength: 1.0,
            order: 0.0, mean_speed: 0.0, avg_neighbors: 0.0,
        };
        sim.reset();
        sim
    }
    fn compute_stats(&mut self) {
        let n = self.boids.len();
        if n == 0 { self.order = 0.0; self.mean_speed = 0.0; return; }
        let (mut sx, mut sy, mut sp_sum) = (0.0, 0.0, 0.0);
        for b in &self.boids {
            let sp = (b.vx * b.vx + b.vy * b.vy).sqrt();
            if sp > 1e-9 { sx += b.vx / sp; sy += b.vy / sp; }
            sp_sum += sp;
        }
        self.order = ((sx * sx + sy * sy).sqrt() / n as f64).clamp(0.0, 1.0);
        self.mean_speed = sp_sum / n as f64;
    }
}
impl Simulation for BoidsSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64) as f64; self.height = height.max(64) as f64;
        for b in &mut self.boids {
            if self.wrap { b.x = b.x.rem_euclid(self.width); b.y = b.y.rem_euclid(self.height); }
            else { b.x = b.x.clamp(0.0, self.width); b.y = b.y.clamp(0.0, self.height); }
        }
    }
    fn reset(&mut self) {
        let mut rng = Rng::new(self.seed);
        let (w, h, max_s, min_s) = (self.width, self.height, self.max_speed, self.max_speed * MIN_SPEED_RATIO);
        let trail_cap = self.trail_length.max(1);
        let preset = self.preset.clone();
        self.boids.clear(); self.boids.reserve(self.count);
        if preset == "vortex" {
            let (cx, cy, rmax) = (w * 0.5, h * 0.5, w.min(h));
            for _ in 0..self.count {
                let r = (0.12 + 0.28 * rng.next_f64()) * rmax;
                let a = rng.range(0.0, std::f64::consts::TAU);
                let sp = rng.range(min_s, max_s);
                let (sa, ca) = a.sin_cos();
                self.boids.push(Boid {
                    x: cx + ca * r, y: cy + sa * r,
                    vx: -sa * sp + ca * rng.range(-12.0, 12.0), vy: ca * sp + sa * rng.range(-12.0, 12.0),
                    trail: Vec::with_capacity(trail_cap),
                });
            }
        } else if preset == "split" {
            let half = self.count / 2;
            for i in 0..self.count {
                let left = i < half; let sp = max_s * 0.75;
                let x = (if left { w * 0.25 } else { w * 0.75 } + rng.gaussian(0.0, 26.0)).rem_euclid(w);
                let y = (h * 0.5 + rng.gaussian(0.0, 52.0)).rem_euclid(h);
                self.boids.push(Boid {
                    x, y, vx: rng.gaussian(0.0, 14.0),
                    vy: (if left { -sp } else { sp }) + rng.gaussian(0.0, 10.0),
                    trail: Vec::with_capacity(trail_cap),
                });
            }
        } else {
            for _ in 0..self.count {
                let a = rng.range(0.0, std::f64::consts::TAU); let sp = rng.range(min_s, max_s);
                let (sa, ca) = a.sin_cos();
                self.boids.push(Boid {
                    x: rng.range(0.0, w), y: rng.range(0.0, h),
                    vx: ca * sp, vy: sa * sp, trail: Vec::with_capacity(trail_cap),
                });
            }
        }
        self.pointer_active = preset == "predator";
        if self.pointer_active {
            self.pointer_repel = true; self.pointer_x = w * 0.5; self.pointer_y = h * 0.5; self.pointer_strength = 1.0;
        }
        self.avg_neighbors = 0.0; self.compute_stats();
    }
    fn step(&mut self, dt: f32) {
        let dt = (dt as f64).clamp(0.001, 0.05);
        let (w, h, n) = (self.width, self.height, self.boids.len());
        if n == 0 { return; }
        let vision = self.vision_radius;
        let (vision2, sep_r) = (vision * vision, (vision * 0.45).max(12.0));
        let sep_r2 = sep_r * sep_r;
        let (max_s, min_s, max_force) = (self.max_speed, self.max_speed * MIN_SPEED_RATIO, self.max_speed * 4.0);
        let wrap = self.wrap;
        let mut forces = vec![(0.0f64, 0.0f64); n];
        let mut neighbor_total = 0usize;
        for i in 0..n {
            let bi = &self.boids[i];
            let (mut sep_x, mut sep_y, mut ali_x, mut ali_y, mut coh_x, mut coh_y, mut cnt) =
                (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0usize);
            for j in 0..n {
                if j == i { continue; }
                let bj = &self.boids[j];
                let (mut dx, mut dy) = (bj.x - bi.x, bj.y - bi.y);
                if wrap { dx -= w * (dx / w).round(); dy -= h * (dy / h).round(); }
                let d2 = dx * dx + dy * dy;
                if d2 > vision2 || d2 < 1e-9 { continue; }
                cnt += 1; ali_x += bj.vx; ali_y += bj.vy; coh_x += dx; coh_y += dy;
                if d2 < sep_r2 {
                    let d = d2.sqrt(); let weight = (sep_r - d) / sep_r;
                    sep_x -= dx / (d + 1e-6) * weight; sep_y -= dy / (d + 1e-6) * weight;
                }
            }
            neighbor_total += cnt;
            let (mut ax, mut ay) = (0.0, 0.0);
            if cnt > 0 {
                if self.alignment > 0.0 {
                    let mag = (ali_x * ali_x + ali_y * ali_y).sqrt();
                    if mag > 1e-9 {
                        ax += (ali_x / mag * max_s - bi.vx) * self.alignment * 2.0;
                        ay += (ali_y / mag * max_s - bi.vy) * self.alignment * 2.0;
                    }
                }
                if self.cohesion > 0.0 {
                    let mag = (coh_x * coh_x + coh_y * coh_y).sqrt();
                    if mag > 1e-9 {
                        ax += (coh_x / mag * max_s - bi.vx) * self.cohesion * 1.2;
                        ay += (coh_y / mag * max_s - bi.vy) * self.cohesion * 1.2;
                    }
                }
            }
            if self.separation > 0.0 {
                let mag = (sep_x * sep_x + sep_y * sep_y).sqrt();
                if mag > 1e-9 {
                    ax += (sep_x / mag * max_s - bi.vx) * self.separation * 2.4;
                    ay += (sep_y / mag * max_s - bi.vy) * self.separation * 2.4;
                }
            }
            if self.pointer_active {
                let (mut dx, mut dy) = (self.pointer_x - bi.x, self.pointer_y - bi.y);
                if wrap { dx -= w * (dx / w).round(); dy -= h * (dy / h).round(); }
                let d2 = dx * dx + dy * dy;
                if d2 < POINTER_RADIUS * POINTER_RADIUS {
                    let d = d2.sqrt() + 1e-6;
                    let strength = (1.0 - d / POINTER_RADIUS) * self.pointer_strength;
                    let sign = if self.pointer_repel { -1.0 } else { 1.0 };
                    ax += (sign * dx / d * max_s - bi.vx) * strength * 10.0;
                    ay += (sign * dy / d * max_s - bi.vy) * strength * 10.0;
                }
            }
            if !wrap {
                let margin = (w.min(h) * 0.12).max(30.0);
                if bi.x < margin { ax += (margin - bi.x) / margin * max_s * 8.0; }
                else if bi.x > w - margin { ax -= (bi.x - (w - margin)) / margin * max_s * 8.0; }
                if bi.y < margin { ay += (margin - bi.y) / margin * max_s * 8.0; }
                else if bi.y > h - margin { ay -= (bi.y - (h - margin)) / margin * max_s * 8.0; }
            }
            let fmag = (ax * ax + ay * ay).sqrt();
            if fmag > max_force { let s = max_force / fmag; ax *= s; ay *= s; }
            forces[i] = (ax, ay);
        }
        let trail_len = self.trail_length;
        for (i, b) in self.boids.iter_mut().enumerate() {
            let (ax, ay) = forces[i];
            b.vx += ax * dt; b.vy += ay * dt;
            let sp = (b.vx * b.vx + b.vy * b.vy).sqrt();
            if sp > 1e-9 {
                let clamped = sp.clamp(min_s, max_s);
                if (clamped - sp).abs() > 1e-9 { let s = clamped / sp; b.vx *= s; b.vy *= s; }
            } else { b.vx = max_s * 0.5; b.vy = 0.0; }
            b.x += b.vx * dt; b.y += b.vy * dt;
            if wrap { b.x = b.x.rem_euclid(w); b.y = b.y.rem_euclid(h); }
            else {
                if b.x < 0.0 { b.x = 0.0; b.vx = b.vx.abs(); } else if b.x > w { b.x = w; b.vx = -b.vx.abs(); }
                if b.y < 0.0 { b.y = 0.0; b.vy = b.vy.abs(); } else if b.y > h { b.y = h; b.vy = -b.vy.abs(); }
            }
            if trail_len > 0 {
                b.trail.push((b.x as f32, b.y as f32));
                if b.trail.len() > trail_len { b.trail.remove(0); }
            } else if !b.trail.is_empty() { b.trail.clear(); }
        }
        self.avg_neighbors = neighbor_total as f64 / n as f64;
        self.compute_stats();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "count" => if let Some(v) = value.as_i64() { self.count = v.clamp(40, 600) as usize; self.reset(); }
            "separation" => if let Some(v) = value.as_f64() { self.separation = v.clamp(0.0, 3.0); }
            "alignment" => if let Some(v) = value.as_f64() { self.alignment = v.clamp(0.0, 3.0); }
            "cohesion" => if let Some(v) = value.as_f64() { self.cohesion = v.clamp(0.0, 3.0); }
            "vision_radius" => if let Some(v) = value.as_f64() { self.vision_radius = v.clamp(20.0, 160.0); }
            "max_speed" => if let Some(v) = value.as_f64() { self.max_speed = v.clamp(20.0, 300.0); }
            "trail_length" => if let Some(v) = value.as_i64() {
                self.trail_length = v.clamp(0, 24) as usize;
                if self.trail_length == 0 { for b in &mut self.boids { b.trail.clear(); } }
            }
            "wrap" => if let Some(v) = value.as_bool() { self.wrap = v; }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()), "count" => ParamValue::Int(self.count as i64),
            "separation" => ParamValue::Float(self.separation), "alignment" => ParamValue::Float(self.alignment),
            "cohesion" => ParamValue::Float(self.cohesion), "vision_radius" => ParamValue::Float(self.vision_radius),
            "max_speed" => ParamValue::Float(self.max_speed), "trail_length" => ParamValue::Int(self.trail_length as i64),
            "wrap" => ParamValue::Bool(self.wrap), _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        match preset_id {
            "vortex" => {
                self.count = 240; self.separation = 1.0; self.alignment = 1.8; self.cohesion = 1.4;
                self.vision_radius = 90.0; self.max_speed = 170.0; self.trail_length = 14; self.wrap = true;
            }
            "predator" => {
                self.count = 260; self.separation = 1.6; self.alignment = 1.6; self.cohesion = 0.7;
                self.vision_radius = 85.0; self.max_speed = 165.0; self.trail_length = 12; self.wrap = true;
            }
            "split" => {
                self.count = 300; self.separation = 1.8; self.alignment = 1.4; self.cohesion = 0.25;
                self.vision_radius = 65.0; self.max_speed = 150.0; self.trail_length = 9; self.wrap = true;
            }
            "swarm" => {
                self.count = 200; self.separation = 1.8; self.alignment = 0.7; self.cohesion = 1.6;
                self.vision_radius = 55.0; self.max_speed = 110.0; self.trail_length = 6; self.wrap = true;
            }
            _ => {
                self.preset = "murmuration".into();
                self.count = 300; self.separation = 1.4; self.alignment = 1.5; self.cohesion = 1.0;
                self.vision_radius = 75.0; self.max_speed = 150.0; self.trail_length = 10; self.wrap = true;
            }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        self.pointer_x = x.clamp(0.0, self.width as f32) as f64;
        self.pointer_y = y.clamp(0.0, self.height as f32) as f64;
        match kind {
            PointerKind::Down => { self.pointer_active = true; self.pointer_repel = (buttons & 2) != 0; }
            PointerKind::Move => {
                if self.pointer_active { self.pointer_repel = (buttons & 2) != 0; }
                else if buttons != 0 { self.pointer_active = true; self.pointer_repel = (buttons & 2) != 0; }
            }
            PointerKind::Up => self.pointer_active = false,
            PointerKind::Wheel => {
                let factor = if buttons != 0 { 0.85 } else { 1.15 };
                self.pointer_strength = (self.pointer_strength * factor).clamp(0.2, 3.0);
            }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Boids".into(), format!("{}", self.boids.len())), ("Order φ".into(), format!("{:.3}", self.order)),
            ("Mean Speed".into(), format!("{:.1} px/s", self.mean_speed)), ("Avg Neighbors".into(), format!("{:.1}", self.avg_neighbors)),
            ("Boundary".into(), if self.wrap { "Wrap".into() } else { "Steer".into() }),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Order φ".into(), self.order)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let sx = (width as f64 / self.width.max(1.0)) as f32; let sy = (height as f64 / self.height.max(1.0)) as f32;
        let scale = sx.min(sy); let (max_s, min_s) = (self.max_speed.max(1.0), self.max_speed.max(1.0) * MIN_SPEED_RATIO);
        let size = (6.0 * scale).clamp(4.0, 9.0);
        for b in &self.boids {
            let sp = (b.vx * b.vx + b.vy * b.vy).sqrt();
            let t = ((sp - min_s) / (max_s - min_s)).clamp(0.0, 1.0) as f32;
            let col = if t < 0.5 { lerp_rgb(CYANOTYPE, SAGE, t * 2.0) } else { lerp_rgb(SAGE, COPPER, (t - 0.5) * 2.0) };
            let len = b.trail.len();
            for i in 1..len {
                let (p0, p1) = (b.trail[i - 1], b.trail[i]);
                if (p1.0 - p0.0).abs() > width as f32 * 0.5 || (p1.1 - p0.1).abs() > height as f32 * 0.5 { continue; }
                let a = 0.05 + 0.30 * (i as f32 / len as f32);
                dl.line(p0.0 * sx, p0.1 * sy, p1.0 * sx, p1.1 * sy, col, a);
            }
            let (x, y) = (b.x as f32 * sx, b.y as f32 * sy);
            let dir = if sp > 1e-9 { ((b.vx / sp) as f32, (b.vy / sp) as f32) } else { (1.0, 0.0) };
            let perp = (-dir.1, dir.0);
            let nose = (x + dir.0 * size, y + dir.1 * size);
            let left = (x - dir.0 * size * 0.65 + perp.0 * size * 0.55, y - dir.1 * size * 0.65 + perp.1 * size * 0.55);
            let right = (x - dir.0 * size * 0.65 - perp.0 * size * 0.55, y - dir.1 * size * 0.65 - perp.1 * size * 0.55);
            dl.line(nose.0, nose.1, left.0, left.1, col, 0.92);
            dl.line(nose.0, nose.1, right.0, right.1, col, 0.92);
            dl.line(left.0, left.1, right.0, right.1, col, 0.65);
            dl.circle(x, y, (1.3 * scale).max(1.0), PARCHMENT, 0.35);
        }
        if self.pointer_active {
            let (px, py) = (self.pointer_x as f32 * sx, self.pointer_y as f32 * sy);
            let col = if self.pointer_repel { CYANOTYPE } else { TERRACOTTA };
            let r = (16.0 * self.pointer_strength.sqrt() as f32).clamp(8.0, 34.0);
            dl.circle(px, py, r, col, 0.55); dl.circle(px, py, r * 2.0, col, 0.18);
        }
        true
    }
}
fn lerp_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn positions_and_speeds_stay_bounded() {
        let mut sim = BoidsSim::new(800, 600, 7);
        for pass in 0..2 {
            if pass == 1 { sim.set_param("wrap", ParamValue::Bool(false)); }
            for _ in 0..90 { sim.step(1.0 / 60.0); }
            for b in &sim.boids {
                assert!(b.x.is_finite() && b.y.is_finite());
                assert!(b.x >= 0.0 && b.x <= 800.0 && b.y >= 0.0 && b.y <= 600.0, "out of bounds: {}, {}", b.x, b.y);
                let sp = (b.vx * b.vx + b.vy * b.vy).sqrt();
                assert!(sp <= sim.max_speed + 1e-6 && sp >= sim.max_speed * MIN_SPEED_RATIO - 1e-6, "bad speed: {sp}");
            }
        }
    }
    #[test]
    fn alignment_increases_order_from_random() {
        let mut sim = BoidsSim::new(600, 450, 1337);
        sim.set_param("count", ParamValue::Int(200));
        sim.set_param("separation", ParamValue::Float(0.0));
        sim.set_param("cohesion", ParamValue::Float(0.0));
        sim.set_param("alignment", ParamValue::Float(2.0));
        sim.set_param("vision_radius", ParamValue::Float(140.0));
        let order0 = sim.order;
        assert!(order0 < 0.35, "initial flock should be disordered: {order0}");
        for _ in 0..150 { sim.step(1.0 / 60.0); }
        assert!(sim.order > order0 + 0.25, "alignment did not increase order: {order0} -> {}", sim.order);
    }
    #[test]
    fn render_emits_segments_and_circles() {
        let mut sim = BoidsSim::new(800, 600, 42);
        for _ in 0..10 { sim.step(1.0 / 60.0); }
        let mut dl = DrawList::default(); dl.clear([0.043, 0.055, 0.067]);
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.segments.is_empty() && dl.segments.len() % 8 == 0 && dl.segments.iter().all(|v| v.is_finite()));
        assert!(!dl.circles.is_empty() && dl.circles.len() % 7 == 0);
    }
}
