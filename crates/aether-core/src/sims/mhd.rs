use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::fft::fft2d;

const N: usize = 64;
const NN: usize = N * N;
const TAU: f64 = std::f64::consts::TAU;
const PI: f64 = std::f64::consts::PI;
const DX: f64 = TAU / N as f64;

const VIEWS: &[SelectOption] = &[
    SelectOption { value: "current", label: "Current j" },
    SelectOption { value: "vorticity", label: "Vorticity ω" },
    SelectOption { value: "bmag", label: "|B| Field" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("resistivity", "Resistivity η", 0.0002, 0.05, 0.0002, 0.002),
    ParamSpec::range("viscosity", "Viscosity ν", 0.0002, 0.05, 0.0002, 0.002),
    ParamSpec::range("alfven_speed", "Alfven Speed", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("dt", "Time Step", 0.001, 0.02, 0.001, 0.01),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View", "current", VIEWS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "orszag_tang", name: "Orszag-Tang Vortex" },
    PresetSpec { id: "current_sheet", name: "Current Sheet" },
    PresetSpec { id: "kelvin_helmholtz", name: "Kelvin-Helmholtz" },
    PresetSpec { id: "magnetosonic", name: "Magnetosonic Pulse" },
    PresetSpec { id: "taylor_green", name: "Taylor-Green MHD" },
];

pub struct MhdSim {
    w: Vec<f64>,
    a: Vec<f64>,
    psi: Vec<f64>,
    j: Vec<f64>,
    bx: Vec<f64>,
    by: Vec<f64>,
    nu: f64,
    eta: f64,
    alfven: f64,
    dt: f64,
    time_scale: f64,
    view: String,
    seed: u64,
    preset: String,
    steps: u64,
    width: u32,
    height: u32,
}

impl MhdSim {
    pub const META: SimMeta = SimMeta {
        id: "mhd",
        name: "Magnetohydrodynamics",
        category: "Plasma",
        description: "2D incompressible MHD in vorticity-flux form (ω, A) with spectral Poisson solver.",
        equation: "ω_t + {ψ,ω} = {A,j} + ν∇²ω,  A_t + {ψ,A} = η∇²A",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            w: vec![0.0; NN], a: vec![0.0; NN], psi: vec![0.0; NN], j: vec![0.0; NN],
            bx: vec![0.0; NN], by: vec![0.0; NN],
            nu: 0.002, eta: 0.002, alfven: 1.0, dt: 0.01, time_scale: 1.0,
            view: "current".into(), seed: seed.max(1), preset: "orszag_tang".into(),
            steps: 0, width, height,
        };
        s.apply_preset("orszag_tang");
        s
    }

    fn k1d(i: usize) -> f64 {
        if i <= N / 2 { i as f64 } else { i as f64 - N as f64 }
    }

    fn solve_poisson(f: &[f64]) -> Vec<f64> {
        let mut re = f.to_vec();
        let mut im = vec![0.0; NN];
        fft2d(&mut re, &mut im, N, N, false);
        for y in 0..N {
            let ky = Self::k1d(y);
            for x in 0..N {
                let kx = Self::k1d(x);
                let k2 = kx * kx + ky * ky;
                let i = y * N + x;
                if k2 > 1e-12 { re[i] /= k2; im[i] /= k2; } else { re[i] = 0.0; im[i] = 0.0; }
            }
        }
        fft2d(&mut re, &mut im, N, N, true);
        re
    }

    #[inline]
    fn dx(f: &[f64], x: usize, y: usize) -> f64 {
        (f[y * N + (x + 1) % N] - f[y * N + (x + N - 1) % N]) / (2.0 * DX)
    }

    #[inline]
    fn dy(f: &[f64], x: usize, y: usize) -> f64 {
        (f[((y + 1) % N) * N + x] - f[((y + N - 1) % N) * N + x]) / (2.0 * DX)
    }

    #[inline]
    fn lap(f: &[f64], x: usize, y: usize) -> f64 {
        let (xm, xp) = ((x + N - 1) % N, (x + 1) % N);
        let (ym, yp) = ((y + N - 1) % N, (y + 1) % N);
        (f[y * N + xp] + f[y * N + xm] + f[yp * N + x] + f[ym * N + x] - 4.0 * f[y * N + x]) / (DX * DX)
    }

    fn refresh(&mut self) {
        self.psi = Self::solve_poisson(&self.w);
        self.j = Self::solve_poisson(&self.a);
        for y in 0..N {
            for x in 0..N {
                let i = y * N + x;
                self.bx[i] = self.alfven * Self::dy(&self.a, x, y);
                self.by[i] = -self.alfven * Self::dx(&self.a, x, y);
            }
        }
    }

    fn rhs(&self, w: &[f64], a: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let psi = Self::solve_poisson(w);
        let j = Self::solve_poisson(a);
        let mut rw = vec![0.0; NN];
        let mut ra = vec![0.0; NN];
        for y in 0..N {
            for x in 0..N {
                let i = y * N + x;
                let (px, py) = (Self::dx(&psi, x, y), Self::dy(&psi, x, y));
                let (wx, wy) = (Self::dx(w, x, y), Self::dy(w, x, y));
                let (ax, ay) = (Self::dx(a, x, y), Self::dy(a, x, y));
                let (jx, jy) = (Self::dx(&j, x, y), Self::dy(&j, x, y));
                let bw = px * wy - py * wx;
                let aj = (ax * jy - ay * jx) * self.alfven;
                let wa = px * ay - py * ax;
                rw[i] = -bw + aj + self.nu * Self::lap(w, x, y);
                ra[i] = -wa + self.eta * Self::lap(a, x, y);
            }
        }
        (rw, ra)
    }

    fn cfl_dt(&self) -> f64 {
        let mut vmax = 0.0f64;
        for y in 0..N {
            for x in 0..N {
                let vx = Self::dy(&self.psi, x, y);
                let vy = -Self::dx(&self.psi, x, y);
                vmax = vmax.max((vx * vx + vy * vy).sqrt());
            }
        }
        let cfl = 0.2 * DX / (vmax + self.alfven + 1.0);
        let visc = 0.1 * DX * DX / (self.nu + self.eta).max(1e-9);
        cfl.min(visc)
    }

    fn rk2_step(&mut self, h: f64) {
        let (k1w, k1a) = self.rhs(&self.w, &self.a);
        let mut wm = vec![0.0; NN];
        let mut am = vec![0.0; NN];
        for i in 0..NN {
            wm[i] = self.w[i] + 0.5 * h * k1w[i];
            am[i] = self.a[i] + 0.5 * h * k1a[i];
        }
        let (k2w, k2a) = self.rhs(&wm, &am);
        for i in 0..NN {
            self.w[i] += h * k2w[i];
            self.a[i] += h * k2a[i];
        }
        self.steps += 1;
    }

    #[inline]
    fn view_val(&self, i: usize) -> f32 {
        match self.view.as_str() {
            "vorticity" => self.w[i] as f32,
            "bmag" => (self.bx[i] * self.bx[i] + self.by[i] * self.by[i]).sqrt() as f32,
            _ => self.j[i] as f32,
        }
    }

    fn apply_preset_impl(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        self.steps = 0;
        let ph = (self.seed % 360) as f64 * PI / 180.0;
        for y in 0..N {
            let fy = y as f64 * DX;
            for x in 0..N {
                let fx = x as f64 * DX;
                let i = y * N + x;
                let (w, a) = match preset_id {
                    "current_sheet" => {
                        let u = (fy - PI) / 0.4;
                        (0.08 * (fx + ph).sin() * (fy - PI).cos(),
                         0.4 * u.cosh().ln() + 0.04 * (fx + ph).cos() * (fy - PI).cos())
                    }
                    "kelvin_helmholtz" => {
                        let dy = fy - PI;
                        let sech2 = 1.0 / (dy / 0.35).cosh().powi(2);
                        (-0.5 / 0.35 * sech2 + 0.05 * (2.0 * fx + ph).sin() * dy.cos(),
                         0.1 * fy.cos() + 0.03 * (2.0 * fx + ph).sin() * dy.cos())
                    }
                    "magnetosonic" => {
                        let g = (-((fx - PI) / 0.45).powi(2)).exp();
                        (0.4 * g * (fy + 0.3 * ph).sin(), 0.3 * g * (fy + ph).cos() + 0.08 * fy.sin())
                    }
                    "taylor_green" => {
                        let p = 0.2 * ph.sin();
                        (2.0 * (fx + p).sin() * (fy + p).sin(),
                         0.25 * ((fx + p).cos() + (fy + p).cos()))
                    }
                    _ => (fx.cos() + fy.cos(), fy.cos() + 0.5 * (2.0 * fx).cos()),
                };
                self.w[i] = w;
                self.a[i] = a;
            }
        }
        self.refresh();
    }
}

impl Simulation for MhdSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    fn reset(&mut self) {
        let p = self.preset.clone();
        self.apply_preset_impl(&p);
    }

    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale;
        if total <= 0.0 { return; }
        let hmax = self.dt.min(self.cfl_dt()).max(1e-5);
        let n = ((total / hmax).ceil() as usize).clamp(1, 8);
        let h = (total / n as f64).min(hmax);
        for _ in 0..n {
            self.rk2_step(h);
        }
        self.refresh();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "resistivity" => if let Some(v) = value.as_f64() { self.eta = v.clamp(1e-5, 0.2); },
            "viscosity" => if let Some(v) = value.as_f64() { self.nu = v.clamp(1e-5, 0.2); },
            "alfven_speed" => if let Some(v) = value.as_f64() {
                self.alfven = v.clamp(0.0, 5.0);
                self.refresh();
            },
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(1e-4, 0.1); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.0, 8.0); },
            "view_mode" => if let Some(s) = value.as_str() { self.view = s.to_string(); },
            "seed" => if let Some(v) = value.as_i64() {
                self.seed = v.max(1) as u64;
                let p = self.preset.clone();
                self.apply_preset_impl(&p);
            },
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "resistivity" => ParamValue::Float(self.eta),
            "viscosity" => ParamValue::Float(self.nu),
            "alfven_speed" => ParamValue::Float(self.alfven),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view.clone()),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) { self.apply_preset_impl(preset_id); }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let active = kind == PointerKind::Down || (kind == PointerKind::Move && buttons != 0);
        if !active { return; }
        let (u, v) = if x.abs() <= 1.5 && y.abs() <= 1.5 {
            (x as f64, y as f64)
        } else {
            (x as f64 / self.width.max(1) as f64, y as f64 / self.height.max(1) as f64)
        };
        let (gx, gy) = (u * TAU, v * TAU);
        let sign = if buttons == 2 { -1.0 } else { 1.0 };
        for yi in 0..N {
            let dy = (yi as f64 * DX - gy + PI).rem_euclid(TAU) - PI;
            for xi in 0..N {
                let dx = (xi as f64 * DX - gx + PI).rem_euclid(TAU) - PI;
                let g = (-(dx * dx + dy * dy) / (2.0 * 0.35 * 0.35)).exp();
                if g > 1e-4 {
                    let i = yi * N + xi;
                    self.w[i] += sign * 4.0 * g;
                    self.a[i] += sign * 1.5 * g;
                }
            }
        }
        self.refresh();
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let (mut ke, mut me, mut jmax, mut divb) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for y in 0..N {
            for x in 0..N {
                let i = y * N + x;
                let vx = Self::dy(&self.psi, x, y);
                let vy = -Self::dx(&self.psi, x, y);
                ke += vx * vx + vy * vy;
                me += self.bx[i] * self.bx[i] + self.by[i] * self.by[i];
                jmax = jmax.max(self.j[i].abs());
                let db = Self::dx(&self.bx, x, y) + Self::dy(&self.by, x, y);
                divb += db * db;
            }
        }
        let inv = 1.0 / NN as f64;
        let ke = 0.5 * ke * inv;
        let me = 0.5 * me * inv;
        let divb = (divb * inv).sqrt();
        vec![
            ("Magnetic Energy".into(), format!("{me:.4}")),
            ("Kinetic Energy".into(), format!("{ke:.4}")),
            ("Max Current".into(), format!("{jmax:.4}")),
            ("div B residual".into(), format!("{divb:.2e}")),
            ("Steps".into(), self.steps.to_string()),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        let m = self.metrics();
        let v = m.first().and_then(|(_, s)| s.parse().ok()).unwrap_or(0.0);
        Some(("Magnetic Energy".into(), v))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width.max(1) as usize, height.max(1) as usize);
        if out.len() < w * h * 4 { return false; }
        let mut field = vec![0.0f32; w * h];
        let (mut mn, mut mx) = (f32::INFINITY, f32::NEG_INFINITY);
        for py in 0..h {
            let fy = (py as f64 + 0.5) * N as f64 / h as f64 - 0.5;
            let y0 = fy.floor() as isize;
            let ty = (fy - y0 as f64) as f32;
            let (ym, yp) = (y0.rem_euclid(N as isize) as usize, (y0 + 1).rem_euclid(N as isize) as usize);
            for px in 0..w {
                let fx = (px as f64 + 0.5) * N as f64 / w as f64 - 0.5;
                let x0 = fx.floor() as isize;
                let tx = (fx - x0 as f64) as f32;
                let (xm, xp) = (x0.rem_euclid(N as isize) as usize, (x0 + 1).rem_euclid(N as isize) as usize);
                let v00 = self.view_val(ym * N + xm);
                let v10 = self.view_val(ym * N + xp);
                let v01 = self.view_val(yp * N + xm);
                let v11 = self.view_val(yp * N + xp);
                let v = (v00 * (1.0 - tx) + v10 * tx) * (1.0 - ty)
                    + (v01 * (1.0 - tx) + v11 * tx) * ty;
                field[py * w + px] = v;
                mn = mn.min(v);
                mx = mx.max(v);
            }
        }
        write_field(&field, w, h, out, colormap, mn, mx);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> MhdSim {
        let mut s = MhdSim::new(800, 600, 42);
        s.apply_preset("orszag_tang");
        s
    }

    #[test]
    fn div_b_near_zero() {
        let mut s = setup();
        s.step(0.01);
        let m = s.metrics();
        let db: f64 = m.iter().find(|(k, _)| k == "div B residual").unwrap().1.parse().unwrap();
        assert!(db < 1e-8, "div B residual too large: {db}");
    }

    #[test]
    fn energies_finite_bounded() {
        let mut s = setup();
        for _ in 0..5 { s.step(0.01); }
        let m = s.metrics();
        for (k, v) in &m {
            if k == "Steps" { continue; }
            let x: f64 = v.parse().unwrap();
            assert!(x.is_finite(), "{k} not finite: {v}");
        }
        let me: f64 = m[0].1.parse().unwrap();
        let ke: f64 = m[1].1.parse().unwrap();
        assert!(me > 0.0 && me < 100.0, "mag energy out of bounds: {me}");
        assert!(ke > 0.0 && ke < 100.0, "kin energy out of bounds: {ke}");
    }

    #[test]
    fn orszag_tang_evolves_and_renders() {
        let mut s = setup();
        let w0 = s.w.clone();
        s.step(0.02);
        assert!(s.steps > 0);
        let diff: f64 = s.w.iter().zip(&w0).map(|(a, b)| (a - b).abs()).sum();
        assert!(diff > 1e-6, "field did not evolve");
        let (w, h) = (64u32, 64u32);
        let mut out = vec![0u8; (w * h * 4) as usize];
        assert!(s.render_field(&mut out, w, h, "viridis"));
        let (mut mn, mut mx) = (255u8, 0u8);
        for p in out.chunks_exact(4) {
            assert_eq!(p[3], 255);
            mn = mn.min(p[0]);
            mx = mx.max(p[0]);
        }
        assert!(mx > mn, "rendered field is uniform");
    }
}
