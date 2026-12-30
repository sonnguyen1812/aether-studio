use aether_core::engine::{ParamValue, Simulation};
use aether_core::math::fft::{fft1d, fft2d};
use aether_core::math::ode::{rk4_step, velocity_verlet_step};
use aether_core::sims::nbody::NBodySim;
use aether_core::sims::quantum::QuantumSim;

#[test]
fn rk4_harmonic_oscillator_order_four() {
    let omega = 1.0_f64;
    let f = |y: &[f64], out: &mut [f64]| {
        out[0] = y[1];
        out[1] = -omega * omega * y[0];
    };
    let t_end: f64 = 4.0;
    let dts = [0.2, 0.1, 0.05, 0.025];
    let mut errors = Vec::new();
    for &dt in &dts {
        let steps = (t_end / dt).round() as usize;
        let mut y = vec![1.0, 0.0];
        let mut next = vec![0.0, 0.0];
        for _ in 0..steps {
            rk4_step(&f, &y, dt, &mut next);
            y.copy_from_slice(&next);
        }
        let exact_x = (omega * t_end).cos();
        let exact_v = -omega * (omega * t_end).sin();
        errors.push((y[0] - exact_x).hypot(y[1] - exact_v));
    }
    let mut sum_order = 0.0;
    for w in errors.windows(2) {
        let ratio = w[0] / w[1];
        sum_order += ratio.log2();
    }
    let avg_order = sum_order / (errors.len() - 1) as f64;
    assert!(
        avg_order > 3.5,
        "expected ~4th order RK4, got avg order {avg_order}, errors={errors:?}"
    );
}

#[test]
fn velocity_verlet_energy_conservation_and_scaling() {
    let omega = 2.0_f64;
    let accel = |q: &[f64], a: &mut [f64]| {
        a[0] = -omega * omega * q[0];
    };
    let energy = |q: f64, v: f64| 0.5 * v * v + 0.5 * omega * omega * q * q;

    let max_drift = |dt: f64, steps: usize| -> f64 {
        let mut q = vec![1.0];
        let mut v = vec![0.0];
        let e0 = energy(q[0], v[0]);
        let mut worst = 0.0_f64;
        for _ in 0..steps {
            velocity_verlet_step(&mut q, &mut v, &accel, dt);
            let de = (energy(q[0], v[0]) - e0).abs();
            if de > worst {
                worst = de;
            }
        }
        worst
    };

    // Fixed physical duration T = 20.0: halving dt reduces energy error ~4x
    let d_coarse = max_drift(0.2, 100);
    let d_med = max_drift(0.1, 200);
    let d_fine = max_drift(0.05, 400);
    assert!(d_coarse > 0.0);
    assert!(
        d_coarse / d_med > 3.0 && d_med / d_fine > 3.0,
        "expected ~4x reduction: {d_coarse}, {d_med}, {d_fine}"
    );
    // Long run boundedness (5000 steps, T = 50)
    let d_long = max_drift(0.05, 5000);
    assert!(d_long < 1e-2, "long-run drift too high: {d_long}");
}

#[test]
fn fft_roundtrip_parseval_and_2d() {
    for &n in &[16usize, 64, 256] {
        let mut re: Vec<f64> = (0..n)
            .map(|i| {
                let x = std::f64::consts::TAU * i as f64 / n as f64;
                (3.0 * x).sin() + 0.5 * (5.0 * x).cos()
            })
            .collect();
        let mut im: Vec<f64> = (0..n)
            .map(|i| {
                let x = std::f64::consts::TAU * i as f64 / n as f64;
                0.25 * (2.0 * x).sin()
            })
            .collect();
        let orig_re = re.clone();
        let orig_im = im.clone();
        let time_energy: f64 = re.iter().zip(&im).map(|(r, i)| r * r + i * i).sum();

        fft1d(&mut re, &mut im, false);
        let freq_energy: f64 = re.iter().zip(&im).map(|(r, i)| r * r + i * i).sum();
        let parseval_rel = ((freq_energy / n as f64) - time_energy).abs() / time_energy;
        assert!(
            parseval_rel < 1e-10,
            "n={n}: Parseval mismatch rel={parseval_rel}"
        );

        fft1d(&mut re, &mut im, true);
        let max_err = re
            .iter()
            .zip(&orig_re)
            .zip(im.iter().zip(&orig_im))
            .map(|((r, r0), (i, i0))| (r - r0).hypot(i - i0))
            .fold(0.0_f64, f64::max);
        assert!(max_err < 1e-10, "n={n}: round-trip error {max_err}");
    }

    // 2D FFT round-trip and Parseval on a non-square 8x16 grid
    let (w, h) = (8usize, 16usize);
    let mut re = vec![0.0; w * h];
    let mut im = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            let fx = x as f64 / w as f64;
            let fy = y as f64 / h as f64;
            re[y * w + x] = (std::f64::consts::TAU * (fx + 2.0 * fy)).sin();
            im[y * w + x] = 0.4 * (std::f64::consts::TAU * (2.0 * fx - fy)).cos();
        }
    }
    let orig_re = re.clone();
    let orig_im = im.clone();
    let e_time: f64 = re.iter().zip(&im).map(|(r, i)| r * r + i * i).sum();
    fft2d(&mut re, &mut im, w, h, false);
    let e_freq: f64 = re.iter().zip(&im).map(|(r, i)| r * r + i * i).sum();
    let rel = ((e_freq / (w * h) as f64) - e_time).abs() / e_time;
    assert!(rel < 1e-10, "2D Parseval mismatch: {rel}");
    fft2d(&mut re, &mut im, w, h, true);
    let max_err = re
        .iter()
        .zip(&orig_re)
        .zip(im.iter().zip(&orig_im))
        .map(|((r, r0), (i, i0))| (r - r0).hypot(i - i0))
        .fold(0.0_f64, f64::max);
    assert!(max_err < 1e-10, "2D round-trip error: {max_err}");
}

