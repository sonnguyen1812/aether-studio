use aether_core::engine::colormaps::colormap_name;
use aether_core::engine::{json_escape, AetherEngine, ParamValue};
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

fn parse_metric_number(raw: &str) -> Option<f64> {
    let s = raw.trim().trim_end_matches('%');
    if let Ok(v) = s.parse::<f64>() { return Some(v); }
    let tok: String = s.chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '+' | '-' | 'e' | 'E')).collect();
    tok.parse::<f64>().ok()
}

fn metric_value(json: &str, key: &str) -> Option<f64> {
    let needle = format!("[\"{key}\",\"");
    let start = json.find(needle.as_str())? + needle.len();
    let rest = &json[start..];
    let end = rest.find('"')?;
    parse_metric_number(&rest[..end])
}

fn plot_value(json: &str) -> Option<f64> {
    let needle = "\"plotValue\":";
    let start = json.rfind(needle)? + needle.len();
    let rest = &json[start..];
    if rest.starts_with("null") { return None; }
    let end = rest.find(|c| c == ',' || c == '}').unwrap_or(rest.len());
    rest[..end].trim().parse::<f64>().ok()
}

fn engine_metrics(engine: &mut AetherEngine) -> String {
    String::from_utf8_lossy(engine.metrics_json()).to_string()
}

fn soliton_study() -> String {
    let dts = [0.02, 0.01, 0.005];
    let t_end = 0.8;
    let mut rows = Vec::new();
    let mut errs = Vec::new();
    let mut max_l2 = 0.0f64;
    let mut finite = true;
    for &dt in &dts {
        let mut engine = AetherEngine::new();
        if !engine.create("soliton", 256, 192, 1337) { finite = false; continue; }
        engine.apply_preset("single_soliton");
        engine.set_param("damping", ParamValue::Float(0.0));
        engine.set_param("time_scale", ParamValue::Float(1.0));
        engine.set_param("dt", ParamValue::Float(dt));
        engine.reset();
        let j0 = engine_metrics(&mut engine);
        let amp0 = plot_value(&j0).unwrap_or(f64::NAN);
        let l2_0 = metric_value(&j0, "L2 Norm").unwrap_or(f64::NAN);
        let steps = ((t_end / dt).round() as u32).max(1);
        for _ in 0..steps {
            engine.step(1.0 / 60.0);
            let j = engine_metrics(&mut engine);
            if let Some(l2) = metric_value(&j, "L2 Norm") {
                if l2_0.is_finite() && l2_0 > 0.0 { max_l2 = max_l2.max((l2 - l2_0).abs() / l2_0); }
            }
        }
        let j1 = engine_metrics(&mut engine);
        let amp1 = plot_value(&j1).unwrap_or(f64::NAN);
        let err = if amp0.is_finite() && amp0 > 0.0 && amp1.is_finite() { ((amp1 - amp0) / amp0).abs() } else { f64::NAN };
        if !err.is_finite() { finite = false; }
        errs.push(err);
        rows.push((dt, err, max_l2));
    }
    let orders = observed_order(&dts, &errs);
    let mean = mean_order(&orders);
    let rows_json: Vec<String> = rows.iter().enumerate().map(|(i, &(dt, err, _))| format!("{{\"dt\":{},\"ampError\":{},\"observedOrder\":{}}}", jf(dt), jf(err), jopt(orders[i]))).collect();
    format!("{{\"preset\":\"single_soliton\",\"tEnd\":{},\"rows\":[{}],\"meanObservedOrder\":{},\"maxL2Drift\":{},\"finite\":{finite}}}", jf(t_end), rows_json.join(","), jopt(mean), jf(max_l2))
}

fn em_wave_study() -> String {
    let cfls = [0.8, 0.4, 0.2];
    let t_end = 120.0;
    let mut rows = Vec::new();
    let mut drifts = Vec::new();
    let mut finite = true;
    for &cfl in &cfls {
        let mut engine = AetherEngine::new();
        if !engine.create("em_wave", 320, 240, 1337) { finite = false; continue; }
        engine.apply_preset("vacuum_pulse");
        engine.set_param("damping", ParamValue::Float(0.0));
        engine.set_param("dt", ParamValue::Float(cfl));
        engine.reset();
        let e0 = plot_value(&engine_metrics(&mut engine)).unwrap_or(f64::NAN);
        let steps = ((t_end / cfl).round() as u32).max(1);
        let mut max_drift = 0.0f64;
        for _ in 0..steps {
            engine.step(1.0 / 60.0);
            let e = plot_value(&engine_metrics(&mut engine)).unwrap_or(f64::NAN);
            if e0.is_finite() && e0 > 0.0 && e.is_finite() { max_drift = max_drift.max((e - e0).abs() / e0); }
        }
        let e1 = plot_value(&engine_metrics(&mut engine)).unwrap_or(f64::NAN);
        let final_drift = if e0.is_finite() && e0 > 0.0 && e1.is_finite() { ((e1 - e0) / e0).abs() } else { f64::NAN };
        if !max_drift.is_finite() { finite = false; }
        drifts.push(max_drift);
        rows.push((cfl, final_drift, max_drift));
    }
    let orders = observed_order(&cfls, &drifts);
    let mean = mean_order(&orders);
    let rows_json: Vec<String> = rows.iter().enumerate().map(|(i, &(cfl, fd, md))| format!("{{\"cfl\":{},\"finalEnergyDrift\":{},\"maxEnergyDrift\":{},\"observedOrder\":{}}}", jf(cfl), jf(fd), jf(md), jopt(orders[i]))).collect();
    format!("{{\"preset\":\"vacuum_pulse\",\"tEnd\":{},\"rows\":[{}],\"meanObservedOrder\":{},\"finite\":{finite}}}", jf(t_end), rows_json.join(","), jopt(mean))
}

