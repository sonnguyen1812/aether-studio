use aether_core::engine::colormaps::colormap_name;
use aether_core::engine::{json_escape, AetherEngine};
use aether_core::math::fft::fft1d;
use aether_core::math::ode::{rk4_step, velocity_verlet_step};
use aether_core::sims::all_meta;
use std::time::Instant;

fn jf(v: f64) -> String {
    if v.is_finite() { format!("{v:.6e}") } else { "null".into() }
}

fn jopt(v: Option<f64>) -> String {
    v.map(jf).unwrap_or_else(|| "null".into())
}

fn observed_order(dts: &[f64], errs: &[f64]) -> Vec<Option<f64>> {
    let mut out = vec![None];
    for i in 1..dts.len().min(errs.len()) {
        let ratio = errs[i - 1] / errs[i];
        let step_ratio = dts[i - 1] / dts[i];
        out.push(if ratio.is_finite() && ratio > 0.0 && step_ratio > 1.0 {
            Some(ratio.ln() / step_ratio.ln())
        } else {
            None
        });
    }
    out
}

fn mean_order(orders: &[Option<f64>]) -> Option<f64> {
    let vals: Vec<f64> = orders.iter().filter_map(|o| *o).filter(|v| v.is_finite()).collect();
    if vals.is_empty() { None } else { Some(vals.iter().sum::<f64>() / vals.len() as f64) }
}

fn fmt_opt(o: Option<f64>) -> String {
    o.map(|v| format!("{v:.3}")).unwrap_or_else(|| "n/a".into())
}

fn rk4_harmonic_error(dt: f64, t_end: f64, omega: f64) -> f64 {
    let f = |y: &[f64], out: &mut [f64]| {
        out[0] = y[1];
        out[1] = -omega * omega * y[0];
    };
    let mut y = [1.0, 0.0];
    let mut next = [0.0, 0.0];
    let steps = (t_end / dt).round() as usize;
    for _ in 0..steps {
        rk4_step(&f, &y, dt, &mut next);
        y = next;
    }
    let ex = (omega * t_end).cos();
    let ev = -omega * (omega * t_end).sin();
    ((y[0] - ex).powi(2) + (y[1] - ev).powi(2)).sqrt()
}

fn verlet_harmonic_drift(dt: f64, t_end: f64, omega: f64) -> (f64, f64) {
    let accel = |q: &[f64], a: &mut [f64]| {
        a[0] = -omega * omega * q[0];
    };
    let energy = |q: &[f64], v: &[f64]| 0.5 * v[0] * v[0] + 0.5 * omega * omega * q[0] * q[0];
    let mut q = [1.0];
    let mut v = [0.0];
    let steps = (t_end / dt).round() as usize;
    let e0 = energy(&q, &v);
    let mut max_drift = 0.0f64;
    for _ in 0..steps {
        velocity_verlet_step(&mut q, &mut v, &accel, dt);
        let d = ((energy(&q, &v) - e0) / e0).abs();
        if d > max_drift { max_drift = d; }
    }
    let final_drift = ((energy(&q, &v) - e0) / e0).abs();
    (max_drift, final_drift)
}

