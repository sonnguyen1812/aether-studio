use aether_core::engine::{AetherEngine, ParamKind, ParamValue, PointerKind};
use aether_core::sims::all_meta;
use std::collections::HashSet;

const W: u32 = 240;
const H: u32 = 180;
const DT: f32 = 1.0 / 60.0;

struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self { Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed }) }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.0 = x;
        x
    }
    fn next_f64(&mut self) -> f64 { (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64 }
    fn next_f32(&mut self) -> f32 { self.next_f64() as f32 }
    fn next_bool(&mut self) -> bool { (self.next_u64() & 1) != 0 }
    fn below(&mut self, n: usize) -> usize { (self.next_u64() % n.max(1) as u64) as usize }
}

fn rand_coord(rng: &mut Rng) -> (f32, f32) {
    let x = (rng.next_f32() * W as f32).clamp(0.0, (W - 1) as f32);
    let y = (rng.next_f32() * H as f32).clamp(0.0, (H - 1) as f32);
    (x, y)
}

fn raw_slice<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(ptr, len) } }
}

fn assert_finite_buffers(engine: &AetherEngine, ctx: &str) {
    let segs = raw_slice(engine.segments_ptr(), engine.segments_len());
    let circles = raw_slice(engine.circles_ptr(), engine.circles_len());
    assert!(segs.iter().all(|v| v.is_finite()), "{ctx}: non-finite segment");
    assert!(circles.iter().all(|v| v.is_finite()), "{ctx}: non-finite circle");
    assert!(engine.background().iter().all(|v| v.is_finite()), "{ctx}: non-finite background");
    if engine.render_mode() == 0 {
        let pixels = raw_slice(engine.pixel_ptr(), engine.pixel_len());
        assert_eq!(pixels.len(), (W as usize) * (H as usize) * 4, "{ctx}: pixel len");
        assert_eq!(engine.pixel_width(), W, "{ctx}: pixel width");
        assert_eq!(engine.pixel_height(), H, "{ctx}: pixel height");
    }
}

fn assert_metrics_json(engine: &mut AetherEngine, ctx: &str) {
    let bytes = engine.metrics_json();
    let text = std::str::from_utf8(bytes).unwrap_or_else(|e| panic!("{ctx}: metrics UTF-8: {e}"));
    assert!(text.contains("\"metrics\""), "{ctx}: missing metrics key: {text}");
    assert!(is_valid_json(text), "{ctx}: invalid metrics JSON: {text}");
    assert!(!text.contains("NaN") && !text.contains("inf") && !text.contains("Infinity"), "{ctx}: non-finite metric: {text}");
}

fn is_valid_json(s: &str) -> bool {
    fn ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && b[*i].is_ascii_whitespace() { *i += 1; }
    }
    fn parse(b: &[u8], i: &mut usize, depth: usize) -> bool {
        if depth > 16 { return false; }
        ws(b, i);
        match b.get(*i).copied() {
            Some(b'"') => {
                *i += 1;
                while *i < b.len() {
                    match b[*i] {
                        b'"' => { *i += 1; return true; }
                        b'\\' => {
                            *i += 1;
                            match b.get(*i).copied() {
                                Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => *i += 1,
                                Some(b'u') if *i + 5 <= b.len() && b[*i + 1..*i + 5].iter().all(|c| c.is_ascii_hexdigit()) => *i += 5,
                                _ => return false,
                            }
                        }
                        0..=0x1f => return false,
                        _ => *i += 1,
                    }
                }
                false
            }
            Some(c @ (b'{' | b'[')) => {
                let close = if c == b'{' { b'}' } else { b']' };
                *i += 1;
                ws(b, i);
                if b.get(*i).copied() == Some(close) { *i += 1; return true; }
                loop {
                    ws(b, i);
                    if c == b'{' {
                        if b.get(*i).copied() != Some(b'"') || !parse(b, i, depth + 1) { return false; }
                        ws(b, i);
                        if b.get(*i).copied() != Some(b':') { return false; }
                        *i += 1;
                    }
                    if !parse(b, i, depth + 1) { return false; }
                    ws(b, i);
                    match b.get(*i).copied() {
                        Some(b',') => *i += 1,
                        Some(x) if x == close => { *i += 1; return true; }
                        _ => return false,
                    }
                }
            }
            Some(b't') if b.get(*i..*i + 4) == Some(&b"true"[..]) => { *i += 4; true }
            Some(b'f') if b.get(*i..*i + 5) == Some(&b"false"[..]) => { *i += 5; true }
            Some(b'n') if b.get(*i..*i + 4) == Some(&b"null"[..]) => { *i += 4; true }
            Some(b'-' | b'0'..=b'9') => {
                let start = *i;
                if b[*i] == b'-' { *i += 1; }
                let d = *i;
                while *i < b.len() && b[*i].is_ascii_digit() { *i += 1; }
                if *i == d { return false; }
                if b.get(*i).copied() == Some(b'.') {
                    *i += 1;
                    let f = *i;
                    while *i < b.len() && b[*i].is_ascii_digit() { *i += 1; }
                    if *i == f { return false; }
                }
                if matches!(b.get(*i).copied(), Some(b'e' | b'E')) {
                    *i += 1;
                    if matches!(b.get(*i).copied(), Some(b'+' | b'-')) { *i += 1; }
                    let e = *i;
                    while *i < b.len() && b[*i].is_ascii_digit() { *i += 1; }
                    if *i == e { return false; }
                }
                *i > start
            }
            _ => false,
        }
    }
    let b = s.as_bytes();
    let mut i = 0;
    parse(b, &mut i, 0) && { ws(b, &mut i); i == b.len() }
}