fn hydrogen_study() -> String {
    let presets = ["1s", "2s", "2p", "3d", "4f", "hybrid"];
    let mut engine = AetherEngine::new();
    let mut rows = Vec::new();
    let (mut max_e_err, mut max_r_err, mut finite) = (0.0f64, 0.0f64, true);
    if engine.create("hydrogen", 320, 240, 1337) {
        for &preset in &presets {
            engine.apply_preset(preset);
            let j = engine_metrics(&mut engine);
            let n = metric_value(&j, "n").unwrap_or(f64::NAN);
            let l = metric_value(&j, "l").unwrap_or(f64::NAN);
            let e = plot_value(&j).unwrap_or(f64::NAN);
            let r = metric_value(&j, "Mean Radius ⟨r⟩").unwrap_or(f64::NAN);
            let dens = metric_value(&j, "Max Density |ψ|²").unwrap_or(f64::NAN);
            let exp_e = -13.6 / (n * n);
            let exp_r = 0.5 * (3.0 * n * n - l * (l + 1.0));
            let e_err = (e - exp_e).abs();
            let r_err = (r - exp_r).abs();
            if !(n.is_finite() && l.is_finite() && e.is_finite() && r.is_finite() && dens.is_finite()) { finite = false; }
            if e_err.is_finite() { max_e_err = max_e_err.max(e_err); } else { finite = false; }
            if r_err.is_finite() { max_r_err = max_r_err.max(r_err); } else { finite = false; }
            rows.push(format!("{{\"preset\":\"{preset}\",\"n\":{},\"l\":{},\"energyEv\":{},\"expectedEnergyEv\":{},\"energyError\":{},\"meanRadius\":{},\"expectedRadius\":{},\"radiusError\":{},\"maxDensity\":{}}}", jf(n), jf(l), jf(e), jf(exp_e), jf(e_err), jf(r), jf(exp_r), jf(r_err), jf(dens)));
        }
    } else { finite = false; }
    format!("{{\"rows\":[{}],\"maxEnergyError\":{},\"maxRadiusError\":{},\"finite\":{finite}}}", rows.join(","), jf(max_e_err), jf(max_r_err))
}

fn brownian_study() -> String {
    let counts = [60u32, 120, 300];
    let t_end = 2.0;
    let expected_msd = 4.0 * (6.0 / 0.6) * t_end;
    let mut rows = Vec::new();
    let (mut max_err, mut finite) = (0.0f64, true);
    for &pc in &counts {
        let mut engine = AetherEngine::new();
        if !engine.create("brownian", 640, 480, 1337) { finite = false; continue; }
        engine.apply_preset("free_diffusion");
        for (k, v) in [("particle_count", pc as f64), ("temperature", 6.0), ("drag", 0.6), ("trap_strength", 0.0), ("drift_x", 0.0), ("drift_y", 0.0), ("active_speed", 0.0), ("dt", 0.01)] {
            engine.set_param(k, ParamValue::Float(v));
        }
        engine.reset();
        for _ in 0..200 { engine.step(1.0 / 60.0); }
        let j = engine_metrics(&mut engine);
        let msd = plot_value(&j).unwrap_or(f64::NAN);
        let speed = metric_value(&j, "Mean speed").unwrap_or(f64::NAN);
        let err = if msd.is_finite() { ((msd - expected_msd) / expected_msd).abs() } else { f64::NAN };
        if !err.is_finite() { finite = false; } else { max_err = max_err.max(err); }
        rows.push(format!("{{\"particles\":{pc},\"msd\":{},\"expectedMsd\":{},\"relativeError\":{},\"meanSpeed\":{}}}", jf(msd), jf(expected_msd), jf(err), jf(speed)));
    }
    format!("{{\"preset\":\"free_diffusion\",\"tEnd\":{},\"expectedMsd\":{},\"rows\":[{}],\"maxRelativeError\":{},\"finite\":{finite}}}", jf(t_end), jf(expected_msd), rows.join(","), jf(max_err))
}

fn crystal_growth_study() -> String {
    let mut engine = AetherEngine::new();
    let (mut rows, mut finite) = (Vec::new(), true);
    let mut prev_frac = -1.0f64;
    let mut monotonic = true;
    if engine.create("crystal_growth", 280, 280, 1337) {
        engine.apply_preset("snowflake");
        engine.set_param("time_scale", ParamValue::Float(1.0));
        engine.reset();
        for &target in &[10u32, 20, 40] {
            while metric_value(&engine_metrics(&mut engine), "Steps").unwrap_or(0.0) < target as f64 {
                engine.step(1.0 / 60.0);
            }
            let j = engine_metrics(&mut engine);
            let frac = metric_value(&j, "Crystal Fraction").unwrap_or(f64::NAN);
            let rad = metric_value(&j, "Radius").unwrap_or(f64::NAN);
            let tips = metric_value(&j, "Branches / Tips").unwrap_or(f64::NAN);
            let sym = metric_value(&j, "Mean Symmetry").unwrap_or(f64::NAN);
            if !(frac.is_finite() && rad.is_finite() && tips.is_finite() && sym.is_finite()) { finite = false; }
            if frac < prev_frac { monotonic = false; }
            prev_frac = frac;
            rows.push(format!("{{\"steps\":{target},\"crystalFraction\":{},\"radius\":{},\"tips\":{},\"meanSymmetry\":{}}}", jf(frac), jf(rad), jf(tips), jf(sym)));
        }
    } else { finite = false; }
    format!("{{\"preset\":\"snowflake\",\"samples\":[{}],\"monotonic\":{monotonic},\"finite\":{finite}}}", rows.join(","))
}

fn seismic_study() -> String {
    let presets = ["earthquake", "layered", "basin", "fault", "lamb"];
    let mut engine = AetherEngine::new();
    let (mut rows, mut finite) = (Vec::new(), true);
    let mut p_faster = true;
    if engine.create("seismic", 160, 120, 1337) {
        for &preset in &presets {
            engine.apply_preset(preset);
            engine.set_param("damping", ParamValue::Float(0.9));
            engine.reset();
            let mut max_e = 0.0f64;
            let mut max_a = 0.0f64;
            for _ in 0..20 {
                engine.step(1.0 / 60.0);
                let j = engine_metrics(&mut engine);
                let e = plot_value(&j).unwrap_or(f64::NAN);
                let a = metric_value(&j, "Max Amplitude").unwrap_or(f64::NAN);
                if e.is_finite() { max_e = max_e.max(e); } else { finite = false; }
                if a.is_finite() { max_a = max_a.max(a); } else { finite = false; }
            }
            let j = engine_metrics(&mut engine);
            let e = plot_value(&j).unwrap_or(f64::NAN);
            let p_front = metric_value(&j, "P Front Radius").unwrap_or(f64::NAN);
            let s_front = metric_value(&j, "S Front Radius").unwrap_or(f64::NAN);
            if !(e.is_finite() && p_front.is_finite() && s_front.is_finite()) { finite = false; }
            if !(p_front >= s_front) { p_faster = false; }
            rows.push(format!("{{\"preset\":\"{preset}\",\"finalEnergy\":{},\"maxEnergy\":{},\"maxAmplitude\":{},\"pFront\":{},\"sFront\":{}}}", jf(e), jf(max_e), jf(max_a), jf(p_front), jf(s_front)));
        }
    } else { finite = false; }
    format!("{{\"steps\":20,\"rows\":[{}],\"pFasterThanS\":{p_faster},\"finite\":{finite}}}", rows.join(","))
}

