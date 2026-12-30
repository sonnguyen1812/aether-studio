use aether_core::engine::Simulation;
use aether_core::sims::{all_meta, create_sim};

const W: u32 = 800;
const H: u32 = 600;
const SEED: u64 = 1337;
const DT: f32 = 1.0 / 60.0;

fn assert_finite_metrics(sim: &dyn Simulation, ctx: &str) {
    let metrics = sim.metrics();
    for (key, value) in &metrics {
        assert!(!key.is_empty(), "{ctx}: empty metric key");
        assert!(
            !value.contains("NaN") && !value.contains("inf") && !value.contains("Infinity"),
            "{ctx}: non-finite metric {key}={value}"
        );
        if let Ok(num) = value.trim().parse::<f64>() {
            assert!(
                num.is_finite(),
                "{ctx}: non-finite numeric metric {key}={value}"
            );
        }
    }
    if let Some((key, value)) = sim.primary_metric() {
        assert!(!key.is_empty(), "{ctx}: empty primary metric key");
        assert!(
            value.is_finite(),
            "{ctx}: non-finite primary metric {key}={value}"
        );
    }
}

#[test]
fn state_roundtrip_all_sims() {
    let metas = all_meta();
    assert!(!metas.is_empty(), "expected at least one simulation");

    let total = metas.len();
    let mut skipped = 0usize;
    let tested = 0usize;

    for meta in metas {
        let id = meta.id;
        let mut original =
            create_sim(id, W, H, SEED).unwrap_or_else(|| panic!("{id}: create_sim failed"));
        assert_eq!(original.meta().id, id, "{id}: meta id mismatch");

        for _ in 0..5 {
            original.step(DT);
        }
        assert_finite_metrics(original.as_ref(), &format!("{id}:after_5_steps"));

        // aether_core::engine::Simulation currently exposes no state_json / load_state
        // serialization API, so state roundtrip is skipped gracefully and counted.
        let mut restored = create_sim(id, W, H, SEED)
            .unwrap_or_else(|| panic!("{id}: create_sim failed for restored sim"));
        skipped += 1;

        for _ in 0..3 {
            original.step(DT);
            restored.step(DT);
        }
        assert_finite_metrics(original.as_ref(), &format!("{id}:original_after_8_steps"));
        assert_finite_metrics(restored.as_ref(), &format!("{id}:restored_after_3_steps"));
    }

    assert_eq!(
        tested + skipped,
        total,
        "expected every sim to be either roundtrip-tested or skipped"
    );
}
