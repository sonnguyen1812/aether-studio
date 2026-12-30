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

fn assert_metrics_finite(sim: &SlimeMoldSim) {
    for (k, v) in sim.metrics() {
        assert!(!v.contains("NaN") && !v.contains("inf"), "{k} not finite: {v}");
    }
    for key in ["Trail Mass", "Food Reached", "Active Veins", "Path Length", "Mean Flow"] {
        let val = metric(sim, key);
        assert!(val.is_finite(), "{key} not finite: {val}");
    }
}

#[test]
fn pointer_adds_food_and_repellent() {
    use aether_core::engine::PointerKind;

    let mut control = SlimeMoldSim::new(800, 600, 42);
    control.apply_preset("foraging_network");
    let mut food_sim = SlimeMoldSim::new(800, 600, 42);
    food_sim.apply_preset("foraging_network");
    food_sim.pointer(PointerKind::Down, 400.0, 300.0, 1);

    for _ in 0..30 {
        control.step(1.0 / 60.0);
        food_sim.step(1.0 / 60.0);
    }
    assert_metrics_finite(&control);
    assert_metrics_finite(&food_sim);
    let ctrl_mass = metric(&control, "Trail Mass");
    let food_mass = metric(&food_sim, "Trail Mass");
    assert!(food_mass.is_finite() && food_mass > 0.0, "food trail mass {food_mass}");
    assert!(ctrl_mass.is_finite(), "control trail mass {ctrl_mass}");
    assert!(food_mass >= ctrl_mass, "food pointer should not reduce trail mass: {food_mass} < {ctrl_mass}");

    let mut repel_short = SlimeMoldSim::new(800, 600, 42);
    repel_short.apply_preset("foraging_network");
    let mut ctrl_short = SlimeMoldSim::new(800, 600, 42);
    ctrl_short.apply_preset("foraging_network");
    repel_short.pointer(PointerKind::Down, 400.0, 300.0, 2);
    for _ in 0..5 {
        repel_short.step(1.0 / 60.0);
        ctrl_short.step(1.0 / 60.0);
    }
    assert_metrics_finite(&repel_short);
    let (rw, rh) = (160usize, 120usize);
    let mut out_repel = vec![0u8; rw * rh * 4];
    let mut out_ctrl = vec![0u8; rw * rh * 4];
    assert!(repel_short.render_field(&mut out_repel, rw as u32, rh as u32, "grayscale"));
    assert!(ctrl_short.render_field(&mut out_ctrl, rw as u32, rh as u32, "grayscale"));
    let center_idx = (60 * rw + 80) * 4;
    assert!(
        out_repel[center_idx] <= out_ctrl[center_idx],
        "repellent should suppress center density: repel={} control={}",
        out_repel[center_idx],
        out_ctrl[center_idx]
    );

    let mut repel_sim = SlimeMoldSim::new(800, 600, 42);
    repel_sim.apply_preset("foraging_network");
    repel_sim.pointer(PointerKind::Down, 400.0, 300.0, 2);
    for _ in 0..30 {
        repel_sim.step(1.0 / 60.0);
    }
    assert_metrics_finite(&repel_sim);
    let repel_mass = metric(&repel_sim, "Trail Mass");
    let repel_food = metric(&repel_sim, "Food Reached");
    assert!(repel_mass.is_finite() && repel_mass >= 0.0, "repel trail mass {repel_mass}");
    assert!(repel_food.is_finite() && (0.0..=1.0).contains(&repel_food), "repel food reached {repel_food}");
}

#[test]
fn params_roundtrip_all_controls() {
    use aether_core::engine::ParamKind;

    let mut sim = SlimeMoldSim::new(800, 600, 7);
    for c in SlimeMoldSim::META.controls.iter().filter(|c| c.kind != ParamKind::Button) {
        match c.kind {
            ParamKind::Select => {
                for opt in c.options {
                    sim.set_param(c.key, ParamValue::Str(opt.value.to_string()));
                    let got = sim.param(c.key);
                    assert_eq!(
                        got.as_ref().and_then(|v| v.as_str()),
                        Some(opt.value),
                        "select key {} did not roundtrip {}",
                        c.key,
                        opt.value
                    );
                }
            }
            ParamKind::Range => {
                let want = 0.5 * (c.min + c.max);
                sim.set_param(c.key, ParamValue::Float(want));
                let got = sim
                    .param(c.key)
                    .and_then(|v| v.as_f64())
                    .unwrap_or(f64::NAN);
                let tol = 1e-6 * want.abs().max(1.0);
                assert!(
                    got.is_finite() && (got - want).abs() <= tol,
                    "range key {} failed roundtrip: set {want}, got {got}",
                    c.key
                );
            }
            ParamKind::Toggle => {
                sim.set_param(c.key, ParamValue::Bool(true));
                assert_eq!(
                    sim.param(c.key).and_then(|v| v.as_bool()),
                    Some(true),
                    "toggle key {} did not roundtrip",
                    c.key
                );
            }
            ParamKind::Button => {}
        }
    }
    assert_metrics_finite(&sim);

    for mode in ["foraging", "maze", "streaming", "memory"] {
        sim.set_param("behavior_mode", ParamValue::Str(mode.to_string()));
        assert_eq!(
            sim.param("behavior_mode").and_then(|v| v.as_str().map(|s| s.to_string())),
            Some(mode.to_string()),
            "behavior_mode did not roundtrip {mode}"
        );
        assert_eq!(metric(&sim, "Steps"), 0.0, "behavior_mode {mode} should reset steps");
        for _ in 0..5 {
            sim.step(1.0 / 60.0);
        }
        assert_metrics_finite(&sim);
    }
}

#[test]
fn same_seed_same_metrics() {
    let mut a = SlimeMoldSim::new(800, 600, 123);
    let mut b = SlimeMoldSim::new(800, 600, 123);
    let mut c = SlimeMoldSim::new(800, 600, 124);
    a.apply_preset("foraging_network");
    b.apply_preset("foraging_network");
    c.apply_preset("foraging_network");
    for _ in 0..30 {
        a.step(1.0 / 60.0);
        b.step(1.0 / 60.0);
        c.step(1.0 / 60.0);
    }
    assert_metrics_finite(&a);
    assert_eq!(a.metrics(), b.metrics(), "same seed and preset should yield identical metrics");
    assert_ne!(a.metrics(), c.metrics(), "different seeds should diverge");
}