fn rigid_body_study() -> String {
    let tss = [0.5, 1.0, 2.0];
    let t_end = 4.0;
    let mut rows = Vec::new();
    let mut errs = Vec::new();
    let mut finite = true;
    for &ts in &tss {
        let mut engine = AetherEngine::new();
        if !engine.create("rigid_body", 320, 240, 1337) { finite = false; continue; }
        engine.apply_preset("dzhanibekov");
        engine.set_param("time_scale", ParamValue::Float(ts));
        engine.reset();
        let e0 = plot_value(&engine_metrics(&mut engine)).unwrap_or(f64::NAN);
        let steps = ((t_end / ((1.0 / 60.0) * ts)).round() as u32).max(1);
        let mut max_drift = 0.0f64;
        for _ in 0..steps {
            engine.step(1.0 / 60.0);
            let e = plot_value(&engine_metrics(&mut engine)).unwrap_or(f64::NAN);
            if e0.is_finite() && e0 > 0.0 && e.is_finite() { max_drift = max_drift.max((e - e0).abs() / e0); }
        }
        let j = engine_metrics(&mut engine);
        let e1 = plot_value(&j).unwrap_or(f64::NAN);
        let final_drift = if e0.is_finite() && e0 > 0.0 && e1.is_finite() { ((e1 - e0) / e0).abs() } else { f64::NAN };
        let qerr = metric_value(&j, "Quat norm error").unwrap_or(f64::NAN);
        if !max_drift.is_finite() || !qerr.is_finite() { finite = false; }
        errs.push(max_drift);
        rows.push((ts, final_drift, max_drift, qerr));
    }
    let orders = observed_order(&tss, &errs);
    let mean = mean_order(&orders);
    let rows_json: Vec<String> = rows.iter().enumerate().map(|(i, &(ts, fd, md, qe))| format!("{{\"timeScale\":{},\"finalEnergyDrift\":{},\"maxEnergyDrift\":{},\"quatNormError\":{},\"observedOrder\":{}}}", jf(ts), jf(fd), jf(md), jf(qe), jopt(orders[i]))).collect();
    format!("{{\"preset\":\"dzhanibekov\",\"tEnd\":{},\"rows\":[{}],\"meanObservedOrder\":{},\"finite\":{finite}}}", jf(t_end), rows_json.join(","), jopt(mean))
}

fn percolation_study() -> String {
    let ps = [0.0, 0.25, 0.60, 0.5927, 0.68, 1.0];
    let mut engine = AetherEngine::new();
    let (mut rows, mut finite) = (Vec::new(), true);
    let mut empty_ok = false;
    let mut full_ok = false;
    let mut span_above = false;
    if engine.create("percolation", 640, 480, 1337) {
        for &p in &ps {
            engine.set_param("occupancy", ParamValue::Float(p));
            let j = engine_metrics(&mut engine);
            let occ = metric_value(&j, "Occupied Fraction").unwrap_or(f64::NAN);
            let cc = metric_value(&j, "Cluster Count").unwrap_or(f64::NAN);
            let lc = metric_value(&j, "Largest Cluster").unwrap_or(f64::NAN);
            let op = metric_value(&j, "Order Parameter").unwrap_or(f64::NAN);
            let sp = metric_value(&j, "Spanning").unwrap_or(0.0) > 0.5;
            if !(occ.is_finite() && cc.is_finite() && lc.is_finite() && op.is_finite()) { finite = false; }
            if p == 0.0 && cc == 0.0 && !sp { empty_ok = true; }
            if p == 1.0 && cc == 1.0 && (lc - 9216.0).abs() < 1e-6 && sp { full_ok = true; }
            if p >= 0.68 && sp { span_above = true; }
            rows.push(format!("{{\"occupancy\":{},\"occupiedFraction\":{},\"clusterCount\":{},\"largestCluster\":{},\"orderParameter\":{},\"spanning\":{sp}}}", jf(p), jf(occ), jf(cc), jf(lc), jf(op)));
        }
    } else { finite = false; }
    format!("{{\"pc\":0.592746,\"rows\":[{}],\"emptyOk\":{empty_ok},\"fullOk\":{full_ok},\"spanningAbovePc\":{span_above},\"finite\":{finite}}}", rows.join(","))
}

fn gpe_study() -> String {
    let dts = [0.04, 0.02, 0.01];
    let t_end = 1.6;
    let mut rows = Vec::new();
    let (mut max_norm_drift, mut finite) = (0.0f64, true);
    for &dt in &dts {
        let mut engine = AetherEngine::new();
        if !engine.create("gpe", 192, 192, 1337) { finite = false; continue; }
        engine.apply_preset("vortex_lattice");
        engine.set_param("dt", ParamValue::Float(dt));
        engine.set_param("time_scale", ParamValue::Float(1.0));
        engine.reset();
        let norm0 = plot_value(&engine_metrics(&mut engine)).unwrap_or(f64::NAN);
        let steps = ((t_end / dt).round() as u32).max(1);
        let mut drift = 0.0f64;
        for _ in 0..steps {
            engine.step(1.0 / 60.0);
            let n = plot_value(&engine_metrics(&mut engine)).unwrap_or(f64::NAN);
            if norm0.is_finite() && norm0 > 0.0 && n.is_finite() { drift = drift.max((n - norm0).abs() / norm0); }
        }
        let j = engine_metrics(&mut engine);
        let n1 = plot_value(&j).unwrap_or(f64::NAN);
        let energy = metric_value(&j, "Energy").unwrap_or(f64::NAN);
        let vortices = metric_value(&j, "Vortices").unwrap_or(f64::NAN);
        if !drift.is_finite() || !energy.is_finite() || !vortices.is_finite() { finite = false; } else { max_norm_drift = max_norm_drift.max(drift); }
        rows.push(format!("{{\"dt\":{},\"maxNormDrift\":{},\"finalNorm\":{},\"energy\":{},\"vortices\":{}}}", jf(dt), jf(drift), jf(n1), jf(energy), jf(vortices)));
    }
    format!("{{\"preset\":\"vortex_lattice\",\"tEnd\":{},\"rows\":[{}],\"maxNormDrift\":{},\"normConserved\":{},\"finite\":{finite}}}", jf(t_end), rows.join(","), jf(max_norm_drift), max_norm_drift < 1e-6)
}

