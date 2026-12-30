use aether_core::engine::{DrawList, ParamKind, ParamValue, PointerKind, Simulation};
use aether_core::sims::{all_meta, create_sim};

const W: u32 = 320;
const H: u32 = 240;
const RW: u32 = W;
const RH: u32 = H;
const DT: f32 = 1.0 / 60.0;

fn assert_string_finite(s: &str, ctx: &str) {
    assert!(
        !s.contains("NaN") && !s.contains("inf") && !s.contains("Infinity"),
        "{ctx}: non-finite string {s:?}"
    );
}

fn assert_metrics_finite(sim: &dyn Simulation, ctx: &str) {
    for (key, val) in sim.metrics() {
        assert_string_finite(&key, ctx);
        assert_string_finite(&val, ctx);
    }
    if let Some((key, val)) = sim.primary_metric() {
        assert_string_finite(&key, ctx);
        assert!(val.is_finite(), "{ctx}: non-finite primary metric {key}={val}");
    }
}

fn check_render(sim: &mut dyn Simulation, meta_id: &str, colormap: &str) {
    let mut rgba = vec![0u8; (RW * RH * 4) as usize];
    let field_ok = sim.render_field(&mut rgba, RW, RH, colormap);
    if field_ok {
        assert_eq!(
            rgba.len(),
            (RW * RH * 4) as usize,
            "{meta_id}: render_field buffer length"
        );
        assert!(
            rgba.iter().any(|&b| b != 0),
            "{meta_id}: render_field buffer is all zero"
        );
    }

    let mut dl = DrawList::default();
    dl.clear([0.043, 0.055, 0.067]);
    let dl_ok = sim.render_drawlist(&mut dl, RW, RH);
    if dl_ok {
        assert!(
            !dl.segments.is_empty() || !dl.circles.is_empty(),
            "{meta_id}: render_drawlist returned empty drawlist"
        );
        assert!(
            dl.segments.iter().all(|v| v.is_finite()),
            "{meta_id}: non-finite segment in drawlist"
        );
        assert!(
            dl.circles.iter().all(|v| v.is_finite()),
            "{meta_id}: non-finite circle in drawlist"
        );
        assert!(
            dl.background.iter().all(|v| v.is_finite()),
            "{meta_id}: non-finite background in drawlist"
        );
        assert_eq!(dl.segments.len() % 8, 0, "{meta_id}: segment stride");
        assert_eq!(dl.circles.len() % 7, 0, "{meta_id}: circle stride");
    }

    assert!(
        field_ok || dl_ok,
        "{meta_id}: simulation supports neither render_field nor render_drawlist"
    );
}

#[test]
fn sim_invariants_across_all_sims() {
    for meta in all_meta() {
        let colormap = if meta.default_colormap.is_empty() {
            "copper"
        } else {
            meta.default_colormap
        };

        // 1) Create at 320x240 with seed 42, step 3x, verify metrics and primary metric.
        let mut sim = create_sim(meta.id, W, H, 42)
            .unwrap_or_else(|| panic!("{}: create_sim returned None", meta.id));
        assert_eq!(sim.meta().id, meta.id, "create_sim meta id mismatch");
        for _ in 0..3 {
            sim.step(DT);
        }
        assert_metrics_finite(sim.as_ref(), &format!("{}:default", meta.id));

        // 2) Render field and/or drawlist at 64x48.
        check_render(sim.as_mut(), meta.id, colormap);

        // Apply every preset (if any), step 3x, verify metrics remain finite.
        for preset in meta.presets {
            let ctx = format!("{}:preset:{}", meta.id, preset.id);
            let mut ps = create_sim(meta.id, W, H, 42)
                .unwrap_or_else(|| panic!("{ctx}: create_sim returned None"));
            ps.apply_preset(preset.id);
            for _ in 0..3 {
                ps.step(DT);
            }
            assert_metrics_finite(ps.as_ref(), &ctx);
        }

        // 3) Exercise every control across its parameter values.
        sim.reset();
        for control in meta.controls {
            match control.kind {
                ParamKind::Button => continue,
                ParamKind::Range => {
                    let mid = (control.min + control.max) * 0.5;
                    sim.set_param(control.key, ParamValue::Float(control.min));
                    sim.set_param(control.key, ParamValue::Float(control.max));
                    sim.set_param(control.key, ParamValue::Float(mid));
                }
                ParamKind::Select => {
                    for opt in control.options {
                        sim.set_param(control.key, ParamValue::Str(opt.value.to_string()));
                    }
                }
                ParamKind::Toggle => {
                    sim.set_param(control.key, ParamValue::Bool(true));
                    sim.set_param(control.key, ParamValue::Bool(false));
                }
            }
            sim.step(DT);
            assert_metrics_finite(
                sim.as_ref(),
                &format!("{}:control:{}", meta.id, control.key),
            );
        }

        // 4) Pointer events at center must not panic and metrics must stay finite.
        sim.reset();
        for (kind, buttons) in [
            (PointerKind::Down, 1),
            (PointerKind::Move, 1),
            (PointerKind::Up, 0),
            (PointerKind::Wheel, 1),
        ] {
            sim.pointer(kind, (W / 2) as f32, (H / 2) as f32, buttons);
            sim.step(DT);
            assert_metrics_finite(sim.as_ref(), &format!("{}:pointer:{kind:?}", meta.id));
        }
    }
}
