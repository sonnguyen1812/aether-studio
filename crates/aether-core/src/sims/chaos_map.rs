use std::f64::consts::PI;
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
const BG: [f32; 3] = [0.043, 0.055, 0.067];
const COPPER: [f32; 3] = [0.820, 0.541, 0.271];
const CYAN: [f32; 3] = [0.435, 0.702, 0.784];
const SAGE: [f32; 3] = [0.498, 0.714, 0.522];
const PARCH: [f32; 3] = [0.925, 0.906, 0.863];
const MAP_OPTS: &[SelectOption] = &[SelectOption { value: "logistic", label: "Logistic" }, SelectOption { value: "henon", label: "Hénon" }, SelectOption { value: "standard", label: "Standard" }, SelectOption { value: "tent", label: "Tent" }];
const VIEW_OPTS: &[SelectOption] = &[SelectOption { value: "bifurcation", label: "Bifurcation" }, SelectOption { value: "cobweb", label: "Cobweb" }, SelectOption { value: "lyapunov", label: "Lyapunov" }];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("map", "Map", "logistic", MAP_OPTS), ParamSpec::range("r", "r / a / K", 0.0, 6.5, 0.001, 3.7),
    ParamSpec::range("x0", "Initial x0", 0.001, 0.999, 0.001, 0.4), ParamSpec::range("iterations", "Iterations", 10.0, 1000.0, 10.0, 120.0),
    ParamSpec::range("transient", "Transient", 0.0, 1000.0, 10.0, 200.0), ParamSpec::select("view", "View", "bifurcation", VIEW_OPTS),
    ParamSpec::range("resolution", "Resolution", 1.0, 4.0, 1.0, 2.0), ParamSpec::range("seed", "Seed", 1.0, 10000.0, 1.0, 1337.0)];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "logistic_bifurcation", name: "Logistic Bifurcation" }, PresetSpec { id: "period_doubling", name: "Period Doubling" },
    PresetSpec { id: "chaos_windows", name: "Chaos & Windows" }, PresetSpec { id: "henon_attractor", name: "Hénon Attractor" }, PresetSpec { id: "cobweb_plot", name: "Cobweb Plot" }];