fn fft_study() -> Vec<(usize, f64, f64, f64, Option<f64>)> {
    let sizes = [256usize, 1024, 4096, 16384];
    let repeats = 5u32;
    let mut rows = Vec::new();
    let mut prev: Option<(f64, f64)> = None;
    for &n in &sizes {
        let orig: Vec<f64> = (0..n)
            .map(|i| {
                let x = i as f64;
                let noise = ((i as u64).wrapping_mul(2654435761) % 1000) as f64 / 1000.0 - 0.5;
                (0.37 * x).sin() + 0.5 * (0.11 * x).cos() + 0.25 * noise
            })
            .collect();
        let mut re = orig.clone();
        let mut im = vec![0.0; n];
        fft1d(&mut re, &mut im, false);
        fft1d(&mut re, &mut im, true);
        let max_err = re
            .iter()
            .zip(&orig)
            .zip(&im)
            .map(|((r, o), i)| {
                let (r, o, i) = (*r, *o, *i);
                ((r - o).powi(2) + i * i).sqrt()
            })
            .fold(0.0f64, f64::max);
        let iters = (65536usize / n).max(1);
        let mut best_ms = f64::INFINITY;
        for _ in 0..repeats {
            let mut re = orig.clone();
            let mut im = vec![0.0; n];
            let t0 = Instant::now();
            for _ in 0..iters {
                re.copy_from_slice(&orig);
                im.fill(0.0);
                fft1d(&mut re, &mut im, false);
                fft1d(&mut re, &mut im, true);
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0 / iters as f64;
            if ms < best_ms { best_ms = ms; }
        }
        let work = n as f64 * (n as f64).log2();
        let ns_per_work = best_ms * 1e6 / work;
        let scaling = prev.map(|(pms, pwork)| (best_ms / pms) / (work / pwork));
        rows.push((n, max_err, best_ms, ns_per_work, scaling));
        prev = Some((best_ms, work));
    }
    rows
}

fn metric_f64(json: &str, key: &str) -> Option<f64> {
    let needle = format!("[\"{key}\",\"");
    let start = json.find(needle.as_str())? + needle.len();
    let rest = &json[start..];
    let end = rest.find('"')?;
    rest[..end].trim().trim_end_matches('%').parse::<f64>().ok()
}

fn sample_drift(engine: &mut AetherEngine) -> f64 {
    let json = String::from_utf8_lossy(engine.metrics_json()).to_string();
    metric_f64(&json, "Energy Drift").unwrap_or(f64::NAN)
}

fn figure8_study(total_steps: u32) -> (Vec<(u32, f64)>, f64) {
    let mut engine = AetherEngine::new();
    if !engine.create("nbody", 800, 600, 1337) {
        return (Vec::new(), f64::NAN);
    }
    engine.apply_preset("figure_eight");
    let mut samples = vec![(0u32, sample_drift(&mut engine))];
    let mut max_drift = 0.0f64;
    let sample_every = 100u32.max(total_steps / 6).max(1);
    for step in 1..=total_steps {
        engine.step(1.0 / 60.0);
        if step % sample_every == 0 || step == total_steps {
            let d = sample_drift(&mut engine);
            if d.is_finite() && d > max_drift { max_drift = d; }
            samples.push((step, d));
        }
    }
    (samples, max_drift)
}

pub fn run_convergence() {
    let dts = [0.2, 0.1, 0.05, 0.025];
    let (omega, t_end) = (1.0, 10.0);

    let rk_errs: Vec<f64> = dts.iter().map(|&dt| rk4_harmonic_error(dt, t_end, omega)).collect();
    let rk_orders = observed_order(&dts, &rk_errs);
    let rk_mean = mean_order(&rk_orders);

    let verlet: Vec<(f64, f64)> = dts.iter().map(|&dt| verlet_harmonic_drift(dt, t_end, omega)).collect();
    let verlet_max: Vec<f64> = verlet.iter().map(|&(m, _)| m).collect();
    let verlet_orders = observed_order(&dts, &verlet_max);
    let verlet_mean = mean_order(&verlet_orders);
    let verlet_bounded = verlet.iter().all(|&(m, f)| f <= m + 1e-12);

    let fft_rows = fft_study();
    let fft_max_err = fft_rows.iter().map(|r| r.1).fold(0.0f64, f64::max);

    let nbody_steps = 600u32;
    let (f8_samples, f8_max_drift) = figure8_study(nbody_steps);
    let f8_final = f8_samples.last().map(|&(_, d)| d).unwrap_or(f64::NAN);

    let rk_rows_json: Vec<String> = dts
        .iter()
        .enumerate()
        .map(|(i, &dt)| {
            format!("{{\"dt\":{},\"error\":{},\"observedOrder\":{}}}", jf(dt), jf(rk_errs[i]), jopt(rk_orders[i]))
        })
        .collect();
    let verlet_rows_json: Vec<String> = dts
        .iter()
        .enumerate()
        .map(|(i, &dt)| {
            format!(
                "{{\"dt\":{},\"maxEnergyDrift\":{},\"finalEnergyDrift\":{},\"observedOrder\":{}}}",
                jf(dt), jf(verlet[i].0), jf(verlet[i].1), jopt(verlet_orders[i])
            )
        })
        .collect();
    let fft_rows_json: Vec<String> = fft_rows
        .iter()
        .map(|&(n, err, ms, ns_work, scaling)| {
            format!(
                "{{\"size\":{n},\"roundTripMaxError\":{},\"ms\":{},\"nsPerNLogN\":{},\"scalingRatio\":{}}}",
                jf(err), jf(ms), jf(ns_work), jopt(scaling)
            )
        })
        .collect();
    let f8_json: Vec<String> = f8_samples
        .iter()
        .map(|&(step, drift)| format!("{{\"step\":{step},\"energyDriftPct\":{}}}", jf(drift)))
        .collect();

    let json = format!(
        "{{\"tool\":\"aether-cli convergence\",\"rk4Harmonic\":{{\"omega\":{},\"tEnd\":{},\"rows\":[{}],\"meanObservedOrder\":{}}},\"velocityVerletHarmonic\":{{\"omega\":{},\"tEnd\":{},\"rows\":[{}],\"meanObservedOrder\":{},\"bounded\":{}}},\"fft\":{{\"rows\":[{}],\"maxRoundTripError\":{}}},\"nbodyFigureEight\":{{\"steps\":{nbody_steps},\"samples\":[{}],\"maxDriftPct\":{},\"finalDriftPct\":{}}}}}",
        jf(omega), jf(t_end), rk_rows_json.join(","), jopt(rk_mean),
        jf(omega), jf(t_end), verlet_rows_json.join(","), jopt(verlet_mean), verlet_bounded,
        fft_rows_json.join(","), jf(fft_max_err),
        f8_json.join(","), jf(f8_max_drift), jf(f8_final)
    );
    println!("{json}");

    println!("\nRK4 harmonic oscillator (omega={omega}, T={t_end}):");
    println!("{:>8} {:>14} {:>10}", "DT", "ERROR", "ORDER");
    for (i, &dt) in dts.iter().enumerate() {
        println!("{:>8} {:>14.6e} {:>10}", dt, rk_errs[i], fmt_opt(rk_orders[i]));
    }
    println!("  mean observed order: {}", fmt_opt(rk_mean));

    println!("\nVelocity Verlet harmonic oscillator (omega={omega}, T={t_end}):");
    println!("{:>8} {:>14} {:>14} {:>10}", "DT", "MAX_DRIFT", "FINAL_DRIFT", "ORDER");
    for (i, &dt) in dts.iter().enumerate() {
        println!(
            "{:>8} {:>14.6e} {:>14.6e} {:>10}",
            dt, verlet[i].0, verlet[i].1, fmt_opt(verlet_orders[i])
        );
    }
    println!("  mean observed order: {} (bounded={verlet_bounded})", fmt_opt(verlet_mean));

    println!("\nFFT round-trip (forward + inverse, best of 5):");
    println!("{:>8} {:>16} {:>12} {:>14} {:>10}", "SIZE", "MAX_ERROR", "MS", "NS/(N logN)", "SCALING");
    for &(n, err, ms, ns_work, scaling) in &fft_rows {
        println!("{:>8} {:>16.6e} {:>12.6e} {:>14.4} {:>10}", n, err, ms, ns_work, fmt_opt(scaling));
    }

    println!("\nNBody figure-8 energy drift ({nbody_steps} steps):");
    println!("{:>8} {:>14}", "STEP", "DRIFT_%");
    for &(step, drift) in &f8_samples {
        println!("{:>8} {:>14.6}", step, drift);
    }
    println!("  max drift: {:.6}%  final drift: {:.6}%", f8_max_drift, f8_final);
}

pub fn run_bench_suite(steps: u32) {
    let steps = steps.max(1);
    let repeats = 3usize;
    let (width, height) = (640u32, 480u32);
    let mut items = Vec::new();
    for m in all_meta() {
        let (mut per_step, mut render_ms) = (Vec::new(), Vec::new());
        let (mut mode, mut buf_bytes) = (0u8, 0usize);
        for _ in 0..repeats {
            let mut engine = AetherEngine::new();
            if !engine.create(m.id, width, height, 1337) { continue; }
            let t0 = Instant::now();
            for _ in 0..steps { engine.step(1.0 / 60.0); }
            per_step.push(t0.elapsed().as_secs_f64() * 1000.0 / steps as f64);
            let t1 = Instant::now();
            mode = engine.render(colormap_name(0));
            render_ms.push(t1.elapsed().as_secs_f64() * 1000.0);
            buf_bytes = if mode == 0 {
                engine.pixel_len()
            } else {
                (engine.segments_len() + engine.circles_len()) * 4
            };
        }
        if per_step.is_empty() { continue; }
        per_step.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        render_ms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let min = per_step[0];
        let median = per_step[per_step.len() / 2];
        let mean = per_step.iter().sum::<f64>() / per_step.len() as f64;
        let r_ms = render_ms[render_ms.len() / 2];
        items.push(format!(
            "{{\"sim\":\"{}\",\"category\":\"{}\",\"steps\":{steps},\"repeats\":{},\"minMsPerStep\":{:.4},\"medianMsPerStep\":{:.4},\"meanMsPerStep\":{:.4},\"renderMs\":{:.3},\"renderMode\":{mode},\"outputBufferBytes\":{buf_bytes}}}",
            json_escape(m.id), json_escape(m.category), per_step.len(), min, median, mean, r_ms
        ));
    }
    println!("[{}]", items.join(","));
}
