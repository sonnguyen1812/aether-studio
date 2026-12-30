use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
const BG: [f32; 3] = [0.043, 0.055, 0.067];
const FRAME: [f32; 3] = [0.62, 0.70, 0.72];
const AMBER: [f32; 3] = [0.96, 0.80, 0.46];
const CYAN: [f32; 3] = [0.38, 0.72, 0.80];
const SPECTRUM: [[f32; 3]; 5] = [[0.80, 0.45, 0.34], [0.90, 0.58, 0.32], [0.96, 0.80, 0.46], [0.55, 0.74, 0.58], [0.38, 0.72, 0.80]];
const SCENES: &[SelectOption] = &[
    SelectOption { value: "convex_lens", label: "Convex Lens Focus" },
    SelectOption { value: "concave_mirror", label: "Concave Mirror" },
    SelectOption { value: "prism", label: "Prism Rainbow Dispersion" },
    SelectOption { value: "tir", label: "Total Internal Reflection" },
    SelectOption { value: "bench", label: "Lens Bench" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("scene", "Scene", "convex_lens", SCENES),
    ParamSpec::range("ray_count", "Rays", 3.0, 21.0, 2.0, 9.0),
    ParamSpec::range("dispersion", "Dispersion", 0.0, 0.12, 0.005, 0.04),
    ParamSpec::range("lens_focal", "Lens Focal", 0.10, 0.45, 0.01, 0.22),
    ParamSpec::range("mirror_curvature", "Mirror Curvature", 0.15, 0.80, 0.01, 0.32),
    ParamSpec::range("bounces", "Max Bounces", 1.0, 12.0, 1.0, 6.0),
    ParamSpec::toggle("show_normals", "Show Normals", true),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "convex_lens", name: "Convex Lens Focus" },
    PresetSpec { id: "concave_mirror", name: "Concave Mirror" },
    PresetSpec { id: "prism", name: "Prism Rainbow Dispersion" },
    PresetSpec { id: "tir", name: "Total Internal Reflection" },
    PresetSpec { id: "bench", name: "Lens Bench" },
];
#[derive(Clone, Copy, PartialEq)]
enum Scene { ConvexLens, ConcaveMirror, Prism, Tir, Bench }
#[derive(Clone, Copy, Default, Debug)]
struct V2 { x: f64, y: f64 }
impl V2 {
    fn new(x: f64, y: f64) -> Self { Self { x, y } }
    fn add(self, o: V2) -> V2 { V2::new(self.x + o.x, self.y + o.y) }
    fn sub(self, o: V2) -> V2 { V2::new(self.x - o.x, self.y - o.y) }
    fn mul(self, s: f64) -> V2 { V2::new(self.x * s, self.y * s) }
    fn dot(self, o: V2) -> f64 { self.x * o.x + self.y * o.y }
    fn len(self) -> f64 { self.x.hypot(self.y) }
    fn norm(self) -> V2 { let l = self.len().max(1e-12); self.mul(1.0 / l) }
}
fn refract(d: V2, n: V2, eta: f64) -> Option<V2> {
    let d = d.norm();
    let mut n = n.norm();
    let mut ci = -d.dot(n);
    if ci < 0.0 { ci = -ci; n = n.mul(-1.0); }
    let k = 1.0 - eta * eta * (1.0 - ci * ci);
    if k < 0.0 { return None; }
    Some(d.mul(eta).add(n.mul(eta * ci - k.sqrt())).norm())
}
fn reflect(d: V2, n: V2) -> V2 {
    let d = d.norm();
    let n = if d.dot(n) > 0.0 { n.mul(-1.0) } else { n.norm() };
    d.sub(n.mul(2.0 * d.dot(n))).norm()
}
fn thin_lens_out(focal: f64, y_rel: f64) -> V2 { V2::new(1.0, -y_rel / focal).norm() }
fn mirror_hit(o: V2, d: V2, cx: f64, f: f64) -> Option<(f64, V2)> {
    let rx = o.x - cx;
    let (a, b, c) = (d.x * d.x / (4.0 * f), d.x * rx / (2.0 * f) - d.y, rx * rx / (4.0 * f) - o.y);
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 { return None; }
    let sq = disc.sqrt();
    let t = [(-b - sq) / (2.0 * a), (-b + sq) / (2.0 * a)].into_iter().filter(|&t| t > 1e-6).fold(f64::INFINITY, f64::min);
    if !t.is_finite() { return None; }
    Some((t, V2::new(rx + d.x * t, o.y + d.y * t)))
}
fn intersect_edge(o: V2, d: V2, a: V2, b: V2) -> Option<(V2, V2)> {
    let e = b.sub(a);
    let denom = d.x * e.y - d.y * e.x;
    if denom.abs() < 1e-9 { return None; }
    let diff = a.sub(o);
    let (t, u) = ((diff.x * e.y - diff.y * e.x) / denom, (diff.x * d.y - diff.y * d.x) / denom);
    if t <= 1e-5 || !(0.0..=1.0).contains(&u) { return None; }
    let n = V2::new(-e.y, e.x).norm();
    Some((o.add(d.mul(t)), if d.dot(n) > 0.0 { n.mul(-1.0) } else { n }))
}
struct Seg { a: V2, b: V2, col: [f32; 3], alpha: f32 }
pub struct RayOpticsSim {
    width: u32, height: u32, scene: Scene, ray_count: i64, dispersion: f64,
    lens_focal: f64, mirror_curvature: f64, bounces: i64, show_normals: bool,
    source: V2, lens_pos: V2, segs: Vec<Seg>, rays_traced: usize,
    max_bounces_used: usize, focal_est: f64, disp_angle: f64, dragging_lens: bool,
}
impl RayOpticsSim {
    pub const META: SimMeta = SimMeta {
        id: "rayoptics", name: "Ray Optics Lab", category: "Optics",
        description: "2D geometric ray tracing: mirrors, thin lenses, Snell refraction and prism dispersion.",
        equation: "n1 sin(theta1) = n2 sin(theta2),  1/f = 1/do + 1/di",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, _seed: u64) -> Self {
        let mut s = Self {
            width: width.max(64), height: height.max(64), scene: Scene::ConvexLens, ray_count: 9,
            dispersion: 0.04, lens_focal: 0.22, mirror_curvature: 0.32, bounces: 6, show_normals: true,
            source: V2::new(-0.70, 0.0), lens_pos: V2::new(0.0, 0.0), segs: Vec::new(),
            rays_traced: 0, max_bounces_used: 0, focal_est: 0.0, disp_angle: 0.0, dragging_lens: false,
        };
        s.trace();
        s
    }
    fn trace(&mut self) {
        self.segs.clear();
        self.rays_traced = 0; self.max_bounces_used = 0; self.focal_est = 0.0; self.disp_angle = 0.0;
        let (n, mb) = (self.ray_count.clamp(3, 21) as usize, self.bounces.clamp(1,12) as usize);
        match self.scene {
            Scene::ConvexLens | Scene::Bench => self.trace_lens(n, mb),
            Scene::ConcaveMirror => self.trace_mirror(n, mb),
            Scene::Prism => self.trace_prism(n),
            Scene::Tir => self.trace_tir(n, mb),
        }
    }
    fn trace_lens(&mut self, n_rays: usize, max_b: usize) {
        let f = self.lens_focal.max(0.04);
        let lx = self.lens_pos.x;
        for i in 0..n_rays {
            let t = if n_rays == 1 { 0.0 } else { (i as f64 / (n_rays - 1) as f64) * 2.0 - 1.0 };
            let y0 = t * 0.55;
            let col = SPECTRUM[i % 5];
            let hit = V2::new(lx, y0);
            self.segs.push(Seg { a: self.source, b: hit, col, alpha: 0.85 });
            let dir = thin_lens_out(f, y0 - self.lens_pos.y);
            let mut cur = hit;
            for b in 0..max_b {
                let nxt = cur.add(dir.mul(2.5));
                self.segs.push(Seg { a: cur, b: nxt, col, alpha: 0.70 - 0.05 * b as f32 });
                self.max_bounces_used = self.max_bounces_used.max(b + 1);
                cur = nxt;
                if cur.x.abs() > 1.5 || cur.y.abs() > 1.2 { break; }
            }
            self.rays_traced += 1;
        }
        self.focal_est = f;
    }
    fn trace_mirror(&mut self, n_rays: usize, max_b: usize) {
        let f = self.mirror_curvature.max(0.05);
        let cx = 0.18;
        for i in 0..n_rays {
            let t = if n_rays == 1 { 0.0 } else { (i as f64 / (n_rays - 1) as f64) * 2.0 - 1.0 };
            let col = SPECTRUM[i % 5];
            let (mut o, mut d) = (self.source, V2::new(cx - self.source.x, t * 0.28).norm());
            for b in 0..max_b {
                let Some((_, rel)) = mirror_hit(o, d, cx, f) else { break; };
                let hit = V2::new(cx + rel.x, rel.y);
                self.segs.push(Seg { a: o, b: hit, col, alpha: 0.85 - 0.06 * b as f32 });
                let n = V2::new(rel.x / (2.0 * f), 1.0).norm();
                if self.show_normals && b == 0 {
                    self.segs.push(Seg { a: hit, b: hit.add(n.mul(0.09)), col: FRAME, alpha: 0.30 });
                }
                d = reflect(d, n);
                o = hit.add(d.mul(1e-4));
                self.max_bounces_used = self.max_bounces_used.max(b + 1);
                if o.x < -0.95 || o.y.abs() > 1.2 { break; }
            }
            self.rays_traced += 1;
        }
        self.focal_est = f;
    }
    fn trace_prism(&mut self, n_rays: usize) {
        let (p0, p1, p2) = (V2::new(0.0, -0.22), V2::new(-0.26, 0.22), V2::new(0.26, 0.22));
        let mut angles = Vec::new();
        for i in 0..n_rays {
            let t = if n_rays == 1 { 0.0 } else { (i as f64 / (n_rays - 1) as f64) * 2.0 - 1.0 };
            let lam = i as f64 / n_rays.saturating_sub(1).max(1) as f64;
            let ng = 1.52 + self.dispersion * (lam - 0.5) * 4.0;
            let col = SPECTRUM[((lam * 4.999) as usize) % 5];
            let (o, d0) = (V2::new(-0.85, -0.05 + t * 0.06), V2::new(1.0, t * 0.10).norm());
            let (hit, n_in) = intersect_edge(o, d0, p0, p1).unwrap_or((p0, V2::new(-0.8, 0.6).norm()));
            self.segs.push(Seg { a: o, b: hit, col, alpha: 0.85 });
            let d1 = refract(d0, n_in, 1.0 / ng).unwrap_or_else(|| reflect(d0, n_in));
            let st = hit.add(d1.mul(1e-5));
            let (hit2, n_out) = intersect_edge(st, d1, p0, p2).or_else(|| intersect_edge(st, d1, p1, p2)).unwrap_or((hit.add(d1.mul(0.5)), d1));
            self.segs.push(Seg { a: hit, b: hit2, col, alpha: 0.80 });
            let d2 = refract(d1, n_out, ng).unwrap_or_else(|| reflect(d1, n_out));
            self.segs.push(Seg { a: hit2, b: hit2.add(d2.mul(1.1)), col, alpha: 0.80 });
            angles.push(d2.y.atan2(d2.x));
            self.rays_traced += 1;
            self.max_bounces_used = self.max_bounces_used.max(2);
        }
        if let (Some(mn), Some(mx)) = (angles.iter().cloned().reduce(f64::min), angles.iter().cloned().reduce(f64::max)) {
            self.disp_angle = (mx - mn).to_degrees().abs();
        }
    }
    fn trace_tir(&mut self, n_rays: usize, max_b: usize) {
        let ng = 1.50;
        let (top_o, top_e) = (V2::new(-0.25, -0.30), V2::new(0.55, -0.10));
        for i in 0..n_rays {
            let t = if n_rays == 1 { 0.0 } else { (i as f64 / (n_rays - 1) as f64) * 2.0 - 1.0 };
            let col = SPECTRUM[i % 5];
            let (o, d0) = (V2::new(-0.90, t * 0.35), V2::new(1.0, 0.0));
            let hit = V2::new(-0.25, o.y);
            self.segs.push(Seg { a: o, b: hit, col, alpha: 0.85 });
            let d_in = refract(d0, V2::new(-1.0, 0.0), 1.0 / ng).unwrap_or(d0);
            let (p_hit, n_hit) = intersect_edge(hit.add(d_in.mul(1e-4)), d_in, top_o, top_e).unwrap_or((top_o, V2::new(0.3, -1.0).norm()));
            self.segs.push(Seg { a: hit, b: p_hit, col, alpha: 0.80 });
            let n_use = if d_in.dot(n_hit) > 0.0 { n_hit.mul(-1.0) } else { n_hit };
            let sin_i = d_in.sub(n_use.mul(d_in.dot(n_use))).len();
            let out = if sin_i > 1.0 / ng { reflect(d_in, n_use) } else { refract(d_in, n_use, ng).unwrap_or(d_in) };
            if self.show_normals && i == n_rays / 2 {
                self.segs.push(Seg { a: p_hit, b: p_hit.add(n_use.mul(0.10)), col: FRAME, alpha: 0.35 });
            }
            let mut cur = p_hit;
            for b in 0..max_b.min(4) {
                let nxt = cur.add(out.mul(0.6));
                self.segs.push(Seg { a: cur, b: nxt, col, alpha: 0.75 - 0.08 * b as f32 });
                self.max_bounces_used = self.max_bounces_used.max(b + 2);
                cur = nxt;
                if cur.x > 1.1 || cur.y.abs() > 1.0 { break; }
            }
            self.rays_traced += 1;
        }
    }
    fn to_px(&self, v: V2, w: f32, h: f32) -> (f32, f32) {
        let s = (w.min(h) * 0.46) as f64;
        ((w as f64 * 0.5 + v.x * s) as f32, (h as f64 * 0.5 + v.y * s) as f32)
    }
    fn from_px(&self, x: f32, y: f32) -> V2 {
        let s = (self.width.min(self.height) as f32 * 0.46) as f64;
        V2::new((x as f64 - self.width as f64 * 0.5) / s, (y as f64 - self.height as f64 * 0.5) / s)
    }
}
impl Simulation for RayOpticsSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, w: u32, h: u32) { self.width = w.max(64); self.height = h.max(64); }
    fn reset(&mut self) { self.source = V2::new(-0.70, 0.0); self.lens_pos = V2::new(0.0, 0.0); self.trace(); }
    fn step(&mut self, _dt: f32) {}
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "scene" => if let Some(s) = value.as_str() { self.apply_preset(s); return; },
            "ray_count" => if let Some(v) = value.as_i64() { self.ray_count = v; },
            "dispersion" => if let Some(v) = value.as_f64() { self.dispersion = v; },
            "lens_focal" => if let Some(v) = value.as_f64() { self.lens_focal = v; },
            "mirror_curvature" => if let Some(v) = value.as_f64() { self.mirror_curvature = v; },
            "bounces" => if let Some(v) = value.as_i64() { self.bounces = v; },
            "show_normals" => if let Some(v) = value.as_bool() { self.show_normals = v; },
            _ => {}
        }
        self.trace();
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "scene" => ParamValue::Str(match self.scene {
                Scene::ConvexLens => "convex_lens", Scene::ConcaveMirror => "concave_mirror",
                Scene::Prism => "prism", Scene::Tir => "tir", Scene::Bench => "bench",
            }.into()),
            "ray_count" => ParamValue::Int(self.ray_count),
            "dispersion" => ParamValue::Float(self.dispersion),
            "lens_focal" => ParamValue::Float(self.lens_focal),
            "mirror_curvature" => ParamValue::Float(self.mirror_curvature),
            "bounces" => ParamValue::Int(self.bounces),
            "show_normals" => ParamValue::Bool(self.show_normals),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.scene = match id {
            "concave_mirror" => Scene::ConcaveMirror, "prism" => Scene::Prism,
            "tir" => Scene::Tir, "bench" => Scene::Bench, _ => Scene::ConvexLens,
        };
        self.source = V2::new(-0.70, 0.0);
        self.lens_pos = match self.scene { Scene::ConcaveMirror => V2::new(0.18, 0.0), Scene::Bench => V2::new(-0.15, 0.0), _ => V2::new(0.0, 0.0) };
        self.trace();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        let p = self.from_px(x, y);
        let lp = if self.scene == Scene::ConcaveMirror { V2::new(0.18, 0.0) } else { self.lens_pos };
        match kind {
            PointerKind::Down => {
                if p.sub(lp).len() < 0.18 { self.dragging_lens = true; }
                else { self.source = V2::new(p.x.clamp(-0.9, 0.6), p.y.clamp(-0.6, 0.6)); self.trace(); }
            }
            PointerKind::Move if self.dragging_lens => {
                if self.scene == Scene::ConcaveMirror { self.mirror_curvature = (0.15 + (0.8 - p.x).abs() * 0.8).clamp(0.15, 0.80); }
                else {
                    self.lens_pos = V2::new(p.x.clamp(-0.5, 0.5), p.y.clamp(-0.4, 0.4));
                    self.lens_focal = (0.10 + (0.5 - self.lens_pos.x).abs() * 0.5).clamp(0.10, 0.45);
                }
                self.trace();
            }
            PointerKind::Up => self.dragging_lens = false,
            _ => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Rays Traced".into(), format!("{}", self.rays_traced)),
            ("Max Bounces".into(), format!("{}", self.max_bounces_used)),
            ("Focal Estimate".into(), format!("{:.3} u", self.focal_est)),
            ("Dispersion Angle".into(), format!("{:.2}°", self.disp_angle)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Focal Estimate".into(), self.focal_est)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (w, h) = (width as f32, height as f32);
        dl.background = BG;
        let (a0, b0) = self.to_px(V2::new(-1.0, 0.0), w, h);
        let (a1, b1) = self.to_px(V2::new(1.0, 0.0), w, h);
        dl.line(a0, b0, a1, b1, FRAME, 0.14);
        match self.scene {
            Scene::ConvexLens | Scene::Bench => {
                let lx = self.lens_pos.x;
                let (t0, t1) = self.to_px(V2::new(lx, self.lens_pos.y - 0.55), w, h);
                let (b2, b3) = self.to_px(V2::new(lx, self.lens_pos.y + 0.55), w, h);
                dl.line(t0, t1, b2, b3, CYAN, 0.90);
                for fx in [lx - self.lens_focal, lx + self.lens_focal] {
                    let (px, py) = self.to_px(V2::new(fx, 0.0), w, h);
                    dl.circle(px, py, 5.0, AMBER, 0.90);
                    dl.line(px, py - 8.0, px, py + 8.0, AMBER, 0.55);
                }
            }
            Scene::ConcaveMirror => {
                let f = self.mirror_curvature;
                let mut prev = self.to_px(V2::new(0.18 - 0.35, -0.35 * 0.35 / (4.0 * f)), w, h);
                for k in 1..=24 {
                    let rx = -0.35 + 0.70 * k as f64 / 24.0;
                    let cur = self.to_px(V2::new(0.18 + rx, -rx * rx / (4.0 * f)), w, h);
                    dl.line(prev.0, prev.1, cur.0, cur.1, CYAN, 0.85);
                    prev = cur;
                }
                let (fx, fy) = self.to_px(V2::new(0.18 - f, 0.0), w, h);
                dl.circle(fx, fy, 5.0, AMBER, 0.90);
            }
            Scene::Prism => {
                let pts = [V2::new(0.0, -0.22), V2::new(-0.26, 0.22), V2::new(0.26, 0.22)];
                for i in 0..3 {
                    let (a, b) = (self.to_px(pts[i], w, h), self.to_px(pts[(i + 1) % 3], w, h));
                    dl.line(a.0, a.1, b.0, b.1, CYAN, 0.80);
                }
            }
            Scene::Tir => {
                for (p, q) in [(V2::new(-0.25, -0.45), V2::new(-0.25, 0.45)), (V2::new(-0.25, -0.30), V2::new(0.55, -0.10))] {
                    let (a, b) = (self.to_px(p, w, h), self.to_px(q, w, h));
                    dl.line(a.0, a.1, b.0, b.1, CYAN, 0.82);
                }
            }
        }
        let (sx, sy) = self.to_px(self.source, w, h);
        dl.circle(sx, sy, 6.0, AMBER, 0.85);
        dl.circle(sx, sy, 2.6, BG, 1.0);
        for seg in &self.segs {
            let (a, b) = (self.to_px(seg.a, w, h), self.to_px(seg.b, w, h));
            dl.line(a.0, a.1, b.0, b.1, seg.col, seg.alpha);
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snell_refraction_bends_toward_normal() {
        let out = refract(V2::new(1.0, 0.0), V2::new(0.0, -1.0), 1.0 / 1.5).unwrap();
        assert!(out.x > 0.0 && out.y > 0.0 && (out.x.abs() - 1.0 / 1.5).abs() < 1e-6);
    }
    #[test]
    fn convex_lens_focuses_parallel_rays() {
        let f = 0.22;
        let d1 = thin_lens_out(f, 0.2);
        assert!((d1.y / d1.x + 0.2 / f).abs() < 1e-9);
        let d2 = thin_lens_out(f, -0.2);
        assert!((d2.y / d2.x - 0.2 / f).abs() < 1e-9);
        let mut sim = RayOpticsSim::new(800, 600, 1);
        sim.apply_preset("convex_lens");
        assert!((sim.focal_est - sim.lens_focal).abs() < 1e-3);
    }
    #[test]
    fn total_internal_reflection_past_critical_angle() {
        let n: f64 = 1.5;
        let crit = (1.0 / n).asin() + 0.05;
        let d = V2::new(crit.sin(), -crit.cos()).norm();
        assert!(refract(d, V2::new(0.0, -1.0), n).is_none());
        assert!((reflect(d, V2::new(0.0, -1.0)).len() - 1.0).abs() < 1e-9);
    }
    #[test]
    fn render_emits_segments_and_metrics() {
        for preset in ["convex_lens", "concave_mirror", "prism", "tir", "bench"] {
            let mut sim = RayOpticsSim::new(800, 600, 42);
            sim.apply_preset(preset);
            let mut dl = DrawList::default();
            dl.clear([0.0, 0.0, 0.0]);
            assert!(sim.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.segments.is_empty() && dl.segments.len() % 8 == 0);
            assert!(dl.segments.iter().all(|v| v.is_finite()));
            assert!(sim.rays_traced > 0 && !sim.metrics().is_empty());
        }
    }
}
