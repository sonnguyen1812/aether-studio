//! Legacy physics validation tests through the public `Simulation` API.

use std::collections::HashSet;

use aether_core::sims::{
    ising::IsingSim, lorenz::LorenzSim, pendulum::PendulumSim, reaction::ReactionSim,
    sandpile::SandpileSim, wave::WaveSim,
};
use aether_core::{ParamValue, Simulation};

fn metric_f64(sim: &dyn Simulation, key: &str) -> f64 {
    let metrics = sim.metrics();
    let raw = metrics
        .iter()
        .find_map(|(k, v)| (k.as_str() == key).then_some(v))
        .unwrap_or_else(|| panic!("missing metric `{key}`"));
    let num: String = raw
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E'))
        .collect();
    num.parse::<f64>()
        .unwrap_or_else(|_| panic!("metric `{key}` is not numeric: {raw:?}"))
}

fn parse_position(raw: &str) -> [f64; 3] {
    let p: Vec<f64> = raw
        .trim_matches(|c| c == '(' || c == ')')
        .split(',')
        .map(|s| s.trim().parse::<f64>().expect("position component"))
        .collect();
    assert_eq!(p.len(), 3, "expected 3 coordinates in {raw:?}");
    [p[0], p[1], p[2]]
}

#[test]
fn wave_pulse_propagates_reflects_and_energy_is_finite() {
    let mut sim = WaveSim::new(160, 120, 3);
    sim.apply_preset("corner_reflection");
    sim.set_param("boundary", ParamValue::Str("reflective".into()));
    sim.set_param("barrier", ParamValue::Bool(false));
    sim.set_param("source_mode", ParamValue::Str("none".into()));
    sim.set_param("damping", ParamValue::Float(0.02));
    sim.set_param("wave_speed", ParamValue::Float(180.0));
    sim.reset();

    // Inject a pulse using the public pointer API.
    sim.pointer(aether_core::PointerKind::Down, 25.0, 60.0, 1);
    sim.pointer(aether_core::PointerKind::Up, 25.0, 60.0, 0);

    let mut max_energy = 0.0f64;
    let mut max_peak = 0.0f64;
    for _ in 0..160 {
        sim.step(1.0 / 60.0);
        let energy = metric_f64(&sim, "Wave Energy");
        let peak = metric_f64(&sim, "Peak |u|");
        assert!(energy.is_finite() && energy >= 0.0, "non-finite wave energy: {energy}");
        assert!(peak.is_finite() && peak >= 0.0, "non-finite peak amplitude: {peak}");
        max_energy = max_energy.max(energy);
        max_peak = max_peak.max(peak);
    }
    assert!(max_energy > 0.0 && max_energy < 1.0e3, "wave energy out of range: {max_energy}");
    assert!(max_peak > 0.0 && max_peak < 50.0, "wave peak out of range: {max_peak}");
    assert!(metric_f64(&sim, "Steps") >= 160.0);

    let mut out = vec![0u8; 160 * 120 * 4];
    assert!(sim.render_field(&mut out, 160, 120, "cyanotype"));
    assert!(out.chunks_exact(4).all(|px| px[3] == 255));
    let colors: HashSet<[u8; 3]> = out.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
    assert!(colors.len() > 1, "wave field should be non-uniform");
}

#[test]
fn pendulum_conserves_energy_at_small_amplitude() {
    let mut sim = PendulumSim::new(800, 600, 1337);
    sim.apply_preset("classic");
    sim.set_param("damping", ParamValue::Float(0.0));
    sim.set_param("gravity", ParamValue::Float(9.81));
    sim.set_param("l1", ParamValue::Float(1.0));
    sim.set_param("l2", ParamValue::Float(1.0));
    sim.reset();

    let e0 = metric_f64(&sim, "Total Energy");
    assert!(e0.is_finite() && e0.abs() > 1e-9, "bad initial energy: {e0}");
    assert_eq!(metric_f64(&sim, "Pendulums"), 2.0);

    for _ in 0..1000 {
        sim.step(1.0 / 60.0);
    }
    let e1 = metric_f64(&sim, "Total Energy");
    let drift_pct = metric_f64(&sim, "Energy Drift");
    let rel_drift = (e1 - e0).abs() / e0.abs();
    assert!(e1.is_finite(), "non-finite total energy: {e1}");
    assert!(
        rel_drift < 1e-3 && drift_pct.abs() / 100.0 < 1e-3,
        "pendulum energy drift too high: rel={rel_drift}, metric={drift_pct}%"
    );
    assert!(metric_f64(&sim, "Max Divergence").is_finite());
    assert!(metric_f64(&sim, "Lyapunov λ").is_finite());
}

