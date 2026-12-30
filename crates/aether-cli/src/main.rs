use aether_core::engine::colormaps::colormap_name;
use aether_core::engine::{json_escape, list_meta_json, AetherEngine, ParamKind, ParamValue, PointerKind};
use aether_core::sims::all_meta;
use std::{env, fs, time::Instant};

mod bench;

struct Lcg(u64);
impl Lcg {
    fn new(seed: u64) -> Self { Self(seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) | 1) }
    fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
    fn next_f64(&mut self) -> f64 { self.next_u32() as f64 / u32::MAX as f64 }
    fn range(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.next_f64() }
}

struct ParsedMetrics { pairs: Vec<(String, String)>, plot_key: Option<String>, plot_value: Option<f64> }

fn parse_json_string(chars: &[char], pos: &mut usize) -> Option<String> {
    if chars.get(*pos) != Some(&'"') { return None; }
    *pos += 1;
    let mut out = String::new();
    while let Some(&c) = chars.get(*pos) {
        *pos += 1;
        match c {
            '"' => return Some(out),
            '\\' => {
                let &e = chars.get(*pos)?;
                *pos += 1;
                match e {
                    'n' => out.push('\n'), 'r' => out.push('\r'), 't' => out.push('\t'),
                    'b' => out.push('\u{0008}'), 'f' => out.push('\u{000C}'),
                    'u' => {
                        let mut code = 0u32;
                        for i in 0..4 { code = code * 16 + chars.get(*pos + i)?.to_digit(16)?; }
                        *pos += 4;
                        if let Some(ch) = char::from_u32(code) { out.push(ch); }
                    }
                    other => out.push(other),
                }
            }
            _ => out.push(c),
        }
    }
    None
}

fn parse_metrics(json: &str) -> Result<ParsedMetrics, String> {
    let marker = "\"metrics\":[";
    let mpos = json.find(marker).ok_or("missing metrics array")?;
    let chars: Vec<char> = json[mpos + marker.len()..].chars().collect();
    let (mut pos, mut pairs) = (0usize, Vec::new());
    loop {
        while pos < chars.len() && chars[pos].is_whitespace() { pos += 1; }
        if pos >= chars.len() { return Err("unterminated metrics array".into()); }
        if chars[pos] == ']' { break; }
        if chars[pos] == ',' { pos += 1; continue; }
        if chars[pos] != '[' { return Err("malformed metric pair".into()); }
        pos += 1;
        while pos < chars.len() && chars[pos].is_whitespace() { pos += 1; }
        let k = parse_json_string(&chars, &mut pos).ok_or("bad metric key")?;
        while pos < chars.len() && (chars[pos].is_whitespace() || chars[pos] == ',') { pos += 1; }
        let v = parse_json_string(&chars, &mut pos).ok_or("bad metric value")?;
        while pos < chars.len() && chars[pos] != ']' { pos += 1; }
        if pos < chars.len() { pos += 1; }
        pairs.push((k, v));
    }
    let plot_key = json.rfind("\"plotKey\":").and_then(|i| {
        let rest = &json[i + 10..];
        if rest.starts_with("null") { None } else {
            let c: Vec<char> = rest.chars().collect();
            parse_json_string(&c, &mut 0)
        }
    });
    let plot_value = json.rfind("\"plotValue\":").and_then(|i| {
        let rest = &json[i + 12..];
        if rest.starts_with("null") { None } else {
            let end = rest.find(|c| c == ',' || c == '}').unwrap_or(rest.len());
            rest[..end].trim().parse::<f64>().ok()
        }
    });
    Ok(ParsedMetrics { pairs, plot_key, plot_value })
}

fn check_metrics_finite(m: &ParsedMetrics) -> Result<(), String> {
    for (k, v) in &m.pairs {
        let l = v.to_ascii_lowercase();
        if l.contains("nan") || l.contains("inf") { return Err(format!("non-finite metric {k}={v}")); }
    }
    if m.plot_key.is_some() && m.plot_value.is_none() { return Err("non-finite primary metric".into()); }
    if let Some(pv) = m.plot_value { if !pv.is_finite() { return Err(format!("non-finite plotValue {pv}")); } }
    Ok(())
}

