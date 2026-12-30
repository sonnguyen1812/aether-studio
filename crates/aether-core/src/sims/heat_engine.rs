use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range_unit("t_hot", "Hot", 300.0, 1200.0, 10.0, 600.0, "K"),
    ParamSpec::range_unit("t_cold", "Cold", 100.0, 500.0, 10.0, 300.0, "K"),
    ParamSpec::range("compression_ratio", "Compression", 2.0, 12.0, 0.1, 6.0),
    ParamSpec::range("load", "Load", 0.0, 1.0, 0.05, 0.5),
    ParamSpec::range("speed", "Speed", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("molecule_count", "Molecules", 10.0, 120.0, 1.0, 48.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "carnot", name: "Carnot" }, PresetSpec { id: "stirling", name: "Stirling" },
    PresetSpec { id: "otto", name: "Otto" }, PresetSpec { id: "diesel", name: "Diesel" },
    PresetSpec { id: "rankine", name: "Rankine" },
];
const META_DEF: SimMeta = SimMeta {
    id: "heat_engine", name: "Heat Engine", category: "Thermodynamics",
    description: "Ideal gas piston engine with PV diagram and reservoirs.",
    equation: "W = Q_in - Q_out, eta = W / Q_in", controls: CONTROLS, presets: PRESETS, default_colormap: "inferno",
};
pub struct HeatEngineSim {
    w: u32, h: u32, seed: u64, mode: u8, t_hot: f64, t_cold: f64, comp_ratio: f64, load: f64,
    speed: f64, time_scale: f64, molecule_count: usize, phase: f64, steps: u64, work: f64,
    heat_in: f64, heat_out: f64, mols: Vec<(f64, f64, f64, f64)>, dragging: bool,
}
impl HeatEngineSim {
    pub const META: SimMeta = META_DEF;
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { w: width.max(64), h: height.max(64), seed, mode: 0, t_hot: 600.0, t_cold: 300.0,
            comp_ratio: 6.0, load: 0.5, speed: 1.0, time_scale: 1.0, molecule_count: 48, phase: 0.0, steps: 0,
            work: 0.0, heat_in: 0.0, heat_out: 0.0, mols: Vec::new(), dragging: false };
        s.seed_mols(); s
    }
    fn seed_mols(&mut self) {
        self.mols.clear();
        let mut st = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut rnd = || { st = st.wrapping_mul(6364136223846793005).wrapping_add(1); ((st >> 33) as f64) / (u32::MAX as f64) };
        for _ in 0..self.molecule_count.max(1) { self.mols.push((rnd(), rnd(), (rnd() - 0.5) * 1.4, (rnd() - 0.5) * 1.4)); }
    }
    fn temps(&self) -> (f64, f64) { let tc = self.t_cold.clamp(50.0, 1190.0); (self.t_hot.max(tc + 20.0), tc) }
    fn state_at(&self, ph: f64) -> (f64, f64, f64, u8) {
        let (g, r, (th, tc)) = (1.4, self.comp_ratio.max(1.5), self.temps());
        let p = ph.rem_euclid(1.0) * 4.0; let st = (p.floor() as usize).min(3) as u8;
        let u = (p - st as f64).clamp(0.0, 1.0);
        let (v, t) = match self.mode {
            0 => { let v4 = (tc / th).powf(1.0 / (g - 1.0)); let (v1, v2, v3) = (1.0, r, r * v4);
                match st { 0 => (v1 + (v2 - v1) * u, th), 1 => { let v = v2 + (v3 - v2) * u; (v, th * (v2 / v).powf(g - 1.0)) },
                    2 => (v3 + (v4 - v3) * u, tc), _ => { let v = v4 + (v1 - v4) * u; (v, tc * (v4 / v).powf(g - 1.0)) } } }
            1 => match st { 0 => (1.0 + (r - 1.0) * u, th), 1 => (r, th + (tc - th) * u), 2 => (r + (1.0 - r) * u, tc), _ => (1.0, tc + (th - tc) * u) },
            2 => { let t2 = tc * r.powf(g - 1.0); let t3 = th.max(t2 + 5.0); let t4 = t3 * r.powf(1.0 - g);
                match st { 0 => { let v = r + (1.0 - r) * u; (v, tc * (r / v).powf(g - 1.0)) }, 1 => (1.0, t2 + (t3 - t2) * u),
                    2 => { let v = 1.0 + (r - 1.0) * u; (v, t3 * (1.0 / v).powf(g - 1.0)) }, _ => (r, t4 + (tc - t4) * u) } }
            3 => { let t2 = tc * r.powf(g - 1.0); let t3 = th.max(t2 + 5.0); let vc = (t3 / t2).min(r); let t4 = t3 * (vc / r).powf(g - 1.0);
                match st { 0 => { let v = r + (1.0 - r) * u; (v, tc * (r / v).powf(g - 1.0)) }, 1 => { let v = 1.0 + (vc - 1.0) * u; (v, t2 * v) },
                    2 => { let v = vc + (r - vc) * u; (v, t3 * (vc / v).powf(g - 1.0)) }, _ => (r, t4 + (tc - t4) * u) } }
            _ => match st { 0 => (1.0, tc + (th - tc) * u), 1 => { let v = 1.0 + (r - 1.0) * u; (v, th * (1.0 / v).powf(0.25)) },
                2 => (r + (1.0 - r) * u, tc), _ => (1.0, tc) },
        };
        (v, t / v, t, st)
    }
    fn cycle_energy(&self) -> (f64, f64, f64) {
        let (g, r, (th, tc)) = (1.4, self.comp_ratio.max(1.5), self.temps());
        let (cv, cp) = (2.5, 3.5);
        match self.mode {
            0 | 1 => { let q = th * r.ln(); let w = q * (1.0 - tc / th); (w, q, q - w) }
            2 => { let t2 = tc * r.powf(g - 1.0); let t3 = th.max(t2 + 5.0); let t4 = t3 * r.powf(1.0 - g);
                let (qi, qo) = (cv * (t3 - t2), cv * (t4 - tc)); (qi - qo, qi, qo) }
            3 => { let t2 = tc * r.powf(g - 1.0); let t3 = th.max(t2 + 5.0); let vc = (t3 / t2).min(r); let t4 = t3 * (vc / r).powf(g - 1.0);
                let (qi, qo) = (cp * (t3 - t2), cv * (t4 - tc)); (qi - qo, qi, qo) }
            _ => { let qi = th * (1.0 + 0.5 * (r - 1.0)); let w = qi * (1.0 - tc / th) * 0.75; (w, qi, qi - w) }
        }
    }
    fn efficiency(&self) -> f64 { if self.heat_in > 1e-9 { (self.work / self.heat_in).clamp(0.0, 1.0) } else { 0.0 } }
    fn set_phase_from_x(&mut self, x: f32) {
        let frac = ((x - 40.0) / (self.w as f32 * 0.56 - 40.0)).clamp(0.05, 0.95) as f64;
        let (mut best, mut bd) = (0.0, f64::MAX);
        for i in 0..256 { let ph = i as f64 / 256.0; let d = (self.state_at(ph).0 / self.comp_ratio.max(1.5) - frac).abs(); if d < bd { bd = d; best = ph; } }
        self.phase = best;
    }
}
impl Simulation for HeatEngineSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.w = width.max(64); self.h = height.max(64); }
    fn reset(&mut self) { self.phase = 0.0; self.steps = 0; self.work = 0.0; self.heat_in = 0.0; self.heat_out = 0.0; self.seed_mols(); }
    fn step(&mut self, dt: f32) {
        let dt = (dt as f64).clamp(0.0, 0.1);
        let dph = dt * self.speed * self.time_scale * (0.25 + 0.5 * self.load);
        self.phase = (self.phase + dph).rem_euclid(1.0);
        let (w, qi, qo) = self.cycle_energy();
        self.work += w * dph; self.heat_in += qi * dph; self.heat_out += qo * dph;
        let spd = (0.3 + 0.7 * (self.t_hot / 600.0)) * dt * 2.0;
        for m in &mut self.mols { m.0 = (m.0 + m.2 * spd).rem_euclid(1.0); m.1 = (m.1 + m.3 * spd).rem_euclid(1.0); }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let v = value.as_f64().unwrap_or(0.0);
        match key {
            "t_hot" => self.t_hot = v.clamp(300.0, 1200.0), "t_cold" => self.t_cold = v.clamp(100.0, 500.0),
            "compression_ratio" => self.comp_ratio = v.clamp(2.0, 12.0), "load" => self.load = v.clamp(0.0, 1.0),
            "speed" => self.speed = v.clamp(0.1, 3.0), "time_scale" => self.time_scale = v.clamp(0.1, 4.0),
            "molecule_count" => { self.molecule_count = v.clamp(10.0, 120.0) as usize; self.seed_mols(); },
            "seed" => { self.seed = v.max(1.0) as u64; self.seed_mols(); }, _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "t_hot" => ParamValue::Float(self.t_hot), "t_cold" => ParamValue::Float(self.t_cold),
            "compression_ratio" => ParamValue::Float(self.comp_ratio), "load" => ParamValue::Float(self.load),
            "speed" => ParamValue::Float(self.speed), "molecule_count" => ParamValue::Int(self.molecule_count as i64),
            "time_scale" => ParamValue::Float(self.time_scale), "seed" => ParamValue::Int(self.seed as i64), _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        match id {
            "carnot" => { self.mode = 0; self.t_hot = 600.0; self.t_cold = 300.0; self.comp_ratio = 6.0; }
            "stirling" => { self.mode = 1; self.t_hot = 700.0; self.t_cold = 300.0; self.comp_ratio = 4.0; }
            "otto" => { self.mode = 2; self.t_hot = 900.0; self.t_cold = 300.0; self.comp_ratio = 8.0; }
            "diesel" => { self.mode = 3; self.t_hot = 1000.0; self.t_cold = 300.0; self.comp_ratio = 10.0; }
            "rankine" => { self.mode = 4; self.t_hot = 800.0; self.t_cold = 300.0; self.comp_ratio = 5.0; }
            _ => return,
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => { self.dragging = true; self.set_phase_from_x(x); }
            PointerKind::Move if self.dragging && buttons != 0 => self.set_phase_from_x(x),
            PointerKind::Up => self.dragging = false, _ => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let t = self.state_at(self.phase).2;
        vec![("Efficiency".into(), format!("{:.1}%", self.efficiency() * 100.0)),
            ("Work Output".into(), format!("{:.1} J", self.work)), ("Heat In".into(), format!("{:.1} J", self.heat_in)),
            ("Heat Out".into(), format!("{:.1} J", self.heat_out)), ("Temperature".into(), format!("{:.0} K", t)),
            ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Efficiency".into(), self.efficiency())) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (w, h) = (width as f32, height as f32);
        let (v, p, t, st) = self.state_at(self.phase);
        let (th, tc) = self.temps(); let r = self.comp_ratio.max(1.5);
        let tf = ((t - tc) / (th - tc).max(1.0)).clamp(0.0, 1.0) as f32;
        let (hot_col, wall) = ([1.0, 0.25 + 0.35 * (1.0 - tf), 0.15], [0.55, 0.62, 0.72]);
        let (x0, x1, yc, ch) = (40.0, w * 0.56, h * 0.44, h * 0.34);
        let (yt, yb) = (yc - ch * 0.5, yc + ch * 0.5);
        dl.line(x0, yt, x1, yt, wall, 0.9); dl.line(x0, yb, x1, yb, wall, 0.9);
        dl.line(x0, yt, x0, yb, wall, 0.9); dl.line(x1, yt, x1, yb, wall, 0.9);
        let vmax = if self.mode == 0 { r * (tc / th).powf(1.0 / 0.4) } else { r };
        let px = x0 + (x1 - x0) * (v / vmax).clamp(0.08, 0.92) as f32;
        dl.line(px, yt + 4.0, px, yb - 4.0, [0.85, 0.88, 0.92], 1.0);
        dl.line(px + 6.0, yc, x1 + 24.0, yc, [0.6, 0.65, 0.72], 0.9);
        let (gx0, gx1, gy0, gy1) = (x0 + 6.0, (px - 6.0).max(x0 + 8.0), yt + 6.0, yb - 6.0);
        for &(mx, my, _, _) in &self.mols { dl.circle(gx0 + (gx1 - gx0) * mx as f32, gy0 + (gy1 - gy0) * my as f32, 2.6, hot_col, 0.95); }
        let (hy, cy) = (h * 0.86, h * 0.08);
        dl.line(x0 + 20.0, hy, x0 + 120.0, hy, [0.95, 0.2, 0.15], 0.9); dl.line(x0 + 20.0, cy, x0 + 120.0, cy, [0.2, 0.55, 1.0], 0.9);
        let midx = (x0 + px) * 0.5;
        if st == 0 || st == 1 || (self.mode == 0 && st == 3) {
            dl.line(midx, hy - 4.0, midx, yb + 4.0, [1.0, 0.3, 0.2], 0.85); dl.circle(midx, yb + 4.0, 3.5, [1.0, 0.35, 0.2], 0.9);
        } else {
            dl.line(midx, yt - 4.0, midx, cy + 4.0, [0.25, 0.6, 1.0], 0.85); dl.circle(midx, yt - 4.0, 3.5, [0.3, 0.65, 1.0], 0.9);
        }
        let (pvx, pvy, pvw, pvh) = (w * 0.64, h * 0.12, w * 0.31, h * 0.66);
        dl.line(pvx, pvy, pvx + pvw, pvy, wall, 0.7); dl.line(pvx, pvy + pvh, pvx + pvw, pvy + pvh, wall, 0.7);
        dl.line(pvx, pvy, pvx, pvy + pvh, wall, 0.7); dl.line(pvx + pvw, pvy, pvx + pvw, pvy + pvh, wall, 0.7);
        let mut pmax = 1e-6f64; for i in 0..64 { pmax = pmax.max(self.state_at(i as f64 / 64.0).1); }
        let map = |vv: f64, pp: f64| -> (f32, f32) {
            (pvx + 8.0 + (vv / (vmax * 1.05)).clamp(0.0, 1.0) as f32 * (pvw - 16.0),
             pvy + pvh - 8.0 - (pp / (pmax * 1.08)).clamp(0.0, 1.0) as f32 * (pvh - 16.0))
        };
        let s0 = self.state_at(0.0); let mut prev = map(s0.0, s0.1);
        for i in 1..=64 {
            let ph = i as f64 / 64.0; let (vv, pp, _, _) = self.state_at(ph); let cur = map(vv, pp);
            let col = if ph <= self.phase + 1e-9 { [1.0, 0.82, 0.25] } else { [0.35, 0.65, 0.75] };
            dl.line(prev.0, prev.1, cur.0, cur.1, col, 0.95); prev = cur;
        }
        for k in 0..18 {
            let (vt, pt) = { let s = self.state_at(k as f64 / 36.0); (s.0, s.1) };
            let (vb, pb) = { let s = self.state_at(0.5 + k as f64 / 36.0); (s.0, s.1) };
            if vb > vt { let (a, b) = (map(vt, pt), map(vb, pb)); dl.line(a.0, a.1, b.0, b.1, [0.45, 0.8, 0.65], 0.28); }
        }
        let cur = map(v, p); dl.circle(cur.0, cur.1, 4.5, [1.0, 0.95, 0.4], 1.0); true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carnot_efficiency_matches() {
        let mut s = HeatEngineSim::new(800, 600, 42); s.apply_preset("carnot");
        s.set_param("t_hot", ParamValue::Float(600.0)); s.set_param("t_cold", ParamValue::Float(300.0));
        for _ in 0..200 { s.step(0.016); }
        assert!((s.efficiency() - 0.5).abs() < 0.02);
    }
    #[test]
    fn work_output_positive() {
        let mut s = HeatEngineSim::new(800, 600, 7); s.apply_preset("otto");
        for _ in 0..100 { s.step(0.02); }
        assert!(s.work > 0.0 && s.heat_in > 0.0 && s.heat_out > 0.0);
    }
    #[test]
    fn render_and_presets() {
        let mut s = HeatEngineSim::new(800, 600, 1);
        for id in ["carnot", "stirling", "otto", "diesel", "rankine"] {
            s.apply_preset(id); s.step(0.05);
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.segments.is_empty() && !dl.circles.is_empty());
            assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
        }
    }
}