#[test]
fn lorenz_bounded_attractor_and_sensitive_to_initial_condition() {
    let mut sim_a = LorenzSim::new(800, 600, 1337);
    let mut sim_b = LorenzSim::new(800, 600, 1338);
    sim_a.set_param("auto_rotate", ParamValue::Bool(false));
    sim_b.set_param("auto_rotate", ParamValue::Bool(false));

    for _ in 0..1500 {
        sim_a.step(1.0 / 60.0);
        sim_b.step(1.0 / 60.0);
    }

    let lyapunov = sim_a.primary_metric().expect("lyapunov metric").1;
    assert!(lyapunov.is_finite() && lyapunov > 0.2 && lyapunov < 2.0, "bad Lyapunov: {lyapunov}");

    let pos_a = parse_position(
        sim_a
            .metrics()
            .iter()
            .find_map(|(k, v)| (k.as_str() == "Position").then_some(v.as_str()))
            .expect("position metric"),
    );
    let pos_b = parse_position(
        sim_b
            .metrics()
            .iter()
            .find_map(|(k, v)| (k.as_str() == "Position").then_some(v.as_str()))
            .expect("position metric"),
    );
    assert!(
        pos_a[0].abs() < 40.0 && pos_a[1].abs() < 45.0 && pos_a[2] > -5.0 && pos_a[2] < 70.0,
        "Lorenz A escaped: {pos_a:?}"
    );
    assert!(
        pos_b[0].abs() < 40.0 && pos_b[1].abs() < 45.0 && pos_b[2] > -5.0 && pos_b[2] < 70.0,
        "Lorenz B escaped: {pos_b:?}"
    );
    let dist = ((pos_a[0] - pos_b[0]).powi(2)
        + (pos_a[1] - pos_b[1]).powi(2)
        + (pos_a[2] - pos_b[2]).powi(2))
    .sqrt();
    assert!(dist > 1.0, "trajectories failed to diverge: dist={dist}");
    assert!(metric_f64(&sim_a, "Divergence") < 0.0);
    assert!(metric_f64(&sim_a, "Speed |v|").is_finite());
}

#[test]
fn reaction_forms_non_uniform_pattern_with_bounded_mass() {
    let mut sim = ReactionSim::new(180, 135, 42);
    let mass0 = metric_f64(&sim, "V mass");
    assert!(mass0.is_finite() && mass0 > 0.0);

    for _ in 0..20 {
        sim.step(1.0 / 60.0);
    }
    let mass1 = metric_f64(&sim, "V mass");
    let peak = metric_f64(&sim, "Peak V");
    let coverage = metric_f64(&sim, "Coverage");
    assert!(mass1.is_finite() && mass1 > mass0, "V mass should grow: {mass0} -> {mass1}");
    assert!(mass1 < 180.0 * 135.0 * 1.2, "V mass unbounded: {mass1}");
    assert!(peak.is_finite() && peak > 0.0 && peak <= 1.2 + 1e-5, "peak out of bounds: {peak}");
    assert!(coverage.is_finite() && coverage > 0.0 && coverage <= 100.0, "bad coverage: {coverage}");

    let mut out = vec![0u8; 180 * 135 * 4];
    assert!(sim.render_field(&mut out, 180, 135, "copper"));
    assert!(out.chunks_exact(4).all(|px| px[3] == 255));
    let colors: HashSet<[u8; 3]> = out.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
    assert!(colors.len() > 2, "reaction pattern should be non-uniform, got {} colors", colors.len());
}

#[test]
fn ising_low_temp_orders_high_temp_disorders() {
    let mut sim = IsingSim::new(200, 150, 1337);
    sim.apply_preset("ferromagnetic");
    for _ in 0..20 {
        sim.step(1.0 / 60.0);
    }
    let low_mag = metric_f64(&sim, "|Magnetization|");
    assert!(low_mag.is_finite() && low_mag > 0.9, "low T did not order: {low_mag}");

    sim.apply_preset("paramagnetic");
    for _ in 0..40 {
        sim.step(1.0 / 60.0);
    }
    let high_mag = metric_f64(&sim, "|Magnetization|");
    assert!(high_mag.is_finite() && high_mag < 0.2, "high T stayed ordered: {high_mag}");
    assert!(low_mag > high_mag + 0.7, "ordering contrast too small: {low_mag} vs {high_mag}");
    assert!(metric_f64(&sim, "Energy / spin").is_finite());
    assert!(metric_f64(&sim, "Domain walls").is_finite());
}

#[test]
fn sandpile_avalanche_conserves_grains_and_stays_bounded() {
    let mut sim = SandpileSim::new(64, 64, 42);
    sim.apply_preset("central_point");
    sim.set_param("add_rate", ParamValue::Int(10));

    for _ in 0..25 {
        sim.step(1.0 / 60.0);
    }
    let added = metric_f64(&sim, "Grains Added");
    let lost = metric_f64(&sim, "Lost to Sink");
    let topples = metric_f64(&sim, "Total Topples");
    let last_av = metric_f64(&sim, "Last Avalanche");
    let mean_av = metric_f64(&sim, "Mean Avalanche");
    assert_eq!(added, 250.0, "unexpected grain count");
    assert_eq!(lost, 0.0, "central pile should not reach boundary");
    assert!(topples > 0.0, "central pile should topple");
    assert!(last_av.is_finite() && last_av >= 0.0, "bad last avalanche: {last_av}");
    assert!(mean_av.is_finite() && mean_av >= 0.0, "bad mean avalanche: {mean_av}");

    let mut buf = vec![0u8; 64 * 64 * 4];
    assert!(sim.render_field(&mut buf, 64, 64, "copper"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
    let colors: HashSet<[u8; 3]> = buf.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
    assert!(colors.len() >= 3, "relaxed pile should span heights, got {} colors", colors.len());
}