fn check_buffers(engine: &AetherEngine, mode: u8) -> Result<(), String> {
    if mode == 0 {
        let (w, h, len) = (engine.pixel_width() as usize, engine.pixel_height() as usize, engine.pixel_len());
        if w == 0 || h == 0 || len != w * h * 4 { return Err(format!("bad pixel buffer {w}x{h} len={len}")); }
    } else {
        let segs = unsafe { std::slice::from_raw_parts(engine.segments_ptr(), engine.segments_len()) };
        let circles = unsafe { std::slice::from_raw_parts(engine.circles_ptr(), engine.circles_len()) };
        if segs.len() % 8 != 0 || circles.len() % 7 != 0 { return Err("misaligned drawlist buffer".into()); }
        if segs.iter().any(|v| !v.is_finite()) || circles.iter().any(|v| !v.is_finite()) { return Err("non-finite drawlist buffer".into()); }
    }
    if engine.background().iter().any(|v| !v.is_finite()) { return Err("non-finite background".into()); }
    Ok(())
}

fn is_energy_or_norm(key: &str) -> bool {
    let k = key.to_lowercase();
    k.contains("energy") || k.contains("norm") || k.contains("hamiltonian") || k.contains("kinetic e") || k.contains("potential e")
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn print_help() {
    println!("Aether CLI — Rust computational physics engine\n\nUsage:\n  aether-cli list [--category <cat>] | meta | validate | check-all\n  aether-cli info <sim_id>\n  aether-cli run <sim_id> [steps] [preset]\n  aether-cli bench [steps] | bench-suite [steps] | convergence\n  aether-cli report [out.json]\n  aether-cli fuzz [seeds]\n  aether-cli gallery [out_dir]\n  aether-cli render <sim> <steps> <out.ppm> [preset] [width] [height] [colormap]\n  aether-cli metrics <sim_id> [--steps N] [--dt D] [--format csv|json] [--width W] [--height H] [--preset ID]");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("list");
    match cmd {
        "list" => {
            let mut category: Option<String> = None;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--category" {
                    match args.get(i + 1) {
                        Some(v) => { category = Some(v.clone()); i += 2; }
                        None => { eprintln!("Missing value for --category"); std::process::exit(1); }
                    }
                } else if let Some(v) = args[i].strip_prefix("--category=") {
                    category = Some(v.to_string());
                    i += 1;
                } else {
                    i += 1;
                }
            }
            let metas: Vec<_> = all_meta()
                .into_iter()
                .filter(|m| category.as_deref().map_or(true, |c| m.category.eq_ignore_ascii_case(c)))
                .collect();
            println!("{:<12} {:<16} {:<34} PRESETS", "ID", "CATEGORY", "NAME");
            for m in metas { println!("{:<12} {:<16} {:<34} {}", m.id, m.category, m.name, m.presets.len()); }
        }
        "info" => {
            let Some(sim_id) = args.get(2).map(|s| s.as_str()) else {
                eprintln!("Usage: aether-cli info <sim_id>");
                std::process::exit(1);
            };
            let Some(m) = all_meta().into_iter().find(|m| m.id == sim_id) else {
                eprintln!("Unknown simulation: {sim_id}");
                std::process::exit(1);
            };
            println!("id:          {}", m.id);
            println!("name:        {}", m.name);
            println!("category:    {}", m.category);
            println!("description: {}", m.description);
            println!("equation:    {}", m.equation);
            println!("colormap:    {}", m.default_colormap);
            if m.controls.is_empty() {
                println!("controls (0):");
                println!("  (none)");
            } else {
                println!("controls ({}):", m.controls.len());
                for c in m.controls {
                    let kind = match c.kind {
                        ParamKind::Range => "range",
                        ParamKind::Select => "select",
                        ParamKind::Toggle => "toggle",
                        ParamKind::Button => "button",
                    };
                    let default = match c.kind {
                        ParamKind::Select => c.default_str.to_string(),
                        ParamKind::Toggle => if c.default_f != 0.0 { "true".to_string() } else { "false".to_string() },
                        _ => format!("{}", c.default_f),
                    };
                    let mut line = format!(
                        "  - key={} type={} default={} min={} max={} step={} label={:?}",
                        c.key, kind, default, c.min, c.max, c.step, c.label
                    );
                    if !c.unit.is_empty() { line.push_str(&format!(" unit={:?}", c.unit)); }
                    if !c.options.is_empty() {
                        let opts: Vec<String> = c.options.iter().map(|o| format!("{} ({})", o.value, o.label)).collect();
                        line.push_str(&format!(" options=[{}]", opts.join(", ")));
                    }
                    println!("{line}");
                }
            }
            if m.presets.is_empty() {
                println!("presets (0):");
                println!("  (none)");
            } else {
                println!("presets ({}):", m.presets.len());
                for p in m.presets { println!("  - {} ({})", p.id, p.name); }
            }
            let mut engine = AetherEngine::new();
            if engine.create(m.id, 160, 120, 1337) {
                let json0 = String::from_utf8_lossy(engine.metrics_json()).to_string();
                let mut pairs = parse_metrics(&json0).map(|p| p.pairs).unwrap_or_default();
                if pairs.is_empty() {
                    engine.step(1.0 / 60.0);
                    let json1 = String::from_utf8_lossy(engine.metrics_json()).to_string();
                    pairs = parse_metrics(&json1).map(|p| p.pairs).unwrap_or_default();
                }
                if pairs.is_empty() {
                    println!("metrics (0):");
                    println!("  (none)");
                } else {
                    println!("metrics ({}):", pairs.len());
                    for (k, v) in pairs { println!("  - {k}: {v}"); }
                }
            } else {
                println!("metrics: (unavailable)");
            }
        }
        "meta" => println!("{}", list_meta_json()),
        "run" => {
            let (sim_id, preset) = (args.get(2).map(|s| s.as_str()).unwrap_or("nbody"), args.get(4).map(|s| s.as_str()));
            let steps: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(120);
            let mut engine = AetherEngine::new();
            if !engine.create(sim_id, 800, 600, 1337) { eprintln!("Unknown simulation: {sim_id}"); std::process::exit(1); }
            if let Some(p) = preset { engine.apply_preset(p); }
            let t0 = Instant::now();
            for _ in 0..steps { engine.step(1.0 / 60.0); }
            let elapsed = t0.elapsed();
            let mode = engine.render("copper");
            let metrics = String::from_utf8_lossy(engine.metrics_json()).to_string();
            println!(
                "{{\"sim\":\"{sim_id}\",\"steps\":{steps},\"ms\":{:.3},\"msPerStep\":{:.4},\"renderMode\":{mode},\"metrics\":{metrics}}}",
                elapsed.as_secs_f64() * 1000.0, elapsed.as_secs_f64() * 1000.0 / steps.max(1) as f64
            );
        }
        "bench" => {
            let steps: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(60);
            let (mut results, mut rows) = (Vec::new(), Vec::new());
            for m in all_meta() {
                let mut engine = AetherEngine::new();
                if !engine.create(m.id, 640, 480, 1337) { continue; }
                let t0 = Instant::now();
                for _ in 0..steps { engine.step(1.0 / 60.0); }
                let sim_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let t1 = Instant::now();
                let mode = engine.render(colormap_name(0));
                let render_ms = t1.elapsed().as_secs_f64() * 1000.0;
                let per_step = sim_ms / steps.max(1) as f64;
                results.push(format!(
                    "{{\"sim\":\"{}\",\"steps\":{steps},\"simMs\":{sim_ms:.2},\"msPerStep\":{per_step:.3},\"renderMs\":{render_ms:.2},\"renderMode\":{mode}}}",
                    m.id
                ));
                rows.push((m.id, sim_ms, per_step, render_ms, mode));
            }
            println!("[{}]", results.join(","));
            println!("\n{:<12} {:>6} {:>9} {:>9} {:>10} {:>5}", "SIM", "STEPS", "SIM_MS", "MS/STEP", "RENDER_MS", "MODE");
            for (id, sim_ms, per_step, render_ms, mode) in rows {
                println!("{id:<12} {steps:>6} {sim_ms:>9.2} {per_step:>9.3} {render_ms:>10.2} {mode:>5}");
            }
        }
        "convergence" => bench::run_convergence(),
        "bench-suite" => {
            let steps: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(60);
            bench::run_bench_suite(steps);
        }
        "report" => {
            let out_path = args.get(2).map(|s| s.as_str());
            let steps: u32 = 30;
            let (mut sims_json, mut summary) = (Vec::new(), Vec::new());
            for m in all_meta() {
                let (mut runs_json, mut preset_ids) = (Vec::new(), vec!["default"]);
                if let Some(p) = m.presets.first() { if p.id != "default" { preset_ids.push(p.id); } }
                for preset in preset_ids {
                    let mut engine = AetherEngine::new();
                    if !engine.create(m.id, 640, 480, 1337) { continue; }
                    if preset != "default" { engine.apply_preset(preset); }
                    let t0 = Instant::now();
                    for _ in 0..steps { engine.step(1.0 / 60.0); }
                    let step_ms = t0.elapsed().as_secs_f64() * 1000.0;
                    let t1 = Instant::now();
                    let mode = engine.render(m.default_colormap);
                    let render_ms = t1.elapsed().as_secs_f64() * 1000.0;
                    let metrics_json = String::from_utf8_lossy(engine.metrics_json()).to_string();
                    let mut energy = Vec::new();
                    if let Ok(parsed) = parse_metrics(&metrics_json) {
                        for (k, v) in &parsed.pairs {
                            if is_energy_or_norm(k) { energy.push(format!("\"{}\":\"{}\"", json_escape(k), json_escape(v))); }
                        }
                    }
                    let per_step = step_ms / steps.max(1) as f64;
                    runs_json.push(format!(
                        "{{\"preset\":\"{}\",\"stepMs\":{step_ms:.3},\"msPerStep\":{per_step:.4},\"renderMs\":{render_ms:.3},\"renderMode\":{mode},\"metrics\":{metrics_json},\"energyNorm\":{{{}}}}}",
                        json_escape(preset), energy.join(",")
                    ));
                    summary.push(format!(
                        "  {:<11} [{}] {:<16} step={:>7.2}ms ({:.3} ms/step) render={:>6.2}ms mode={} energy/norm={}",
                        m.id, m.category, preset, step_ms, per_step, render_ms, mode, energy.len()
                    ));
                }
                sims_json.push(format!(
                    "{{\"sim\":\"{}\",\"category\":\"{}\",\"name\":\"{}\",\"runs\":[{}]}}",
                    json_escape(m.id), json_escape(m.category), json_escape(m.name), runs_json.join(",")
                ));
            }
            let report = format!(
                "{{\"tool\":\"aether-cli report\",\"steps\":{steps},\"width\":640,\"height\":480,\"sims\":[{}]}}",
                sims_json.join(",")
            );
            if let Some(path) = out_path {
                if let Err(e) = fs::write(path, &report) { eprintln!("Failed to write report {path}: {e}"); std::process::exit(1); }
            }
            println!("Aether report ({} sims, {steps} steps @ 640x480):", sims_json.len());
            for line in summary { println!("{line}"); }
            if let Some(path) = out_path { println!("Wrote JSON report to {path}"); }
        }
        "fuzz" => {
            let seeds: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4).max(1);
            let (mut results, mut failures, mut checks) = (Vec::new(), Vec::new(), 0usize);
            for m in all_meta() {
                let (mut sim_ok, mut sim_errs) = (true, Vec::new());
                for s in 0..seeds {
                    let mut rng = Lcg::new(0xA37E_0000_u64 ^ ((s as u64) << 16) ^ (m.id.len() as u64));
                    let mut engine = AetherEngine::new();
                    checks += 1;
                    if !engine.create(m.id, 160, 120, 1000 + s as u64) {
                        sim_ok = false; sim_errs.push(format!("seed {s}: create failed")); continue;
                    }
                    engine.reset();
                    for _ in 0..12 {
                        match rng.next_u32() % 4 {
                            0 => {
                                if let Some(c) = m.controls.get((rng.next_u32() as usize) % m.controls.len().max(1)) {
                                    let val = match c.kind {
                                        ParamKind::Range => Some(ParamValue::Float(rng.range(c.min.min(c.max), c.min.max(c.max)))),
                                        ParamKind::Toggle => Some(ParamValue::Bool(rng.next_u32() % 2 == 0)),
                                        ParamKind::Select => c.options.get((rng.next_u32() as usize) % c.options.len().max(1)).map(|o| ParamValue::Str(o.value.to_string())),
                                        ParamKind::Button => None,
                                    };
                                    if let Some(v) = val { engine.set_param(c.key, v); }
                                }
                            }
                            1 | 2 => {
                                let kind = match rng.next_u32() % 4 {
                                    0 => PointerKind::Down, 1 => PointerKind::Move, 2 => PointerKind::Up, _ => PointerKind::Wheel,
                                };
                                let buttons = if kind == PointerKind::Down || kind == PointerKind::Move { 1 } else { 0 };
                                engine.pointer(kind, rng.range(0.0, 160.0) as f32, rng.range(0.0, 120.0) as f32, buttons);
                            }
                            _ => engine.step(1.0 / 60.0),
                        }
                    }
                    for _ in 0..4 { engine.step(1.0 / 60.0); }
                    let mode = engine.render(m.default_colormap);
                    checks += 1;
                    if let Err(e) = check_buffers(&engine, mode) { sim_ok = false; sim_errs.push(format!("seed {s}: {e}")); }
                    checks += 1;
                    let metrics_json = String::from_utf8_lossy(engine.metrics_json()).to_string();
                    if let Err(e) = parse_metrics(&metrics_json).and_then(|p| check_metrics_finite(&p)) {
                        sim_ok = false; sim_errs.push(format!("seed {s}: {e}"));
                    }
                }
                if !sim_ok { failures.push(format!("\"{}\"", json_escape(m.id))); }
                results.push(format!(
                    "{{\"sim\":\"{}\",\"seeds\":{seeds},\"pass\":{sim_ok},\"errors\":[{}]}}",
                    json_escape(m.id), sim_errs.iter().map(|e| format!("\"{}\"", json_escape(e))).collect::<Vec<_>>().join(",")
                ));
            }
            let pass = failures.is_empty();
            println!(
                "{{\"status\":\"{}\",\"seeds\":{seeds},\"sims\":{},\"checks\":{checks},\"failures\":{},\"failedSims\":[{}],\"results\":[{}]}}",
                if pass { "PASS" } else { "FAIL" }, results.len(), failures.len(), failures.join(","), results.join(",")
            );
            if !pass { std::process::exit(1); }
        }
        "render" => {
            let sim_id = args.get(2).map(|s| s.as_str()).unwrap_or("fluid");
            let steps: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(60);
            let out_path = args.get(4).map(|s| s.as_str()).unwrap_or("frame.ppm");
            let preset = args.get(5).map(|s| s.as_str()).filter(|s| !s.is_empty() && *s != "-");
            let width: u32 = args.get(6).and_then(|s| s.parse().ok()).unwrap_or(640);
            let height: u32 = args.get(7).and_then(|s| s.parse().ok()).unwrap_or(480);
            let colormap = args.get(8).map(|s| s.as_str()).unwrap_or("copper");
            let mut engine = AetherEngine::new();
            if !engine.create(sim_id, width, height, 1337) { eprintln!("Unknown simulation: {sim_id}"); std::process::exit(1); }
            if let Some(p) = preset { engine.apply_preset(p); }
            for _ in 0..steps { engine.step(1.0 / 60.0); }
            if engine.render(colormap) != 0 { eprintln!("Simulation {sim_id} uses drawlist rendering, not field pixels"); std::process::exit(1); }
            let (w, h) = (engine.pixel_width() as usize, engine.pixel_height() as usize);
            let rgba = unsafe { std::slice::from_raw_parts(engine.pixel_ptr(), engine.pixel_len()) };
            if w == 0 || h == 0 || rgba.len() < w * h * 4 {
                eprintln!("Invalid pixel buffer for {sim_id}: {w}x{h}, len={}", rgba.len()); std::process::exit(1);
            }
            let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
            ppm.reserve(w * h * 3);
            for px in rgba.chunks_exact(4) { ppm.extend_from_slice(&px[..3]); }
            if let Err(e) = fs::write(out_path, ppm) { eprintln!("Failed to write {out_path}: {e}"); std::process::exit(1); }
            println!("wrote {out_path} ({w}x{h})");
        }
        "gallery" => {
            let out_dir = args.get(2).map(|s| s.as_str()).unwrap_or("gallery");
            if let Err(e) = fs::create_dir_all(out_dir) { eprintln!("Failed to create {out_dir}: {e}"); std::process::exit(1); }
            let mut items = Vec::new();
            for m in all_meta() {
                let mut engine = AetherEngine::new();
                if !engine.create(m.id, 480, 360, 1337) { eprintln!("create failed: {}", m.id); continue; }
                if let Some(p) = m.presets.first() { engine.apply_preset(p.id); }
                for _ in 0..45 { engine.step(1.0 / 60.0); }
                let mode = engine.render(m.default_colormap);
                let metrics_json = String::from_utf8_lossy(engine.metrics_json()).to_string();
                if mode == 0 {
                    let (w, h) = (engine.pixel_width() as usize, engine.pixel_height() as usize);
                    let rgba = unsafe { std::slice::from_raw_parts(engine.pixel_ptr(), engine.pixel_len()) };
                    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
                    ppm.reserve(w * h * 3);
                    for px in rgba.chunks_exact(4) { ppm.extend_from_slice(&px[..3]); }
                    let name = format!("{}.ppm", m.id);
                    if let Err(e) = fs::write(format!("{out_dir}/{name}"), ppm) { eprintln!("write {name}: {e}"); }
                    items.push((m, name, "field"));
                } else {
                    let (segs, circles) = (
                        unsafe { std::slice::from_raw_parts(engine.segments_ptr(), engine.segments_len()) },
                        unsafe { std::slice::from_raw_parts(engine.circles_ptr(), engine.circles_len()) },
                    );
                    let bg = engine.background();
                    let summary = format!(
                        "{{\"sim\":\"{}\",\"name\":\"{}\",\"category\":\"{}\",\"renderMode\":1,\"width\":480,\"height\":360,\"steps\":45,\"segmentsLen\":{},\"circlesLen\":{},\"background\":[{},{},{}],\"metrics\":{}}}",
                        json_escape(m.id), json_escape(m.name), json_escape(m.category),
                        segs.len(), circles.len(), bg[0], bg[1], bg[2], metrics_json
                    );
                    let name = format!("{}.json", m.id);
                    if let Err(e) = fs::write(format!("{out_dir}/{name}"), summary) { eprintln!("write {name}: {e}"); }
                    items.push((m, name, "drawlist"));
                }
            }
            let mut html = String::from("<!doctype html><html><head><meta charset=\"utf-8\"><title>Aether Gallery</title></head><body><h1>Aether Gallery</h1><p>480x360, 45 steps</p><ul>\n");
            for (m, file, kind) in &items {
                html.push_str(&format!(
                    "<li><b>{}</b> [{}] {} — <a href=\"{}\">{}</a> <small>{}</small></li>\n",
                    html_escape(m.id), html_escape(m.category), html_escape(m.name),
                    html_escape(file), html_escape(file), kind
                ));
            }
            html.push_str("</ul></body></html>\n");
            let index = format!("{out_dir}/index.html");
            if let Err(e) = fs::write(&index, html) { eprintln!("Failed to write {index}: {e}"); std::process::exit(1); }
            println!("wrote {index} ({} sims)", items.len());
        }
        "check-all" => {
            let (mut failures, mut passed) = (Vec::new(), 0usize);
            for m in all_meta() {
                let mut engine = AetherEngine::new();
                let mut errs = Vec::new();
                if !engine.create(m.id, 480, 360, 1337) {
                    errs.push("create failed".to_string());
                } else {
                    engine.reset();
                    for _ in 0..15 { engine.step(1.0 / 60.0); }
                    let mode = engine.render(m.default_colormap);
                    if let Err(e) = check_buffers(&engine, mode) { errs.push(e); }
                    let metrics_json = String::from_utf8_lossy(engine.metrics_json()).to_string();
                    let check = parse_metrics(&metrics_json).and_then(|p| {
                        if p.pairs.is_empty() { return Err("no metrics reported".to_string()); }
                        check_metrics_finite(&p)
                    });
                    if let Err(e) = check { errs.push(e); }
                }
                if errs.is_empty() { passed += 1; println!("PASS {}", m.id); }
                else { println!("FAIL {}: {}", m.id, errs.join("; ")); failures.push(format!("\"{}\"", json_escape(m.id))); }
            }
            let ok = failures.is_empty();
            println!(
                "{{\"status\":\"{}\",\"sims\":{},\"passed\":{passed},\"failures\":{},\"failedSims\":[{}]}}",
                if ok { "PASS" } else { "FAIL" }, passed + failures.len(), failures.len(), failures.join(",")
            );
            if !ok { std::process::exit(1); }
        }
        "validate" => {
            let (mut failures, mut passed) = (Vec::new(), 0usize);
            for m in all_meta() {
                let mut engine = AetherEngine::new();
                let mut errs = Vec::new();
                if !engine.create(m.id, 320, 240, 1337) {
                    errs.push("create failed".to_string());
                } else {
                    engine.reset();
                    for _ in 0..20 { engine.step(1.0 / 60.0); }
                    let mode = engine.render(m.default_colormap);
                    if let Err(e) = check_buffers(&engine, mode) { errs.push(e); }
                    let metrics_json = String::from_utf8_lossy(engine.metrics_json()).to_string();
                    let check = parse_metrics(&metrics_json).and_then(|p| {
                        if p.pairs.is_empty() { return Err("no metrics reported".to_string()); }
                        check_metrics_finite(&p)
                    });
                    if let Err(e) = check { errs.push(e); }
                }
                if errs.is_empty() { passed += 1; println!("PASS {}", m.id); }
                else { println!("FAIL {}: {}", m.id, errs.join("; ")); failures.push(format!("\"{}\"", json_escape(m.id))); }
            }
            let (total, ok) = (passed + failures.len(), failures.is_empty());
            println!(
                "{{\"status\":\"{}\",\"sims\":{total},\"passed\":{passed},\"failures\":{},\"failedSims\":[{}]}}",
                if ok { "PASS" } else { "FAIL" }, failures.len(), failures.join(",")
            );
            if !ok { std::process::exit(1); }
        }
        "metrics" => {
            let sim_id = args.get(2).map(|s| s.as_str()).unwrap_or("nbody");
            let (mut steps, mut dt, mut format, mut width, mut height) = (120u32, 1.0f64 / 60.0, "csv".to_string(), 800u32, 600u32);
            let mut preset: Option<String> = None;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--steps" => { if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) { steps = v; } i += 2; }
                    "--dt" => { if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) { dt = v; } i += 2; }
                    "--format" => { if let Some(v) = args.get(i + 1) { format = v.to_ascii_lowercase(); } i += 2; }
                    "--width" => { if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) { width = v; } i += 2; }
                    "--height" => { if let Some(v) = args.get(i + 1).and_then(|s| s.parse().ok()) { height = v; } i += 2; }
                    "--preset" => { preset = args.get(i + 1).cloned(); i += 2; }
                    _ => { i += 1; }
                }
            }
            let mut engine = AetherEngine::new();
            if !engine.create(sim_id, width, height, 1337) { eprintln!("Unknown simulation: {sim_id}"); std::process::exit(1); }
            if let Some(p) = preset.as_deref() { engine.apply_preset(p); }
            for _ in 0..steps { engine.step(dt as f32); }
            let metrics_json = String::from_utf8_lossy(engine.metrics_json()).to_string();
            let parsed = match parse_metrics(&metrics_json) {
                Ok(p) => p,
                Err(e) => { eprintln!("Failed to parse metrics: {e}"); std::process::exit(1); }
            };
            if format == "json" {
                let pairs: Vec<String> = parsed.pairs.iter().map(|(k, v)| format!("[\"{}\",\"{}\"]", json_escape(k), json_escape(v))).collect();
                let plot_value = parsed.plot_value.map(|v| format!("{v}")).unwrap_or_else(|| "null".to_string());
                println!("{{\"sim\":\"{}\",\"steps\":{steps},\"metrics\":[{}],\"plotValue\":{plot_value}}}", json_escape(sim_id), pairs.join(","));
            } else {
                for (k, v) in &parsed.pairs { println!("{k},{v}"); }
            }
        }
        "pointer" => {
            let mut engine = AetherEngine::new();
            let _ = engine.create("nbody", 800, 600, 1337);
            engine.pointer(PointerKind::Down, 0.0, 0.0, 1);
        }
        _ => print_help(),
    }
}
