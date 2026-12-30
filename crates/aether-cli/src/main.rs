use aether_core::engine::colormaps::colormap_name;
use aether_core::engine::{list_meta_json, AetherEngine, PointerKind};
use std::env;
use std::fs;
use std::time::Instant;

fn print_help() {
    println!("Aether CLI — Rust computational physics engine\n");
    println!("Usage:");
    println!("  aether-cli list");
    println!("  aether-cli run <sim_id> [steps] [preset]");
    println!("  aether-cli bench [steps]");
    println!("  aether-cli meta");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("list");
    match cmd {
        "list" => {
            let mut engine = AetherEngine::new();
            for sim_id in ["nbody", "fluid", "wave", "pendulum", "lorenz", "reaction", "plasma", "fractal", "quantum", "ising", "sandpile", "cloth", "boids"] {
                if engine.create(sim_id, 800, 600, 1337) {
                    println!("{sim_id}");
                }
            }
        }
        "meta" => {
            println!("{}", list_meta_json());
        }
        "run" => {
            let sim_id = args.get(2).map(|s| s.as_str()).unwrap_or("nbody");
            let steps: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(120);
            let preset = args.get(4).map(|s| s.as_str());
            let mut engine = AetherEngine::new();
            if !engine.create(sim_id, 800, 600, 1337) {
                eprintln!("Unknown simulation: {sim_id}");
                std::process::exit(1);
            }
            if let Some(p) = preset {
                engine.apply_preset(p);
            }
            let t0 = Instant::now();
            for _ in 0..steps {
                engine.step(1.0 / 60.0);
            }
            let elapsed = t0.elapsed();
            let mode = engine.render("copper");
            let metrics = String::from_utf8_lossy(engine.metrics_json()).to_string();
            println!(
                "{{\"sim\":\"{sim_id}\",\"steps\":{steps},\"ms\":{:.3},\"msPerStep\":{:.4},\"renderMode\":{mode},\"metrics\":{metrics}}}",
                elapsed.as_secs_f64() * 1000.0,
                elapsed.as_secs_f64() * 1000.0 / steps.max(1) as f64
            );
        }
        "bench" => {
            let steps: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(60);
            let mut results = Vec::new();
            for sim_id in ["nbody", "fluid", "wave", "pendulum", "lorenz", "reaction", "plasma", "fractal", "quantum", "ising", "sandpile", "cloth", "boids"] {
                let mut engine = AetherEngine::new();
                if !engine.create(sim_id, 640, 480, 1337) {
                    continue;
                }
                let t0 = Instant::now();
                for _ in 0..steps {
                    engine.step(1.0 / 60.0);
                }
                let sim_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let t1 = Instant::now();
                let mode = engine.render(colormap_name(0));
                let render_ms = t1.elapsed().as_secs_f64() * 1000.0;
                results.push(format!(
                    "{{\"sim\":\"{sim_id}\",\"steps\":{steps},\"simMs\":{:.2},\"msPerStep\":{:.3},\"renderMs\":{:.2},\"renderMode\":{mode}}}",
                    sim_ms,
                    sim_ms / steps.max(1) as f64,
                    render_ms
                ));
            }
            println!("[{}]", results.join(","));
        }
        "render" => {
            let sim_id = args.get(2).map(|s| s.as_str()).unwrap_or("fluid");
            let steps: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(60);
            let out_path = args.get(4).map(|s| s.as_str()).unwrap_or("frame.ppm");
            let mut engine = AetherEngine::new();
            if !engine.create(sim_id, 640, 480, 1337) {
                eprintln!("Unknown simulation: {sim_id}");
                std::process::exit(1);
            }
            for _ in 0..steps {
                engine.step(1.0 / 60.0);
            }
            let mode = engine.render("copper");
            if mode != 0 {
                eprintln!("Simulation {sim_id} uses drawlist rendering, not field pixels");
                std::process::exit(1);
            }
            let w = engine.pixel_width() as usize;
            let h = engine.pixel_height() as usize;
            let ptr = engine.pixel_ptr();
            let pixels = unsafe { std::slice::from_raw_parts(ptr, engine.pixel_len()) };
            let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
            ppm.extend_from_slice(pixels);
            fs::write(out_path, ppm).expect("write ppm");
            println!("wrote {out_path} ({w}x{h})");
        }
        "pointer" => {
            let mut engine = AetherEngine::new();
            let _ = engine.create("nbody", 800, 600, 1337);
            engine.pointer(PointerKind::Down, 0.0, 0.0, 1);
        }
        _ => print_help(),
    }
}
