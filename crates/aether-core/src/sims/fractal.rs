use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};

const MAX_W: u32 = 360;
const MIN_ZOOM: f64 = 0.2;
const MAX_ZOOM: f64 = 200.0;
const MIN_ITER: i64 = 16;
const MAX_ITER: i64 = 512;

const FRACTAL_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "mandelbrot", label: "Mandelbrot" },
    SelectOption { value: "julia", label: "Julia" },
    SelectOption { value: "burning_ship", label: "Burning Ship" },
    SelectOption { value: "newton", label: "Newton" },
    SelectOption { value: "tricorn", label: "Tricorn" },
    SelectOption { value: "celtic", label: "Celtic" },
    SelectOption { value: "phoenix", label: "Phoenix" },
    SelectOption { value: "multibrot", label: "Multibrot" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("fractal", "Fractal", "mandelbrot", FRACTAL_OPTIONS),
    ParamSpec::range_unit("max_iter", "Max Iterations", 16.0, 512.0, 8.0, 160.0, "iter"),
    ParamSpec::range_unit("zoom", "Zoom", 0.2, 200.0, 0.1, 1.0, "x"),
    ParamSpec::range("center_x", "Center Re", -2.5, 1.5, 0.001, -0.5),
    ParamSpec::range("center_y", "Center Im", -1.5, 1.5, 0.001, 0.0),
    ParamSpec::range("julia_cx", "Julia c Re", -2.0, 2.0, 0.005, -0.7269),
    ParamSpec::range("julia_cy", "Julia c Im", -2.0, 2.0, 0.005, 0.1889),
    ParamSpec::range("exponent", "Multibrot Power", 2.0, 6.0, 1.0, 2.0),
    ParamSpec::range("palette_shift", "Palette Shift", 0.0, 1.0, 0.01, 0.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "mandelbrot_seashore", name: "Mandelbrot Seashore" },
    PresetSpec { id: "seahorse_valley", name: "Seahorse Valley" },
    PresetSpec { id: "julia_spiral", name: "Julia Spiral" },
    PresetSpec { id: "burning_ship", name: "Burning Ship" },
    PresetSpec { id: "newton", name: "Newton" },
    PresetSpec { id: "tricorn", name: "Tricorn" },
    PresetSpec { id: "multibrot_cubic", name: "Multibrot Cubic" },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind { Mandelbrot, Julia, BurningShip, Newton, Tricorn, Celtic, Phoenix, Multibrot }

impl Kind {
    fn from_id(id: &str) -> Self {
        match id {
            "julia" => Kind::Julia, "burning_ship" => Kind::BurningShip,
            "newton" => Kind::Newton, "tricorn" => Kind::Tricorn,
            "celtic" => Kind::Celtic, "phoenix" => Kind::Phoenix,
            "multibrot" => Kind::Multibrot, _ => Kind::Mandelbrot,
        }
    }
    fn id(self) -> &'static str {
        match self {
            Kind::Mandelbrot => "mandelbrot", Kind::Julia => "julia",
            Kind::BurningShip => "burning_ship", Kind::Newton => "newton",
            Kind::Tricorn => "tricorn", Kind::Celtic => "celtic",
            Kind::Phoenix => "phoenix", Kind::Multibrot => "multibrot",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Kind::Mandelbrot => "Mandelbrot", Kind::Julia => "Julia",
            Kind::BurningShip => "Burning Ship", Kind::Newton => "Newton",
            Kind::Tricorn => "Tricorn", Kind::Celtic => "Celtic",
            Kind::Phoenix => "Phoenix", Kind::Multibrot => "Multibrot",
        }
    }
}

pub struct FractalSim {
    kind: Kind, max_iter: u32, zoom: f64, center_x: f64, center_y: f64,
    julia_cx: f64, julia_cy: f64, exponent: u32, palette_shift: f64,
    width: u32, height: u32, field_w: u32, field_h: u32, field: Vec<f32>, screen: Vec<f32>,
    dirty: bool, dragging: bool, last_px: f32, last_py: f32, interior_frac: f64, mean_escape: f64,
}