fn elastic_beam_study() -> String {
    let presets = ["cantilever_sag", "buckling_column", "bridge_span", "driven_oscillator", "snap_arch"];
    let mut engine = AetherEngine::new();
    let (mut rows, mut finite) = (Vec::new(), true);
    if engine.create("elastic_beam", 320, 240, 1337) {
        for &preset in &presets {
            engine.apply_preset(preset);
            for _ in 0..30 { engine.step(1.0 / 60.0); }
            let j = engine_metrics(&mut engine);
            let defl = plot_value(&j).unwrap_or(f64::NAN);
            let energy = metric_value(&j, "Energy").unwrap_or(f64::NAN);
            let curv = metric_value(&j, "Max Curvature").unwrap_or(f64::NAN);
            let mode = metric_value(&j, "Mode").unwrap_or(f64::NAN);
            if !(defl.is_finite() && energy.is_finite() && curv.is_finite() && mode.is_finite()) { finite = false; }
            rows.push(format!("{{\"preset\":\"{preset}\",\"maxDeflection\":{},\"energy\":{},\"maxCurvature\":{},\"mode\":{}}}", jf(defl), jf(energy), jf(curv), jf(mode)));
        }
    } else { finite = false; }
    let mut buckled = false;
    let mut straight_defl = f64::NAN;
    let mut buckled_defl = f64::NAN;
    let mut e2 = AetherEngine::new();
    if e2.create("elastic_beam", 320, 240, 1337) {
        e2.apply_preset("buckling_column");
        e2.set_param("gravity", ParamValue::Float(0.0));
        e2.set_param("compression", ParamValue::Float(0.0));
        e2.set_param("damping", ParamValue::Float(0.05));
        for _ in 0..120 { e2.step(1.0 / 60.0); }
        straight_defl = plot_value(&engine_metrics(&mut e2)).unwrap_or(f64::NAN);
        e2.apply_preset("buckling_column");
        e2.set_param("gravity", ParamValue::Float(0.0));
        e2.set_param("compression", ParamValue::Float(0.35));
        e2.set_param("damping", ParamValue::Float(0.05));
        for _ in 0..120 { e2.step(1.0 / 60.0); }
        buckled_defl = plot_value(&engine_metrics(&mut e2)).unwrap_or(f64::NAN);
        buckled = straight_defl.is_finite() && buckled_defl.is_finite() && buckled_defl > straight_defl;
    }
    format!("{{\"rows\":[{}],\"straightDeflection\":{},\"buckledDeflection\":{},\"compressionBuckled\":{buckled},\"finite\":{finite}}}", rows.join(","), jf(straight_defl), jf(buckled_defl))
}

fn spin_wave_study() -> String {
    let presets = ["packet", "domain_wall", "ferromagnetic_resonance", "antiferromagnetic", "spin_glass"];
    let mut engine = AetherEngine::new();
    let (mut rows, mut finite) = (Vec::new(), true);
    let mut max_norm_err = 0.0f64;
    if engine.create("spin_wave", 320, 240, 1337) {
        for &preset in &presets {
            engine.apply_preset(preset);
            for _ in 0..30 { engine.step(1.0 / 60.0); }
            let j = engine_metrics(&mut engine);
            let mz = plot_value(&j).unwrap_or(f64::NAN);
            let energy = metric_value(&j, "Total energy").unwrap_or(f64::NAN);
            let precess = metric_value(&j, "Precession amplitude").unwrap_or(f64::NAN);
            let nerr = metric_value(&j, "|s| norm error").unwrap_or(f64::NAN);
            if !(mz.is_finite() && energy.is_finite() && precess.is_finite() && nerr.is_finite()) { finite = false; } else { max_norm_err = max_norm_err.max(nerr); }
            rows.push(format!("{{\"preset\":\"{preset}\",\"mz\":{},\"energy\":{},\"precession\":{},\"normError\":{}}}", jf(mz), jf(energy), jf(precess), jf(nerr)));
        }
    } else { finite = false; }
    format!("{{\"steps\":30,\"rows\":[{}],\"maxNormError\":{},\"normPreserved\":{},\"finite\":{finite}}}", rows.join(","), jf(max_norm_err), max_norm_err < 1e-6)
}

fn molecular_dynamics_study() -> String {
    let dts = [0.008, 0.004, 0.002];
    let steps = 120u32;
    let mut rows = Vec::new();
    let mut drifts = Vec::new();
    let mut finite = true;
    for &dt in &dts {
        let mut engine = AetherEngine::new();
        if !engine.create("molecular_dynamics", 320, 240, 1337) { finite = false; continue; }
        engine.apply_preset("liquid");
        engine.set_param("particle_count", ParamValue::Float(120.0));
        engine.set_param("temperature", ParamValue::Float(0.9));
        engine.set_param("thermostat", ParamValue::Str("none".into()));
        engine.set_param("dt", ParamValue::Float(dt));
        engine.set_param("time_scale", ParamValue::Float(1.0));
        engine.reset();
        let j0 = engine_metrics(&mut engine);
        let e0 = metric_value(&j0, "Total Energy").unwrap_or(f64::NAN);
        let mut max_drift = 0.0f64;
        for _ in 0..steps {
            engine.step(1.0 / 60.0);
            let j = engine_metrics(&mut engine);
            let e = metric_value(&j, "Total Energy").unwrap_or(f64::NAN);
            if e0.is_finite() && e0.abs() > 1e-12 && e.is_finite() {
                max_drift = max_drift.max((e - e0).abs() / e0.abs());
            }
        }
        let j1 = engine_metrics(&mut engine);
        let e1 = metric_value(&j1, "Total Energy").unwrap_or(f64::NAN);
        let final_drift = if e0.is_finite() && e0.abs() > 1e-12 && e1.is_finite() {
            ((e1 - e0) / e0.abs()).abs()
        } else {
            f64::NAN
        };
        let temp = metric_value(&j1, "Temperature").unwrap_or(f64::NAN);
        let pressure = metric_value(&j1, "Pressure").unwrap_or(f64::NAN);
        if !max_drift.is_finite() || !final_drift.is_finite() || !temp.is_finite() || !pressure.is_finite() { finite = false; }
        drifts.push(max_drift);
        rows.push((dt, final_drift, max_drift, temp, pressure));
    }
    let orders = observed_order(&dts, &drifts);
    let mean = mean_order(&orders);
    let rows_json: Vec<String> = rows.iter().enumerate().map(|(i, &(dt, fd, md, temp, pressure))| format!("{{\"dt\":{},\"finalEnergyDrift\":{},\"maxEnergyDrift\":{},\"temperature\":{},\"pressure\":{},\"observedOrder\":{}}}", jf(dt), jf(fd), jf(md), jf(temp), jf(pressure), jopt(orders[i]))).collect();
    format!("{{\"preset\":\"liquid\",\"steps\":{steps},\"rows\":[{}],\"meanObservedOrder\":{},\"finite\":{finite}}}", rows_json.join(","), jopt(mean))
}

