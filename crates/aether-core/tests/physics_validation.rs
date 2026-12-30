//! Cross-simulation physics validation through the public `Simulation` API.

use std::collections::HashSet;

use aether_core::engine::DrawList;
use aether_core::sims::{
    boids::BoidsSim, cloth::ClothSim, fluid::FluidSim, fractal::FractalSim, ising::IsingSim,
    lorenz::LorenzSim, nbody::NBodySim, pendulum::PendulumSim, plasma::PlasmaSim,
    quantum::QuantumSim, reaction::ReactionSim, sandpile::SandpileSim, wave::WaveSim,
};
use aether_core::{ParamValue, Simulation};

/// Reads a numeric metric, tolerating trailing units such as `%`, `J`, or `px/s`.
fn metric_f64(sim: &dyn Simulation, key: &str) -> f64 {
    let metrics = sim.metrics();
    let raw = metrics.iter().find_map(|(k, v)| (k.as_str() == key).then_some(v));
    let raw = raw.unwrap_or_else(|| panic!("missing metric `{key}`"));
    let num: String = raw.chars().take_while(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E')).collect();
    num.parse::<f64>().unwrap_or_else(|_| panic!("metric `{key}` is not numeric: {raw:?}"))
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

fn assert_drawlist_finite(dl: &DrawList, x0: f32, x1: f32, y0: f32, y1: f32) {
    assert_eq!(dl.segments.len() % 8, 0);
    assert_eq!(dl.circles.len() % 7, 0);
    for s in dl.segments.chunks_exact(8) {
        assert!(s[..4].iter().all(|v| v.is_finite()), "non-finite segment: {:?}", &s[..4]);
        assert!((x0..=x1).contains(&s[0]) && (y0..=y1).contains(&s[1]), "segment start OOB: {:?}", &s[..4]);
        assert!((x0..=x1).contains(&s[2]) && (y0..=y1).contains(&s[3]), "segment end OOB: {:?}", &s[..4]);
    }
    for c in dl.circles.chunks_exact(7) {
        assert!(c[0].is_finite() && c[1].is_finite() && c[2].is_finite() && c[2] > 0.0);
        assert!((x0..=x1).contains(&c[0]) && (y0..=y1).contains(&c[1]), "circle OOB: {:?}", &c[..3]);
    }
}
#[test]
fn nbody_figure_eight_conserves_energy_and_stays_bounded() {
    let mut sim = NBodySim::new(800, 600, 1337);
    sim.apply_preset("figure_eight");
    assert_eq!(sim.body_positions().len(), 3);
    let (_, _, e0) = sim.compute_energy();
    assert!(e0.is_finite() && e0.abs() > 1e-9);
    for _ in 0..600 { sim.step(1.0 / 60.0); }
    let (_, _, e1) = sim.compute_energy();
    let drift = ((e1 - e0) / e0).abs();
    assert!(drift < 0.02, "figure-eight energy drift too high: {drift}");
    for (x, y) in sim.body_positions() {
        assert!(x.is_finite() && y.is_finite());
        assert!(x.hypot(y) < 200.0, "body escaped: ({x}, {y})");
    }
}
#[test]
fn fluid_conserves_scalar_and_keeps_velocities_finite() {
    let mut sim = FluidSim::new(128, 128, 7);
    sim.apply_preset("swirl");
    let dye0 = metric_f64(&sim, "Total Dye");
    assert!(dye0 > 0.0 && dye0.is_finite());
    for _ in 0..40 { sim.step(1.0 / 60.0); }
    let dye1 = metric_f64(&sim, "Total Dye");
    let rel = (dye1 - dye0).abs() / dye0;
    assert!(dye1.is_finite() && rel < 0.12, "dye density drifted too far: {dye0} -> {dye1}");
    let max_speed = metric_f64(&sim, "Max Speed");
    let mean_speed = metric_f64(&sim, "Mean Speed");
    assert!(max_speed.is_finite() && (0.0..1.0).contains(&max_speed), "bad max speed {max_speed}");
    assert!(mean_speed.is_finite() && (0.0..0.5).contains(&mean_speed), "bad mean speed {mean_speed}");
    assert_eq!(metric_f64(&sim, "Steps"), 40.0);
}
#[test]
fn wave_is_stable_at_max_dt_over_200_steps() {
    let mut sim = WaveSim::new(160, 120, 7);
    sim.apply_preset("double_slit");
    let mut max_energy = 0.0f64;
    for _ in 0..200 {
        sim.step(0.05);
        let energy = sim.primary_metric().expect("wave energy metric").1;
        assert!(energy.is_finite() && energy >= 0.0, "non-finite wave energy: {energy}");
        max_energy = max_energy.max(energy);
    }
    assert!(max_energy < 1.0e3, "wave energy blew up: {max_energy}");
    let peak = metric_f64(&sim, "Peak |u|");
    assert!(peak.is_finite() && peak > 0.0 && peak < 50.0, "unexpected peak amplitude: {peak}");
    let mut out = vec![0u8; 160 * 120 * 4];
    assert!(sim.render_field(&mut out, 160, 120, "cyanotype"));
    assert!(out.chunks_exact(4).all(|p| p[3] == 255));
    let first = [out[0], out[1], out[2]];
    assert!(out.chunks_exact(4).any(|p| [p[0], p[1], p[2]] != first), "wave render should vary");
}
#[test]
fn pendulum_conserves_energy_over_1000_steps() {
    let mut sim = PendulumSim::new(800, 600, 1337);
    sim.apply_preset("classic");
    for _ in 0..1000 { sim.step(1.0 / 60.0); }
    let drift_pct = metric_f64(&sim, "Energy Drift");
    assert!(drift_pct.abs() / 100.0 < 1e-3, "pendulum energy drift too high: {drift_pct}%");
    assert!(metric_f64(&sim, "Total Energy").is_finite());
    assert!(sim.primary_metric().expect("divergence metric").1.is_finite());
}
#[test]
fn lorenz_orbit_bounded_and_sensitive() {
    let mut sim = LorenzSim::new(800, 600, 1337);
    sim.set_param("auto_rotate", ParamValue::Bool(false));
    for _ in 0..5000 { sim.step(1.0 / 60.0); }
    let lyapunov = sim.primary_metric().expect("lyapunov metric").1;
    assert!(lyapunov.is_finite() && lyapunov > 0.2 && lyapunov < 2.0, "bad Lyapunov: {lyapunov}");
    let metrics = sim.metrics();
    let pos_raw = metrics.iter().find_map(|(k, v)| (k.as_str() == "Position").then_some(v)).expect("position");
    let [x, y, z] = parse_position(pos_raw);
    assert!(x.abs() < 40.0 && y.abs() < 45.0 && z > -5.0 && z < 70.0, "Lorenz escaped: ({x}, {y}, {z})");
    assert!(metric_f64(&sim, "Divergence") < 0.0);
    assert!(metric_f64(&sim, "Speed |v|").is_finite());
}
#[test]
fn reaction_diffusion_stays_bounded_and_evolves() {
    let mut sim = ReactionSim::new(180, 135, 42);
    let mass0 = metric_f64(&sim, "V mass");
    assert!(mass0 > 0.0 && mass0.is_finite());
    let mut before = vec![0u8; 180 * 135 * 4];
    assert!(sim.render_field(&mut before, 180, 135, "copper"));
    for _ in 0..20 { sim.step(1.0 / 60.0); }
    let mass1 = metric_f64(&sim, "V mass");
    let peak = metric_f64(&sim, "Peak V");
    let coverage = metric_f64(&sim, "Coverage");
    assert!(mass1.is_finite() && mass1 > mass0, "B mass should grow: {mass0} -> {mass1}");
    assert!(peak >= 0.0 && peak <= 1.2 + 1e-5, "reaction field out of bounds: {peak}");
    assert!(coverage >= 0.0 && coverage <= 100.0, "bad coverage: {coverage}");
    let mut after = vec![0u8; 180 * 135 * 4];
    assert!(sim.render_field(&mut after, 180, 135, "copper"));
    assert_ne!(before, after, "field should evolve from initial state");
    assert!(after.chunks_exact(4).all(|p| p[3] == 255));
    let first = [after[0], after[1], after[2]];
    assert!(after.chunks_exact(4).any(|p| [p[0], p[1], p[2]] != first));
}
#[test]
fn plasma_conserves_kinetic_energy_in_uniform_b_field() {
    let mut sim = PlasmaSim::new(800, 600, 1337);
    sim.apply_preset("exb");
    sim.set_param("e_strength", ParamValue::Float(0.0));
    sim.set_param("b_strength", ParamValue::Float(1.0));
    sim.set_param("dt", ParamValue::Float(0.005));
    sim.set_param("time_scale", ParamValue::Float(1.0));
    let ke0 = sim.primary_metric().expect("kinetic energy metric").1;
    assert!(ke0.is_finite() && ke0 > 0.0);
    for _ in 0..400 { sim.step(0.01); }
    let ke1 = sim.primary_metric().expect("kinetic energy metric").1;
    let rel = (ke1 - ke0).abs() / ke0;
    assert!(rel < 1e-4, "kinetic energy drifted in static B: {ke0} -> {ke1} (rel {rel})");
    assert_eq!(metric_f64(&sim, "Particles"), 20.0);
    assert!(metric_f64(&sim, "Avg Speed").is_finite());
}
#[test]
fn fractal_mandelbrot_interior_and_exterior() {
    let (w, h) = (320u32, 240u32);
    let mut sim = FractalSim::new(w, h, 1);
    let mut out = vec![0u8; (w * h * 4) as usize];
    assert!(sim.render_field(&mut out, w, h, "grayscale"));
    let pixel = |x: u32, y: u32| -> [u8; 4] {
        let o = ((y * w + x) * 4) as usize;
        [out[o], out[o + 1], out[o + 2], out[o + 3]]
    };
    // (0, 0) lies in the Mandelbrot interior; (1, 1) escapes quickly.
    let inside = pixel(200, 120);
    let outside = pixel(280, 200);
    assert!(inside[0] == 0 && inside[1] == 0 && inside[2] == 0, "interior should be value 0: {inside:?}");
    assert!(outside[0] > 20, "exterior point should escape: {outside:?}");
    assert!(out.chunks_exact(4).all(|p| p[3] == 255));
    let colors: HashSet<[u8; 3]> = out.chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect();
    assert!(colors.len() > 8, "render should be non-uniform, got {} colors", colors.len());
    let interior_pct = metric_f64(&sim, "Interior");
    assert!(interior_pct > 3.0 && interior_pct < 50.0, "unexpected interior fraction: {interior_pct}%");
    assert!(sim.primary_metric().expect("mean escape metric").1.is_finite());
}
#[test]
fn quantum_norm_is_conserved() {
    let mut sim = QuantumSim::new(320, 240, 42);
    sim.apply_preset("free_packet");
    let norm0 = metric_f64(&sim, "Norm ⟨ψ|ψ⟩");
    assert!(norm0.is_finite() && (norm0 - 1.0).abs() < 1e-5);
    for _ in 0..60 { sim.step(1.0 / 60.0); }
    let norm1 = metric_f64(&sim, "Norm ⟨ψ|ψ⟩");
    assert!(norm1.is_finite(), "norm became non-finite: {norm1}");
    assert!((norm1 - norm0).abs() < 1e-4, "norm drift too large: {norm0} -> {norm1}");
    assert!(sim.primary_metric().expect("width metric").1.is_finite());
}
#[test]
fn ising_low_temperature_orders_high_temperature_disorders() {
    let mut sim = IsingSim::new(200, 150, 1337);
    sim.apply_preset("ferromagnetic");
    for _ in 0..20 { sim.step(1.0 / 60.0); }
    let low_mag = sim.primary_metric().expect("magnetization metric").1;
    assert!(low_mag.is_finite() && low_mag.abs() > 0.9, "low T did not magnetize: {low_mag}");
    sim.apply_preset("paramagnetic");
    for _ in 0..40 { sim.step(1.0 / 60.0); }
    let high_mag = sim.primary_metric().expect("magnetization metric").1;
    assert!(high_mag.is_finite() && high_mag.abs() < 0.2, "high T stayed ordered: {high_mag}");
    assert!(low_mag.abs() > high_mag.abs() + 0.7);
}
#[test]
fn sandpile_conserves_grains_and_relaxes() {
    let mut sim = SandpileSim::new(64, 64, 42);
    sim.apply_preset("central_point");
    sim.set_param("add_rate", ParamValue::Int(10));
    for _ in 0..25 { sim.step(1.0 / 60.0); }
    assert_eq!(metric_f64(&sim, "Grains Added"), 250.0, "unexpected grain count");
    assert_eq!(metric_f64(&sim, "Lost to Sink"), 0.0, "central pile should not reach boundary");
    assert!(metric_f64(&sim, "Total Topples") > 0.0, "central pile should topple");
    assert!(sim.primary_metric().expect("avalanche metric").1.is_finite());
    let mut buf = vec![0u8; 64 * 64 * 4];
    assert!(sim.render_field(&mut buf, 64, 64, "copper"));
    assert!(buf.chunks_exact(4).all(|p| p[3] == 255));
    let colors: HashSet<[u8; 3]> = buf.chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect();
    assert!(colors.len() >= 3, "relaxed pile should span heights, got {} colors", colors.len());

    sim.apply_preset("random_rain");
    for _ in 0..12 { sim.step(1.0 / 60.0); }
    let added_rain = metric_f64(&sim, "Grains Added");
    let lost_rain = metric_f64(&sim, "Lost to Sink");
    assert_eq!(added_rain, 12.0 * 32.0);
    assert!(lost_rain >= 0.0 && lost_rain <= added_rain);
}
#[test]
fn cloth_stays_finite_and_bounded_under_gravity_and_wind() {
    let mut sim = ClothSim::new(640, 480, 42);
    sim.set_param("gravity", ParamValue::Float(9.81));
    sim.set_param("wind", ParamValue::Float(8.0));
    for _ in 0..120 { sim.step(1.0 / 60.0); }
    assert_eq!(metric_f64(&sim, "Nodes"), 192.0);
    let mean_depth = metric_f64(&sim, "Mean Depth");
    let kinetic = metric_f64(&sim, "Kinetic E");
    assert!(mean_depth.is_finite() && mean_depth > 0.0, "bad mean depth: {mean_depth}");
    assert!(kinetic.is_finite() && kinetic >= 0.0, "bad kinetic energy: {kinetic}");
    let mut dl = DrawList::default();
    assert!(sim.render_drawlist(&mut dl, 640, 480));
    assert!(!dl.segments.is_empty() && !dl.circles.is_empty());
    assert_drawlist_finite(&dl, -1000.0, 2000.0, -1000.0, 2000.0);
}
#[test]
fn boids_positions_finite_and_alignment_orders_flock() {
    let mut sim = BoidsSim::new(600, 450, 1337);
    sim.set_param("count", ParamValue::Int(200));
    sim.set_param("separation", ParamValue::Float(0.0));
    sim.set_param("cohesion", ParamValue::Float(0.0));
    sim.set_param("alignment", ParamValue::Float(2.0));
    sim.set_param("vision_radius", ParamValue::Float(140.0));
    let order0 = sim.primary_metric().expect("order metric").1;
    assert!(order0 < 0.35, "initial flock should be disordered: {order0}");
    for _ in 0..150 { sim.step(1.0 / 60.0); }
    let order1 = sim.primary_metric().expect("order metric").1;
    assert!(order1.is_finite() && order1 > order0 + 0.25 && order1 <= 1.0, "alignment failed: {order0} -> {order1}");
    let mean_speed = metric_f64(&sim, "Mean Speed");
    assert!(mean_speed.is_finite() && mean_speed > 0.0 && mean_speed <= 150.0 + 1e-3);
    assert_eq!(metric_f64(&sim, "Boids"), 200.0);
    let mut dl = DrawList::default();
    assert!(sim.render_drawlist(&mut dl, 600, 450));
    assert!(!dl.segments.is_empty() && !dl.circles.is_empty());
    assert_drawlist_finite(&dl, -50.0, 650.0, -50.0, 500.0);
}