impl FractalSim {
    pub const META: SimMeta = SimMeta {
        id: "fractal",
        name: "Fractal Explorer",
        category: "Fractals",
        description: "Interactive Mandelbrot, Julia, Burning Ship, Newton, Tricorn, Celtic, Phoenix and Multibrot fractals with smooth escape-time coloring.",
        equation: "z_{n+1} = z_n^2 + c",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, _seed: u64) -> Self {
        Self {
            kind: Kind::Mandelbrot, max_iter: 160, zoom: 1.0, center_x: -0.5, center_y: 0.0,
            julia_cx: -0.7269, julia_cy: 0.1889, exponent: 2, palette_shift: 0.0,
            width: width.max(1), height: height.max(1), field_w: 0, field_h: 0,
            field: Vec::new(), screen: Vec::new(), dirty: true,
            dragging: false, last_px: 0.0, last_py: 0.0, interior_frac: 0.0, mean_escape: 0.0,
        }
    }

    fn internal_size(width: u32, height: u32) -> (u32, u32) {
        let w = width.max(1);
        let h = height.max(1);
        let rw = w.min(MAX_W);
        let rh = ((h as f64 * rw as f64 / w as f64).round() as u32).max(1);
        (rw, rh)
    }

    /// Newton iteration for z^3 - 1 = 0; returns (iterations, basin 0..2).
    fn newton(&self, cr: f64, ci: f64) -> (u32, u8) {
        let (mut zr, mut zi) = (cr, ci);
        for i in 0..self.max_iter {
            let sr = zr * zr - zi * zi;
            let si = 2.0 * zr * zi;
            let nr = zr * sr - zi * si - 1.0;
            let ni = zr * si + zi * sr;
            let dr = 3.0 * sr;
            let di = 3.0 * si;
            let den = dr * dr + di * di;
            if den < 1e-12 { return (self.max_iter, 0); }
            let znr = zr - (nr * dr + ni * di) / den;
            let zni = zi - (ni * dr - nr * di) / den;
            let step2 = (znr - zr) * (znr - zr) + (zni - zi) * (zni - zi);
            zr = znr;
            zi = zni;
            if step2 < 1e-14 {
                let ang = zi.atan2(zr);
                let basin = if ang.abs() < 1.0 { 0 } else if ang > 0.0 { 1 } else { 2 };
                return (i + 1, basin);
            }
        }
        (self.max_iter, 0)
    }

    /// Returns (iterations, smooth escape value). Interior points return max_iter.
    fn escape(&self, cr: f64, ci: f64) -> (u32, f64) {
        if self.kind == Kind::Newton {
            let (it, basin) = self.newton(cr, ci);
            return (it, basin as f64);
        }
        let julia = self.kind == Kind::Julia;
        let (mut zr, mut zi) = if julia { (cr, ci) } else { (0.0, 0.0) };
        let (kr, ki) = if julia { (self.julia_cx, self.julia_cy) } else { (cr, ci) };
        let (mut zpr, mut zpi) = (0.0, 0.0);
        let (mut zr2, mut zi2) = (zr * zr, zi * zi);
        let mut i = 0u32;
        while i < self.max_iter && zr2 + zi2 <= 4.0 {
            match self.kind {
                Kind::BurningShip => {
                    let (ar, ai) = (zr.abs(), zi.abs());
                    zr = ar * ar - ai * ai + kr;
                    zi = 2.0 * ar * ai + ki;
                }
                Kind::Tricorn => {
                    zi = -2.0 * zr * zi + ki;
                    zr = zr2 - zi2 + kr;
                }
                Kind::Celtic => {
                    zi = 2.0 * zr * zi + ki;
                    zr = (zr2 - zi2).abs() + kr;
                }
                Kind::Phoenix => {
                    let (nr, ni) = (
                        zr2 - zi2 + kr + self.julia_cx * zpr - self.julia_cy * zpi,
                        2.0 * zr * zi + ki + self.julia_cx * zpi + self.julia_cy * zpr,
                    );
                    zpr = zr; zpi = zi;
                    zr = nr; zi = ni;
                }
                Kind::Multibrot if self.exponent > 2 => {
                    let (mut pr, mut pi) = (zr, zi);
                    for _ in 1..self.exponent {
                        let (tr, ti) = (pr * zr - pi * zi, pr * zi + pi * zr);
                        pr = tr; pi = ti;
                    }
                    zr = pr + kr; zi = pi + ki;
                }
                _ => {
                    zi = 2.0 * zr * zi + ki;
                    zr = zr2 - zi2 + kr;
                }
            }
            zr2 = zr * zr;
            zi2 = zi * zi;
            i += 1;
        }
        if i >= self.max_iter { return (self.max_iter, 0.0); }
        let log_zn = (zr2 + zi2).ln() * 0.5;
        let base = if self.kind == Kind::Multibrot && self.exponent > 2 {
            (self.exponent as f64).ln()
        } else {
            std::f64::consts::LN_2
        };
        let nu = (log_zn / base).ln() / base;
        (i, (i as f64 + 1.0 - nu).max(0.0))
    }