fn plasma_pic_study() -> String {
    let dts = [0.04, 0.02, 0.01];
    let steps = 60u32;
    let mut rows = Vec::new();
    let mut drifts = Vec::new();
    let mut finite = true;
    for &dt in &dts {
        let mut engine = AetherEngine::new();
        if !engine.create("plasma_pic", 320, 240, 1337) { finite = false; continue; }
        engine.apply_preset("plasma_osc");
        engine.set_param("particle_count", ParamValue::Float(256.0));
        engine.set_param("dt", ParamValue::Float(dt));
        engine.set_param("time_scale", ParamValue::Float(1.0));
        engine.reset();
        let j0 = engine_metrics(&mut engine);
        let e0 = metric_value(&j0, "Total Energy").unwrap_or(f64::NAN);
        let mut max_drift = 0.0f64;
        let mut max_mom = 0.0f64;
        for _ in 0..steps {
            engine.step(1.0 / 60.0);
            let j = engine_metrics(&mut engine);
            let e = metric_value(&j, "Total Energy").unwrap_or(f64::NAN);
            let mom = metric_value(&j, "Momentum").unwrap_or(f64::NAN);
            if e0.is_finite() && e0.abs() > 1e-12 && e.is_finite() {
                max_drift = max_drift.max((e - e0).abs() / e0.abs());
            }
            if mom.is_finite() { max_mom = max_mom.max(mom.abs()); } else { finite = false; }
        }
        let j1 = engine_metrics(&mut engine);
        let e1 = metric_value(&j1, "Total Energy").unwrap_or(f64::NAN);
        let final_drift = if e0.is_finite() && e0.abs() > 1e-12 && e1.is_finite() {
            ((e1 - e0) / e0.abs()).abs()
        } else {
            f64::NAN
        };
        let fpeak = metric_value(&j1, "Field Peak").unwrap_or(f64::NAN);
        if !max_drift.is_finite() || !final_drift.is_finite() || !fpeak.is_finite() { finite = false; }
        drifts.push(max_drift);
        rows.push((dt, final_drift, max_drift, max_mom, fpeak));
    }
    let orders = observed_order(&dts, &drifts);
    let mean = mean_order(&orders);
    let rows_json: Vec<String> = rows.iter().enumerate().map(|(i, &(dt, fd, md, mm, fp))| format!("{{\"dt\":{},\"finalEnergyDrift\":{},\"maxEnergyDrift\":{},\"maxMomentum\":{},\"fieldPeak\":{},\"observedOrder\":{}}}", jf(dt), jf(fd), jf(md), jf(mm), jf(fp), jopt(orders[i]))).collect();
    format!("{{\"preset\":\"plasma_osc\",\"steps\":{steps},\"rows\":[{}],\"meanObservedOrder\":{},\"finite\":{finite}}}", rows_json.join(","), jopt(mean))
}

fn quasicrystal_study() -> String {
    let presets = ["five_fold", "seven_fold", "eight_fold", "ten_fold", "diffraction"];
    let mut engine = AetherEngine::new();
    let (mut rows, mut res_rows, mut finite) = (Vec::new(), Vec::new(), true);
    let mut order_preserved = true;
    if engine.create("quasicrystal", 256, 256, 1337) {
        for &preset in &presets {
            engine.apply_preset(preset);
            let _ = engine.render(colormap_name(0));
            let j0 = engine_metrics(&mut engine);
            let order0 = metric_value(&j0, "Rotational Order").unwrap_or(f64::NAN);
            let peaks = metric_value(&j0, "Peak Count").unwrap_or(f64::NAN);
            let contrast = metric_value(&j0, "Contrast").unwrap_or(f64::NAN);
            let entropy = metric_value(&j0, "Entropy").unwrap_or(f64::NAN);
            for _ in 0..10 { engine.step(1.0 / 60.0); }
            let _ = engine.render(colormap_name(0));
            let j1 = engine_metrics(&mut engine);
            let order1 = metric_value(&j1, "Rotational Order").unwrap_or(f64::NAN);
            if !(order0.is_finite() && order1.is_finite() && peaks.is_finite() && contrast.is_finite() && entropy.is_finite()) { finite = false; }
            if !((order0 - order1).abs() < 1e-9) { order_preserved = false; }
            rows.push(format!("{{\"preset\":\"{preset}\",\"rotationalOrder\":{},\"orderAfterSteps\":{},\"peaks\":{},\"contrast\":{},\"entropy\":{}}}", jf(order0), jf(order1), jf(peaks), jf(contrast), jf(entropy)));
        }
        for &res in &["64", "128"] {
            let mut e = AetherEngine::new();
            if !e.create("quasicrystal", 256, 256, 1337) { finite = false; continue; }
            e.apply_preset("five_fold");
            e.set_param("resolution", ParamValue::Str(res.into()));
            let _ = e.render(colormap_name(0));
            let j = engine_metrics(&mut e);
            let contrast = metric_value(&j, "Contrast").unwrap_or(f64::NAN);
            let entropy = metric_value(&j, "Entropy").unwrap_or(f64::NAN);
            let peaks = metric_value(&j, "Peak Count").unwrap_or(f64::NAN);
            if !(contrast.is_finite() && entropy.is_finite() && peaks.is_finite()) { finite = false; }
            res_rows.push(format!("{{\"resolution\":{res},\"contrast\":{},\"entropy\":{},\"peaks\":{}}}", jf(contrast), jf(entropy), jf(peaks)));
        }
    } else { finite = false; }
    format!("{{\"preset\":\"five_fold\",\"rows\":[{}],\"resolutionConvergence\":[{}],\"orderPreserved\":{order_preserved},\"finite\":{finite}}}", rows.join(","), res_rows.join(","))
}