#[test]
fn figure_eight_energy_drift_small_and_scales_with_dt() {
    let run = |dt: f64, total_time: f64| -> f64 {
        let mut sim = NBodySim::new(800, 600, 1337);
        sim.apply_preset("figure_eight");
        sim.set_param("dt", ParamValue::Float(dt));
        sim.reset();
        let e0 = sim.compute_energy().2;
        let steps = (total_time / dt).round() as usize;
        for _ in 0..steps {
            sim.step(1.0 / 60.0);
        }
        let e1 = sim.compute_energy().2;
        ((e1 - e0) / e0.abs()).abs()
    };

    let t = 2.4_f64;
    let drift_coarse = run(0.004, t);
    let drift_fine = run(0.002, t);
    assert!(
        drift_coarse < 0.02,
        "figure-8 drift too high: {drift_coarse}"
    );
    assert!(
        drift_fine < 0.02,
        "figure-8 fine drift too high: {drift_fine}"
    );
    assert!(
        drift_fine <= drift_coarse * 1.1 + 1e-12,
        "halving dt should not increase drift: coarse={drift_coarse}, fine={drift_fine}"
    );
}

fn quantum_norm(sim: &QuantumSim) -> f64 {
    sim.metrics()
        .into_iter()
        .find(|(k, _)| k == "Norm ⟨ψ|ψ⟩")
        .and_then(|(_, v)| v.parse().ok())
        .expect("norm metric present")
}

#[test]
fn quantum_norm_conserved_over_100_steps() {
    let mut sim = QuantumSim::new(800, 600, 1337);
    sim.apply_preset("harmonic");
    let norm0 = quantum_norm(&sim);
    assert!((norm0 - 1.0).abs() < 1e-6, "initial norm {norm0}");
    for _ in 0..100 {
        sim.step(1.0 / 60.0);
    }
    let norm1 = quantum_norm(&sim);
    assert!(
        (norm1 - norm0).abs() < 1e-4,
        "norm drifted from {norm0} to {norm1}"
    );
}

#[test]
fn barnes_hut_solar_system_energy_bounded_across_theta() {
    let run = |theta: f64| -> f64 {
        let mut sim = NBodySim::new(800, 600, 1337);
        sim.apply_preset("solar_system");
        // count=120 produces 36 bodies (> 32), exercising the Barnes-Hut quadtree
        sim.set_param("count", ParamValue::Int(120));
        sim.set_param("theta", ParamValue::Float(theta));
        let e0 = sim.compute_energy().2;
        for _ in 0..150 {
            sim.step(1.0 / 60.0);
        }
        let e1 = sim.compute_energy().2;
        ((e1 - e0) / e0.abs()).abs()
    };

    let drift_low_theta = run(0.3);
    let drift_high_theta = run(0.9);
    assert!(
        drift_low_theta < 0.05,
        "theta=0.3 drift too high: {drift_low_theta}"
    );
    assert!(
        drift_high_theta < 0.05,
        "theta=0.9 drift too high: {drift_high_theta}"
    );
    assert!(
        drift_low_theta <= drift_high_theta * 1.5 + 0.01,
        "theta=0.3 ({drift_low_theta}) should be comparable or better than theta=0.9 ({drift_high_theta})"
    );
}