    /// Returns (normalized color in 0..1, iterations to escape/converge).
    fn eval(&self, cr: f64, ci: f64) -> (f32, f64) {
        if self.kind == Kind::Newton {
            let (it, basin) = self.newton(cr, ci);
            if it >= self.max_iter { return (0.0, self.max_iter as f64); }
            let base = match basin { 0 => 0.18, 1 => 0.48, _ => 0.78 };
            let ring = 0.10 * (0.5 + 0.5 * (it as f64 * 0.25).cos());
            return (((base + ring + self.palette_shift).rem_euclid(1.0)) as f32, it as f64);
        }
        let (it, mu) = self.escape(cr, ci);
        if it >= self.max_iter { return (0.0, self.max_iter as f64); }
        let phase = mu * 0.12 + self.palette_shift * std::f64::consts::TAU;
        let t = 0.5 + 0.5 * (phase.sin() * 0.65 + (phase * 0.5 + mu * 0.02).sin() * 0.35);
        (t.clamp(0.0, 1.0) as f32, it as f64)
    }

    fn compute_field(&mut self, rw: u32, rh: u32) {
        let n = (rw * rh) as usize;
        if self.field.len() != n { self.field.resize(n, 0.0); }
        let half_h = 1.5 / self.zoom;
        let half_w = half_h * (rw as f64 / rh as f64);
        let (x0, y0) = (self.center_x - half_w, self.center_y - half_h);
        let (dx, dy) = (2.0 * half_w / rw as f64, 2.0 * half_h / rh as f64);
        let max_f = self.max_iter as f64;
        let (mut interior, mut escaped, mut sum_it) = (0usize, 0usize, 0.0f64);
        for py in 0..rh {
            let ci = y0 + (py as f64 + 0.5) * dy;
            for px in 0..rw {
                let cr = x0 + (px as f64 + 0.5) * dx;
                let (v, iters) = self.eval(cr, ci);
                self.field[(py * rw + px) as usize] = v;
                if iters >= max_f { interior += 1; } else { escaped += 1; sum_it += iters; }
            }
        }
        let total = n.max(1) as f64;
        self.interior_frac = interior as f64 / total;
        self.mean_escape = if escaped > 0 { sum_it / escaped as f64 } else { 0.0 };
        self.field_w = rw;
        self.field_h = rh;
    }

    fn clamp_view(&mut self) {
        self.center_x = self.center_x.clamp(-2.5, 1.5);
        self.center_y = self.center_y.clamp(-1.5, 1.5);
        self.zoom = self.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
    }

    fn clear_render(&mut self) {
        self.dragging = false; self.interior_frac = 0.0; self.mean_escape = 0.0;
        self.field_w = 0; self.field_h = 0; self.dirty = true;
    }
}