fn airfoil_study() -> String {
    let presets = ["symmetric_airfoil", "cambered_wing", "high_aoa", "high_circulation", "flat_plate"];
    let mut engine = AetherEngine::new();
    let (mut rows, mut finite) = (Vec::new(), true);
    if engine.create("airfoil", 320, 240, 1337) {
        for &preset in &presets {
            engine.apply_preset(preset);
            for _ in 0..30 { engine.step(1.0 / 60.0); }
            let j = engine_metrics(&mut engine);
            let cl = metric_value(&j, "Lift Coefficient Cl").unwrap_or(f64::NAN);
            let stag = metric_value(&j, "Stagnation Angle").unwrap_or(f64::NAN);
            let max_speed = metric_value(&j, "Max Speed").unwrap_or(f64::NAN);
            let min_cp = metric_value(&j, "Min Cp").unwrap_or(f64::NAN);
            if !(cl.is_finite() && stag.is_finite() && max_speed.is_finite() && min_cp.is_finite()) { finite = false; }
            rows.push(format!("{{\"preset\":\"{preset}\",\"liftCoeff\":{},\"stagnationAngle\":{},\"maxSpeed\":{},\"minCp\":{}}}", jf(cl), jf(stag), jf(max_speed), jf(min_cp)));
        }
    } else { finite = false; }
    let mut symmetric_zero_lift = false;
    let mut e2 = AetherEngine::new();
    if e2.create("airfoil", 320, 240, 1337) {
        e2.apply_preset("symmetric_airfoil");
        e2.set_param("camber", ParamValue::Float(0.0));
        e2.set_param("angle_of_attack", ParamValue::Float(0.0));
        e2.reset();
        let j = engine_metrics(&mut e2);
        let cl0 = metric_value(&j, "Lift Coefficient Cl").unwrap_or(f64::NAN);
        symmetric_zero_lift = cl0.is_finite() && cl0.abs() < 1e-6;
    }
    let resolutions = [64i64, 128, 256];
    let mut res_rows = Vec::new();
    for &res in &resolutions {
        let mut e = AetherEngine::new();
        if !e.create("airfoil", 320, 240, 1337) { finite = false; continue; }
        e.apply_preset("cambered_wing");
        e.set_param("resolution", ParamValue::Int(res));
        e.reset();
        let j = engine_metrics(&mut e);
        let cl = metric_value(&j, "Lift Coefficient Cl").unwrap_or(f64::NAN);
        let max_speed = metric_value(&j, "Max Speed").unwrap_or(f64::NAN);
        let min_cp = metric_value(&j, "Min Cp").unwrap_or(f64::NAN);
        if !(cl.is_finite() && max_speed.is_finite() && min_cp.is_finite()) { finite = false; }
        res_rows.push(format!("{{\"resolution\":{res},\"liftCoeff\":{},\"maxSpeed\":{},\"minCp\":{}}}", jf(cl), jf(max_speed), jf(min_cp)));
    }
    format!("{{\"presets\":[{}],\"resolutionConvergence\":[{}],\"symmetricZeroLift\":{symmetric_zero_lift},\"finite\":{finite}}}", rows.join(","), res_rows.join(","))
}

fn slime_mold_study() -> String {
    let maze_targets = [10u32, 20, 40, 80];
    let stream_targets = [10u32, 20, 40, 60];
    let (mut maze_rows, mut stream_rows, mut finite) = (Vec::new(), Vec::new(), true);
    let mut engine = AetherEngine::new();
    if engine.create("slime_mold", 320, 240, 1337) {
        engine.apply_preset("maze");
        engine.set_param("time_scale", ParamValue::Float(1.0));
        engine.reset();
        let mut step_now = 0u32;
        for &target in &maze_targets {
            while step_now < target {
                engine.step(1.0 / 60.0);
                step_now += 1;
            }
            let j = engine_metrics(&mut engine);
            let sim_steps = metric_value(&j, "Steps").unwrap_or(f64::NAN);
            let veins = metric_value(&j, "Active Veins").unwrap_or(f64::NAN);
            let path = metric_value(&j, "Path Length").unwrap_or(f64::NAN);
            let flow = metric_value(&j, "Mean Flow").unwrap_or(f64::NAN);
            let mass = metric_value(&j, "Trail Mass").unwrap_or(f64::NAN);
            if !(sim_steps.is_finite() && veins.is_finite() && path.is_finite() && flow.is_finite() && mass.is_finite()) {
                finite = false;
            }
            maze_rows.push(format!(
                "{{\"steps\":{target},\"simSteps\":{},\"activeVeins\":{},\"pathLength\":{},\"meanFlow\":{},\"trailMass\":{}}}",
                jf(sim_steps), jf(veins), jf(path), jf(flow), jf(mass)
            ));
        }
        engine.apply_preset("shuttle");
        engine.set_param("time_scale", ParamValue::Float(1.0));
        engine.reset();
        step_now = 0;
        for &target in &stream_targets {
            while step_now < target {
                engine.step(1.0 / 60.0);
                step_now += 1;
            }
            let j = engine_metrics(&mut engine);
            let sim_steps = metric_value(&j, "Steps").unwrap_or(f64::NAN);
            let sync = metric_value(&j, "Sync Order").unwrap_or(f64::NAN);
            let flow = metric_value(&j, "Mean Flow").unwrap_or(f64::NAN);
            let mass = metric_value(&j, "Trail Mass").unwrap_or(f64::NAN);
            if !(sim_steps.is_finite() && sync.is_finite() && flow.is_finite() && mass.is_finite()) {
                finite = false;
            }
            stream_rows.push(format!(
                "{{\"steps\":{target},\"simSteps\":{},\"syncOrder\":{},\"meanFlow\":{},\"trailMass\":{}}}",
                jf(sim_steps), jf(sync), jf(flow), jf(mass)
            ));
        }
    } else {
        finite = false;
    }
    format!(
        "{{\"preset\":\"maze\",\"mazeSamples\":[{}],\"streamingSamples\":[{}],\"finite\":{finite}}}",
        maze_rows.join(","), stream_rows.join(",")
    )
}