#[derive(Clone, Copy, PartialEq, Eq)]
enum MapKind { Logistic, Henon, Standard, Tent }
#[derive(Clone, Copy, PartialEq, Eq)]
enum View { Bifurcation, Cobweb, Lyapunov }
impl MapKind {
    fn from_id(s: &str) -> Self { match s { "henon" => Self::Henon, "standard" => Self::Standard, "tent" => Self::Tent, _ => Self::Logistic } }
    fn id(self) -> &'static str { match self { Self::Logistic => "logistic", Self::Henon => "henon", Self::Standard => "standard", Self::Tent => "tent" } }
    fn label(self) -> &'static str { match self { Self::Logistic => "Logistic", Self::Henon => "Hénon", Self::Standard => "Standard", Self::Tent => "Tent" } }
    fn default_r(self) -> f64 { match self { Self::Logistic => 3.7, Self::Henon => 1.4, Self::Standard => 1.2, Self::Tent => 1.9 } }
    fn eff_r(self, r: f64) -> f64 { match self { Self::Logistic => r.clamp(0.0, 4.0), Self::Henon => r.clamp(0.0, 1.5), Self::Tent => r.clamp(0.0, 2.0), Self::Standard => r } }
    fn x_range(self) -> (f64, f64) { match self { Self::Logistic | Self::Tent => (0.0, 1.0), Self::Henon => (-1.5, 1.5), Self::Standard => (-PI, PI) } }
    fn r_range(self) -> (f64, f64) { match self { Self::Logistic => (2.4, 4.0), Self::Tent => (1.0, 2.0), Self::Henon => (0.8, 1.4), Self::Standard => (0.0, 2.0 * PI) } }
    fn advance(self, r: f64, x: f64, y: f64) -> (f64, f64) {
        match self {
            Self::Logistic => (r * x * (1.0 - x), 0.0),
            Self::Tent => (r * if x < 0.5 { x } else { 1.0 - x }, 0.0),
            Self::Henon => (1.0 - r * x * x + y, 0.3 * x),
            Self::Standard => { let p = y + r * x.sin(); ((x + p).rem_euclid(2.0 * PI) - PI, p) }
        }
    }
}
impl View {
    fn from_id(s: &str) -> Self { match s { "cobweb" => Self::Cobweb, "lyapunov" => Self::Lyapunov, _ => Self::Bifurcation } }
    fn id(self) -> &'static str { match self { Self::Bifurcation => "bifurcation", Self::Cobweb => "cobweb", Self::Lyapunov => "lyapunov" } }
}
fn lyap_at(map: MapKind, r: f64, x0: f64, trans: usize, iters: usize) -> f64 {
    let eps = 1.0e-7;
    let (mut ax, mut ay) = (x0, 0.0);
    for _ in 0..trans { let (nx, ny) = map.advance(r, ax, ay); ax = nx; ay = ny; }
    let (mut bx, mut by) = (ax + eps, ay);
    let (mut sum, mut n) = (0.0, 0usize);
    for _ in 0..iters {
        let (nax, nay) = map.advance(r, ax, ay);
        let (nbx, nby) = map.advance(r, bx, by);
        ax = nax; ay = nay;
        let (dx, dy) = (nbx - ax, nby - ay);
        let norm = dx.hypot(dy);
        if norm.is_finite() && norm > 1.0e-15 {
            sum += (norm / eps).ln(); n += 1;
            let s = eps / norm; bx = ax + dx * s; by = ay + dy * s;
        } else { bx = ax + eps; by = ay; }
    }
    if n > 0 { sum / n as f64 } else { 0.0 }
}
pub struct ChaosMapSim {
    width: u32, height: u32, seed: u64, map: MapKind, view: View, r: f64, x0: f64,
    iterations: usize, transient: usize, resolution: usize, orbit: Vec<f64>, lyap: f64, mean: f64,
    period: usize, chaotic: bool, points: usize, dragging: bool,
}
impl ChaosMapSim {
    pub const META: SimMeta = SimMeta { id: "chaos_map", name: "Chaos Maps & Bifurcation", category: "Chaos",
        description: "Discrete chaos maps: logistic bifurcation, Lyapunov curves, cobweb orbits, Hénon, standard and tent maps.",
        equation: "x_{n+1} = r x_n (1 − x_n); Hénon: x' = 1 − a x² + y, y' = 0.3x; Standard: p' = p + K sin θ",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper" };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self { width: width.max(64), height: height.max(64), seed: if seed == 0 { 1337 } else { seed },
            map: MapKind::Logistic, view: View::Bifurcation, r: 3.7, x0: 0.4, iterations: 120, transient: 200,
            resolution: 2, orbit: Vec::with_capacity(256), lyap: 0.0, mean: 0.0, period: 0, chaotic: false, points: 0, dragging: false };
        sim.recompute(); sim
    }
    fn recompute(&mut self) {
        let r = self.map.eff_r(self.r);
        let (mut x, mut y) = (self.x0.clamp(0.001, 0.999), 0.0);
        for _ in 0..self.transient { let (nx, ny) = self.map.advance(r, x, y); x = nx; y = ny; }
        let eps = 1.0e-7;
        let (mut bx, mut by) = (x + eps, y);
        self.orbit.clear();
        let (mut sum, mut lsum, mut ln) = (0.0, 0.0, 0usize);
        for _ in 0..self.iterations {
            let (nx, ny) = self.map.advance(r, x, y);
            let (nbx, nby) = self.map.advance(r, bx, by);
            x = nx; y = ny;
            if !x.is_finite() || x.abs() > 1.0e6 { x = self.x0; y = 0.0; }
            self.orbit.push(x);
            if self.orbit.len() > 256 { self.orbit.remove(0); }
            sum += x;
            let (dx, dy) = (nbx - x, nby - y);
            let norm = dx.hypot(dy);
            if norm.is_finite() && norm > 1.0e-15 {
                lsum += (norm / eps).ln(); ln += 1;
                let s = eps / norm; bx = x + dx * s; by = y + dy * s;
            } else { bx = x + eps; by = y; }
        }
        self.mean = if self.iterations > 0 { sum / self.iterations as f64 } else { 0.0 };
        self.lyap = if ln > 0 { lsum / ln as f64 } else { 0.0 };
        self.chaotic = self.lyap > 0.01;
        self.period = 0;
        let (n, tail) = (self.orbit.len(), self.orbit.len().min(64));
        if tail >= 2 && !self.chaotic {
            'outer: for p in 1..=tail / 2 {
                for i in (tail - p)..tail {
                    if (self.orbit[n - tail + i] - self.orbit[n - tail + i - p]).abs() > 1.0e-5 { continue 'outer; }
                }
                self.period = p; break;
            }
            if self.period == 0 { self.period = 1; }
        }
        self.points = self.orbit.len();
    }
    fn my(&self, v: f64, lo: f64, hi: f64, h: f32, m: f32) -> f32 {
        m + (1.0 - ((v - lo) / (hi - lo).max(1.0e-9)).clamp(0.0, 1.0) as f32) * (h - 2.0 * m)
    }
    fn px(&self, v: f64, lo: f64, hi: f64, w: f32, m: f32) -> f32 {
        m + ((v - lo) / (hi - lo).max(1.0e-9)).clamp(0.0, 1.0) as f32 * (w - 2.0 * m)
    }
    fn draw_bifurcation(&mut self, dl: &mut DrawList, w: f32, h: f32) {
        let m = 36.0;
        let ((rmin, rmax), (xmin, xmax)) = (self.map.r_range(), self.map.x_range());
        let cols = ((w as usize) / 2).clamp(60, 380);
        let samples = (self.resolution * 2).clamp(1, 8);
        let (trans, iters) = (self.transient.min(100), self.iterations.min(60));
        let x0 = self.x0.clamp(xmin, xmax);
        for i in 0..cols {
            let t = i as f64 / (cols - 1) as f64;
            let r = self.map.eff_r(rmin + (rmax - rmin) * t);
            let (mut x, mut y) = (x0, 0.0);
            for _ in 0..trans { let (nx, ny) = self.map.advance(r, x, y); x = nx; y = ny; }
            for _ in 0..iters { let (nx, ny) = self.map.advance(r, x, y); x = nx; y = ny; }
            let px = m + t as f32 * (w - 2.0 * m);
            for _ in 0..samples {
                let (nx, ny) = self.map.advance(r, x, y); x = nx; y = ny;
                if x.is_finite() && x >= xmin && x <= xmax {
                    dl.circle(px, self.my(x, xmin, xmax, h, m), 1.1, COPPER, 0.7); self.points += 1;
                }
            }
        }
        dl.line(m, h - m, w - m, h - m, SAGE, 0.2);
    }
    fn draw_lyapunov(&mut self, dl: &mut DrawList, w: f32, h: f32) {
        let m = 36.0;
        let (rmin, rmax) = self.map.r_range();
        let (lo, hi) = (-2.0, 1.2);
        let cols = ((w as usize) / 2).clamp(80, 420);
        let (trans, iters) = (self.transient.min(120), self.iterations.min(120));
        let mut prev: Option<(f32, f32)> = None;
        for i in 0..cols {
            let t = i as f64 / (cols - 1) as f64;
            let r = self.map.eff_r(rmin + (rmax - rmin) * t);
            let lam = lyap_at(self.map, r, self.x0, trans, iters);
            let (px, py) = (m + t as f32 * (w - 2.0 * m), self.my(lam, lo, hi, h, m));
            if let Some((qx, qy)) = prev { dl.line(qx, qy, px, py, if lam > 0.0 { COPPER } else { CYAN }, 0.85); }
            prev = Some((px, py)); self.points += 1;
        }
        let zero = self.my(0.0, lo, hi, h, m);
        dl.line(m, zero, w - m, zero, SAGE, 0.35);
    }
    fn draw_cobweb(&mut self, dl: &mut DrawList, w: f32, h: f32) {
        let m = 36.0;
        let (xmin, xmax) = self.map.x_range();
        let r = self.map.eff_r(self.r);
        dl.line(m, h - m, w - m, m, SAGE, 0.25);
        let segs = 180usize;
        let mut prev = (m, self.my(self.map.advance(r, xmin, 0.0).0, xmin, xmax, h, m));
        for i in 1..=segs {
            let x = xmin + (xmax - xmin) * i as f64 / segs as f64;
            let (fx, _) = self.map.advance(r, x, 0.0);
            let (px, py) = (m + (i as f32 / segs as f32) * (w - 2.0 * m), self.my(fx, xmin, xmax, h, m));
            dl.line(prev.0, prev.1, px, py, CYAN, 0.5); prev = (px, py);
        }
        let n = self.orbit.len();
        if n >= 2 {
            let steps = (n - 1).min(self.iterations.max(1));
            let mut x = self.orbit[n - steps - 1];
            for i in (n - steps)..n {
                let nx = self.orbit[i];
                let (px, py) = (self.px(x, xmin, xmax, w, m), self.my(nx, xmin, xmax, h, m));
                dl.line(px, self.my(x, xmin, xmax, h, m), px, py, COPPER, 0.75);
                dl.line(px, py, self.px(nx, xmin, xmax, w, m), py, COPPER, 0.75);
                x = nx; self.points += 1;
            }
            let lx = *self.orbit.last().unwrap_or(&self.x0);
            dl.circle(self.px(lx, xmin, xmax, w, m), self.my(lx, xmin, xmax, h, m), 3.5, PARCH, 0.95);
        }
        dl.line(m, h - m, w - m, h - m, SAGE, 0.2);
    }
}
impl Simulation for ChaosMapSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }
    fn reset(&mut self) { self.recompute(); }
    fn step(&mut self, _dt: f32) {}
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "map" => if let Some(s) = value.as_str() {
                let next = MapKind::from_id(s);
                if next != self.map { self.map = next; self.r = next.default_r(); self.recompute(); }
            },
            "view" => if let Some(s) = value.as_str() { self.view = View::from_id(s); self.recompute(); },
            "r" => if let Some(v) = value.as_f64() { self.r = v.clamp(0.0, 6.5); self.recompute(); },
            "x0" => if let Some(v) = value.as_f64() { self.x0 = v.clamp(0.001, 0.999); self.recompute(); },
            "iterations" => if let Some(v) = value.as_i64() { self.iterations = v.clamp(10, 1000) as usize; self.recompute(); },
            "transient" => if let Some(v) = value.as_i64() { self.transient = v.clamp(0, 1000) as usize; self.recompute(); },
            "resolution" => if let Some(v) = value.as_i64() { self.resolution = v.clamp(1, 4) as usize; },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "map" => ParamValue::Str(self.map.id().into()), "view" => ParamValue::Str(self.view.id().into()), "r" => ParamValue::Float(self.r), "x0" => ParamValue::Float(self.x0),
            "iterations" => ParamValue::Int(self.iterations as i64), "transient" => ParamValue::Int(self.transient as i64), "resolution" => ParamValue::Int(self.resolution as i64), "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.map = MapKind::Logistic; self.x0 = 0.4; self.iterations = 120; self.transient = 200; self.resolution = 2;
        match preset_id {
            "period_doubling" => { self.view = View::Cobweb; self.r = 3.2; }
            "chaos_windows" => { self.view = View::Lyapunov; self.r = 3.9; self.iterations = 240; }
            "henon_attractor" => { self.map = MapKind::Henon; self.view = View::Cobweb; self.r = 1.4; self.x0 = 0.1; }
            "cobweb_plot" => { self.view = View::Cobweb; self.r = 3.8; self.x0 = 0.2; }
            _ => { self.view = View::Bifurcation; self.r = 3.7; }
        }
        self.recompute();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, buttons: u32) {
        let w = self.width.max(64) as f32;
        match kind {
            PointerKind::Down | PointerKind::Move => {
                if buttons & 1 == 0 { self.dragging = false; return; }
                self.dragging = true;
                let t = ((x - 36.0) / (w - 72.0).max(1.0)).clamp(0.0, 1.0) as f64;
                if self.view == View::Cobweb { self.x0 = 0.001 + t * 0.998; }
                else { let (rmin, rmax) = self.map.r_range(); self.r = (rmin + (rmax - rmin) * t).clamp(0.0, 6.5); }
                self.recompute();
            }
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => { self.r = (self.r + if buttons != 0 { -0.05 } else { 0.05 }).clamp(0.0, 6.5); self.recompute(); }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let regime = if self.chaotic { "Chaotic".to_string() } else { format!("Period-{}", self.period.max(1)) };
        vec![
            ("Map".into(), self.map.label().into()), ("r / a / K".into(), format!("{:.4}", self.r)),
            ("Lyapunov λ".into(), format!("{:+.4}", self.lyap)), ("Orbit Mean".into(), format!("{:.4}", self.mean)),
            ("Regime".into(), regime), ("Points Plotted".into(), format!("{}", self.points)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Lyapunov λ".into(), self.lyap)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        dl.background = BG;
        let (w, h) = (width.max(64) as f32, height.max(64) as f32);
        self.points = 0;
        match self.view {
            View::Bifurcation => self.draw_bifurcation(dl, w, h),
            View::Lyapunov => self.draw_lyapunov(dl, w, h),
            View::Cobweb => self.draw_cobweb(dl, w, h),
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn logistic(r: f64) -> ChaosMapSim {
        let mut s = ChaosMapSim::new(800, 600, 1337); s.set_param("r", ParamValue::Float(r)); s
    }
    #[test]
    fn logistic_fixed_and_chaos_regimes() {
        let s = logistic(2.8);
        let fixed = 1.0 - 1.0 / 2.8;
        assert!((*s.orbit.last().unwrap() - fixed).abs() < 1.0e-4);
        assert!(!s.chaotic && s.lyap < 0.0 && s.period == 1);
        let s = logistic(3.2);
        assert!(!s.chaotic && s.lyap < 0.0 && s.period == 2, "period={} lyap={}", s.period, s.lyap);
        let s = logistic(4.0);
        assert!(s.chaotic && s.lyap > 0.3, "lyap={}", s.lyap);
        assert!((s.mean - 0.5).abs() < 0.05, "mean={}", s.mean);
    }
    #[test]
    fn render_emits_geometry() {
        for view in ["bifurcation", "cobweb", "lyapunov"] {
            let mut s = ChaosMapSim::new(800, 600, 1337);
            s.set_param("view", ParamValue::Str(view.into()));
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(dl.segments.len() >= 8 || dl.circles.len() >= 7);
            assert!(dl.segments.chunks_exact(8).all(|x| x.iter().all(|v| v.is_finite())));
            assert!(dl.circles.chunks_exact(7).all(|c| c[0].is_finite() && c[1].is_finite() && c[2] > 0.0));
        }
    }
}