impl Simulation for FractalSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(1); self.height = height.max(1); self.dirty = true;
    }

    fn reset(&mut self) {
        self.kind = Kind::Mandelbrot;
        self.max_iter = 160;
        self.zoom = 1.0;
        self.center_x = -0.5;
        self.center_y = 0.0;
        self.julia_cx = -0.7269;
        self.julia_cy = 0.1889;
        self.exponent = 2;
        self.palette_shift = 0.0;
        self.clear_render();
    }

    fn step(&mut self, _dt: f32) {}

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let mut ok = true;
        match key {
            "fractal" => if let Some(v) = value.as_str() { self.kind = Kind::from_id(v); } else { ok = false; },
            "max_iter" => if let Some(v) = value.as_i64() { self.max_iter = v.clamp(MIN_ITER, MAX_ITER) as u32; } else { ok = false; },
            "zoom" => if let Some(v) = value.as_f64() { self.zoom = v.clamp(MIN_ZOOM, MAX_ZOOM); } else { ok = false; },
            "center_x" => if let Some(v) = value.as_f64() { self.center_x = v.clamp(-2.5, 1.5); } else { ok = false; },
            "center_y" => if let Some(v) = value.as_f64() { self.center_y = v.clamp(-1.5, 1.5); } else { ok = false; },
            "julia_cx" => if let Some(v) = value.as_f64() { self.julia_cx = v.clamp(-2.0, 2.0); } else { ok = false; },
            "julia_cy" => if let Some(v) = value.as_f64() { self.julia_cy = v.clamp(-2.0, 2.0); } else { ok = false; },
            "exponent" => if let Some(v) = value.as_f64().or_else(|| value.as_i64().map(|n| n as f64)) {
                self.exponent = v.round().clamp(2.0, 6.0) as u32;
            } else { ok = false; },
            "palette_shift" => if let Some(v) = value.as_f64() { self.palette_shift = v.clamp(0.0, 1.0); } else { ok = false; },
            _ => ok = false,
        }
        if ok { self.dirty = true; }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "fractal" => ParamValue::Str(self.kind.id().to_string()),
            "max_iter" => ParamValue::Int(self.max_iter as i64),
            "zoom" => ParamValue::Float(self.zoom), "center_x" => ParamValue::Float(self.center_x),
            "center_y" => ParamValue::Float(self.center_y), "julia_cx" => ParamValue::Float(self.julia_cx),
            "julia_cy" => ParamValue::Float(self.julia_cy),
            "exponent" => ParamValue::Float(self.exponent as f64),
            "palette_shift" => ParamValue::Float(self.palette_shift),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.reset();
        match preset_id {
            "seahorse_valley" => { self.max_iter = 280; self.center_x = -0.745; self.center_y = 0.11; self.zoom = 25.0; }
            "julia_spiral" => { self.kind = Kind::Julia; self.max_iter = 200; self.julia_cx = -0.7269; self.julia_cy = 0.1889; self.zoom = 1.2; }
            "burning_ship" => { self.kind = Kind::BurningShip; self.max_iter = 180; self.center_x = -0.5; self.center_y = -0.5; self.zoom = 1.2; }
            "newton" => { self.kind = Kind::Newton; self.max_iter = 64; self.center_x = 0.0; self.center_y = 0.0; self.zoom = 1.1; }
            "tricorn" => { self.kind = Kind::Tricorn; self.max_iter = 200; self.center_x = 0.0; self.center_y = 0.0; self.zoom = 1.2; self.palette_shift = 0.15; }
            "celtic" => { self.kind = Kind::Celtic; self.max_iter = 200; self.center_x = -0.5; self.center_y = 0.0; self.zoom = 1.2; self.palette_shift = 0.25; }
            "phoenix" => { self.kind = Kind::Phoenix; self.max_iter = 220; self.center_x = 0.0; self.center_y = 0.0; self.zoom = 1.2; self.julia_cx = -0.5; self.julia_cy = 0.0; self.palette_shift = 0.35; }
            "multibrot_cubic" => { self.kind = Kind::Multibrot; self.exponent = 3; self.max_iter = 180; self.center_x = 0.0; self.center_y = 0.0; self.zoom = 1.2; self.palette_shift = 0.5; }
            _ => {}
        }
        self.dirty = true;
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => {
                if buttons & 1 != 0 { self.dragging = true; self.last_px = x; self.last_py = y; }
            }
            PointerKind::Move => {
                if self.dragging && buttons & 1 != 0 {
                    let (dx, dy) = ((x - self.last_px) as f64, (y - self.last_py) as f64);
                    let half_h = 1.5 / self.zoom;
                    let half_w = half_h * (self.width as f64 / self.height.max(1) as f64);
                    self.center_x -= dx / self.width.max(1) as f64 * 2.0 * half_w;
                    self.center_y -= dy / self.height.max(1) as f64 * 2.0 * half_h;
                    self.last_px = x; self.last_py = y;
                    self.clamp_view();
                    self.dirty = true;
                } else if self.dragging {
                    self.dragging = false;
                }
            }
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {
                let factor = if buttons != 0 { 0.85 } else { 1.18 };
                self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
                self.dirty = true;
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Fractal".into(), self.kind.label().into()),
            ("Max Iter".into(), format!("{}", self.max_iter)),
            ("Zoom".into(), format!("{:.2}x", self.zoom)),
            ("Center".into(), format!("({:.4}, {:.4})", self.center_x, self.center_y)),
            ("Interior".into(), format!("{:.1}%", self.interior_frac * 100.0)),
            ("Mean Escape".into(), format!("{:.1}", self.mean_escape)),
        ] // 6 metrics
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Mean Escape".into(), self.mean_escape))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        if width == 0 || height == 0 || out.len() < (width as usize * height as usize * 4) {
            return false;
        }
        if width != self.width || height != self.height {
            self.width = width; self.height = height; self.dirty = true;
        }
        let (rw, rh) = Self::internal_size(width, height);
        let screen_len = (width as usize) * (height as usize);
        if self.screen.len() != screen_len { self.screen.resize(screen_len, 0.0); }
        if self.dirty || self.field_w != rw || self.field_h != rh {
            self.compute_field(rw, rh);
            let (rw_u, rh_u) = (rw as usize, rh as usize);
            for y in 0..height as usize {
                let sy = ((y * rh_u) / height as usize).min(rh_u - 1);
                let row = sy * rw_u;
                for x in 0..width as usize {
                    let sx = ((x * rw_u) / width as usize).min(rw_u - 1);
                    self.screen[y * width as usize + x] = self.field[row + sx];
                }
            }
            self.dirty = false;
        }
        write_field(&self.screen, width as usize, height as usize, out, colormap, 0.0, 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interior_takes_max_iter_and_outside_escapes_fast() {
        let sim = FractalSim::new(320, 240, 1);
        assert_eq!(sim.kind, Kind::Mandelbrot);
        let (it_in, _) = sim.escape(0.0, 0.0);
        assert_eq!(it_in, sim.max_iter);
        let (it_out, _) = sim.escape(2.0, 2.0);
        assert!(it_out <= 2, "outside point took {it_out} iterations");
    }

    #[test]
    fn zoom_and_pan_change_render() {
        let (w, h) = (160u32, 120u32);
        let mut sim = FractalSim::new(w, h, 1);
        let mut a = vec![0u8; (w * h * 4) as usize];
        let mut b = vec![0u8; (w * h * 4) as usize];
        let mut c = vec![0u8; (w * h * 4) as usize];
        assert!(sim.render_field(&mut a, w, h, "copper"));
        sim.pointer(PointerKind::Wheel, 80.0, 60.0, 0);
        assert!(sim.zoom > 1.0);
        assert!(sim.render_field(&mut b, w, h, "copper"));
        assert_ne!(a, b);
        sim.pointer(PointerKind::Down, 80.0, 60.0, 1);
        sim.pointer(PointerKind::Move, 100.0, 70.0, 1);
        sim.pointer(PointerKind::Up, 100.0, 70.0, 0);
        assert!(sim.center_x < -0.5);
        assert!(sim.render_field(&mut c, w, h, "copper"));
        assert_ne!(b, c);
    }

    #[test]
    fn render_outputs_non_uniform_pixels() {
        let (w, h) = (180u32, 135u32);
        let mut sim = FractalSim::new(w, h, 1);
        let mut out = vec![0u8; (w * h * 4) as usize];
        assert!(sim.render_field(&mut out, w, h, "copper"));
        let mut colors = std::collections::HashSet::new();
        for px in out.chunks_exact(4) {
            assert_eq!(px[3], 255);
            colors.insert([px[0], px[1], px[2]]);
        }
        assert!(colors.len() > 16, "only {} distinct colors", colors.len());
        assert_eq!(sim.metrics().len(), 6);
        assert!(sim.primary_metric().is_some());
        sim.apply_preset("julia_spiral");
        assert_eq!(sim.kind, Kind::Julia);
    }

    #[test]
    fn new_fractals_palette_shift_and_reset_work() {
        let (w, h) = (64u32, 48u32);
        let mut sim = FractalSim::new(w, h, 1);
        let mut out = vec![0u8; (w * h * 4) as usize];
        for id in ["tricorn", "celtic", "phoenix", "multibrot"] {
            sim.set_param("fractal", ParamValue::Str(id.into()));
            if id == "multibrot" {
                sim.set_param("exponent", ParamValue::Float(3.0));
                assert_eq!(sim.param("exponent"), Some(ParamValue::Float(3.0)));
            }
            assert!(sim.render_field(&mut out, w, h, "copper"));
            assert!(out.chunks_exact(4).any(|px| px[0] > 0 || px[1] > 0 || px[2] > 0));
        }
        sim.apply_preset("mandelbrot_seashore");
        assert!(sim.render_field(&mut out, w, h, "copper"));
        let base = out.clone();
        sim.set_param("palette_shift", ParamValue::Float(0.5));
        assert_eq!(sim.param("palette_shift"), Some(ParamValue::Float(0.5)));
        assert!(sim.render_field(&mut out, w, h, "copper"));
        assert_ne!(base, out);
        sim.pointer(PointerKind::Wheel, 32.0, 24.0, 0);
        sim.reset();
        assert_eq!(sim.kind, Kind::Mandelbrot);
        assert_eq!(sim.zoom, 1.0);
        assert_eq!(sim.center_x, -0.5);
        assert_eq!(sim.center_y, 0.0);
        assert_eq!(sim.palette_shift, 0.0);
        assert_eq!(sim.exponent, 2);
    }
}