fn parse_metrics(json: &str) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    let Some(start) = json.find("\"metrics\":[") else { return out; };
    let mut rest = &json[start + 11..];
    while let Some(open) = rest.find("[\"") {
        let after = &rest[open + 2..];
        let Some(k_end) = after.find('"') else { break; };
        let key = after[..k_end].to_string();
        let after_key = &after[k_end + 1..];
        let Some(v_open) = after_key.find('"') else { break; };
        let after_v = &after_key[v_open + 1..];
        let Some(v_end) = after_v.find('"') else { break; };
        if let Some(v) = parse_metric_number(&after_v[..v_end]) {
            out.push((key, v));
        }
        rest = &after_v[v_end + 1..];
    }
    out
}

fn conservation_study(sim_id: &str, presets: &[&str], steps: u32) -> String {
    let mut engine = AetherEngine::new();
    let mut finite = true;
    let mut rows = Vec::new();
    if engine.create(sim_id, 320, 240, 1337) {
        let list: Vec<&str> = if presets.is_empty() { vec![""] } else { presets.to_vec() };
        for &preset in &list {
            if !preset.is_empty() { engine.apply_preset(preset); }
            engine.reset();
            let m0 = parse_metrics(&engine_metrics(&mut engine));
            if m0.is_empty() { finite = false; }
            let mut max_drift = vec![0.0f64; m0.len()];
            let mut last: Vec<f64> = m0.iter().map(|(_, v)| *v).collect();
            for _ in 0..steps {
                engine.step(1.0 / 60.0);
                let m = parse_metrics(&engine_metrics(&mut engine));
                for (k, v) in &m {
                    if let Some(j) = m0.iter().position(|(k0, _)| k0 == k) {
                        let base = m0[j].1;
                        if base.is_finite() && base.abs() > 1e-12 && v.is_finite() {
                            max_drift[j] = max_drift[j].max((v - base).abs() / base.abs());
                        }
                        last[j] = *v;
                    }
                }
            }
            let mut overall = 0.0f64;
            let mut metric_json = Vec::new();
            for (i, (k, v0)) in m0.iter().enumerate() {
                let aux = k.eq_ignore_ascii_case("steps") || k.eq_ignore_ascii_case("step") || k.eq_ignore_ascii_case("time");
                if !aux { overall = overall.max(max_drift[i]); }
                metric_json.push(format!("\"{}\":{{\"initial\":{},\"final\":{},\"maxRelDrift\":{}}}", json_escape(k), jf(*v0), jf(last[i]), jf(max_drift[i])));
            }
            if !overall.is_finite() { finite = false; }
            let p = if preset.is_empty() { "default" } else { preset };
            rows.push(format!("{{\"preset\":\"{}\",\"steps\":{steps},\"metrics\":{{{}}},\"maxRelDrift\":{}}}", json_escape(p), metric_json.join(","), jf(overall)));
        }
    } else { finite = false; }
    format!("{{\"sim\":\"{}\",\"rows\":[{}],\"finite\":{finite}}}", json_escape(sim_id), rows.join(","))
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

    let soliton_json = soliton_study();
    let em_wave_json = em_wave_study();
    let hydrogen_json = hydrogen_study();
    let brownian_json = brownian_study();
    let crystal_json = crystal_growth_study();
    let seismic_json = seismic_study();
    let rigid_json = rigid_body_study();
    let percolation_json = percolation_study();
    let gpe_json = gpe_study();
    let elastic_json = elastic_beam_study();
    let spin_wave_json = spin_wave_study();
    let molecular_json = molecular_dynamics_study();
    let plasma_json = plasma_pic_study();
    let quasicrystal_json = quasicrystal_study();
    let airfoil_json = airfoil_study();
    let slime_mold_json = slime_mold_study();
    let shock_tube_json = conservation_study("shock_tube", &[], 60);
    let heat_flow_json = conservation_study("heat_flow", &[], 60);
    let stochastic_json = conservation_study("stochastic_resonance", &[], 60);
    let grav_wave_json = conservation_study("grav_wave", &[], 60);
    let cahn_hilliard_json = conservation_study("cahn_hilliard", &[], 60);
    let sine_gordon_json = conservation_study("sine_gordon", &[], 60);
    let bloch_json = conservation_study("bloch", &[], 60);
    let ocean_wave_json = conservation_study("ocean_wave", &[], 60);
    let porous_flow_json = conservation_study("porous_flow", &[], 60);
    let heat_engine_json = conservation_study("heat_engine", &[], 60);
    let relativity_json = conservation_study("relativity", &[], 60);
    let spiral_galaxy_json = conservation_study("spiral_galaxy", &[], 60);
    let phyllotaxis_json = conservation_study("phyllotaxis", &[], 60);
    let phonon_lattice_json = conservation_study("phonon_lattice", &[], 60);
    let precession_json = conservation_study("precession", &[], 60);
    let double_pendulum_json = conservation_study("double_pendulum", &[], 60);
    let bz_reaction_json = conservation_study("bz_reaction", &[], 60);
    let kelvin_helmholtz_json = conservation_study("kelvin_helmholtz", &[], 60);
    let turing_json = conservation_study("turing", &[], 60);
    let hopfield_json = conservation_study("hopfield", &[], 60);
    let rayleigh_benard_json = conservation_study("rayleigh_benard", &[], 60);
    let ising_3d_json = conservation_study("ising_3d", &[], 60);
    let lotka_volterra_json = conservation_study("lotka_volterra", &[], 60);
    let chua_circuit_json = conservation_study("chua_circuit", &[], 60);
    let coupled_pendulums_json = conservation_study("coupled_pendulums", &[], 60);
    let izhikevich_network_json = conservation_study("izhikevich_network", &[], 60);
    let three_body_json = conservation_study("three_body", &[], 60);
    let fitzhugh_nagumo_json = conservation_study("fitzhugh_nagumo", &[], 60);
    let mandelbulb_json = conservation_study("mandelbulb", &[], 60);
    let rossler_attractor_json = conservation_study("rossler_attractor", &[], 60);
    let rayleigh_taylor_json = conservation_study("rayleigh_taylor", &[], 60);
    let maxwell_2d_json = conservation_study("maxwell_2d", &[], 60);
    let orbital_resonance_json = conservation_study("orbital_resonance", &[], 60);
    let fpu_chain_json = conservation_study("fpu_chain", &[], 60);
    let quantum_walk_json = conservation_study("quantum_walk", &[], 60);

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
        "{{\"tool\":\"aether-cli convergence\",\"rk4Harmonic\":{{\"omega\":{},\"tEnd\":{},\"rows\":[{}],\"meanObservedOrder\":{}}},\"velocityVerletHarmonic\":{{\"omega\":{},\"tEnd\":{},\"rows\":[{}],\"meanObservedOrder\":{},\"bounded\":{}}},\"fft\":{{\"rows\":[{}],\"maxRoundTripError\":{}}},\"nbodyFigureEight\":{{\"steps\":{nbody_steps},\"samples\":[{}],\"maxDriftPct\":{},\"finalDriftPct\":{}}},\"soliton\":{soliton_json},\"emWave\":{em_wave_json},\"hydrogen\":{hydrogen_json},\"brownian\":{brownian_json},\"crystalGrowth\":{crystal_json},\"seismic\":{seismic_json},\"rigidBody\":{rigid_json},\"percolation\":{percolation_json},\"gpe\":{gpe_json},\"elasticBeam\":{elastic_json},\"spinWave\":{spin_wave_json},\"molecularDynamics\":{molecular_json},\"plasmaPic\":{plasma_json},\"quasicrystal\":{quasicrystal_json},\"airfoil\":{airfoil_json},\"shockTube\":{shock_tube_json},\"heatFlow\":{heat_flow_json},\"stochasticResonance\":{stochastic_json},\"gravWave\":{grav_wave_json},\"cahnHilliard\":{cahn_hilliard_json},\"sineGordon\":{sine_gordon_json},\"bloch\":{bloch_json},\"oceanWave\":{ocean_wave_json},\"porousFlow\":{porous_flow_json},\"heatEngine\":{heat_engine_json},\"relativity\":{relativity_json},\"spiralGalaxy\":{spiral_galaxy_json},\"phyllotaxis\":{phyllotaxis_json},\"phononLattice\":{phonon_lattice_json},\"precession\":{precession_json},\"doublePendulum\":{double_pendulum_json},\"bzReaction\":{bz_reaction_json},\"kelvinHelmholtz\":{kelvin_helmholtz_json},\"turing\":{turing_json},\"hopfield\":{hopfield_json},\"rayleighBenard\":{rayleigh_benard_json},\"ising3d\":{ising_3d_json},\"slimeMold\":{slime_mold_json},\"lotkaVolterra\":{lotka_volterra_json},\"chuaCircuit\":{chua_circuit_json},\"coupledPendulums\":{coupled_pendulums_json},\"izhikevichNetwork\":{izhikevich_network_json},\"threeBody\":{three_body_json},\"fitzhughNagumo\":{fitzhugh_nagumo_json},\"mandelbulb\":{mandelbulb_json},\"rosslerAttractor\":{rossler_attractor_json},\"rayleighTaylor\":{rayleigh_taylor_json},\"maxwell2d\":{maxwell_2d_json},\"orbitalResonance\":{orbital_resonance_json},\"fpuChain\":{fpu_chain_json},\"quantumWalk\":{quantum_walk_json}}}",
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

    println!("\nRecent simulation convergence/invariants (JSON):");
    for (name, js) in [
        ("soliton", &soliton_json), ("em_wave", &em_wave_json), ("hydrogen", &hydrogen_json),
        ("brownian", &brownian_json), ("crystal_growth", &crystal_json), ("seismic", &seismic_json),
        ("rigid_body", &rigid_json), ("percolation", &percolation_json), ("gpe", &gpe_json),
        ("elastic_beam", &elastic_json), ("spin_wave", &spin_wave_json),
        ("molecular_dynamics", &molecular_json), ("plasma_pic", &plasma_json),
        ("quasicrystal", &quasicrystal_json), ("airfoil", &airfoil_json),
        ("shock_tube", &shock_tube_json), ("heat_flow", &heat_flow_json),
        ("stochastic_resonance", &stochastic_json), ("grav_wave", &grav_wave_json),
        ("cahn_hilliard", &cahn_hilliard_json), ("sine_gordon", &sine_gordon_json),
        ("bloch", &bloch_json), ("ocean_wave", &ocean_wave_json),
        ("porous_flow", &porous_flow_json), ("heat_engine", &heat_engine_json),
        ("relativity", &relativity_json), ("spiral_galaxy", &spiral_galaxy_json),
        ("phyllotaxis", &phyllotaxis_json), ("phonon_lattice", &phonon_lattice_json),
        ("precession", &precession_json), ("double_pendulum", &double_pendulum_json),
        ("bz_reaction", &bz_reaction_json), ("kelvin_helmholtz", &kelvin_helmholtz_json),
        ("turing", &turing_json), ("hopfield", &hopfield_json),
        ("rayleigh_benard", &rayleigh_benard_json), ("ising_3d", &ising_3d_json),
        ("lotka_volterra", &lotka_volterra_json), ("chua_circuit", &chua_circuit_json),
        ("coupled_pendulums", &coupled_pendulums_json), ("izhikevich_network", &izhikevich_network_json),
        ("slime_mold", &slime_mold_json),
        ("three_body", &three_body_json),
        ("fitzhugh_nagumo", &fitzhugh_nagumo_json),
        ("mandelbulb", &mandelbulb_json),
        ("rossler_attractor", &rossler_attractor_json),
        ("rayleigh_taylor", &rayleigh_taylor_json),
        ("maxwell_2d", &maxwell_2d_json),
        ("orbital_resonance", &orbital_resonance_json),
        ("fpu_chain", &fpu_chain_json),
        ("quantum_walk", &quantum_walk_json),
    ] {
        println!("  {name}: {js}");
    }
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
