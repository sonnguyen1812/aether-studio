# Aether Architecture

## Core Contracts

Every simulation implements `aether_core::engine::Simulation` (`Send`):

```rust
pub trait Simulation: Send {
    fn meta(&self) -> &'static SimMeta;
    fn resize(&mut self, width: u32, height: u32);
    fn reset(&mut self);
    fn step(&mut self, dt: f32);
    fn set_param(&mut self, key: &str, value: ParamValue);
    fn param(&self, key: &str) -> Option<ParamValue>;
    fn apply_preset(&mut self, preset_id: &str);
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32);
    fn metrics(&self) -> Vec<(String, String)>;
    fn primary_metric(&self) -> Option<(String, f64)> { None }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool { false }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool { false }
}
```

### Render modes

1. **Field mode (`render_field` returns `true`)**: grid/continuum simulations (fluid, wave, reaction-diffusion, fractal, quantum, ising, sandpile). Rust writes RGBA pixels (`width * height * 4`) directly into `AetherEngine::pixel_buf` using scientific colormaps. JavaScript reads the WASM memory view, copies into an `ImageData`, and scales it onto the canvas.
2. **DrawList mode (`render_field` returns `false`)**: particle/vector simulations (N-body, pendulum, Lorenz, plasma, cloth, boids). Rust outputs flat `f32` arrays in screen pixel coordinates:
   - `segments`: `[x1, y1, x2, y2, r, g, b, a]`
   - `circles`: `[x, y, radius, r, g, b, a]`
   JavaScript renders them with Canvas2D (`lighter` blend for emissive bodies).

### WASM ABI (`crates/aether-wasm`)

All calls go through a single global `Mutex<AetherEngine>`. JS writes short strings into a 16-byte aligned 4096-byte scratch buffer (`aether_scratch_ptr`, `aether_scratch_len`) and passes `(ptr, len)` to Rust. Output buffers are read via pointer/length getters; JS recreates typed-array views on each call because `wasm.memory.buffer` can detach when Rust grows memory.

Key exports:
- `aether_list_meta_ptr/len` — JSON metadata for all simulations (controls, presets, equations).
- `aether_create(id_ptr, id_len, width, height, seed: u32)`
- `aether_resize`, `aether_reset`, `aether_apply_preset`, `aether_step(dt)`
- `aether_set_param_f64/bool/str`, `aether_pointer(kind, x, y, buttons)`
- `aether_render(colormap_id) -> mode` (0 = pixels, 1 = drawlist)
- `aether_pixel_ptr/len/width/height`, `aether_segments_ptr/len`, `aether_circles_ptr/len`, `aether_background(out_ptr)`
- `aether_metrics_ptr/len` — JSON `{ "metrics": [[k,v],...], "plotKey": ..., "plotValue": ... }`

### Concurrency & parallel waves

Each simulation lives in its own file `crates/aether-core/src/sims/<id>.rs`. Parallel agents edit disjoint files only; `sims/mod.rs` is pre-wired with all module declarations and factory entries so no shared-file edits occur during a wave. The coordinator compiles, fixes integration errors, runs `cargo test --workspace`, rebuilds WASM, verifies the UI in a real browser, and commits each wave.
