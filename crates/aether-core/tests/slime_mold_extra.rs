//! Integration tests for the public API of `SlimeMoldSim`.

use aether_core::engine::{ParamKind, ParamValue, PointerKind};
use aether_core::sims::slime_mold::SlimeMoldSim;
use aether_core::Simulation;

fn assert_metrics_finite(sim: &SlimeMoldSim) {
    let metrics = sim.metrics();
    assert!(!metrics.is_empty(), "metrics should not be empty");
    for (name, value) in &metrics {
        assert!(
            !value.contains("NaN") && !value.contains("inf") && !value.contains("Infinity"),
            "metric {name:?} is not finite: {value:?}"
        );
    }
    if let Some((name, value)) = sim.primary_metric() {
        assert!(value.is_finite(), "primary metric {name:?} is not finite: {value}");
    }
}

fn metric_value(sim: &SlimeMoldSim, key: &str) -> Option<String> {
    sim.metrics()
        .into_iter()
        .find(|(name, _)| name.as_str() == key)
        .map(|(_, value)| value)
}

fn behavior_mode(sim: &SlimeMoldSim) -> String {
    sim.param("behavior_mode")
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

#[test]
fn pointer_food_and_repellent_modify_fields_and_metrics_stay_finite() {
    let mut sim = SlimeMoldSim::new(800, 600, 7);
    sim.apply_preset("foraging_network");

    let mut before = vec![0u8; 160 * 120 * 4];
    assert!(sim.render_field(&mut before, 160, 120, "copper"));

    // Stamp food at an empty spot (grid cell ~ (80, 60)).
    sim.pointer(PointerKind::Down, 400.0, 300.0, 1);
    let mut after_food = vec![0u8; 160 * 120 * 4];
    assert!(sim.render_field(&mut after_food, 160, 120, "copper"));
    assert_ne!(
        after_food, before,
        "food pointer should modify the rendered field"
    );

    // Stamp repellent on the same spot: food contributes 1.6, repellent subtracts 0.7.
    sim.pointer(PointerKind::Down, 400.0, 300.0, 2);
    let mut after_repel = vec![0u8; 160 * 120 * 4];
    assert!(sim.render_field(&mut after_repel, 160, 120, "copper"));
    assert_ne!(
        after_repel, after_food,
        "repellent pointer should modify the rendered field"
    );

    for _ in 0..10 {
        sim.step(1.0 / 60.0);
        assert_metrics_finite(&sim);
    }
}

#[test]
fn param_roundtrip_for_all_twelve_controls() {
    let mut sim = SlimeMoldSim::new(800, 600, 1337);
    let controls = sim.meta().controls;
    assert_eq!(controls.len(), 12, "slime mold should expose 12 controls");

    let mut seen = Vec::new();
    for spec in controls {
        seen.push(spec.key);
        match spec.kind {
            ParamKind::Select => {
                let opt = spec
                    .options
                    .last()
                    .expect("select control should have options")
                    .value;
                sim.set_param(spec.key, ParamValue::Str(opt.to_string()));
                let got = sim
                    .param(spec.key)
                    .and_then(|v| v.as_str().map(str::to_string));
                assert_eq!(
                    got.as_deref(),
                    Some(opt),
                    "select roundtrip failed for {}",
                    spec.key
                );
            }
            _ => {
                // Midpoint is exact for every numeric control, including the
                // integer-valued `agents` (4250) and `seed` (5000).
                let value = 0.5 * (spec.min + spec.max);
                sim.set_param(spec.key, ParamValue::Float(value));
                let got = sim
                    .param(spec.key)
                    .and_then(|v| v.as_f64())
                    .unwrap_or_else(|| panic!("param({}) returned no float", spec.key));
                assert!(
                    (got - value).abs() < 1e-9,
                    "roundtrip failed for {}: set {value}, got {got}",
                    spec.key
                );
            }
        }
    }

    assert_eq!(seen.len(), 12);
    for key in [
        "behavior_mode",
        "agents",
        "sensor_angle_deg",
        "sensor_offset",
        "turn_angle_deg",
        "decay",
        "diffusion",
        "flow_gamma",
        "mortality",
        "stimulus_period",
        "time_scale",
        "seed",
    ] {
        assert!(seen.contains(&key), "missing control {key}");
        assert!(sim.param(key).is_some(), "param({key}) should be Some");
    }
    assert!(sim.param("not_a_real_param").is_none());
}

#[test]
fn behavior_mode_switching_resets_cleanly_with_finite_metrics() {
    let mut sim = SlimeMoldSim::new(800, 600, 21);
    let expected_primary = [
        ("foraging", "Trail Mass"),
        ("maze", "Active Veins"),
        ("streaming", "Mean Flow"),
        ("memory", "Habituation"),
    ];

    // Cycle twice so every mode is entered from a previously stepped mode.
    for _round in 0..2 {
        for (mode, primary_name) in expected_primary {
            sim.set_param("behavior_mode", ParamValue::Str(mode.to_string()));

            assert_eq!(
                behavior_mode(&sim),
                mode,
                "behavior_mode should switch to {mode}"
            );
            assert_eq!(
                metric_value(&sim, "Mode").as_deref(),
                Some(mode),
                "Mode metric should report {mode}"
            );
            assert_eq!(
                metric_value(&sim, "Steps").as_deref(),
                Some("0"),
                "switching to {mode} should reset step count"
            );
            assert_metrics_finite(&sim);

            let (name, value) = sim.primary_metric().expect("primary metric should exist");
            assert_eq!(name, primary_name, "unexpected primary metric for {mode}");
            assert!(value.is_finite(), "primary metric for {mode} should be finite");

            for _ in 0..8 {
                sim.step(1.0 / 60.0);
                assert_metrics_finite(&sim);
            }
            assert_eq!(
                metric_value(&sim, "Steps").as_deref(),
                Some("8"),
                "stepping should advance step count in {mode}"
            );
        }
    }

    // Unknown mode names fall back to foraging.
    sim.set_param("behavior_mode", ParamValue::Str("nonexistent".to_string()));
    assert_eq!(behavior_mode(&sim), "foraging");
    assert_metrics_finite(&sim);
}

#[test]
fn determinism_same_seed_matches_and_different_seed_changes_foraging_trail_mass() {
    let mut a = SlimeMoldSim::new(800, 600, 1234);
    let mut b = SlimeMoldSim::new(800, 600, 1234);
    let mut c = SlimeMoldSim::new(800, 600, 4321);
    a.apply_preset("foraging_network");
    b.apply_preset("foraging_network");
    c.apply_preset("foraging_network");

    for _ in 0..25 {
        a.step(1.0 / 60.0);
        b.step(1.0 / 60.0);
        c.step(1.0 / 60.0);
    }

    assert_eq!(
        a.metrics(),
        b.metrics(),
        "same seed and preset should produce identical metrics"
    );
    assert_eq!(
        a.primary_metric(),
        b.primary_metric(),
        "same seed and preset should produce identical primary metric"
    );

    let (name_a, mass_a) = a.primary_metric().expect("foraging primary metric");
    let (name_c, mass_c) = c.primary_metric().expect("foraging primary metric");
    assert_eq!(name_a, "Trail Mass");
    assert_eq!(name_c, "Trail Mass");
    assert!(mass_a.is_finite() && mass_c.is_finite());
    assert!(mass_a > 0.0 && mass_c > 0.0);
    assert_ne!(
        mass_a, mass_c,
        "different seeds should produce different trail mass (a={mass_a}, c={mass_c})"
    );
}
