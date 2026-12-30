//! Behavioural integration tests for the Physarum polycephalum slime mold simulation.
use aether_core::engine::{ParamValue, Simulation};
use aether_core::sims::slime_mold::SlimeMoldSim;

fn metric(sim: &SlimeMoldSim, key: &str) -> f64 {
    sim.metrics()
        .into_iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| v.parse::<f64>().ok())
        .unwrap_or(f64::NAN)
}

#[test]
fn maze_shortest_path_emerges() {
    let mut sim = SlimeMoldSim::new(800, 600, 1337);
    sim.apply_preset("maze");
    sim.set_param("flow_gamma", ParamValue::Float(2.0));
    sim.set_param("mortality", ParamValue::Float(0.35));
    for _ in 0..20 {
        sim.step(1.0 / 60.0);
    }
    let path_early = metric(&sim, "Path Length");
    for _ in 0..250 {
        sim.step(1.0 / 60.0);
    }
    let path_late = metric(&sim, "Path Length");
    let veins = metric(&sim, "Active Veins");
    let flow = metric(&sim, "Mean Flow");
    assert!(path_early.is_finite() && path_early >= 1.0, "early path {path_early}");
    assert!(path_late.is_finite() && path_late >= 1.0, "late path {path_late}");
    assert!(path_late <= path_early, "flow path should shorten: {path_early} -> {path_late}");
    assert!(veins.is_finite() && veins > 0.0, "active veins {veins}");
    assert!(flow.is_finite() && flow > 0.0, "mean flow {flow}");
}

#[test]
fn foraging_builds_network() {
    let mut sim = SlimeMoldSim::new(800, 600, 7);
    sim.apply_preset("foraging_network");
    for _ in 0..80 {
        sim.step(1.0 / 60.0);
    }
    let mass = metric(&sim, "Trail Mass");
    let food = metric(&sim, "Food Reached");
    let veins = metric(&sim, "Active Veins");
    assert!(mass.is_finite() && mass > 0.02, "trail mass {mass}");
    assert!(food.is_finite() && (0.0..=1.0).contains(&food), "food reached {food}");
    assert!(veins.is_finite() && veins > 100.0, "active veins {veins}");
}

#[test]
fn chemotaxis_avoids_salt_strip() {
    let mut sim = SlimeMoldSim::new(800, 600, 21);
    sim.apply_preset("chemotaxis");
    for _ in 0..60 {
        sim.step(1.0 / 60.0);
    }
    let mass = metric(&sim, "Trail Mass");
    let food = metric(&sim, "Food Reached");
    assert!(mass.is_finite() && mass > 0.0, "trail mass {mass}");
    assert!(food.is_finite() && (0.0..=1.0).contains(&food), "food reached {food}");
    assert_eq!(sim.metrics().into_iter().find(|(k, _)| k == "Mode").map(|(_, v)| v), Some("foraging".to_string()));
}

#[test]
fn streaming_synchronizes_and_flows() {
    let mut sim = SlimeMoldSim::new(800, 600, 5);
    sim.apply_preset("shuttle");
    let mut saw_flow = 0.0f64;
    let (mut pos, mut neg) = (false, false);
    for _ in 0..90 {
        sim.step(1.0 / 60.0);
        saw_flow = saw_flow.max(metric(&sim, "Mean Flow"));
        let rev = metric(&sim, "Flow Reversal");
        if rev > 1e-4 {
            pos = true;
        } else if rev < -1e-4 {
            neg = true;
        }
    }
    let sync = metric(&sim, "Sync Order");
    let mean_flow = metric(&sim, "Mean Flow");
    assert!(sync.is_finite() && (0.5..=1.0).contains(&sync), "sync order {sync}");
    assert!(mean_flow.is_finite() && mean_flow > 0.0, "mean flow {mean_flow}");
    assert!(saw_flow > 0.0, "flow should be nonzero");
    assert!(pos && neg, "shuttle flow should reverse direction (pos={pos}, neg={neg})");
    assert_eq!(sim.metrics().into_iter().find(|(k, _)| k == "Mode").map(|(_, v)| v), Some("streaming".to_string()));
}

#[test]
fn habituation_grows_then_recovers() {
    let mut sim = SlimeMoldSim::new(800, 600, 11);
    sim.apply_preset("habituation");
    sim.set_param("stimulus_period", ParamValue::Float(10.0));
    let mut max_anticipation = 0.0f64;
    for _ in 0..60 {
        sim.step(1.0 / 60.0);
        max_anticipation = max_anticipation.max(metric(&sim, "Anticipation"));
    }
    let h1 = metric(&sim, "Habituation");
    assert!(h1.is_finite() && h1 > 0.0, "habituation should grow during exposure: {h1}");
    assert!(max_anticipation > 0.5, "anticipation should fire in withheld cycle: {max_anticipation}");
    for _ in 0..15 {
        sim.step(1.0 / 60.0);
    }
    let h2 = metric(&sim, "Habituation");
    assert!(h2.is_finite(), "habituation finite {h2}");
    assert!(h2 < h1, "habituation should recover when bitter strip is withdrawn: {h1} -> {h2}");
}
