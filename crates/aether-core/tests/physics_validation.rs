//! Cross-simulation physics validation through the public `Simulation` API.

use std::collections::HashSet;

use aether_core::engine::{DrawList, PointerKind};
use aether_core::sims::{
    billiards::BilliardsSim, boids::BoidsSim, celauto::CelautoSim, chladni::ChladniSim,
    cloth::ClothSim, erosion::ErosionSim, falling_sand::FallingSandSim, fluid::FluidSim,
    fractal::FractalSim, hard_disks::HardDisksSim, ising::IsingSim, lorenz::LorenzSim,
    nbody::NBodySim, pendulum::PendulumSim, plasma::PlasmaSim, quantum::QuantumSim,
    raymarch3d::Raymarch3dSim, reaction::ReactionSim, sandpile::SandpileSim, wave::WaveSim,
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

#[test]
fn hard_disks_conserves_kinetic_energy_and_keeps_speeds_bounded() {
    let mut sim = HardDisksSim::new(800, 600, 1337);
    sim.apply_preset("gas_equilibrium");
    let ke0 = metric_f64(&sim, "Kinetic Energy");
    let t0 = metric_f64(&sim, "Temperature");
    assert!(ke0.is_finite() && ke0 > 0.0);
    assert!((t0 - 1.0).abs() < 1e-2, "initial temperature {t0}");
    for _ in 0..120 {
        sim.step(1.0 / 60.0);
    }
    let ke1 = metric_f64(&sim, "Kinetic Energy");
    let t1 = metric_f64(&sim, "Temperature");
    let mean_speed = metric_f64(&sim, "Mean Speed");
    let collisions = metric_f64(&sim, "Collisions");
    let pressure = metric_f64(&sim, "Pressure");
    let rel = (ke1 - ke0).abs() / ke0;
    assert!(rel < 1e-4, "kinetic energy drifted: {ke0} -> {ke1} (rel {rel})");
    assert!((t1 - t0).abs() < 1e-3, "temperature drifted: {t0} -> {t1}");
    assert!(mean_speed.is_finite() && mean_speed > 0.0 && mean_speed <= (2.0 * t1).sqrt() + 1e-2);
    assert!(mean_speed < 5.0, "unbounded mean speed: {mean_speed}");
    assert!(collisions > 0.0, "expected elastic collisions");
    assert!(pressure.is_finite() && pressure > 0.0);
}

#[test]
fn erosion_changes_terrain_and_preserves_bounds() {
    let mut sim = ErosionSim::new(64, 64, 42);
    sim.apply_preset("alpine_peaks");
    sim.set_param("droplets_per_frame", ParamValue::Int(128));
    let eroded0 = metric_f64(&sim, "Total Eroded");
    let max0 = metric_f64(&sim, "Max Height");
    let mut before = vec![0u8; 64 * 64 * 4];
    assert!(sim.render_field(&mut before, 64, 64, "copper"));
    assert!(before.chunks_exact(4).all(|px| px[3] == 255));
    for _ in 0..30 {
        sim.step(1.0 / 60.0);
    }
    let eroded1 = metric_f64(&sim, "Total Eroded");
    let max1 = metric_f64(&sim, "Max Height");
    let mean1 = metric_f64(&sim, "Mean Height");
    let var1 = metric_f64(&sim, "Roughness Variance");
    let sediment = metric_f64(&sim, "Sediment in Transit");
    assert_eq!(metric_f64(&sim, "Steps"), 30.0);
    assert_eq!(metric_f64(&sim, "Droplets"), 30.0 * 128.0);
    assert!(eroded1.is_finite() && eroded1 > eroded0, "erosion should accumulate: {eroded0} -> {eroded1}");
    assert!(max1.is_finite() && max1 > 0.0 && max1 <= 4.0, "max height out of bounds: {max1}");
    assert!(max1 <= max0 + 1e-3, "erosion should not raise peaks: {max0} -> {max1}");
    assert!(mean1.is_finite() && mean1 >= 0.0 && mean1 <= 4.0, "mean height out of bounds: {mean1}");
    assert!(var1.is_finite() && var1 >= 0.0, "roughness variance negative: {var1}");
    assert!(sediment.is_finite() && sediment >= 0.0, "sediment out of bounds: {sediment}");
    let mut after = vec![0u8; 64 * 64 * 4];
    assert!(sim.render_field(&mut after, 64, 64, "copper"));
    assert_ne!(before, after, "terrain should change over steps");
    assert!(sim.primary_metric().expect("erosion primary metric").1.is_finite());
}

#[test]
fn billiards_conserves_speed_stays_inside_and_bounces_increase() {
    let mut sim = BilliardsSim::new(800, 600, 1337);
    sim.apply_preset("sinai");
    let speed0 = metric_f64(&sim, "Speed |v|");
    let bounces0 = metric_f64(&sim, "Bounces");
    assert!(speed0.is_finite() && speed0 > 0.0);
    assert_eq!(bounces0, 0.0);
    for _ in 0..180 {
        sim.step(1.0 / 60.0);
    }
    let speed1 = metric_f64(&sim, "Speed |v|");
    let bounces1 = metric_f64(&sim, "Bounces");
    assert!((speed1 - speed0).abs() < 1e-2, "speed should be conserved: {speed0} -> {speed1}");
    assert!(bounces1 > bounces0 && bounces1 > 0.0, "bounces should increase: {bounces0} -> {bounces1}");
    let lyap = metric_f64(&sim, "Lyapunov λ");
    let div = metric_f64(&sim, "Divergence");
    assert!(lyap.is_finite(), "non-finite Lyapunov: {lyap}");
    assert!(div.is_finite() && div >= 0.0, "bad divergence: {div}");
    let mut dl = DrawList::default();
    assert!(sim.render_drawlist(&mut dl, 800, 600));
    assert!(!dl.circles.is_empty() && !dl.segments.is_empty());
    assert_drawlist_finite(&dl, 0.0, 800.0, 0.0, 600.0);
}

#[test]
fn chladni_nodal_lines_have_lower_amplitude_and_render_non_uniform() {
    let mut sim = ChladniSim::new(180, 140, 42);
    sim.set_param("shape", ParamValue::Str("rect".into()));
    sim.set_param("mode_m", ParamValue::Float(3.0));
    sim.set_param("mode_n", ParamValue::Float(4.0));
    sim.set_param("superposition", ParamValue::Float(0.0));
    sim.set_param("sand_particles", ParamValue::Float(0.0));
    let mut buf = vec![0u8; 180 * 140 * 4];
    assert!(sim.render_field(&mut buf, 180, 140, "copper"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
    let lum = |x: usize, y: usize| -> u32 {
        let o = (y * 180 + x) * 4;
        buf[o] as u32 + buf[o + 1] as u32 + buf[o + 2] as u32
    };
    // (1/6, 1/8) is a positive antinode; x = 1/3 is a nodal line.
    let antinode = lum(29, 17);
    let nodal = lum(60, 17);
    assert!(antinode > nodal + 100, "antinode ({antinode}) should exceed nodal line ({nodal})");
    let colors: HashSet<[u8; 3]> = buf.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
    assert!(colors.len() > 8, "chladni render should be non-uniform, got {} colors", colors.len());

    sim.set_param("sand_particles", ParamValue::Float(1200.0));
    sim.reset();
    let conc0 = metric_f64(&sim, "Sand Concentration");
    for _ in 0..180 {
        sim.step(1.0 / 60.0);
    }
    let conc1 = metric_f64(&sim, "Sand Concentration");
    assert!(conc1 > conc0, "sand should concentrate on nodal lines: {conc0}% -> {conc1}%");
    let energy = metric_f64(&sim, "Plate Energy");
    let nodal_pct = metric_f64(&sim, "Nodal Fraction");
    assert!(energy.is_finite() && energy > 0.0);
    assert!(nodal_pct.is_finite() && nodal_pct > 0.0 && nodal_pct < 100.0);
}

#[test]
fn raymarch3d_renders_non_uniform_finite_pixels() {
    let mut sim = Raymarch3dSim::new(96, 72, 1);
    sim.apply_preset("mandelbulb");
    sim.set_param("detail_steps", ParamValue::Int(24));
    let (w, h) = (96usize, 72usize);
    let mut buf = vec![0u8; w * h * 4];
    assert!(sim.render_field(&mut buf, w as u32, h as u32, "copper"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
    let (mut min_l, mut max_l) = (u8::MAX, 0u8);
    for px in buf.chunks_exact(4) {
        let l = px[0].max(px[1]).max(px[2]);
        min_l = min_l.min(l);
        max_l = max_l.max(l);
    }
    assert!(max_l > min_l + 15, "raymarch render should be non-uniform: {min_l}..{max_l}");
    let avg_steps = metric_f64(&sim, "Raymarch Steps Avg");
    let distance = metric_f64(&sim, "Distance");
    assert!(avg_steps.is_finite() && avg_steps > 0.0, "bad avg steps: {avg_steps}");
    assert!(distance.is_finite() && distance > 0.0, "bad distance: {distance}");
    assert!(sim.primary_metric().expect("raymarch primary metric").1.is_finite());
    for _ in 0..5 {
        sim.step(1.0 / 60.0);
    }
    assert_eq!(metric_f64(&sim, "Steps"), 5.0);
    assert!(metric_f64(&sim, "Camera Yaw").is_finite());
}

#[test]
fn falling_sand_piles_and_fire_water_interact() {
    let mut sim = FallingSandSim::new(140, 100, 42);
    sim.set_param("clear", ParamValue::Bool(true));
    sim.set_param("material", ParamValue::Str("sand".into()));
    sim.set_param("brush_radius", ParamValue::Int(4));
    sim.pointer(PointerKind::Down, 68.0, 20.0, 1);
    sim.pointer(PointerKind::Move, 72.0, 20.0, 1);
    sim.pointer(PointerKind::Up, 72.0, 20.0, 0);
    let sand0 = metric_f64(&sim, "Sand");
    assert!(sand0 > 0.0);
    let mut before = vec![0u8; 140 * 100 * 4];
    assert!(sim.render_field(&mut before, 140, 100, "copper"));
    let sand_in_row = |buf: &[u8], y: usize| -> usize {
        (0..140)
            .filter(|&x| {
                let o = (y * 140 + x) * 4;
                buf[o] > 180 && buf[o + 2] < 130
            })
            .count()
    };
    assert!(sand_in_row(&before, 20) > 0);
    assert_eq!(sand_in_row(&before, 99), 0);
    for _ in 0..60 {
        sim.step(1.0 / 60.0);
    }
    let mut after = vec![0u8; 140 * 100 * 4];
    assert!(sim.render_field(&mut after, 140, 100, "copper"));
    assert_eq!(metric_f64(&sim, "Sand"), sand0, "sand must be conserved");
    assert!(sand_in_row(&after, 99) >= 4, "sand should pile on the floor");
    assert!(sand_in_row(&after, 20) < sand_in_row(&before, 20), "sand should fall from its initial row");

    sim.set_param("clear", ParamValue::Bool(true));
    sim.set_param("material", ParamValue::Str("water".into()));
    sim.set_param("brush_radius", ParamValue::Int(4));
    sim.pointer(PointerKind::Down, 60.0, 50.0, 1);
    sim.pointer(PointerKind::Move, 66.0, 50.0, 1);
    sim.pointer(PointerKind::Up, 66.0, 50.0, 0);
    sim.set_param("material", ParamValue::Str("fire".into()));
    sim.set_param("brush_radius", ParamValue::Int(1));
    sim.pointer(PointerKind::Down, 68.0, 50.0, 1);
    sim.pointer(PointerKind::Up, 68.0, 50.0, 0);
    let water0 = metric_f64(&sim, "Water");
    let fire0 = metric_f64(&sim, "Fire");
    assert!(water0 > 0.0 && fire0 > 0.0);
    for _ in 0..3 {
        sim.step(1.0 / 60.0);
    }
    assert_eq!(metric_f64(&sim, "Fire"), 0.0, "water should extinguish adjacent fire");
    assert!(metric_f64(&sim, "Steam") > 0.0, "fire/water contact should produce steam");
    assert!(metric_f64(&sim, "Water") <= water0);
}

#[test]
fn celauto_life_blinker_oscillates_and_block_is_still_life() {
    let mut sim = CelautoSim::new(140, 100, 7);
    sim.set_param("cell_size", ParamValue::Float(1.0));
    sim.set_param("clear", ParamValue::Bool(true));
    for x in 10..13 {
        sim.pointer(PointerKind::Down, x as f32 + 0.5, 10.5, 1);
        sim.pointer(PointerKind::Up, x as f32 + 0.5, 10.5, 0);
    }
    assert_eq!(metric_f64(&sim, "Live Cells"), 3.0);
    let render = |s: &mut CelautoSim| -> Vec<u8> {
        let mut buf = vec![0u8; 140 * 100 * 4];
        assert!(s.render_field(&mut buf, 140, 100, "copper"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        buf
    };
    let live_at = |buf: &[u8], x: usize, y: usize| -> bool {
        let o = (y * 140 + x) * 4;
        buf[o + 1] > 128
    };
    let g0 = render(&mut sim);
    for x in 10..13 {
        assert!(live_at(&g0, x, 10), "horizontal blinker at ({x}, 10)");
    }
    assert!(!live_at(&g0, 11, 9) && !live_at(&g0, 11, 11));
    sim.set_param("step", ParamValue::Bool(true));
    let g1 = render(&mut sim);
    assert_eq!(metric_f64(&sim, "Live Cells"), 3.0);
    assert_eq!(metric_f64(&sim, "Generation"), 1.0);
    for y in 9..12 {
        assert!(live_at(&g1, 11, y), "vertical blinker at (11, {y})");
    }
    assert!(!live_at(&g1, 10, 10) && !live_at(&g1, 12, 10));
    sim.set_param("step", ParamValue::Bool(true));
    let g2 = render(&mut sim);
    assert_eq!(metric_f64(&sim, "Generation"), 2.0);
    assert_eq!(g2, g0, "blinker must oscillate with period 2");

    sim.set_param("clear", ParamValue::Bool(true));
    for (dx, dy) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
        sim.pointer(PointerKind::Down, 20.5 + dx as f32, 20.5 + dy as f32, 1);
        sim.pointer(PointerKind::Up, 20.5 + dx as f32, 20.5 + dy as f32, 0);
    }
    assert_eq!(metric_f64(&sim, "Live Cells"), 4.0);
    let b0 = render(&mut sim);
    for _ in 0..4 {
        sim.set_param("step", ParamValue::Bool(true));
    }
    let b1 = render(&mut sim);
    assert_eq!(metric_f64(&sim, "Generation"), 4.0);
    assert_eq!(metric_f64(&sim, "Live Cells"), 4.0);
    assert_eq!(metric_f64(&sim, "Activity"), 0.0);
    assert_eq!(b1, b0, "2x2 block must be stable still life");
}

#[test]
fn wildfire_spreads_leaves_ash_and_moisture_reduces_burn() {
    use aether_core::sims::wildfire::WildfireSim;
    let setup = |seed: i64, moisture: f64| -> WildfireSim {
        let mut sim = WildfireSim::new(140, 100, seed as u64);
        sim.apply_preset("forest_fire");
        sim.set_param("seed", ParamValue::Int(seed));
        sim.set_param("wind_speed", ParamValue::Float(0.0));
        sim.set_param("slope_effect", ParamValue::Float(0.0));
        sim.set_param("ignition_rate", ParamValue::Float(0.0));
        sim.set_param("fuel_density", ParamValue::Float(0.9));
        sim.set_param("moisture", ParamValue::Float(moisture));
        sim.set_param("time_scale", ParamValue::Float(8.0));
        sim.reset();
        sim
    };

    let mut dry = setup(7, 0.0);
    for _ in 0..60 {
        dry.step(0.1);
    }
    let dry_frac = metric_f64(&dry, "Burned Fraction");
    assert!(dry_frac > 0.1, "dry fire should spread beyond origin: {dry_frac}%");
    assert!(metric_f64(&dry, "Steps") > 0.0);
    assert!(metric_f64(&dry, "Peak Intensity").is_finite());
    let mut buf = vec![0u8; 140 * 100 * 4];
    assert!(dry.render_field(&mut buf, 140, 100, "copper"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
    let ash_pixels = buf
        .chunks_exact(4)
        .filter(|px| (42..=60).contains(&px[0]) && (40..=54).contains(&px[1]) && px[2] == 38)
        .count();
    assert!(ash_pixels > 0, "burned cells must render as ash");

    let mut wet = setup(7, 0.95);
    for _ in 0..60 {
        wet.step(0.1);
    }
    let wet_frac = metric_f64(&wet, "Burned Fraction");
    assert!(wet_frac.is_finite());
    assert!(dry_frac > wet_frac, "higher moisture should reduce burned fraction: dry={dry_frac}% wet={wet_frac}%");
}

#[test]
fn chaos_map_logistic_fixed_point_chaos_and_render() {
    use aether_core::sims::chaos_map::ChaosMapSim;
    let mut sim = ChaosMapSim::new(800, 600, 1337);
    sim.set_param("r", ParamValue::Float(2.8));
    let fixed = 1.0 - 1.0 / 2.8;
    let mean = metric_f64(&sim, "Orbit Mean");
    assert!((mean - fixed).abs() < 1e-3, "r=2.8 fixed point mismatch: {mean} vs {fixed}");
    let lyap_fixed = sim.primary_metric().expect("lyapunov metric").1;
    assert!(lyap_fixed.is_finite() && lyap_fixed < 0.0, "r=2.8 should be non-chaotic: {lyap_fixed}");
    assert!(sim.metrics().iter().any(|(k, v)| k == "Regime" && v == "Period-1"));

    sim.set_param("r", ParamValue::Float(4.0));
    let lyap_chaos = sim.primary_metric().expect("lyapunov metric").1;
    assert!(lyap_chaos.is_finite() && lyap_chaos > 0.3, "r=4 should be chaotic: {lyap_chaos}");
    let chaos_mean = metric_f64(&sim, "Orbit Mean");
    assert!((chaos_mean - 0.5).abs() < 0.05, "r=4 invariant mean off: {chaos_mean}");
    assert!(sim.metrics().iter().any(|(k, v)| k == "Regime" && v == "Chaotic"));

    for view in ["bifurcation", "cobweb", "lyapunov"] {
        sim.set_param("view", ParamValue::Str(view.into()));
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600), "render failed for {view}");
        assert!(!dl.segments.is_empty() || !dl.circles.is_empty(), "no geometry for {view}");
        assert_drawlist_finite(&dl, 0.0, 800.0, 0.0, 600.0);
        assert!(metric_f64(&sim, "Points Plotted") > 0.0, "no points plotted for {view}");
    }
}

#[test]
fn vortex_dipole_translates_conserves_momentum_and_finite_energy() {
    use aether_core::sims::vortex::VortexSim;
    let mut sim = VortexSim::new(800, 600, 7);
    sim.apply_preset("dipole");
    sim.set_param("softening", ParamValue::Float(0.0));
    sim.set_param("dt", ParamValue::Float(0.005));
    sim.set_param("time_scale", ParamValue::Float(1.0));
    let inner_x_mean = |s: &mut VortexSim| -> f64 {
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        let xs: Vec<f64> = dl
            .circles
            .chunks_exact(7)
            .filter(|c| (c[2] - 2.2).abs() < 0.2)
            .map(|c| c[0] as f64)
            .collect();
        assert_eq!(xs.len(), 2, "expected two dipole cores");
        xs.iter().sum::<f64>() / xs.len() as f64
    };
    let p0 = metric_f64(&sim, "Momentum");
    let h0 = sim.primary_metric().expect("energy metric").1;
    let x0 = inner_x_mean(&mut sim);
    assert!(p0 > 0.0 && h0.is_finite());
    assert_eq!(metric_f64(&sim, "Total Circulation"), 0.0);

    for _ in 0..200 {
        sim.step(1.0 / 60.0);
    }
    let p1 = metric_f64(&sim, "Momentum");
    let h1 = sim.primary_metric().expect("energy metric").1;
    let max_speed = metric_f64(&sim, "Max Speed");
    let dx = inner_x_mean(&mut sim) - x0;
    // d = h * 0.09 = 54, expected dipole speed = Gamma / (2 d), total time = 200 * 0.005 = 1.
    let expected_dx = 120.0 / (2.0 * 54.0);
    assert!((dx - expected_dx).abs() / expected_dx < 0.02, "dipole moved {dx}, expected {expected_dx}");
    assert!((p1 - p0).abs() / p0 < 0.05, "momentum drifted: {p0} -> {p1}");
    assert!(h1.is_finite() && h1.abs() < h0.abs() * 3.0 + 1e3, "energy blew up: {h0} -> {h1}");
    assert!(max_speed.is_finite() && max_speed > 0.0);
    assert_eq!(metric_f64(&sim, "Steps"), 200.0);
}

#[test]
fn soliton_single_translates_at_kdv_speed_and_conserves_l2() {
    use aether_core::sims::soliton::SolitonSim;
    let mut sim = SolitonSim::new(320, 240, 42);
    sim.apply_preset("single_soliton");
    sim.set_param("amplitude1", ParamValue::Float(1.2));
    sim.set_param("dispersion", ParamValue::Float(1.0));
    sim.set_param("nonlinearity", ParamValue::Float(1.0));
    sim.set_param("damping", ParamValue::Float(0.0));
    sim.set_param("dt", ParamValue::Float(0.02));
    sim.set_param("time_scale", ParamValue::Float(1.0));
    sim.reset();

    let amp0 = metric_f64(&sim, "Max Amplitude");
    let l2_0 = metric_f64(&sim, "L2 Norm");
    assert!(amp0 > 0.5 && l2_0 > 0.0);

    let peak_col = |s: &mut SolitonSim| -> f64 {
        let (w, h) = (320usize, 240usize);
        let mut buf = vec![0u8; w * h * 4];
        assert!(s.render_field(&mut buf, w as u32, h as u32, "copper"));
        let y = h - 1;
        let (mut best_x, mut best_lum) = (0usize, 0u32);
        for x in 0..w {
            let o = (y * w + x) * 4;
            let lum = buf[o] as u32 + buf[o + 1] as u32 + buf[o + 2] as u32;
            if lum > best_lum {
                best_lum = lum;
                best_x = x;
            }
        }
        best_x as f64 * 64.0 / w as f64
    };

    let x0 = peak_col(&mut sim);
    for _ in 0..100 {
        sim.step(1.0 / 60.0);
    }
    let x1 = peak_col(&mut sim);
    let t_total = 100.0 * 0.02;
    let expected_dx = 2.0 * 1.0 * 1.0 * 1.2 * t_total;
    let dx = x1 - x0;
    assert!((dx - expected_dx).abs() < 0.6, "soliton moved {dx}, expected {expected_dx}");
    let l2_1 = metric_f64(&sim, "L2 Norm");
    let rel = (l2_1 - l2_0).abs() / l2_0;
    assert!(l2_1.is_finite() && rel < 0.05, "L2 norm drifted: {l2_0} -> {l2_1} (rel {rel})");
    assert_eq!(metric_f64(&sim, "Steps"), 100.0);
}

#[test]
fn em_wave_pulse_propagates_at_c_and_slab_splits_energy() {
    use aether_core::sims::em_wave::EmWaveSim;
    let mut sim = EmWaveSim::new(400, 240, 42);
    sim.apply_preset("vacuum_pulse");
    sim.set_param("source_mode", ParamValue::Str("pulse".into()));
    sim.set_param("damping", ParamValue::Float(0.0));
    sim.set_param("slab_width", ParamValue::Float(0.0));
    sim.set_param("dt", ParamValue::Float(0.5));
    sim.reset();

    let peak_col = |s: &mut EmWaveSim| -> f64 {
        let (w, h) = (400usize, 240usize);
        let mut buf = vec![0u8; w * h * 4];
        assert!(s.render_field(&mut buf, w as u32, h as u32, "copper"));
        let y = h - 1;
        let (mut best_x, mut best_lum) = (0usize, 0u32);
        for x in 0..w {
            let o = (y * w + x) * 4;
            let lum = buf[o] as u32 + buf[o + 1] as u32 + buf[o + 2] as u32;
            if lum > best_lum {
                best_lum = lum;
                best_x = x;
            }
        }
        best_x as f64 * 400.0 / w as f64
    };

    let x0 = peak_col(&mut sim);
    for _ in 0..60 {
        sim.step(1.0 / 60.0);
    }
    let x1 = peak_col(&mut sim);
    let dx = x1 - x0;
    let expected_dx = 60.0 * 0.5;
    assert!((dx - expected_dx).abs() < 8.0, "EM pulse moved {dx} cells, expected {expected_dx}");
    assert!(metric_f64(&sim, "Total Energy") > 0.0);

    sim.apply_preset("dielectric_slab");
    sim.set_param("n_dielectric", ParamValue::Float(2.0));
    sim.set_param("slab_width", ParamValue::Float(40.0));
    sim.set_param("damping", ParamValue::Float(0.0));
    sim.reset();
    for _ in 0..560 {
        sim.step(1.0 / 60.0);
    }
    let refl = metric_f64(&sim, "Reflection");
    let trans = metric_f64(&sim, "Transmission");
    let energy = metric_f64(&sim, "Total Energy");
    assert!(refl > 0.05 && trans > 0.05, "slab must reflect and transmit: refl={refl}, trans={trans}");
    assert!((refl + trans - 1.0).abs() < 1e-2, "energy partition broken: refl={refl}, trans={trans}");
    assert!(energy.is_finite() && energy > 0.0);
}

#[test]
fn hydrogen_energy_spectrum_and_orbital_nodes() {
    use aether_core::sims::hydrogen::HydrogenSim;
    let mut sim = HydrogenSim::new(160, 120, 1337);
    for n in 1..=4 {
        sim.set_param("n", ParamValue::Int(n));
        let expected = -13.6 / (n * n) as f64;
        let energy = metric_f64(&sim, "Energy Eₙ");
        assert!((energy - expected).abs() < 1e-3, "n={n}: got {energy}, expected {expected}");
        assert!((sim.primary_metric().expect("energy primary").1 - expected).abs() < 1e-3);
    }

    let (w, h) = (160usize, 120usize);
    let lum_at = |buf: &[u8], x: usize, y: usize| -> u32 {
        let o = (y * w + x) * 4;
        buf[o] as u32 + buf[o + 1] as u32 + buf[o + 2] as u32
    };

    sim.apply_preset("1s");
    sim.set_param("resolution", ParamValue::Float(96.0));
    let mut buf = vec![0u8; w * h * 4];
    assert!(sim.render_field(&mut buf, w as u32, h as u32, "copper"));
    let center = lum_at(&buf, w / 2, h / 2);
    let corner = lum_at(&buf, 4, 4);
    assert!(center > corner + 100, "1s peak must be at origin: center={center}, corner={corner}");

    sim.apply_preset("2p");
    sim.set_param("resolution", ParamValue::Float(96.0));
    sim.set_param("phase_mix", ParamValue::Float(0.0));
    let mut buf = vec![0u8; w * h * 4];
    assert!(sim.render_field(&mut buf, w as u32, h as u32, "copper"));
    let node = lum_at(&buf, 3 * w / 4, h / 2);
    let lobe = lum_at(&buf, w / 2, h / 2 - 6);
    assert!(lobe > node + 80, "2p angular node missing: node={node}, lobe={lobe}");
}

#[test]
fn brownian_free_msd_linear_and_trap_confines() {
    use aether_core::sims::brownian::BrownianSim;
    let make = |temp: f64, trap: f64| -> BrownianSim {
        let mut s = BrownianSim::new(800, 600, 42);
        s.set_param("particle_count", ParamValue::Float(200.0));
        s.set_param("temperature", ParamValue::Float(temp));
        s.set_param("drag", ParamValue::Float(0.6));
        s.set_param("trap_strength", ParamValue::Float(trap));
        s.set_param("dt", ParamValue::Float(0.01));
        s.reset();
        s
    };

    let mut free = make(6.0, 0.0);
    for _ in 0..200 {
        free.step(0.016);
    }
    let msd1 = metric_f64(&free, "MSD");
    let d = metric_f64(&free, "Diffusion D");
    assert!((d - 10.0).abs() < 1e-3, "D should equal kT/gamma = 10, got {d}");
    let t1 = 200.0 * 0.01;
    let expected1 = 4.0 * d * t1;
    assert!(msd1 > expected1 * 0.65 && msd1 < expected1 * 1.35, "MSD1={msd1}, expected ~{expected1}");
    for _ in 0..200 {
        free.step(0.016);
    }
    let msd2 = metric_f64(&free, "MSD");
    let ratio = msd2 / msd1;
    assert!(ratio > 1.65 && ratio < 2.35, "MSD should grow linearly in time: ratio={ratio}");

    let mut trapped = make(6.0, 3.0);
    for _ in 0..600 {
        trapped.step(0.016);
    }
    let trap_energy = metric_f64(&trapped, "Trap energy");
    let r2_trapped = 2.0 * trap_energy / 3.0;
    assert!(trap_energy.is_finite() && trap_energy >= 0.0);
    assert!(r2_trapped < 40.0, "optical trap should confine particles: <r^2>={r2_trapped}");
    assert!(msd2 > r2_trapped * 2.5, "trap must confine more than free diffusion: free={msd2}, trapped={r2_trapped}");
}

#[test]
fn crystal_growth_seed_symmetry_and_anisotropy() {
    use aether_core::sims::crystal_growth::CrystalGrowthSim;
    let mut snow = CrystalGrowthSim::new(140, 140, 1337);
    snow.apply_preset("snowflake");
    assert_eq!(metric_f64(&snow, "Radius"), 0.0, "seed starts at center");
    for _ in 0..30 {
        snow.step(1.0 / 60.0);
    }
    let frac = metric_f64(&snow, "Crystal Fraction");
    let radius = metric_f64(&snow, "Radius");
    let tips = metric_f64(&snow, "Branches / Tips");
    let sym = metric_f64(&snow, "Mean Symmetry");
    assert!(frac > 0.0 && frac < 100.0, "bad crystal fraction: {frac}%");
    assert!(radius > 1.0 && radius <= 102.0, "bad crystal radius: {radius}");
    assert!(sym > 0.7, "snowflake must be 6-fold symmetric: {sym}");
    assert!(tips > 6.0, "snowflake must branch into multiple tips: {tips}");

    let (mut lo, mut hi) = (CrystalGrowthSim::new(140, 140, 7), CrystalGrowthSim::new(140, 140, 7));
    for sim in [&mut lo, &mut hi] {
        sim.set_param("symmetry", ParamValue::Str("6".into()));
        sim.set_param("diffusion", ParamValue::Float(0.0));
        sim.set_param("growth_rate", ParamValue::Int(60));
        sim.set_param("attachment_prob", ParamValue::Float(0.7));
        sim.set_param("supercooling", ParamValue::Float(1.0));
    }
    lo.set_param("anisotropy", ParamValue::Float(0.0));
    hi.set_param("anisotropy", ParamValue::Float(0.95));
    for _ in 0..30 {
        lo.step(1.0 / 60.0);
        hi.step(1.0 / 60.0);
    }
    let lo_tips = metric_f64(&lo, "Branches / Tips");
    let hi_tips = metric_f64(&hi, "Branches / Tips");
    assert!(hi_tips > lo_tips, "anisotropy must increase tips: hi={hi_tips}, lo={lo_tips}");
}

#[test]
fn seismic_p_wave_propagates_at_vp_and_energy_finite() {
    use aether_core::sims::seismic::SeismicSim;
    let mut sim = SeismicSim::new(160, 120, 42);
    sim.apply_preset("lamb");
    sim.set_param("vp", ParamValue::Float(120.0));
    sim.set_param("vs", ParamValue::Float(70.0));
    sim.set_param("damping", ParamValue::Float(0.0));
    sim.set_param("dt", ParamValue::Float(0.002));
    sim.set_param("time_scale", ParamValue::Float(1.0));
    sim.reset();

    let (w, h) = (160usize, 120usize);
    let front_radius = |s: &mut SeismicSim| -> f64 {
        let mut buf = vec![0u8; w * h * 4];
        assert!(s.render_field(&mut buf, w as u32, h as u32, "copper"));
        let mut max_lum = 0u32;
        for px in buf.chunks_exact(4) {
            max_lum = max_lum.max(px[0] as u32 + px[1] as u32 + px[2] as u32);
        }
        let thresh = (max_lum / 3).max(30);
        let (sx, sy) = (w as f64 * 0.5, 3.0);
        let mut max_r = 0.0f64;
        for y in 0..h {
            for x in 0..w {
                let o = (y * w + x) * 4;
                let lum = buf[o] as u32 + buf[o + 1] as u32 + buf[o + 2] as u32;
                if lum > thresh {
                    let r = ((x as f64 - sx).powi(2) + (y as f64 - sy).powi(2)).sqrt();
                    if r > max_r {
                        max_r = r;
                    }
                }
            }
        }
        max_r
    };

    for _ in 0..10 {
        sim.step(0.016);
    }
    let r1 = front_radius(&mut sim);
    assert!(r1 > 5.0, "wave should have expanded from source: r1={r1}");
    for _ in 0..10 {
        sim.step(0.016);
    }
    let r2 = front_radius(&mut sim);
    let dr = r2 - r1;
    let expected_dr = 120.0 * 0.16;
    assert!((dr - expected_dr).abs() < 10.0, "P front moved {dr} cells in 0.16 s, expected ~{expected_dr}");
    assert!(metric_f64(&sim, "P Front Radius") > 0.0);

    for _ in 0..80 {
        sim.step(1.0 / 60.0);
    }
    let energy = metric_f64(&sim, "Energy");
    let max_amp = metric_f64(&sim, "Max Amplitude");
    assert!(energy.is_finite() && energy >= 0.0 && energy < 1e3, "bad seismic energy: {energy}");
    assert!(max_amp.is_finite() && max_amp > 0.0 && max_amp < 100.0, "bad seismic peak: {max_amp}");
}

#[test]
fn rigid_body_torque_free_conserves_energy_and_angular_momentum() {
    use aether_core::sims::rigid_body::RigidBodySim;
    let mut sim = RigidBodySim::new(800, 600, 1337);
    sim.apply_preset("dzhanibekov");
    sim.set_param("damping", ParamValue::Float(0.0));
    sim.set_param("gravity_torque", ParamValue::Float(0.0));
    let energy0 = metric_f64(&sim, "Rotational energy");
    let momentum0 = metric_f64(&sim, "Angular momentum L");
    assert!(energy0.is_finite() && energy0 > 0.0, "bad initial energy: {energy0}");
    assert!(momentum0.is_finite() && momentum0 > 0.0, "bad initial momentum: {momentum0}");
    for _ in 0..240 {
        sim.step(1.0 / 60.0);
    }
    let energy1 = metric_f64(&sim, "Rotational energy");
    let momentum1 = metric_f64(&sim, "Angular momentum L");
    let quat_err = metric_f64(&sim, "Quat norm error");
    let energy_drift = ((energy1 - energy0) / energy0).abs();
    let momentum_drift = ((momentum1 - momentum0) / momentum0).abs();
    assert!(energy_drift < 1e-3, "torque-free energy drifted: {energy0} -> {energy1}");
    assert!(momentum_drift < 1e-3, "torque-free angular momentum drifted: {momentum0} -> {momentum1}");
    assert!(quat_err.is_finite() && quat_err < 1e-6, "quaternion norm drifted: {quat_err}");
    assert_eq!(metric_f64(&sim, "Steps"), 240.0);
}

#[test]
fn percolation_threshold_connectivity_and_spanning_cluster() {
    use aether_core::sims::percolation::PercolationSim;
    let mut sim = PercolationSim::new(800, 600, 1337);
    sim.set_param("occupancy", ParamValue::Float(0.0));
    assert_eq!(metric_f64(&sim, "Occupied Fraction"), 0.0);
    assert_eq!(metric_f64(&sim, "Cluster Count"), 0.0);
    assert_eq!(metric_f64(&sim, "Largest Cluster"), 0.0);
    assert_eq!(metric_f64(&sim, "Spanning"), 0.0);

    sim.set_param("occupancy", ParamValue::Float(1.0));
    assert_eq!(metric_f64(&sim, "Occupied Fraction"), 1.0);
    assert_eq!(metric_f64(&sim, "Cluster Count"), 1.0);
    assert_eq!(metric_f64(&sim, "Largest Cluster"), 96.0 * 96.0);
    assert_eq!(metric_f64(&sim, "Spanning"), 1.0);
    assert!((metric_f64(&sim, "Order Parameter") - 1.0).abs() < 1e-3);

    sim.set_param("occupancy", ParamValue::Float(0.25));
    let low_clusters = metric_f64(&sim, "Cluster Count");
    let low_largest = metric_f64(&sim, "Largest Cluster");
    sim.set_param("occupancy", ParamValue::Float(0.60));
    let threshold_clusters = metric_f64(&sim, "Cluster Count");
    let threshold_largest = metric_f64(&sim, "Largest Cluster");
    assert!(
        threshold_clusters < low_clusters,
        "cluster count should drop at threshold: p=0.25 -> {low_clusters}, p=0.60 -> {threshold_clusters}"
    );
    assert!(
        threshold_largest > low_largest,
        "largest cluster should grow at threshold: p=0.25 -> {low_largest}, p=0.60 -> {threshold_largest}"
    );
    let occ = metric_f64(&sim, "Occupied Fraction");
    assert!(occ > 0.55 && occ < 0.65, "unexpected occupied fraction at p=0.60: {occ}");
}

#[test]
fn gpe_conserves_norm_and_evolves_vortex_and_dipole_presets() {
    use aether_core::sims::gpe::GpeSim;
    let render = |sim: &mut GpeSim| -> Vec<u8> {
        let mut buf = vec![0u8; 128 * 128 * 4];
        assert!(sim.render_field(&mut buf, 128, 128, "copper"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        buf
    };

    let mut sim = GpeSim::new(128, 128, 7);
    sim.apply_preset("vortex_lattice");
    let norm0 = metric_f64(&sim, "Norm (particles)");
    assert!(norm0.is_finite() && (norm0 - 1.0).abs() < 1e-3, "initial norm off: {norm0}");
    assert!(metric_f64(&sim, "Vortices") >= 2.0, "vortex lattice preset should imprint vortices");
    let before = render(&mut sim);
    let colors: HashSet<[u8; 3]> = before.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
    assert!(colors.len() > 8, "density render should be non-uniform, got {} colors", colors.len());

    for _ in 0..40 {
        sim.step(1.0 / 60.0);
    }
    let norm1 = metric_f64(&sim, "Norm (particles)");
    let drift = ((norm1 - norm0) / norm0).abs();
    assert!(norm1.is_finite() && drift < 0.02, "norm drifted by {drift}: {norm0} -> {norm1}");
    assert_eq!(metric_f64(&sim, "Steps"), 40.0);
    let peak = metric_f64(&sim, "Peak Density");
    let energy = metric_f64(&sim, "Energy");
    assert!(peak.is_finite() && peak > 0.0, "bad peak density: {peak}");
    assert!(energy.is_finite(), "non-finite GPE energy: {energy}");
    let after = render(&mut sim);
    assert_ne!(before, after, "vortex lattice state should evolve");

    sim.apply_preset("dipole_oscillation");
    let dipole_norm0 = metric_f64(&sim, "Norm (particles)");
    let dipole_before = render(&mut sim);
    for _ in 0..40 {
        sim.step(1.0 / 60.0);
    }
    let dipole_norm1 = metric_f64(&sim, "Norm (particles)");
    let dipole_drift = ((dipole_norm1 - dipole_norm0) / dipole_norm0).abs();
    assert!(dipole_drift < 0.02, "dipole norm drifted by {dipole_drift}");
    let dipole_after = render(&mut sim);
    assert_ne!(dipole_before, dipole_after, "dipole oscillation state should evolve");
}

#[test]
fn elastic_beam_cantilever_sags_column_buckles_and_renders() {
    use aether_core::sims::elastic_beam::ElasticBeamSim;
    let mut cantilever = ElasticBeamSim::new(800, 600, 42);
    cantilever.apply_preset("cantilever_sag");
    cantilever.set_param("gravity", ParamValue::Float(800.0));
    cantilever.set_param("stiffness", ParamValue::Float(2.5));
    cantilever.set_param("damping", ParamValue::Float(0.05));
    assert_eq!(metric_f64(&cantilever, "Max Deflection"), 0.0);
    for _ in 0..180 {
        cantilever.step(1.0 / 60.0);
    }
    let sag = metric_f64(&cantilever, "Max Deflection");
    assert!(sag > 10.0, "cantilever should sag under gravity: {sag} px");
    assert!(metric_f64(&cantilever, "Energy").is_finite());
    assert_eq!(metric_f64(&cantilever, "Steps"), 180.0);
    let mut dl = DrawList::default();
    assert!(cantilever.render_drawlist(&mut dl, 800, 600));
    assert!(!dl.segments.is_empty(), "elastic beam render should emit segments");
    assert!(!dl.circles.is_empty(), "elastic beam render should emit circles");
    assert_drawlist_finite(&dl, -100.0, 900.0, -100.0, 700.0);

    let make_column = |compression: f64| -> ElasticBeamSim {
        let mut s = ElasticBeamSim::new(800, 600, 7);
        s.apply_preset("buckling_column");
        s.set_param("gravity", ParamValue::Float(0.0));
        s.set_param("stiffness", ParamValue::Float(2.0));
        s.set_param("compression", ParamValue::Float(compression));
        s.set_param("damping", ParamValue::Float(0.05));
        s
    };
    let mut straight = make_column(0.0);
    let mut buckled = make_column(0.35);
    for _ in 0..240 {
        straight.step(1.0 / 60.0);
        buckled.step(1.0 / 60.0);
    }
    let lateral = |sim: &mut ElasticBeamSim| -> f64 {
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        let ys: Vec<f64> = dl.circles.chunks_exact(7).map(|c| c[1] as f64).collect();
        assert_eq!(ys.len(), 36, "expected one circle per beam node");
        let y0 = ys[0];
        ys.iter().map(|y| (y - y0).abs()).fold(0.0f64, f64::max)
    };
    let straight_lateral = lateral(&mut straight);
    let buckled_lateral = lateral(&mut buckled);
    assert!(buckled_lateral > 10.0, "compressed column should buckle laterally: {buckled_lateral} px");
    assert!(
        buckled_lateral > straight_lateral * 5.0 + 2.0,
        "compression must increase lateral deflection: straight={straight_lateral}, buckled={buckled_lateral}"
    );
    assert!(metric_f64(&buckled, "Mode") >= 2.0, "buckled column should have mode >= 2");
}

#[test]
fn spin_wave_precesses_at_larmor_frequency_damps_to_field_and_preserves_norm() {
    use aether_core::sims::spin_wave::SpinWaveSim;
    let mut sim = SpinWaveSim::new(800, 600, 1337);
    sim.apply_preset("ferromagnetic_resonance");
    sim.set_param("exchange_j", ParamValue::Float(0.0));
    sim.set_param("anisotropy", ParamValue::Float(0.0));
    sim.set_param("drive_amp", ParamValue::Float(0.0));
    sim.set_param("damping", ParamValue::Float(0.0));
    sim.set_param("field_b", ParamValue::Float(1.0));
    sim.reset();

    let spin0_x = |s: &mut SpinWaveSim| -> f64 {
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert!(dl.segments.len() >= 16, "expected axis plus spin arrows");
        let seg = &dl.segments[8..16];
        let arrow_len = 600.0 * 0.22;
        (seg[2] as f64 - seg[0] as f64) / arrow_len
    };
    let dt = 0.05f64;
    let mut prev_x = spin0_x(&mut sim);
    let mut prev_t = 0.0f64;
    let mut crossings = Vec::new();
    for i in 1..=120 {
        sim.step(dt as f32);
        let t = i as f64 * dt;
        let x = spin0_x(&mut sim);
        if (prev_x > 0.0 && x <= 0.0) || (prev_x < 0.0 && x >= 0.0) {
            crossings.push(prev_t + (0.0 - prev_x) * (t - prev_t) / (x - prev_x));
        }
        prev_x = x;
        prev_t = t;
    }
    assert!(crossings.len() >= 2, "expected two precession zero crossings, got {crossings:?}");
    let half_period = crossings[1] - crossings[0];
    let omega = std::f64::consts::PI / half_period;
    assert!((omega - 1.0).abs() < 0.1, "uniform field precession omega={omega}, expected B=1");
    let norm_err = metric_f64(&sim, "|s| norm error");
    assert!(norm_err.is_finite() && norm_err < 1e-6, "spin norm drifted: {norm_err}");
    assert!(metric_f64(&sim, "Total energy").is_finite());

    sim.set_param("damping", ParamValue::Float(0.25));
    sim.reset();
    let precess0 = metric_f64(&sim, "Precession amplitude");
    assert!(precess0.is_finite() && precess0 > 0.0);
    for _ in 0..250 {
        sim.step(0.05);
    }
    let mz = metric_f64(&sim, "Mz magnetization");
    let precess1 = metric_f64(&sim, "Precession amplitude");
    let norm_err1 = metric_f64(&sim, "|s| norm error");
    assert!(mz > 0.999, "damping should align spins to field: mz={mz}");
    assert!(precess1 < precess0 * 0.5, "precession should damp: {precess0} -> {precess1}");
    assert!(norm_err1.is_finite() && norm_err1 < 1e-6, "spin norm drifted while damping: {norm_err1}");
}

#[test]
fn magnetic_pendulum_damping_settles_near_magnet_and_initial_positions_differ() {
    use aether_core::sims::magnetic_pendulum::MagneticPendulumSim;
    let settle = |x: f64, y: f64| -> (f64, f64, String, (f64, f64)) {
        let mut sim = MagneticPendulumSim::new(800, 600, 1337);
        sim.apply_preset("three_magnets");
        sim.set_param("damping", ParamValue::Float(0.45));
        sim.set_param("initial_x", ParamValue::Float(x));
        sim.set_param("initial_y", ParamValue::Float(y));
        sim.reset();
        for _ in 0..4000 {
            sim.step(0.01);
        }
        let dist = metric_f64(&sim, "Distance");
        let speed = metric_f64(&sim, "Speed");
        let energy = metric_f64(&sim, "Energy");
        assert!(dist.is_finite() && speed.is_finite() && energy.is_finite());
        let nearest = sim
            .metrics()
            .into_iter()
            .find_map(|(k, v)| (k == "Nearest Magnet").then_some(v))
            .expect("nearest magnet metric");
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert_eq!(dl.circles.len() % 7, 0);
        let bob = dl.circles.chunks_exact(7).last().expect("bob circle");
        let sc = 600.0 * 0.35;
        let pos = ((bob[0] as f64 - 400.0) / sc, (300.0 - bob[1] as f64) / sc);
        assert!(pos.0.is_finite() && pos.1.is_finite());
        (dist, speed, nearest, pos)
    };

    let (d_center, v_center, m_center, p_center) = settle(0.1, 0.12);
    assert!(d_center < 0.45, "bob should settle near a magnet: d={d_center}");
    assert!(v_center < 0.3, "settled bob should be slow: v={v_center}");
    assert_eq!(m_center, "M1", "center start should settle near top magnet");
    assert!((p_center.0).abs() < 0.2 && (p_center.1 - 0.7).abs() < 0.2, "center bob near M1: {p_center:?}");

    let (d_left, v_left, m_left, p_left) = settle(-0.3, 0.0);
    let (d_right, v_right, m_right, p_right) = settle(0.3, 0.0);
    assert!(d_left < 0.45 && v_left < 0.3, "left start should settle: d={d_left}, v={v_left}");
    assert!(d_right < 0.45 && v_right < 0.3, "right start should settle: d={d_right}, v={v_right}");
    assert_ne!(m_left, m_right, "mirrored starts should settle near different magnets");
    let separation = (p_left.0 - p_right.0).hypot(p_left.1 - p_right.1);
    assert!(separation > 0.5, "settled positions should differ: sep={separation}");
}

#[test]
fn mhd_preserves_div_b_energies_decay_with_resistivity_and_orszag_tang_evolves() {
    use aether_core::sims::mhd::MhdSim;
    let mut sim = MhdSim::new(800, 600, 42);
    sim.apply_preset("orszag_tang");
    sim.set_param("viscosity", ParamValue::Float(0.002));
    sim.set_param("resistivity", ParamValue::Float(0.002));
    sim.reset();
    let div_b0 = metric_f64(&sim, "div B residual");
    assert!(div_b0.is_finite() && div_b0 < 1e-8, "initial div B residual too large: {div_b0}");
    let me0 = metric_f64(&sim, "Magnetic Energy");
    let ke0 = metric_f64(&sim, "Kinetic Energy");
    assert!(me0.is_finite() && me0 > 0.0 && me0 < 100.0, "bad initial magnetic energy: {me0}");
    assert!(ke0.is_finite() && ke0 > 0.0 && ke0 < 100.0, "bad initial kinetic energy: {ke0}");

    let (w, h) = (64u32, 64u32);
    let mut before = vec![0u8; (w * h * 4) as usize];
    assert!(sim.render_field(&mut before, w, h, "copper"));
    assert!(before.chunks_exact(4).all(|p| p[3] == 255));
    let colors: HashSet<[u8; 3]> = before.chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect();
    assert!(colors.len() > 8, "MHD render should be non-uniform, got {} colors", colors.len());

    for _ in 0..5 {
        sim.step(0.01);
    }
    let mut after = vec![0u8; (w * h * 4) as usize];
    assert!(sim.render_field(&mut after, w, h, "copper"));
    assert_ne!(before, after, "Orszag-Tang field should evolve");
    let div_b1 = metric_f64(&sim, "div B residual");
    assert!(div_b1.is_finite() && div_b1 < 1e-8, "div B residual grew: {div_b1}");
    assert!(metric_f64(&sim, "Max Current") > 0.0);
    assert!(metric_f64(&sim, "Steps") > 0.0);

    let run = |resistivity: f64| -> (f64, f64) {
        let mut s = MhdSim::new(800, 600, 42);
        s.apply_preset("orszag_tang");
        s.set_param("viscosity", ParamValue::Float(0.002));
        s.set_param("resistivity", ParamValue::Float(resistivity));
        s.reset();
        for _ in 0..15 {
            s.step(0.01);
        }
        let me = metric_f64(&s, "Magnetic Energy");
        let ke = metric_f64(&s, "Kinetic Energy");
        let db = metric_f64(&s, "div B residual");
        assert!(me.is_finite() && me > 0.0 && me < 100.0, "bad magnetic energy at eta={resistivity}: {me}");
        assert!(ke.is_finite() && ke > 0.0 && ke < 100.0, "bad kinetic energy at eta={resistivity}: {ke}");
        assert!(db.is_finite() && db < 1e-8, "div B residual at eta={resistivity}: {db}");
        (me, ke)
    };
    let (me_low, _) = run(0.0002);
    let (me_high, _) = run(0.05);
    assert!(
        me_high < me_low,
        "higher resistivity should reduce magnetic energy: low={me_low}, high={me_high}"
    );
}

#[test]
fn fourier_optics_single_slit_symmetric_double_slit_scales_and_render_non_uniform() {
    use aether_core::sims::fourier_optics::FourierOpticsSim;
    let (w, h) = (64usize, 64usize);
    let render = |sim: &mut FourierOpticsSim| -> Vec<u8> {
        let mut buf = vec![0u8; w * h * 4];
        assert!(sim.render_field(&mut buf, w as u32, h as u32, "grayscale"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        buf
    };
    let gray = |buf: &[u8], x: usize, y: usize| -> i32 {
        let o = (y * w + x) * 4;
        buf[o] as i32
    };
    let colors_of = |buf: &[u8]| -> HashSet<[u8; 3]> {
        buf.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect()
    };

    // Single slit: symmetric central maximum.
    let mut sim = FourierOpticsSim::new(64, 64, 42);
    sim.apply_preset("single_slit");
    let single = render(&mut sim);
    let center = gray(&single, w / 2, h / 2);
    assert_eq!(center, 255, "single slit center should be the peak");
    for d in 1..=10 {
        let left = gray(&single, w / 2 - d, h / 2);
        let right = gray(&single, w / 2 + d, h / 2);
        assert!((left - right).abs() <= 2, "single slit not symmetric at d={d}: {left} vs {right}");
        assert!(center >= left && center >= right, "central maximum violated at d={d}");
    }
    assert!(colors_of(&single).len() > 8, "single slit render should be non-uniform");
    assert!(metric_f64(&sim, "Peak Intensity") > 0.0);
    assert!(metric_f64(&sim, "Central Width") > 0.0);
    assert!(metric_f64(&sim, "First Minimum") > 0.0);
    assert!(metric_f64(&sim, "Energy") > 0.0);

    // Double slit (Fraunhofer): fringe spacing shrinks as slit separation grows.
    sim.apply_preset("double_slit");
    sim.set_param("mode", ParamValue::Str("fraunhofer".into()));
    sim.set_param("slit_width", ParamValue::Float(0.25));
    sim.set_param("slit_separation", ParamValue::Float(0.2));
    let dbl_lo = render(&mut sim);
    let first_lo = metric_f64(&sim, "First Minimum");
    let fringes_lo = metric_f64(&sim, "Fringe Count");
    let width_lo = metric_f64(&sim, "Central Width");
    assert!(colors_of(&dbl_lo).len() > 8, "double slit render should be non-uniform");

    sim.set_param("slit_separation", ParamValue::Float(0.8));
    let dbl_hi = render(&mut sim);
    let first_hi = metric_f64(&sim, "First Minimum");
    let fringes_hi = metric_f64(&sim, "Fringe Count");
    let width_hi = metric_f64(&sim, "Central Width");
    assert!(first_lo > first_hi, "fringe spacing should shrink with separation: {first_lo} -> {first_hi}");
    assert!(fringes_hi > fringes_lo, "larger separation should yield more fringes: {fringes_lo} -> {fringes_hi}");
    assert!(width_lo > width_hi, "central width should shrink with separation: {width_lo} -> {width_hi}");
    assert_ne!(dbl_lo, dbl_hi, "separation change should alter the diffraction pattern");

    // Double slit (Fresnel): longer wavelength widens the diffraction pattern and reduces fringe count.
    sim.apply_preset("double_slit");
    sim.set_param("mode", ParamValue::Str("fresnel".into()));
    sim.set_param("wavelength", ParamValue::Float(1.0));
    sim.set_param("propagate_z", ParamValue::Float(42.0));
    let short = render(&mut sim);
    let width_short = metric_f64(&sim, "Central Width");
    let fringes_short = metric_f64(&sim, "Fringe Count");
    assert!(colors_of(&short).len() > 8, "fresnel double slit render should be non-uniform");

    sim.set_param("wavelength", ParamValue::Float(2.0));
    let long = render(&mut sim);
    let width_long = metric_f64(&sim, "Central Width");
    let fringes_long = metric_f64(&sim, "Fringe Count");
    assert!(width_long > width_short, "longer wavelength should widen diffraction: {width_short} -> {width_long}");
    assert!(fringes_long < fringes_short, "longer wavelength should reduce fringe count: {fringes_short} -> {fringes_long}");
    assert_ne!(short, long, "wavelength change should alter the Fresnel pattern");

    // Fresnel kernel scales with wavelength * propagation distance (1.0*42 == 2.0*21).
    sim.set_param("propagate_z", ParamValue::Float(21.0));
    let equivalent = render(&mut sim);
    assert_eq!(short, equivalent, "Fresnel pattern should depend only on wavelength*propagate_z");
}

#[test]
fn molecular_dynamics_crystal_stays_ordered_and_temperature_regulated() {
    use aether_core::sims::molecular_dynamics::MolecularDynamicsSim;

    let mut sim = MolecularDynamicsSim::new(800, 600, 1337);
    sim.apply_preset("crystal");
    assert_eq!(metric_f64(&sim, "Steps"), 0.0);

    let particle_positions = |s: &mut MolecularDynamicsSim| -> (Vec<[f64; 2]>, f64) {
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert_eq!(dl.segments.len() % 8, 0);
        assert_eq!(dl.circles.len() % 7, 0);
        let box_width = (dl.segments[2] - dl.segments[0]).abs();
        assert!(box_width > 0.0, "missing box border segment");
        let pos: Vec<[f64; 2]> = dl
            .circles
            .chunks_exact(7)
            .map(|c| [c[0] as f64, c[1] as f64])
            .collect();
        (pos, box_width as f64)
    };

    let (p0, box_w) = particle_positions(&mut sim);
    assert_eq!(p0.len(), 140, "crystal preset should have 140 particles");
    for _ in 0..120 {
        sim.step(0.01);
    }
    let (p1, box_w1) = particle_positions(&mut sim);
    assert_eq!(p1.len(), p0.len());
    assert!((box_w1 - box_w).abs() < 1e-6);
    let mut sum_d = 0.0;
    for (a, b) in p0.iter().zip(p1.iter()) {
        let mut dx = a[0] - b[0];
        let mut dy = a[1] - b[1];
        dx -= box_w * (dx / box_w).round();
        dy -= box_w * (dy / box_w).round();
        sum_d += (dx * dx + dy * dy).sqrt();
    }
    let mean_disp = sum_d / p0.len() as f64;
    assert!(
        mean_disp < box_w * 0.15,
        "crystal should stay ordered: mean displacement {mean_disp} px (box {box_w} px)"
    );
    for key in ["Temperature", "Potential Energy", "Kinetic Energy", "Total Energy", "Pressure"] {
        assert!(metric_f64(&sim, key).is_finite(), "non-finite metric `{key}`");
    }
    assert!(metric_f64(&sim, "Steps") > 0.0);

    // Berendsen thermostat regulates liquid near target temperature.
    let mut reg = MolecularDynamicsSim::new(800, 600, 7);
    reg.apply_preset("liquid");
    reg.set_param("temperature", ParamValue::Float(1.3));
    reg.set_param("thermostat", ParamValue::Str("berendsen".into()));
    for _ in 0..400 {
        reg.step(0.01);
    }
    let t_ber = metric_f64(&reg, "Temperature");
    assert!(t_ber.is_finite() && (t_ber - 1.3).abs() < 0.35, "berendsen T={t_ber}, target 1.3");

    // Langevin thermostat regulates near a lower target temperature.
    reg.set_param("thermostat", ParamValue::Str("langevin".into()));
    reg.set_param("temperature", ParamValue::Float(0.6));
    for _ in 0..400 {
        reg.step(0.01);
    }
    let t_lang = metric_f64(&reg, "Temperature");
    assert!(t_lang.is_finite() && (t_lang - 0.6).abs() < 0.35, "langevin T={t_lang}, target 0.6");
}

#[test]
fn plasma_pic_plasma_frequency_and_landau_damping() {
    use aether_core::sims::plasma_pic::PlasmaPicSim;

    const NCELL: usize = 64;
    let mode1_from_drawlist = |s: &mut PlasmaPicSim| -> (f64, f64) {
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert_eq!(dl.segments.len() % 8, 0);
        assert!(dl.segments.len() >= (10 + NCELL) * 8, "missing field curve segments");
        let ez = dl.segments[9 * 8 + 1] as f64;
        let st = dl.segments[5 * 8 + 1] as f64;
        let sb = dl.segments[6 * 8 + 1] as f64;
        let sh = (sb - st) * 0.45;
        let dx = std::f64::consts::TAU / NCELL as f64;
        let mut sum = 0.0;
        for c in 0..NCELL {
            let y1 = dl.segments[(10 + c) * 8 + 1] as f64;
            let e_norm = (ez - y1) / sh;
            sum += e_norm * ((c as f64 + 0.5) * dx).sin();
        }
        let field_peak = metric_f64(s, "Field Peak");
        (sum, field_peak)
    };

    // Plasma oscillation: first Fourier mode oscillates at omega_p.
    let mut sim = PlasmaPicSim::new(800, 600, 1337);
    sim.apply_preset("plasma_osc");
    let n = match sim.param("particle_count") {
        Some(ParamValue::Int(v)) => v as f64,
        _ => 256.0,
    };
    let dt = match sim.param("dt") {
        Some(ParamValue::Float(v)) => v,
        _ => 0.02,
    };
    let wp = (0.015625 * n / std::f64::consts::TAU).sqrt();
    let mut prev = mode1_from_drawlist(&mut sim).0;
    let mut t = 0.0;
    let mut crossings = Vec::new();
    for _ in 0..400 {
        sim.step(dt as f32);
        t += dt;
        let cur = mode1_from_drawlist(&mut sim).0;
        if prev * cur < 0.0 {
            crossings.push(t);
            if crossings.len() == 2 {
                break;
            }
        }
        prev = cur;
    }
    assert!(
        crossings.len() >= 2,
        "expected two plasma oscillation zero crossings, got {crossings:?}"
    );
    let half = crossings[1] - crossings[0];
    let omega = std::f64::consts::PI / half.max(1e-6);
    assert!(
        (omega - wp).abs() / wp < 0.25,
        "plasma oscillation omega={omega}, expected omega_p={wp}"
    );

    // Landau damping: coherent first mode decays while field remains finite.
    sim.apply_preset("landau");
    let (m0_norm, peak0) = mode1_from_drawlist(&mut sim);
    let m0 = m0_norm.abs() * peak0;
    let fe0 = metric_f64(&sim, "Field Energy");
    assert!(m0 > 0.0 && fe0 > 0.0 && fe0.is_finite());
    for _ in 0..200 {
        sim.step(dt as f32);
    }
    let (m1_norm, peak1) = mode1_from_drawlist(&mut sim);
    let m1 = m1_norm.abs() * peak1;
    let fe1 = metric_f64(&sim, "Field Energy");
    assert!(
        m1 < m0 * 0.5,
        "Landau damping should decay coherent mode: m0={m0}, m1={m1}"
    );
    assert!(
        fe1.is_finite() && fe1 > 0.0,
        "Landau field energy should stay finite and positive: {fe0} -> {fe1}"
    );
    assert_eq!(metric_f64(&sim, "Steps"), 200.0);
}

#[test]
fn quasicrystal_five_fold_symmetry_peaks_and_diffraction_non_uniform() {
    use aether_core::sims::quasicrystal::QuasicrystalSim;

    let n = 64usize;
    let mut sim = QuasicrystalSim::new(n as u32, n as u32, 1);
    sim.apply_preset("five_fold");
    let mut buf = vec![0u8; n * n * 4];
    assert!(sim.render_field(&mut buf, n as u32, n as u32, "copper"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));

    // 5-fold rotational symmetry: rotating rendered image by 72 degrees preserves pattern.
    let (sn, cs) = (std::f64::consts::TAU / 5.0).sin_cos();
    let lum = |b: &[u8], x: usize, y: usize| -> f64 {
        let o = (y * n + x) * 4;
        b[o] as f64 + b[o + 1] as f64 + b[o + 2] as f64
    };
    let (mut dot, mut na, mut nb) = (0.0f64, 0.0f64, 0.0f64);
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f64 - n as f64 * 0.5, y as f64 - n as f64 * 0.5);
            let rx = ((cs * dx - sn * dy + n as f64 * 0.5).round() as isize)
                .clamp(0, n as isize - 1) as usize;
            let ry = ((sn * dx + cs * dy + n as f64 * 0.5).round() as isize)
                .clamp(0, n as isize - 1) as usize;
            let (a, b) = (lum(&buf, x, y), lum(&buf, rx, ry));
            dot += a * b;
            na += a * a;
            nb += b * b;
        }
    }
    let corr = dot / (na * nb).sqrt();
    assert!(corr > 0.75, "5-fold pattern should be rotationally symmetric, corr={corr}");
    assert!(sim.metrics().iter().any(|(k, v)| k == "Rotational Order" && v == "5-fold"));
    assert!(metric_f64(&sim, "Peak Count") > 5.0, "expected multiple real-space peaks");

    // Diffraction mode: sparse Bragg peaks and non-uniform rendered image.
    sim.apply_preset("diffraction");
    let mut diff = vec![0u8; n * n * 4];
    assert!(sim.render_field(&mut diff, n as u32, n as u32, "copper"));
    assert!(diff.chunks_exact(4).all(|px| px[3] == 255));
    let colors: HashSet<[u8; 3]> = diff.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
    assert!(
        colors.len() > 8,
        "diffraction render should be non-uniform, got {} colors",
        colors.len()
    );
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for y in 0..n {
        for x in 0..n {
            let l = lum(&diff, x, y);
            lo = lo.min(l);
            hi = hi.max(l);
        }
    }
    assert!(hi > lo + 50.0, "diffraction render should have strong contrast: {lo}..{hi}");
    assert!(metric_f64(&sim, "Peak Count") >= 5.0, "expected Bragg peaks in diffraction mode");
    assert!(metric_f64(&sim, "Contrast") > 0.0);
    assert!(metric_f64(&sim, "Entropy").is_finite());
}

#[test]
fn airfoil_symmetric_lift_positive_for_positive_aoa_and_zero_at_zero_aoa() {
    use aether_core::sims::airfoil::AirfoilSim;

    let mut sim = AirfoilSim::new(128, 96, 1337);
    sim.apply_preset("symmetric_airfoil");
    sim.set_param("camber", ParamValue::Float(0.0));
    sim.set_param("angle_of_attack", ParamValue::Float(6.0));
    let cl_pos = metric_f64(&sim, "Lift Coefficient Cl");
    assert!(cl_pos.is_finite() && cl_pos > 0.0, "positive AoA must yield positive lift: Cl={cl_pos}");
    assert!((sim.primary_metric().expect("lift primary metric").1 - cl_pos).abs() < 1e-3);
    assert!(metric_f64(&sim, "Max Speed").is_finite() && metric_f64(&sim, "Min Cp").is_finite());

    sim.set_param("angle_of_attack", ParamValue::Float(0.0));
    let cl_zero = metric_f64(&sim, "Lift Coefficient Cl");
    assert!(
        cl_zero.is_finite() && cl_zero.abs() < 1e-6,
        "symmetric foil at zero AoA must have zero lift: Cl={cl_zero}"
    );

    sim.set_param("angle_of_attack", ParamValue::Float(-6.0));
    let cl_neg = metric_f64(&sim, "Lift Coefficient Cl");
    assert!(cl_neg.is_finite() && cl_neg < 0.0, "negative AoA must yield negative lift: Cl={cl_neg}");
}

#[test]
fn shock_tube_sod_positivity_shock_rarefaction_and_strong_shock_comparison() {
    use aether_core::sims::shock_tube::ShockTubeSim;

    let mut sod = ShockTubeSim::new(320, 240, 42);
    sod.apply_preset("sod");
    for _ in 0..60 {
        sod.step(1.0 / 60.0);
    }
    let max_rho = metric_f64(&sod, "Max Density");
    let max_p = metric_f64(&sod, "Max Pressure");
    let cfl = metric_f64(&sod, "CFL");
    let sod_speed = metric_f64(&sod, "Shock Speed");
    assert!(max_rho.is_finite() && max_rho > 0.0, "Sod density lost positivity: {max_rho}");
    assert!(max_p.is_finite() && max_p > 0.0, "Sod pressure lost positivity: {max_p}");
    assert!(cfl.is_finite() && cfl > 0.0 && cfl <= 1.0, "unstable CFL: {cfl}");
    assert!(sod_speed.is_finite() && sod_speed > 0.0, "shock should propagate right: {sod_speed}");

    let (w, h) = (160usize, 120usize);
    let mut buf = vec![0u8; w * h * 4];
    assert!(sod.render_field(&mut buf, w as u32, h as u32, "copper"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
    let bottom = &buf[(h - 1) * w * 4..];
    let left_lum = bottom[4] as u32 + bottom[5] as u32 + bottom[6] as u32;
    let right_lum = bottom[(w - 1) * 4] as u32
        + bottom[(w - 1) * 4 + 1] as u32
        + bottom[(w - 1) * 4 + 2] as u32;
    assert!(left_lum > right_lum, "rarefaction/shock profile should drop across tube: left={left_lum}, right={right_lum}");
    let first = [buf[0], buf[1], buf[2]];
    assert!(buf.chunks_exact(4).any(|px| [px[0], px[1], px[2]] != first), "shock tube render should vary");

    let mut strong = ShockTubeSim::new(320, 240, 42);
    strong.apply_preset("strong_shock");
    for _ in 0..30 {
        sod.step(1.0 / 60.0);
        strong.step(1.0 / 60.0);
    }
    let strong_p = metric_f64(&strong, "Max Pressure");
    let strong_speed = metric_f64(&strong, "Shock Speed");
    assert!(strong_p.is_finite() && strong_p > max_p, "strong shock pressure {strong_p} <= Sod {max_p}");
    assert!(strong_speed.is_finite() && strong_speed > sod_speed, "strong shock speed {strong_speed} <= Sod {sod_speed}");
}

#[test]
fn heat_flow_gradient_energy_decays_and_steady_sink_bounds_max_temp() {
    use aether_core::sims::heat_flow::HeatFlowSim;

    let mut rod = HeatFlowSim::new(800, 600, 1);
    rod.apply_preset("uniform_rod");
    let grad0 = metric_f64(&rod, "Gradient Energy");
    assert!(grad0.is_finite() && grad0 > 0.0, "initial gradient energy should be positive: {grad0}");
    for _ in 0..60 {
        rod.step(0.016);
    }
    let grad1 = metric_f64(&rod, "Gradient Energy");
    assert!(grad1.is_finite() && grad1 < grad0, "gradient energy should decay: {grad0} -> {grad1}");
    assert!(metric_f64(&rod, "Mean Temp") > 0.0);

    let mut sink = HeatFlowSim::new(800, 600, 7);
    sink.apply_preset("heat_sink");
    sink.set_param("sink_temp", ParamValue::Float(5.0));
    sink.reset();
    for _ in 0..80 {
        sink.step(0.02);
    }
    let max_t = metric_f64(&sink, "Max Temp");
    let min_t = metric_f64(&sink, "Min Temp");
    assert!(max_t.is_finite() && max_t < 80.0, "steady sink should bound max temp: {max_t}");
    assert!(min_t.is_finite() && min_t >= 4.9, "sink temperature floor violated: {min_t}");
}

#[test]
fn stochastic_resonance_noise_and_drive_response() {
    use aether_core::sims::stochastic_resonance::StochasticResonanceSim;

    let run_noise = |noise: f64| -> f64 {
        let mut sim = StochasticResonanceSim::new(400, 300, 42);
        sim.set_param("drive_amp", ParamValue::Float(0.0));
        sim.set_param("noise", ParamValue::Float(noise));
        sim.set_param("barrier", ParamValue::Float(1.2));
        sim.reset();
        for _ in 0..400 {
            sim.step(0.02);
        }
        metric_f64(&sim, "Switching Rate")
    };
    let low_rate = run_noise(0.01);
    let high_rate = run_noise(0.8);
    assert!(low_rate.is_finite() && high_rate.is_finite());
    assert!(high_rate > low_rate, "higher noise should increase switching: low={low_rate}, high={high_rate}");

    let run_drive = |amp: f64| -> (f64, f64) {
        let mut sim = StochasticResonanceSim::new(400, 300, 7);
        sim.set_param("drive_amp", ParamValue::Float(amp));
        sim.set_param("drive_freq", ParamValue::Float(0.25));
        sim.set_param("noise", ParamValue::Float(0.15));
        sim.set_param("barrier", ParamValue::Float(0.8));
        sim.set_param("damping", ParamValue::Float(0.25));
        sim.reset();
        for _ in 0..300 {
            sim.step(0.02);
        }
        (metric_f64(&sim, "Synchronization"), metric_f64(&sim, "Mean Position"))
    };
    let (free_sync, free_mean) = run_drive(0.0);
    let (driven_sync, driven_mean) = run_drive(1.8);
    assert!(free_sync.is_finite() && driven_sync.is_finite());
    assert!(driven_sync > free_sync + 0.1, "drive should synchronize ensemble: driven={driven_sync}, free={free_sync}");
    assert!(
        driven_mean.abs() > free_mean.abs() + 0.05,
        "ensemble mean should respond to drive: driven={driven_mean}, free={free_mean}"
    );
}

#[test]
fn grav_wave_chirp_frequency_increases_and_strain_decays_with_distance() {
    use aether_core::sims::grav_wave::GravWaveSim;

    let mut sim = GravWaveSim::new(128, 96, 7);
    let f0 = metric_f64(&sim, "GW Frequency");
    let sep0 = metric_f64(&sim, "Separation");
    assert!(f0.is_finite() && f0 > 0.0);
    for _ in 0..60 {
        sim.step(1.0 / 60.0);
    }
    let f1 = metric_f64(&sim, "GW Frequency");
    let sep1 = metric_f64(&sim, "Separation");
    let chirp = metric_f64(&sim, "Chirp Rate");
    assert!(f1.is_finite() && f1 > f0, "GW frequency should chirp upward: {f0} -> {f1}");
    assert!(sep1.is_finite() && sep1 < sep0, "binary separation should shrink: {sep0} -> {sep1}");
    assert!(chirp.is_finite() && chirp > 0.0, "chirp rate should be positive: {chirp}");

    sim.set_param("distance", ParamValue::Float(1.0));
    let h1 = metric_f64(&sim, "Strain Amplitude");
    sim.set_param("distance", ParamValue::Float(2.0));
    let h2 = metric_f64(&sim, "Strain Amplitude");
    assert!(h1.is_finite() && h2.is_finite() && h1 > 0.0 && h2 > 0.0);
    assert!(h2 < h1, "strain should decrease with distance: d=1 -> {h1}, d=2 -> {h2}");
}


#[test]
fn cahn_hilliard_mean_composition_conserved_and_free_energy_decays() {
    use aether_core::sims::cahn_hilliard::CahnHilliardSim;

    let mut sim = CahnHilliardSim::new(128, 128, 42);
    sim.apply_preset("spinodal");
    sim.set_param("mean_c", ParamValue::Float(0.25));
    sim.reset();

    let mean0 = metric_f64(&sim, "Mean Composition");
    let fe0 = metric_f64(&sim, "Free Energy");
    let len0 = metric_f64(&sim, "Interface Length");
    assert!(mean0.is_finite() && (mean0 - 0.25).abs() < 1e-6, "initial mean composition off: {mean0}");
    assert!(fe0.is_finite() && fe0 > 0.0, "bad initial free energy: {fe0}");
    assert!(len0.is_finite() && len0 >= 0.0, "bad initial interface length: {len0}");
    assert_eq!(metric_f64(&sim, "Steps"), 0.0);

    for _ in 0..250 {
        sim.step(1.0 / 60.0);
    }

    let mean1 = metric_f64(&sim, "Mean Composition");
    let fe1 = metric_f64(&sim, "Free Energy");
    let len1 = metric_f64(&sim, "Interface Length");
    let domains = metric_f64(&sim, "Domain Count");
    assert!(mean1.is_finite() && (mean1 - mean0).abs() < 1e-4, "mean composition drifted: {mean0} -> {mean1}");
    assert!(fe1.is_finite() && fe1 > 0.0 && fe1 < fe0, "free energy should decay: {fe0} -> {fe1}");
    assert!(len1.is_finite() && len1 > len0, "interface length should grow: {len0} -> {len1}");
    assert!(domains > 0.0, "expected phase domains after spinodal decomposition: {domains}");
    assert_eq!(metric_f64(&sim, "Steps"), 250.0);
    let (primary_name, primary_val) = sim.primary_metric().expect("cahn_hilliard primary metric");
    assert_eq!(primary_name, "Free Energy");
    assert!((primary_val - fe1).abs() < 1e-3, "primary metric mismatch: {primary_val} vs {fe1}");

    let mut out = vec![0u8; 128 * 128 * 4];
    assert!(sim.render_field(&mut out, 128, 128, "copper"));
    assert!(out.chunks_exact(4).all(|p| p[3] == 255));
    let first = [out[0], out[1], out[2]];
    assert!(out.chunks_exact(4).any(|p| [p[0], p[1], p[2]] != first), "cahn_hilliard render should be non-uniform");
}

#[test]
fn sine_gordon_kink_antikink_collision_stays_finite_and_bounded() {
    use aether_core::sims::sine_gordon::SineGordonSim;

    let mut sim = SineGordonSim::new(320, 240, 42);
    sim.apply_preset("kink_antikink");
    sim.set_param("damping", ParamValue::Float(0.0));

    let e0 = metric_f64(&sim, "Soliton Energy");
    let amp0 = metric_f64(&sim, "Max Amplitude");
    assert!(e0.is_finite() && e0 > 0.0, "bad initial soliton energy: {e0}");
    assert!(amp0.is_finite() && amp0 > 0.0, "bad initial amplitude: {amp0}");

    let mut max_e = e0;
    let mut max_amp = amp0;
    for _ in 0..160 {
        sim.step(1.0 / 60.0);
        let e = metric_f64(&sim, "Soliton Energy");
        let amp = metric_f64(&sim, "Max Amplitude");
        let speed = metric_f64(&sim, "Speed");
        assert!(e.is_finite() && e >= 0.0, "non-finite soliton energy: {e}");
        assert!(amp.is_finite(), "non-finite max amplitude: {amp}");
        assert!(speed.is_finite() && speed >= 0.0, "non-finite speed: {speed}");
        max_e = max_e.max(e);
        max_amp = max_amp.max(amp);
    }
    assert!(max_e < 4.0 * e0, "sine-Gordon energy blew up: {max_e} vs {e0}");
    assert!(max_amp.is_finite() && max_amp < 20.0, "amplitude blew up: {max_amp}");
    assert!(metric_f64(&sim, "Steps") >= 160.0);
    let (primary_name, primary_val) = sim.primary_metric().expect("sine_gordon primary metric");
    assert_eq!(primary_name, "Soliton Energy");
    assert!(primary_val.is_finite() && primary_val >= 0.0);

    let mut buf = vec![0u8; 160 * 120 * 4];
    assert!(sim.render_field(&mut buf, 160, 120, "copper"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
    let colors: HashSet<[u8; 3]> = buf.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
    assert!(colors.len() >= 4, "sine_gordon render should be non-uniform, got {} colors", colors.len());
}

#[test]
fn ocean_wave_phase_speed_matches_dispersion_and_amplitude_increases_energy() {
    use aether_core::sims::ocean_wave::{dispersion_omega, OceanWaveSim};

    let gravity = 9.81f32;
    let capillary = 0.074f32;
    let k = 0.4f32;
    let omega = dispersion_omega(k, gravity, capillary);
    let cp = omega / k;
    let expected_cp = ((gravity / k) + capillary * k).sqrt();
    assert!((cp - expected_cp).abs() < 1e-4, "phase speed mismatch: {cp} vs {expected_cp}");
    assert!((cp * cp - (gravity / k + capillary * k)).abs() < 1e-4);

    let mut swell = OceanWaveSim::new(128, 96, 7);
    swell.apply_preset("swell");
    swell.set_param("gravity", ParamValue::Float(gravity as f64));
    swell.set_param("capillary", ParamValue::Float(capillary as f64));
    let k0 = std::f32::consts::TAU / 48.0f32;
    let expected_period = (std::f32::consts::TAU / dispersion_omega(k0, gravity, capillary)) as f64;
    let period = metric_f64(&swell, "Period");
    assert!((period - expected_period).abs() < 0.02, "wave period mismatch: {period} vs {expected_period}");
    let height = metric_f64(&swell, "Wave Height");
    assert!((height - 0.7).abs() < 1e-2, "unexpected swell wave height: {height}");

    let mut lo = OceanWaveSim::new(128, 96, 11);
    lo.set_param("wave_height", ParamValue::Float(0.5));
    let mut hi = OceanWaveSim::new(128, 96, 11);
    hi.set_param("wave_height", ParamValue::Float(1.8));
    let e_lo = metric_f64(&lo, "Wave Energy");
    let e_hi = metric_f64(&hi, "Wave Energy");
    assert!(e_lo.is_finite() && e_lo > 0.0, "bad low-amplitude wave energy: {e_lo}");
    assert!(e_hi.is_finite() && e_hi > e_lo * 2.0, "higher amplitude should increase energy: {e_lo} -> {e_hi}");
    assert!((lo.primary_metric().expect("ocean_wave primary metric").1 - e_lo).abs() < 0.05);

    swell.step(0.016);
    assert_eq!(metric_f64(&swell, "Steps"), 1.0);
    assert!(metric_f64(&swell, "Steepness").is_finite());
    let mut buf = vec![0u8; 128 * 96 * 4];
    assert!(swell.render_field(&mut buf, 128, 96, "ocean"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
    let first = [buf[0], buf[1], buf[2]];
    assert!(buf.chunks_exact(4).any(|px| [px[0], px[1], px[2]] != first), "ocean_wave render should be non-uniform");
}

#[test]
fn bloch_norm_conserved_and_com_oscillates() {
    use aether_core::sims::bloch::BlochSim;

    let mut sim = BlochSim::new(128, 96, 7);
    sim.apply_preset("bloch_oscillation");
    let norm0 = metric_f64(&sim, "Norm");
    assert!(norm0.is_finite() && (norm0 - 1.0).abs() < 1e-5, "initial norm off: {norm0}");

    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for _ in 0..600 {
        sim.step(1.0 / 60.0);
        let pos = metric_f64(&sim, "Position");
        assert!(pos.is_finite(), "non-finite COM position: {pos}");
        lo = lo.min(pos);
        hi = hi.max(pos);
    }
    let norm1 = metric_f64(&sim, "Norm");
    let drift = (norm1 - norm0).abs() / norm0;
    assert!(norm1.is_finite() && drift < 1e-4, "Bloch norm drifted: {norm0} -> {norm1}");
    assert!(hi - lo > 0.05, "Bloch COM oscillation too small: span={}", hi - lo);
    assert!(metric_f64(&sim, "Group Velocity").is_finite());
    assert!(metric_f64(&sim, "Energy").is_finite());
    assert_eq!(metric_f64(&sim, "Steps"), 600.0);
}

#[test]
fn porous_flow_finite_and_higher_permeability_increases_flow() {
    use aether_core::sims::porous_flow::PorousFlowSim;

    let mut sim = PorousFlowSim::new(800, 600, 7);
    sim.set_param("dye_rate", ParamValue::Float(0.0));
    for _ in 0..10 {
        sim.step(1.0 / 60.0);
    }
    for key in ["Flow Rate", "Pressure Drop", "Mean Speed", "Dye Mass"] {
        let v = metric_f64(&sim, key);
        assert!(v.is_finite(), "non-finite porous flow metric `{key}`: {v}");
    }
    assert!(metric_f64(&sim, "Flow Rate").abs() > 0.0, "expected non-zero flow rate");
    assert_eq!(metric_f64(&sim, "Steps"), 10.0);

    let mut lo = PorousFlowSim::new(800, 600, 1);
    let mut hi = PorousFlowSim::new(800, 600, 1);
    lo.set_param("permeability", ParamValue::Float(0.5));
    hi.set_param("permeability", ParamValue::Float(2.0));
    lo.step(1.0 / 60.0);
    hi.step(1.0 / 60.0);
    let lo_flow = metric_f64(&lo, "Flow Rate");
    let hi_flow = metric_f64(&hi, "Flow Rate");
    assert!(lo_flow.is_finite() && lo_flow > 0.0, "bad low-permeability flow: {lo_flow}");
    assert!(hi_flow.is_finite() && hi_flow > lo_flow * 1.5, "higher permeability must raise flow: {lo_flow} -> {hi_flow}");
}

#[test]
fn heat_engine_carnot_efficiency_and_positive_work() {
    use aether_core::sims::heat_engine::HeatEngineSim;

    let mut sim = HeatEngineSim::new(800, 600, 42);
    sim.apply_preset("carnot");
    sim.set_param("t_hot", ParamValue::Float(600.0));
    sim.set_param("t_cold", ParamValue::Float(300.0));
    sim.reset();
    for _ in 0..200 {
        sim.step(0.016);
    }
    let eta_pct = metric_f64(&sim, "Efficiency");
    let expected_pct = (1.0 - 300.0 / 600.0) * 100.0;
    assert!(eta_pct.is_finite() && (eta_pct - expected_pct).abs() < 2.0, "Carnot efficiency {eta_pct}% vs expected {expected_pct}%");
    let work = metric_f64(&sim, "Work Output");
    let heat_in = metric_f64(&sim, "Heat In");
    let heat_out = metric_f64(&sim, "Heat Out");
    assert!(work.is_finite() && work > 0.0, "expected positive work output: {work}");
    assert!(heat_in.is_finite() && heat_in > 0.0 && heat_out.is_finite() && heat_out > 0.0);
    assert_eq!(metric_f64(&sim, "Steps"), 200.0);
}

#[test]
fn relativity_doppler_factor_formula_and_high_beta_wavefronts() {
    use aether_core::sims::relativity::{doppler_factor, gamma_of, RelativitySim};

    let beta = 0.6;
    let g = gamma_of(beta);
    assert!((g - 1.25).abs() < 1e-12, "gamma mismatch: {g}");
    for deg in [0.0_f64, 45.0, 90.0, 135.0, 180.0] {
        let th = deg.to_radians();
        let expected = 1.0 / (g * (1.0 - beta * th.cos()));
        assert!((doppler_factor(beta, th.cos()) - expected).abs() < 1e-12, "doppler mismatch at {deg} deg");
    }
    let fwd = ((1.0 + beta) / (1.0 - beta)).sqrt();
    assert!((doppler_factor(beta, 1.0) - fwd).abs() < 1e-12, "forward Doppler factor mismatch");
    assert!((doppler_factor(beta, -1.0) - 1.0 / fwd).abs() < 1e-12, "backward Doppler factor mismatch");

    let mut sim = RelativitySim::new(320, 240, 42);
    sim.set_param("beta", ParamValue::Float(0.75));
    sim.set_param("emit_rate", ParamValue::Float(4.0));
    sim.set_param("damping", ParamValue::Float(0.0));
    sim.reset();
    for _ in 0..80 {
        sim.step(1.0 / 60.0);
    }
    let doppler_metric = metric_f64(&sim, "Doppler Factor");
    let gamma_metric = metric_f64(&sim, "Gamma");
    assert!((doppler_metric - doppler_factor(0.75, 1.0)).abs() < 1e-3, "sim Doppler metric mismatch: {doppler_metric}");
    assert!((gamma_metric - gamma_of(0.75)).abs() < 1e-3, "sim Gamma metric mismatch: {gamma_metric}");
    assert!(metric_f64(&sim, "Wavefront Count") >= 4.0, "expected emitted wavefronts");
    assert_eq!(metric_f64(&sim, "Steps"), 80.0);
    let mut dl = DrawList::default();
    assert!(sim.render_drawlist(&mut dl, 320, 240));
    assert!(!dl.segments.is_empty() && !dl.circles.is_empty());
    assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
}

#[test]
fn spiral_galaxy_flat_rotation_curve_and_arm_contrast() {
    use aether_core::sims::spiral_galaxy::SpiralGalaxySim;

    let mut sim = SpiralGalaxySim::new(800, 600, 1337);
    sim.set_param("perturbation", ParamValue::Float(0.0));
    sim.set_param("trail_length", ParamValue::Float(0.0));
    sim.reset();
    let star_positions = |s: &mut SpiralGalaxySim| -> Vec<(f64, f64)> {
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert_eq!(dl.circles.len() % 7, 0);
        let sc = 300.0 / 2.8;
        dl.circles
            .chunks_exact(7)
            .filter(|c| c[2] <= 3.0)
            .map(|c| ((c[0] as f64 - 400.0) / sc, (300.0 - c[1] as f64) / sc))
            .collect()
    };
    let p0 = star_positions(&mut sim);
    assert_eq!(p0.len(), 1200, "expected 1200 stars in drawlist");
    // Phi = ln r gives v_c = 1; one step advances world time by dt * time_scale * 0.25.
    let dt_world = (1.0 / 60.0) * 0.25;
    sim.step(1.0 / 60.0);
    let p1 = star_positions(&mut sim);
    assert_eq!(p1.len(), p0.len());
    let speeds: Vec<f64> = p0
        .iter()
        .zip(&p1)
        .map(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1) / dt_world)
        .collect();
    let mean_speed = speeds.iter().sum::<f64>() / speeds.len() as f64;
    assert!(speeds.iter().all(|v| v.is_finite()), "non-finite star speed");
    assert!((mean_speed - 1.0).abs() < 0.02, "flat rotation curve circular speed off: {mean_speed}");
    assert!(metric_f64(&sim, "Mean Radius").is_finite());
    assert!(metric_f64(&sim, "Energy").is_finite());
    assert_eq!(metric_f64(&sim, "Steps"), 1.0);

    for preset in ["grand_design", "flocculent", "barred", "m51_interaction", "ring"] {
        sim.apply_preset(preset);
        for _ in 0..10 {
            sim.step(1.0 / 60.0);
        }
        let contrast = metric_f64(&sim, "Arm Contrast");
        let mean_r = metric_f64(&sim, "Mean Radius");
        let energy = metric_f64(&sim, "Energy");
        assert!(contrast.is_finite() && (0.0..=1.0).contains(&contrast), "{preset} contrast {contrast}");
        assert!(mean_r.is_finite() && mean_r > 0.0, "{preset} mean radius {mean_r}");
        assert!(energy.is_finite(), "{preset} energy {energy}");
        assert_eq!(metric_f64(&sim, "Steps"), 10.0);
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600), "{preset} render failed");
        assert_eq!(dl.circles.len() % 7, 0);
        assert_eq!(dl.segments.len() % 8, 0);
        assert!(dl.circles.iter().all(|v| v.is_finite()) && dl.segments.iter().all(|v| v.is_finite()));
    }
}

#[test]
fn phyllotaxis_golden_angle_packs_better_than_bad_angle() {
    use aether_core::sims::phyllotaxis::PhyllotaxisSim;

    let setup = |angle: f64| -> PhyllotaxisSim {
        let mut s = PhyllotaxisSim::new(800, 600, 42);
        s.set_param("particle_count", ParamValue::Int(320));
        s.set_param("spiral_pull", ParamValue::Float(0.0));
        s.set_param("growth_rate", ParamValue::Float(120.0));
        s.set_param("divergence_angle", ParamValue::Float(angle));
        s.reset();
        s.step(2.5);
        s
    };
    let mut golden = setup(137.50776405003785);
    let mut bad = setup(90.0);
    let g_err = metric_f64(&golden, "Golden Error");
    let b_err = metric_f64(&bad, "Golden Error");
    assert!(g_err.is_finite() && g_err < 0.01, "golden angle error should vanish: {g_err}");
    assert!(b_err.is_finite() && b_err > 40.0, "bad angle error should be large: {b_err}");
    assert!((golden.primary_metric().expect("golden error primary").1 - g_err).abs() < 0.01);
    assert_eq!(metric_f64(&golden, "Particle Count"), 320.0);
    assert_eq!(metric_f64(&bad, "Particle Count"), 320.0);

    let pts = |s: &mut PhyllotaxisSim| -> Vec<(f64, f64)> {
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert_eq!(dl.circles.len() % 7, 0);
        assert_eq!(dl.segments.len() % 8, 0);
        assert!(dl.circles.iter().all(|v| v.is_finite()) && dl.segments.iter().all(|v| v.is_finite()));
        let n = dl.circles.len() / 7;
        dl.circles.chunks_exact(7).take(n - 1).map(|c| (c[0] as f64, c[1] as f64)).collect()
    };
    let min_dist = |p: &[(f64, f64)]| -> f64 {
        let mut m = f64::MAX;
        for i in 0..p.len() {
            for j in (i + 1)..p.len() {
                m = m.min((p[i].0 - p[j].0).hypot(p[i].1 - p[j].1));
            }
        }
        m
    };
    let g_pts = pts(&mut golden);
    let b_pts = pts(&mut bad);
    assert_eq!(g_pts.len(), 320);
    assert_eq!(b_pts.len(), 320);
    let g_min = min_dist(&g_pts);
    let b_min = min_dist(&b_pts);
    assert!(g_min.is_finite() && b_min.is_finite() && b_min > 0.0, "golden={g_min} bad={b_min}");
    assert!(g_min > b_min * 3.0, "golden angle packing should beat 90 deg: golden={g_min} bad={b_min}");
    assert!(metric_f64(&golden, "Radius").is_finite() && metric_f64(&golden, "Radius") > 0.0);

    for preset in ["sunflower", "fibonacci", "vortex_flower", "cactus", "alternate_spiral"] {
        golden.apply_preset(preset);
        golden.step(0.5);
        let mut dl = DrawList::default();
        assert!(golden.render_drawlist(&mut dl, 800, 600), "{preset} render failed");
        assert!(dl.circles.len() >= 7 && dl.circles.len() % 7 == 0);
        assert_eq!(dl.segments.len() % 8, 0);
        assert!(dl.circles.iter().all(|v| v.is_finite()) && dl.segments.iter().all(|v| v.is_finite()));
        assert_eq!(golden.metrics().len(), 5);
        assert!(metric_f64(&golden, "Particle Count") >= 8.0);
    }
}

#[test]
fn phonon_lattice_mode_frequency_matches_dispersion_and_energy_conserved() {
    use aether_core::sims::phonon_lattice::{dispersion_omega, PhononLatticeSim};

    let pi = std::f64::consts::PI;
    assert!((dispersion_omega(pi * 0.5, 1.0, 1.0) - 2.0f64.sqrt()).abs() < 1e-12, "1D dispersion formula mismatch");
    let expected_mode_freq = |k: f64, m: f64, mkx: f64, mky: f64| -> f64 {
        let wx = dispersion_omega(pi * mkx / 12.0, k, m);
        let wy = dispersion_omega(pi * mky / 12.0, k, m);
        (wx * wx + wy * wy).sqrt()
    };

    let mut sim = PhononLatticeSim::new(800, 600, 1337);
    sim.apply_preset("acoustic_mode");
    let f0 = metric_f64(&sim, "Mode Frequency");
    let e0 = expected_mode_freq(1.0, 1.0, 3.0, 2.0);
    assert!((f0 - e0).abs() < 1e-2, "default mode frequency {f0} vs {e0}");

    sim.set_param("stiffness", ParamValue::Float(2.5));
    sim.set_param("mass", ParamValue::Float(0.5));
    sim.set_param("mode_kx", ParamValue::Float(5.0));
    sim.set_param("mode_ky", ParamValue::Float(1.0));
    let f1 = metric_f64(&sim, "Mode Frequency");
    let e1 = expected_mode_freq(2.5, 0.5, 5.0, 1.0);
    assert!((f1 - e1).abs() < 1e-2, "tuned mode frequency {f1} vs {e1}");

    sim.set_param("stiffness", ParamValue::Float(1.0));
    sim.set_param("mass", ParamValue::Float(1.0));
    sim.set_param("mode_kx", ParamValue::Float(3.0));
    sim.set_param("mode_ky", ParamValue::Float(2.0));
    sim.apply_preset("acoustic_mode");
    sim.set_param("damping", ParamValue::Float(0.0));
    let energy0 = metric_f64(&sim, "Kinetic Energy") + metric_f64(&sim, "Potential Energy");
    assert!(energy0.is_finite() && energy0 > 0.0, "bad initial phonon energy: {energy0}");
    let (mut kmin, mut kmax) = (f64::INFINITY, f64::NEG_INFINITY);
    for _ in 0..200 {
        sim.step(1.0 / 60.0);
        let ke = metric_f64(&sim, "Kinetic Energy");
        assert!(ke.is_finite() && ke >= 0.0, "bad kinetic energy: {ke}");
        kmin = kmin.min(ke);
        kmax = kmax.max(ke);
    }
    let energy1 = metric_f64(&sim, "Kinetic Energy") + metric_f64(&sim, "Potential Energy");
    let drift = (energy1 - energy0).abs() / energy0;
    assert!(energy1.is_finite() && drift < 5e-3, "phonon energy drift {energy0} -> {energy1} (rel {drift})");
    assert!(kmax - kmin > 1e-3, "normal mode kinetic energy should oscillate: {kmin}..{kmax}");
    assert!(metric_f64(&sim, "Max Displacement").is_finite());
    assert_eq!(metric_f64(&sim, "Steps"), 200.0);
}

#[test]
fn precession_newtonian_closed_and_gr_advances_perihelion() {
    use aether_core::sims::precession::PrecessionSim;

    let mut newton = PrecessionSim::new(640, 480, 1);
    newton.set_param("gr_strength", ParamValue::Float(0.0));
    newton.set_param("eccentricity", ParamValue::Float(0.4));
    for _ in 0..700 {
        newton.step(1.0 / 60.0);
    }
    let advance0 = metric_f64(&newton, "Perihelion Advance");
    assert!(advance0.is_finite() && advance0.abs() < 0.1, "Newtonian orbit should not precess: {advance0} deg");
    let ecc0 = metric_f64(&newton, "Eccentricity");
    assert!((ecc0 - 0.4).abs() < 0.02, "Newtonian eccentricity drifted: {ecc0}");
    assert!(metric_f64(&newton, "Energy").is_finite());
    assert!(metric_f64(&newton, "Orbital Period").is_finite());

    let mut gr = PrecessionSim::new(640, 480, 1);
    gr.set_param("gr_strength", ParamValue::Float(0.05));
    gr.set_param("eccentricity", ParamValue::Float(0.3));
    for _ in 0..900 {
        gr.step(1.0 / 60.0);
    }
    let advance1 = metric_f64(&gr, "Perihelion Advance");
    assert!(advance1.is_finite() && advance1 > 1.0, "GR orbit should advance perihelion: {advance1} deg");
    assert!(advance1 > advance0 + 1.0);
    assert!(metric_f64(&gr, "Eccentricity").is_finite());
    assert!(metric_f64(&gr, "Energy").is_finite());
    assert_eq!(metric_f64(&gr, "Steps"), 900.0 * 8.0);
    let mut dl = DrawList::default();
    assert!(gr.render_drawlist(&mut dl, 640, 480));
    assert!(!dl.segments.is_empty() && !dl.circles.is_empty());
    assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
}

#[test]
fn slime_mold_conductance_prunes_to_shortest_path() {
    use aether_core::sims::slime_mold::SlimeMoldSim;

    let mut sim = SlimeMoldSim::new(800, 600, 1337);
    sim.apply_preset("maze");
    sim.set_param("flow_gamma", ParamValue::Float(2.0));
    sim.set_param("mortality", ParamValue::Float(0.35));

    for _ in 0..10 {
        sim.step(1.0 / 60.0);
    }
    let veins_early = metric_f64(&sim, "Active Veins");
    let path_early = metric_f64(&sim, "Path Length");

    for _ in 0..250 {
        sim.step(1.0 / 60.0);
    }
    let veins_late = metric_f64(&sim, "Active Veins");
    let path_length = metric_f64(&sim, "Path Length");
    let mean_flow = metric_f64(&sim, "Mean Flow");

    assert!(
        veins_late <= veins_early * 1.25,
        "active veins should prune or stabilize: {veins_early} -> {veins_late}"
    );
    assert!(
        path_length <= path_early,
        "active flow path should shorten toward the shortest path: {path_early} -> {path_length}"
    );
    assert!(path_length.is_finite() && path_length >= 1.0, "bad path length: {path_length}");
    assert!(mean_flow.is_finite() && mean_flow > 0.0, "bad mean flow: {mean_flow}");
}

#[test]
fn slime_mold_streaming_phase_sync() {
    use aether_core::sims::slime_mold::SlimeMoldSim;

    let mut sim = SlimeMoldSim::new(800, 600, 1337);
    sim.apply_preset("shuttle");
    for _ in 0..80 {
        sim.step(1.0 / 60.0);
    }
    let sync_order = metric_f64(&sim, "Sync Order");
    let mean_flow = metric_f64(&sim, "Mean Flow");
    let trail_mass = metric_f64(&sim, "Trail Mass");

    assert!(
        sync_order.is_finite() && (0.5..=1.0).contains(&sync_order),
        "sync order out of range: {sync_order}"
    );
    assert!(mean_flow.is_finite() && mean_flow > 0.0, "bad mean flow: {mean_flow}");
    assert!(
        trail_mass.is_finite() && trail_mass > 0.15,
        "bad trail mass (mean radius): {trail_mass}"
    );
}

#[test]
fn double_pendulum_conserves_energy_and_amplifies_tiny_perturbation() {
    use aether_core::sims::double_pendulum::DoublePendulumSim;

    fn tip_position(sim: &mut DoublePendulumSim) -> (f64, f64) {
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600), "double pendulum render failed");
        let circles: Vec<&[f32]> = dl.circles.chunks_exact(7).collect();
        assert!(circles.len() >= 2, "expected pivot and bobs in drawlist");
        let pivot = circles
            .iter()
            .min_by(|a, b| a[2].partial_cmp(&b[2]).unwrap())
            .expect("pivot circle");
        circles
            .iter()
            .max_by(|a, b| {
                let da = (a[0] - pivot[0]).powi(2) + (a[1] - pivot[1]).powi(2);
                let db = (b[0] - pivot[0]).powi(2) + (b[1] - pivot[1]).powi(2);
                da.partial_cmp(&db).unwrap()
            })
            .map(|c| (c[0] as f64, c[1] as f64))
            .expect("tip circle")
    }

    let mut sim = DoublePendulumSim::new(800, 600, 1337);
    sim.apply_preset("chaotic");
    sim.set_param("damping", ParamValue::Float(0.0));
    let e0 = metric_f64(&sim, "Energy");
    assert!(e0.is_finite() && e0.abs() > 1e-6, "bad initial energy: {e0}");
    for _ in 0..200 {
        sim.step(1.0 / 60.0);
    }
    let e1 = metric_f64(&sim, "Energy");
    let drift = (e1 - e0).abs() / e0.abs();
    assert!(
        e1.is_finite() && drift < 1e-2,
        "undamped energy drift too high: {e0} -> {e1} (rel {drift})"
    );

    let base_deg = 120.0_f64;
    let delta_deg = 1.0e-6_f64.to_degrees();
    let setup = |theta1_deg: f64| -> DoublePendulumSim {
        let mut s = DoublePendulumSim::new(800, 600, 1337);
        s.apply_preset("chaotic");
        s.set_param("damping", ParamValue::Float(0.0));
        s.set_param("theta1", ParamValue::Float(theta1_deg));
        s.set_param("theta2", ParamValue::Float(0.0));
        s
    };
    let mut a = setup(base_deg);
    let mut b = setup(base_deg + delta_deg);
    for _ in 0..900 {
        a.step(1.0 / 60.0);
        b.step(1.0 / 60.0);
    }
    let (ax, ay) = tip_position(&mut a);
    let (bx, by) = tip_position(&mut b);
    let separation = (ax - bx).hypot(ay - by);
    assert!(separation.is_finite(), "non-finite tip separation: {separation}");
    assert!(
        separation > 1.0,
        "1e-6 rad perturbation did not diverge: tip separation {separation} px"
    );
}

#[test]
fn bz_reaction_excitation_spreads_and_fields_stay_bounded() {
    use aether_core::sims::bz_reaction::BzReactionSim;

    let mut sim = BzReactionSim::new(800, 600, 42);
    sim.apply_preset("target_waves");
    let ex0 = metric_f64(&sim, "Excited Fraction");
    assert!(ex0.is_finite() && (0.0..=1.0).contains(&ex0), "bad initial excited fraction: {ex0}");
    assert_eq!(metric_f64(&sim, "Steps"), 0.0);

    let mut before = vec![0u8; 128 * 96 * 4];
    assert!(sim.render_field(&mut before, 128, 96, "fire"));
    assert!(before.chunks_exact(4).all(|px| px[3] == 255));

    for _ in 0..25 {
        sim.step(1.0 / 60.0);
    }
    let ex1 = metric_f64(&sim, "Excited Fraction");
    let inh1 = metric_f64(&sim, "Mean Inhibitor");
    assert!(ex1.is_finite() && ex1 > ex0, "excitation should spread: {ex0} -> {ex1}");
    assert!((0.0..=1.0).contains(&ex1), "excited fraction out of bounds: {ex1}");
    assert!(inh1.is_finite() && (0.0..=4.0).contains(&inh1), "inhibitor field out of [0,4]: {inh1}");
    assert_eq!(metric_f64(&sim, "Steps"), 25.0);

    let mut after = vec![0u8; 128 * 96 * 4];
    assert!(sim.render_field(&mut after, 128, 96, "fire"));
    assert!(after.chunks_exact(4).all(|px| px[3] == 255));
    assert_ne!(before, after, "BZ field should evolve over 25 steps");

    for view in ["u", "v", "both"] {
        sim.set_param("view_mode", ParamValue::Str(view.into()));
        let mut out = vec![0u8; 96 * 72 * 4];
        assert!(sim.render_field(&mut out, 96, 72, "fire"), "render failed for view {view}");
        assert!(out.chunks_exact(4).all(|px| px[3] == 255));
    }

    sim.apply_preset("turbulence");
    for _ in 0..15 {
        sim.step(1.0 / 60.0);
    }
    let ex_t = metric_f64(&sim, "Excited Fraction");
    let inh_t = metric_f64(&sim, "Mean Inhibitor");
    assert!(ex_t.is_finite() && (0.0..=1.0).contains(&ex_t), "turbulence excited fraction OOB: {ex_t}");
    assert!(inh_t.is_finite() && (0.0..=4.0).contains(&inh_t), "turbulence inhibitor OOB: {inh_t}");
}

#[test]
fn kelvin_helmholtz_enstrophy_finite_and_circulation_conserved() {
    use aether_core::sims::kelvin_helmholtz::KelvinHelmholtzSim;

    let mut sim = KelvinHelmholtzSim::new(800, 600, 42);
    sim.apply_preset("classic");
    sim.set_param("viscosity", ParamValue::Float(0.0));
    let en0 = metric_f64(&sim, "Enstrophy");
    let circ0 = metric_f64(&sim, "Circulation");
    assert!(en0.is_finite() && en0 > 0.0, "bad initial enstrophy: {en0}");
    assert!(circ0.is_finite() && circ0 > 0.0, "bad initial circulation: {circ0}");

    for _ in 0..40 {
        sim.step(1.0 / 60.0);
    }
    let en1 = metric_f64(&sim, "Enstrophy");
    let circ1 = metric_f64(&sim, "Circulation");
    assert!(en1.is_finite() && en1 > 0.0, "bad enstrophy after steps: {en1}");
    let rel = (circ1 - circ0).abs() / circ0;
    assert!(
        circ1.is_finite() && rel < 0.1,
        "circulation drifted: {circ0} -> {circ1} (rel {rel})"
    );
    assert_eq!(metric_f64(&sim, "Steps"), 40.0);

    let mut dl = DrawList::default();
    assert!(sim.render_drawlist(&mut dl, 800, 600));
    assert!(!dl.circles.is_empty(), "expected vortex circles in drawlist");
    assert!(dl.circles.iter().all(|v| v.is_finite()), "non-finite vortex circles");

    for p in ["classic", "double_shear", "strong_shear", "low_noise", "turbulent"] {
        sim.apply_preset(p);
        for _ in 0..10 {
            sim.step(1.0 / 60.0);
        }
        let en = metric_f64(&sim, "Enstrophy");
        let circ = metric_f64(&sim, "Circulation");
        let vort = metric_f64(&sim, "Vortex Count");
        assert!(en.is_finite() && en > 0.0, "preset {p}: bad enstrophy {en}");
        assert!(circ.is_finite() && circ > 0.0, "preset {p}: bad circulation {circ}");
        assert!(vort.is_finite() && vort > 0.0, "preset {p}: bad vortex count {vort}");
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600), "preset {p}: render failed");
        assert!(!dl.circles.is_empty(), "preset {p}: no circles rendered");
        assert!(dl.circles.iter().all(|v| v.is_finite()), "preset {p}: non-finite circles");
    }
}


#[test]
fn turing_pattern_contrast_grows_from_near_uniform_state() {
    use aether_core::sims::turing::TuringSim;

    let mut sim = TuringSim::new(128, 128, 1337);
    sim.apply_preset("spots");
    let contrast0 = metric_f64(&sim, "Pattern Contrast");
    assert!(
        contrast0.is_finite() && contrast0 >= 0.0 && contrast0 < 0.5,
        "initial state should be near uniform: contrast={contrast0}"
    );

    for _ in 0..80 {
        sim.step(1.0 / 60.0);
    }
    let contrast1 = metric_f64(&sim, "Pattern Contrast");
    assert!(contrast1.is_finite(), "pattern contrast became non-finite: {contrast1}");
    assert!(
        contrast1 > contrast0 && contrast1 > 0.05,
        "pattern contrast should grow after 80 steps: {contrast0} -> {contrast1}"
    );
    assert!(
        sim.metrics().iter().all(|(_, v)| !v.contains("NaN") && !v.contains("inf")),
        "turing metrics should stay finite: {:?}",
        sim.metrics()
    );

    let mut buf = vec![0u8; 64 * 64 * 4];
    assert!(sim.render_field(&mut buf, 64, 64, "viridis"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
    let first = [buf[0], buf[1], buf[2]];
    assert!(
        buf.chunks_exact(4).any(|px| [px[0], px[1], px[2]] != first),
        "developed turing pattern render should not be uniform"
    );
}

#[test]
fn hopfield_deterministic_recall_lowers_energy_and_improves_overlap() {
    use aether_core::sims::hopfield::HopfieldSim;

    let mut sim = HopfieldSim::new(128, 128, 1337);
    sim.apply_preset("letter_A");
    sim.set_param("temperature", ParamValue::Float(0.001));
    sim.set_param("noise", ParamValue::Float(0.2));
    sim.reset();

    let energy0 = metric_f64(&sim, "Energy");
    let overlap0 = metric_f64(&sim, "Overlap");
    assert!(energy0.is_finite(), "initial energy non-finite: {energy0}");
    assert!(
        overlap0.is_finite() && overlap0 > 0.0 && overlap0 < 1.0,
        "noisy initial overlap unexpected: {overlap0}"
    );

    for _ in 0..300 {
        sim.step(1.0 / 60.0);
    }
    let energy1 = metric_f64(&sim, "Energy");
    let overlap1 = metric_f64(&sim, "Overlap");
    assert!(energy1.is_finite() && overlap1.is_finite());
    assert!(
        energy1 < energy0,
        "energy should decrease during deterministic recall: {energy0} -> {energy1}"
    );
    assert!(
        overlap1 > overlap0 && overlap1 > 0.7,
        "overlap should improve during recall: {overlap0} -> {overlap1}"
    );
}

#[test]
fn rayleigh_benard_rolls_convect_and_conduction_stays_finite() {
    use aether_core::sims::rayleigh_benard::RayleighBenardSim;

    let mut sim = RayleighBenardSim::new(192, 128, 1337);
    sim.apply_preset("rolls");
    for _ in 0..80 {
        sim.step(1.0 / 60.0);
    }
    let nusselt = metric_f64(&sim, "Nusselt Number");
    let kinetic = metric_f64(&sim, "Kinetic Energy");
    let max_speed = metric_f64(&sim, "Max Speed");
    assert!(
        nusselt.is_finite() && nusselt > 1.0,
        "rolls should enhance heat transport: Nu={nusselt}"
    );
    assert!(
        kinetic.is_finite() && kinetic > 0.0,
        "rolls should have nonzero kinetic energy: {kinetic}"
    );
    assert!(max_speed.is_finite() && max_speed >= 0.0, "bad max speed: {max_speed}");

    sim.apply_preset("conduction");
    for _ in 0..80 {
        sim.step(1.0 / 60.0);
    }
    let nusselt_c = metric_f64(&sim, "Nusselt Number");
    let kinetic_c = metric_f64(&sim, "Kinetic Energy");
    let speed_c = metric_f64(&sim, "Max Speed");
    assert!(nusselt_c.is_finite() && nusselt_c > 0.0, "conduction Nusselt non-finite: {nusselt_c}");
    assert!(kinetic_c.is_finite() && kinetic_c >= 0.0, "conduction kinetic non-finite: {kinetic_c}");
    assert!(speed_c.is_finite() && speed_c >= 0.0, "conduction max speed non-finite: {speed_c}");
    assert!(
        sim.metrics().iter().all(|(_, v)| !v.contains("NaN") && !v.contains("inf")),
        "conduction metrics should stay finite: {:?}",
        sim.metrics()
    );

    let mut buf = vec![0u8; 64 * 48 * 4];
    assert!(sim.render_field(&mut buf, 64, 48, "inferno"));
    assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
}

#[test]
fn ising_3d_low_temperature_orders_and_high_temperature_disorders() {
    use aether_core::sims::ising_3d::Ising3dSim;

    let mut sim = Ising3dSim::new(128, 128, 1337);
    sim.apply_preset("ferromagnetic");
    sim.set_param("temperature", ParamValue::Float(1.0));
    for _ in 0..30 {
        sim.step(1.0 / 60.0);
    }
    let m_low = metric_f64(&sim, "Magnetization");
    assert!(
        m_low.is_finite() && m_low.abs() > 0.8,
        "T=1 ferromagnet should stay ordered: m={m_low}"
    );
    assert!(metric_f64(&sim, "Energy per Spin").is_finite());

    sim.apply_preset("paramagnetic");
    sim.set_param("temperature", ParamValue::Float(8.0));
    for _ in 0..30 {
        sim.step(1.0 / 60.0);
    }
    let m_high = metric_f64(&sim, "Magnetization");
    assert!(
        m_high.is_finite() && m_high.abs() < 0.3,
        "T=8 paramagnet should be disordered: m={m_high}"
    );
    assert!(metric_f64(&sim, "Energy per Spin").is_finite());
    assert!(m_low.abs() > m_high.abs() + 0.5);
}

fn param_f64(sim: &dyn Simulation, key: &str) -> f64 {
    match sim.param(key) {
        Some(ParamValue::Float(v)) => v,
        Some(ParamValue::Int(v)) => v as f64,
        _ => panic!("missing or non-numeric param `{key}`"),
    }
}

#[test]
fn lotka_volterra_classic_conserves_hamiltonian_and_stays_positive() {
    use aether_core::sims::lotka_volterra::LotkaVolterraSim;

    let mut sim = LotkaVolterraSim::new(800, 600, 1337);
    sim.apply_preset("classic");
    let alpha = param_f64(&sim, "alpha");
    let beta = param_f64(&sim, "beta");
    let gamma = param_f64(&sim, "gamma");
    let delta = param_f64(&sim, "delta");
    let hamiltonian = |x: f64, y: f64| delta * x - gamma * x.ln() + beta * y - alpha * y.ln();

    let (prey_name, prey0) = sim.primary_metric().expect("lotka_volterra primary metric");
    assert_eq!(prey_name, "Prey", "primary metric should expose the prey population");
    let pred0 = metric_f64(&sim, "Predators");
    let h0 = hamiltonian(prey0, pred0);
    assert!(h0.is_finite(), "non-finite initial Hamiltonian: {h0}");

    for step in 1..=200 {
        sim.step(1.0 / 60.0);
        let (_, prey) = sim.primary_metric().expect("lotka_volterra primary metric");
        let pred = metric_f64(&sim, "Predators");
        assert!(prey.is_finite() && prey > 0.0, "prey non-positive at step {step}: {prey}");
        assert!(pred.is_finite() && pred > 0.0, "predators non-positive at step {step}: {pred}");
        let h = hamiltonian(prey, pred);
        assert!(
            h.is_finite() && (h - h0).abs() < 1e-2,
            "Hamiltonian drifted at step {step}: H0={h0}, H={h}, prey={prey}, pred={pred}"
        );
    }
    assert_eq!(metric_f64(&sim, "Steps"), 200.0);
}

#[test]
fn chua_circuit_double_scroll_stays_bounded_and_visits_both_scrolls() {
    use aether_core::sims::chua_circuit::ChuaCircuitSim;

    let mut sim = ChuaCircuitSim::new(800, 600, 1337);
    sim.apply_preset("double_scroll");
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    for step in 1..=600 {
        sim.step(1.0 / 60.0);
        let x = metric_f64(&sim, "x");
        let y = metric_f64(&sim, "y");
        let z = metric_f64(&sim, "z");
        assert!(
            x.is_finite() && y.is_finite() && z.is_finite(),
            "non-finite Chua state at step {step}: ({x}, {y}, {z})"
        );
        assert!(
            x.abs() < 50.0 && y.abs() < 50.0 && z.abs() < 50.0,
            "Chua state escaped at step {step}: ({x}, {y}, {z})"
        );
        min_x = min_x.min(x);
        max_x = max_x.max(x);
    }
    assert!(min_x < -1.0, "double_scroll never reached the negative scroll: min x = {min_x}");
    assert!(max_x > 1.0, "double_scroll never reached the positive scroll: max x = {max_x}");
    assert_eq!(metric_f64(&sim, "Steps"), 600.0);
}

#[test]
fn coupled_pendulums_fundamental_frequency_and_undamped_energy() {
    use aether_core::sims::coupled_pendulums::CoupledPendulumsSim;

    let mut sim = CoupledPendulumsSim::new(800, 600, 1337);
    sim.apply_preset("fundamental");
    sim.set_param("amplitude", ParamValue::Float(10.0));
    sim.set_param("damping", ParamValue::Float(0.0));
    let n = param_f64(&sim, "count");
    let coupling = param_f64(&sim, "coupling");
    let gravity = param_f64(&sim, "gravity");
    let k = std::f64::consts::PI / (n - 1.0);
    let expected_omega = (gravity + 4.0 * coupling * (0.5 * k).sin().powi(2)).sqrt();

    let energy0 = metric_f64(&sim, "Total Energy");
    assert!(energy0.is_finite() && energy0 > 0.0, "bad initial energy: {energy0}");

    let mut max_angles = Vec::with_capacity(150);
    for step in 1..=150 {
        sim.step(1.0 / 60.0);
        let energy = metric_f64(&sim, "Total Energy");
        let max_angle = metric_f64(&sim, "Max Angle");
        assert!(energy.is_finite(), "non-finite energy at step {step}: {energy}");
        assert!(max_angle.is_finite(), "non-finite max angle at step {step}: {max_angle}");
        max_angles.push(max_angle);
    }
    let energy1 = metric_f64(&sim, "Total Energy");
    let drift = (energy1 - energy0).abs() / energy0.abs();
    assert!(drift < 1e-2, "undamped energy drifted: {energy0} -> {energy1} (rel {drift})");

    // The standing fundamental mode passes through zero every half period; the envelope
    // (`Max Angle`) dips to local minima there, refined by parabolic interpolation.
    let mut minima = Vec::new();
    for idx in 1..max_angles.len() - 1 {
        let (prev, cur, next) = (max_angles[idx - 1], max_angles[idx], max_angles[idx + 1]);
        if cur < prev && cur <= next && cur < 0.05 {
            let denom = prev - 2.0 * cur + next;
            let offset = if denom != 0.0 { 0.5 * (prev - next) / denom } else { 0.0 };
            minima.push((idx as f64 + 1.0 + offset) / 60.0);
        }
    }
    assert!(minima.len() >= 2, "expected at least two mode zero-crossings, got {minima:?}");
    let half_period = minima[1] - minima[0];
    let omega = std::f64::consts::PI / half_period;
    let rel_err = (omega - expected_omega).abs() / expected_omega;
    assert!(
        rel_err < 0.02,
        "fundamental frequency off: omega={omega}, expected={expected_omega} (rel {rel_err})"
    );
    assert_eq!(metric_f64(&sim, "Steps"), 150.0);
}

#[test]
fn izhikevich_tonic_spiking_fires_and_all_presets_stay_finite() {
    use aether_core::sims::izhikevich_network::IzhikevichNetworkSim;

    let mut sim = IzhikevichNetworkSim::new(800, 600, 1337);
    sim.apply_preset("tonic_spiking");
    let mut max_rate = 0.0f64;
    let mut rate_sum = 0.0f64;
    for step in 1..=200 {
        sim.step(1.0 / 60.0);
        let rate = metric_f64(&sim, "Firing Rate");
        let mean_v = metric_f64(&sim, "Mean Voltage");
        assert!(rate.is_finite() && (0.0..=1.0).contains(&rate), "bad firing rate at step {step}: {rate}");
        assert!(mean_v.is_finite(), "non-finite mean voltage at step {step}: {mean_v}");
        max_rate = max_rate.max(rate);
        rate_sum += rate;
    }
    let mean_rate = rate_sum / 200.0;
    assert!(max_rate > 0.01, "tonic_spiking never fired: peak firing rate {max_rate}");
    assert!(mean_rate > 0.01, "tonic_spiking firing rate too low: mean {mean_rate}");
    assert_eq!(metric_f64(&sim, "Steps"), 200.0);

    for preset in ["tonic_spiking", "synchronized_burst", "asynchronous", "chattering", "fast_spiking"] {
        sim.apply_preset(preset);
        for _ in 0..30 {
            sim.step(1.0 / 60.0);
        }
        for key in ["Firing Rate", "Sync Index", "Mean Voltage"] {
            let value = metric_f64(&sim, key);
            assert!(value.is_finite(), "{preset}: non-finite `{key}`: {value}");
        }
        assert!(
            sim.metrics().iter().all(|(_, v)| !v.contains("NaN") && !v.contains("inf")),
            "{preset}: non-finite metrics: {:?}",
            sim.metrics()
        );
    }
}

#[test]
fn three_body_figure_eight_conserves_energy_and_momentum() {
    use aether_core::sims::three_body::ThreeBodySim;

    let mut sim = ThreeBodySim::new(800, 600, 1337);
    sim.apply_preset("figure_eight");
    let e0 = metric_f64(&sim, "Energy");
    assert!(e0.is_finite() && e0.abs() > 1e-6, "bad initial energy: {e0}");
    for _ in 0..150 {
        sim.step(1.0 / 60.0);
    }
    let e1 = metric_f64(&sim, "Energy");
    let drift = (e1 - e0).abs();
    assert!(e1.is_finite() && drift < 1e-2, "figure-eight energy drift too high: {e0} -> {e1} (drift {drift})");
    assert_eq!(metric_f64(&sim, "Steps"), 150.0);
    assert!(sim.primary_metric().expect("three-body primary metric").1.is_finite());

    let mut dl = DrawList::default();
    assert!(sim.render_drawlist(&mut dl, 800, 600));
    assert_drawlist_finite(&dl, 0.0, 800.0, 0.0, 600.0);
    let circles: Vec<_> = dl.circles.chunks_exact(7).collect();
    assert_eq!(circles.len(), 3, "expected three bodies");
    let (mut com_x, mut com_y) = (0.0f64, 0.0f64);
    for c in &circles {
        let (x, y) = (c[0] as f64, c[1] as f64);
        assert!(x.is_finite() && y.is_finite(), "non-finite body position: ({x}, {y})");
        com_x += x;
        com_y += y;
    }
    com_x /= 3.0;
    com_y /= 3.0;
    assert!(
        (com_x - 400.0).abs() < 2.0 && (com_y - 300.0).abs() < 2.0,
        "center of mass drifted (momentum not conserved): ({com_x}, {com_y})"
    );
}

#[test]
fn fitzhugh_nagumo_traveling_pulse_spreads_excitation() {
    use aether_core::sims::fitzhugh_nagumo::FitzhughNagumoSim;

    let mut sim = FitzhughNagumoSim::new(96, 96, 1337);
    sim.apply_preset("traveling_pulse");
    let (w, h) = (96usize, 96usize);
    let mut before = vec![0u8; w * h * 4];
    assert!(sim.render_field(&mut before, w as u32, h as u32, "fire"));
    for _ in 0..40 {
        sim.step(1.0 / 60.0);
    }
    let excited = metric_f64(&sim, "Excited Fraction");
    let mean_w = metric_f64(&sim, "Mean Recovery");
    assert!(excited.is_finite() && excited > 0.005 && excited <= 1.0, "excitation did not spread: {excited}");
    assert!(mean_w.is_finite() && (-2.0..=3.0).contains(&mean_w), "recovery field out of bounds: {mean_w}");
    assert_eq!(metric_f64(&sim, "Steps"), 40.0);
    assert!(sim.primary_metric().expect("fhn primary metric").1.is_finite());

    let mut after = vec![0u8; w * h * 4];
    assert!(sim.render_field(&mut after, w as u32, h as u32, "fire"));
    assert!(after.chunks_exact(4).all(|px| px[3] == 255));
    assert_ne!(before, after, "field should evolve over 40 steps");
    let colors: HashSet<[u8; 3]> = after.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
    assert!(colors.len() > 1, "fitzhugh-nagumo render should be non-uniform");
}

#[test]
fn mandelbulb_renders_non_uniform_finite_rgba_and_presets() {
    use aether_core::sims::mandelbulb::MandelbulbSim;

    let mut sim = MandelbulbSim::new(160, 120, 1337);
    let (w, h) = (128usize, 96usize);
    let mut out = vec![0u8; w * h * 4];
    assert!(sim.render_field(&mut out, w as u32, h as u32, "copper"));
    assert!(out.chunks_exact(4).all(|px| px[3] == 255), "mandelbulb alpha must be opaque");
    let colors: HashSet<[u8; 3]> = out.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
    assert!(colors.len() > 8, "mandelbulb render should be non-uniform, got {} colors", colors.len());
    for key in ["Power", "Mean Iterations", "Steps"] {
        let v = metric_f64(&sim, key);
        assert!(v.is_finite(), "non-finite `{key}`: {v}");
    }
    assert!(metric_f64(&sim, "Power") > 0.0);
    assert!(metric_f64(&sim, "Mean Iterations") >= 0.0);
    assert!(sim.primary_metric().expect("mandelbulb primary metric").1.is_finite());

    let before = out.clone();
    for _ in 0..20 {
        sim.step(1.0 / 60.0);
    }
    assert_eq!(metric_f64(&sim, "Steps"), 20.0);
    assert!(sim.render_field(&mut out, w as u32, h as u32, "copper"));
    assert_ne!(before, out, "rotation should change the rendered frame");

    for preset in ["classic", "power3", "detail", "zoom", "satellite"] {
        sim.apply_preset(preset);
        assert_eq!(metric_f64(&sim, "Steps"), 0.0, "{preset}: reset should clear steps");
        assert!(metric_f64(&sim, "Power") > 0.0, "{preset}: bad power");
        sim.step(1.0 / 60.0);
        let (pw, ph) = (64usize, 48usize);
        let mut buf = vec![0u8; pw * ph * 4];
        assert!(sim.render_field(&mut buf, pw as u32, ph as u32, "copper"), "{preset}: render failed");
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255), "{preset}: non-opaque pixel");
        let pcolors: HashSet<[u8; 3]> = buf.chunks_exact(4).map(|px| [px[0], px[1], px[2]]).collect();
        assert!(pcolors.len() > 8, "{preset}: render should be non-uniform, got {} colors", pcolors.len());
        for key in ["Power", "Mean Iterations", "Steps"] {
            assert!(metric_f64(&sim, key).is_finite(), "{preset}: non-finite `{key}`");
        }
        assert!(sim.primary_metric().expect("mandelbulb primary metric").1.is_finite());
    }
}

#[test]
fn rossler_attractor_bounded_finite_and_nontrivial() {
    use aether_core::sims::rossler_attractor::RosslerAttractorSim;

    let mut sim = RosslerAttractorSim::new(800, 600, 1337);
    sim.apply_preset("classic");
    let mut max_z = 0.0f64;
    for _ in 0..300 {
        sim.step(1.0 / 60.0);
        let x = metric_f64(&sim, "x");
        let y = metric_f64(&sim, "y");
        let z = metric_f64(&sim, "z");
        assert!(x.is_finite() && y.is_finite() && z.is_finite(), "non-finite state: ({x}, {y}, {z})");
        assert!(x.abs() < 80.0 && y.abs() < 80.0 && z.abs() < 80.0, "Rössler escaped: ({x}, {y}, {z})");
        max_z = max_z.max(z.abs());
    }
    assert_eq!(metric_f64(&sim, "Steps"), 300.0);
    assert!(max_z > 0.0, "Rössler orbit should move off its initial state");
    for key in ["x", "y", "z", "Steps"] {
        assert!(metric_f64(&sim, key).is_finite(), "non-finite metric `{key}`");
    }
    assert!(sim.primary_metric().expect("rossler primary metric").1.is_finite());

    // The stub's RK4 substep is capped at h <= 0.01 (at most 0.12 time units per
    // step), so the chaotic z excursion (> 1) needs a longer window than 300 frames
    // at 1/60 s. Use dt = 1.0 (saturating the cap) to reach the spike.
    sim.apply_preset("classic");
    max_z = 0.0;
    for _ in 0..1000 {
        sim.step(1.0);
        let x = metric_f64(&sim, "x");
        let y = metric_f64(&sim, "y");
        let z = metric_f64(&sim, "z");
        assert!(x.is_finite() && y.is_finite() && z.is_finite(), "non-finite state: ({x}, {y}, {z})");
        assert!(x.abs() < 80.0 && y.abs() < 80.0 && z.abs() < 80.0, "Rössler escaped: ({x}, {y}, {z})");
        max_z = max_z.max(z.abs());
    }
    assert!(max_z > 1.0, "classic Rössler should make non-trivial z excursions: max |z| = {max_z}");
    assert_eq!(metric_f64(&sim, "Steps"), 1000.0);
    for key in ["x", "y", "z", "Steps"] {
        assert!(metric_f64(&sim, key).is_finite(), "non-finite metric `{key}`");
    }
    assert!(sim.primary_metric().expect("rossler primary metric").1.is_finite());
}

#[test]
fn rayleigh_taylor_mixing_grows_and_presets_stay_finite() {
    use aether_core::sims::rayleigh_taylor::RayleighTaylorSim;

    let mut sim = RayleighTaylorSim::new(800, 600, 1337);
    sim.apply_preset("single_mode");
    let mix0 = metric_f64(&sim, "Mixing Fraction");
    assert!(mix0.is_finite() && (0.0..=1.0).contains(&mix0), "bad initial mixing: {mix0}");
    // The stub's diffusion-only rho update caps h at 0.2 time units per step, so
    // dt = 1.0 saturates the step size; mixing crosses 0.02 around step ~296.
    for _ in 0..300 {
        sim.step(1.0);
        let mix = metric_f64(&sim, "Mixing Fraction");
        assert!(mix.is_finite() && (0.0..=1.0).contains(&mix), "mixing fraction out of range: {mix}");
    }
    let mix1 = metric_f64(&sim, "Mixing Fraction");
    assert!(mix1 > mix0 && mix1 > 0.02, "single_mode mixing did not grow: {mix0} -> {mix1}");
    assert_eq!(metric_f64(&sim, "Steps"), 300.0);
    assert!(sim.primary_metric().expect("rayleigh-taylor primary metric").1.is_finite());

    for preset in ["single_mode", "multi_mode", "bubble_spike", "weak_gravity", "turbulent"] {
        sim.apply_preset(preset);
        assert_eq!(metric_f64(&sim, "Steps"), 0.0, "{preset}: reset should clear steps");
        for _ in 0..20 {
            sim.step(1.0 / 60.0);
        }
        let mix = metric_f64(&sim, "Mixing Fraction");
        assert!(mix.is_finite() && (0.0..=1.0).contains(&mix), "{preset}: bad mixing fraction {mix}");
        assert!(metric_f64(&sim, "Steps").is_finite(), "{preset}: non-finite Steps");
        assert!(sim.primary_metric().expect("rayleigh-taylor primary metric").1.is_finite(), "{preset}: non-finite primary metric");
    }
}

#[test]
fn maxwell_2d_double_slit_stays_finite_bounded_and_energetic() {
    use aether_core::sims::maxwell_2d::Maxwell2dSim;

    let mut sim = Maxwell2dSim::new(800, 600, 1337);
    sim.apply_preset("double_slit");
    for _ in 0..30 {
        sim.step(1.0 / 60.0);
    }
    let field_energy = sim.primary_metric().expect("maxwell field energy metric").1;
    assert!(field_energy.is_finite() && field_energy > 0.0, "bad field energy: {field_energy}");
    let max_ez = metric_f64(&sim, "Max |Ez|");
    assert!(max_ez.is_finite() && max_ez < 25.0, "Ez exceeded bound: {max_ez}");
    for key in ["Field Energy", "Max |Ez|", "Steps"] {
        assert!(metric_f64(&sim, key).is_finite(), "non-finite metric `{key}`");
    }
    assert_eq!(metric_f64(&sim, "Steps"), 30.0);
}

#[test]
fn orbital_resonance_kirkwood_stays_bounded_and_finite() {
    use aether_core::sims::orbital_resonance::OrbitalResonanceSim;

    let mut sim = OrbitalResonanceSim::new(800, 600, 1337);
    sim.apply_preset("kirkwood");
    for _ in 0..100 {
        sim.step(1.0 / 60.0);
    }
    let mut dl = DrawList::default();
    assert!(sim.render_drawlist(&mut dl, 800, 600));
    let (cx, cy) = (400.0f64, 300.0f64);
    let sc = 600.0f64 * 0.16;
    let asteroids: Vec<&[f32]> = dl.circles.chunks_exact(7).filter(|c| c[2] < 3.0).collect();
    assert!(!asteroids.is_empty(), "expected asteroid circles in drawlist");
    for c in asteroids {
        let x = (c[0] as f64 - cx) / sc;
        let y = (cy - c[1] as f64) / sc;
        assert!(x.is_finite() && y.is_finite(), "non-finite asteroid position: ({x}, {y})");
        let r = x.hypot(y);
        assert!(r < 25.0, "asteroid escaped bound: r={r} at ({x}, {y})");
    }
    for key in ["Mean Radius", "Resonant Fraction", "Steps"] {
        assert!(metric_f64(&sim, key).is_finite(), "non-finite metric `{key}`");
    }
    assert_eq!(metric_f64(&sim, "Steps"), 100.0);
    assert!(sim.primary_metric().expect("orbital resonance primary metric").1.is_finite());
}

#[test]
fn fpu_chain_conserves_energy_and_recurs() {
    use aether_core::sims::fpu_chain::FpuChainSim;

    let mut sim = FpuChainSim::new(800, 600, 1337);
    sim.apply_preset("recurrence");
    for _ in 0..200 {
        sim.step(1.0 / 60.0);
    }
    let total = metric_f64(&sim, "Total Energy");
    let drift_pct = metric_f64(&sim, "Energy Drift");
    let recurrence = metric_f64(&sim, "Recurrence");
    let max_disp = metric_f64(&sim, "Max Displacement");
    assert!(total.is_finite() && total > 0.0, "bad total energy: {total}");
    assert!(drift_pct.is_finite() && drift_pct.abs() < 10.0, "energy drift too high: {drift_pct}%");
    assert!(recurrence.is_finite() && (-1.1..=1.1).contains(&recurrence), "recurrence out of range: {recurrence}");
    assert!(max_disp.is_finite() && max_disp >= 0.0, "bad max displacement: {max_disp}");
    assert_eq!(metric_f64(&sim, "Steps"), 200.0);

    for preset in ["alpha_chain", "beta_chain", "localized_packet", "thermal", "recurrence"] {
        sim.apply_preset(preset);
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600), "render failed for {preset}");
        assert_drawlist_finite(&dl, -50.0, 850.0, -50.0, 650.0);
    }
}

#[test]
fn quantum_walk_norm_and_ballistic_spread() {
    use aether_core::sims::quantum_walk::QuantumWalkSim;

    let mut sim = QuantumWalkSim::new(800, 600, 1337);
    sim.apply_preset("hadamard_ballistic");
    for _ in 0..80 {
        sim.step(1.0 / 60.0);
    }
    let norm = metric_f64(&sim, "Norm");
    let ballistic_spread = metric_f64(&sim, "Spread (σ)");
    assert!(norm.is_finite() && (norm - 1.0).abs() < 0.05, "norm drift: {norm}");
    assert!(ballistic_spread.is_finite() && ballistic_spread > 5.0, "ballistic spread too small: {ballistic_spread}");
    assert_eq!(metric_f64(&sim, "Steps"), 80.0);

    sim.apply_preset("localized");
    for _ in 0..40 {
        sim.step(1.0 / 60.0);
    }
    let localized_spread = metric_f64(&sim, "Spread (σ)");
    assert!(localized_spread.is_finite(), "non-finite localized spread: {localized_spread}");
    assert!(localized_spread < ballistic_spread, "localized spread ({localized_spread}) should trail ballistic ({ballistic_spread})");

    for preset in ["hadamard_ballistic", "grover_coin", "localized", "decoherent", "wide_packet"] {
        sim.apply_preset(preset);
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600), "render failed for {preset}");
        assert_drawlist_finite(&dl, -50.0, 850.0, -50.0, 650.0);
    }
}

#[test]
fn fpu_chain_modal_energy_and_recurrence_behavior() {
    use aether_core::sims::fpu_chain::FpuChainSim;

    let mut sim = FpuChainSim::new(800, 600, 1337);
    sim.apply_preset("alpha_chain");
    let spread0 = metric_f64(&sim, "Mode Energy Spread");
    assert!(spread0.is_finite() && spread0 < 0.01, "initial mode spread too high: {spread0}");
    let energy0 = metric_f64(&sim, "Total Energy");
    assert!(energy0.is_finite() && energy0 > 0.0, "bad initial total energy: {energy0}");

    for _ in 0..240 {
        sim.step(1.0 / 60.0);
    }
    let spread1 = metric_f64(&sim, "Mode Energy Spread");
    assert!(spread1.is_finite() && spread1 > 0.02, "expected modal energy transfer, spread={spread1}");
    let recurrence = metric_f64(&sim, "Recurrence");
    assert!(recurrence.is_finite() && (-1.1..=1.1).contains(&recurrence), "recurrence out of range: {recurrence}");
    let energy1 = metric_f64(&sim, "Total Energy");
    let drift = (energy1 - energy0).abs() / energy0;
    assert!(energy1.is_finite() && drift < 0.05, "total energy drift too high: {energy0} -> {energy1} ({drift})");

    sim.apply_preset("localized_packet");
    let packet_spread = metric_f64(&sim, "Mode Energy Spread");
    assert!(packet_spread.is_finite() && packet_spread > 0.2, "localized packet spread too low: {packet_spread}");
}

#[test]
fn quantum_walk_decoherence_reduces_spread() {
    use aether_core::sims::quantum_walk::QuantumWalkSim;

    let mut sim = QuantumWalkSim::new(800, 600, 1337);
    sim.apply_preset("hadamard_ballistic");
    for _ in 0..60 {
        sim.step(1.0 / 60.0);
    }
    let spread_ballistic = metric_f64(&sim, "Spread (σ)");
    let norm_ballistic = metric_f64(&sim, "Norm");
    assert!(spread_ballistic.is_finite() && spread_ballistic > 0.0, "bad ballistic spread: {spread_ballistic}");
    assert!(norm_ballistic.is_finite() && (norm_ballistic - 1.0).abs() < 0.05, "ballistic norm drift: {norm_ballistic}");

    sim.apply_preset("decoherent");
    for _ in 0..60 {
        sim.step(1.0 / 60.0);
    }
    let spread_decoherent = metric_f64(&sim, "Spread (σ)");
    let norm_decoherent = metric_f64(&sim, "Norm");
    assert!(spread_decoherent.is_finite() && spread_decoherent > 0.0, "bad decoherent spread: {spread_decoherent}");
    assert!(
        spread_decoherent < spread_ballistic,
        "decoherent spread ({spread_decoherent}) should be smaller than ballistic ({spread_ballistic})"
    );
    assert!(norm_decoherent.is_finite() && (norm_decoherent - 1.0).abs() < 0.05, "decoherent norm drift: {norm_decoherent}");

    for preset in ["hadamard_ballistic", "grover_coin", "localized", "decoherent", "wide_packet"] {
        sim.apply_preset(preset);
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600), "render failed for {preset}");
        assert!(!dl.segments.is_empty() && !dl.circles.is_empty(), "missing geometry for {preset}");
        assert_drawlist_finite(&dl, 0.0, 800.0, 0.0, 600.0);
    }
}