#[test]
fn all_sims_listed() {
    let metas = all_meta();
    assert!(metas.len() >= 13, "expected at least 13 sims, got {}", metas.len());
    let mut ids = HashSet::new();
    for meta in metas {
        assert!(!meta.id.is_empty(), "sim id must not be empty");
        assert!(ids.insert(meta.id), "duplicate sim id: {}", meta.id);
    }
}

#[test]
fn every_sim_runs_and_renders() {
    for meta in all_meta() {
        let mut engine = AetherEngine::new();
        assert!(engine.create(meta.id, W, H, 42), "{}: create failed", meta.id);
        for _ in 0..30 { engine.step(DT); }
        let mode = engine.render("copper");
        assert!(mode == 0 || mode == 1, "{}: invalid render mode {mode}", meta.id);
        assert_finite_buffers(&engine, meta.id);
        if mode == 0 {
            let pixels = raw_slice(engine.pixel_ptr(), engine.pixel_len());
            assert!(pixels.iter().any(|&b| b != 0), "{}: all-zero pixel buffer", meta.id);
        }
        assert_metrics_json(&mut engine, meta.id);
    }
}

#[test]
fn random_params_and_pointer_fuzz() {
    let mut rng = Rng::new(0x5EED_CAFE_F00D_1234);
    for meta in all_meta() {
        for config in 0..3 {
            let ctx = format!("{}#config{config}", meta.id);
            let mut engine = AetherEngine::new();
            assert!(engine.create(meta.id, W, H, 1000 + config as u64 * 37), "{ctx}: create failed");
            for control in meta.controls {
                match control.kind {
                    ParamKind::Button => continue,
                    ParamKind::Range => {
                        let lo = control.min.min(control.max);
                        let hi = control.min.max(control.max);
                        engine.set_param(control.key, ParamValue::Float(lo + rng.next_f64() * (hi - lo)));
                    }
                    ParamKind::Toggle => engine.set_param(control.key, ParamValue::Bool(rng.next_bool())),
                    ParamKind::Select => {
                        if let Some(opt) = control.options.get(rng.below(control.options.len())) {
                            engine.set_param(control.key, ParamValue::Str(opt.value.to_string()));
                        }
                    }
                }
            }
            let wheel = rng.next_u64() as u32 & 1;
            for (kind, buttons) in [(PointerKind::Down, 1), (PointerKind::Move, 1), (PointerKind::Up, 0), (PointerKind::Wheel, wheel)] {
                let (x, y) = rand_coord(&mut rng);
                engine.pointer(kind, x, y, buttons);
            }
            for _ in 0..15 { engine.step(DT); }
            let mode = engine.render("copper");
            assert!(mode == 0 || mode == 1, "{ctx}: invalid render mode {mode}");
            assert_finite_buffers(&engine, &ctx);
            assert_metrics_json(&mut engine, &ctx);
        }
    }
}

#[test]
fn presets_all_apply() {
    for meta in all_meta() {
        for preset in meta.presets {
            let ctx = format!("{}:{}", meta.id, preset.id);
            let mut engine = AetherEngine::new();
            assert!(engine.create(meta.id, W, H, 42), "{ctx}: create failed");
            engine.apply_preset(preset.id);
            for _ in 0..15 { engine.step(DT); }
            let mode = engine.render("copper");
            assert!(mode == 0 || mode == 1, "{ctx}: invalid render mode {mode}");
            assert_finite_buffers(&engine, &ctx);
            assert_metrics_json(&mut engine, &ctx);
        }
    }
}

#[test]
fn same_seed_deterministic_across_sims() {
    for meta in all_meta() {
        let mut e1 = AetherEngine::new();
        let mut e2 = AetherEngine::new();
        assert!(e1.create(meta.id, W, H, 42), "{}: create failed (e1)", meta.id);
        assert!(e2.create(meta.id, W, H, 42), "{}: create failed (e2)", meta.id);
        if let Some(preset) = meta.presets.first() {
            e1.apply_preset(preset.id);
            e2.apply_preset(preset.id);
        }
        for _ in 0..10 {
            e1.step(DT);
            e2.step(DT);
        }
        let m1 = e1.metrics_json().to_vec();
        let m2 = e2.metrics_json().to_vec();
        assert_eq!(
            std::str::from_utf8(&m1).unwrap(),
            std::str::from_utf8(&m2).unwrap(),
            "{}: same-seed metrics JSON diverged",
            meta.id
        );

        let mut e3 = AetherEngine::new();
        assert!(e3.create(meta.id, W, H, 43), "{}: create failed (e3)", meta.id);
        if let Some(preset) = meta.presets.first() {
            e3.apply_preset(preset.id);
        }
        for _ in 0..10 {
            e3.step(DT);
        }
        let mode = e3.render("copper");
        assert!(mode == 0 || mode == 1, "{}: invalid render mode {mode}", meta.id);
        assert_finite_buffers(&e3, meta.id);
    }
}
