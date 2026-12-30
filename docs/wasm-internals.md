# Aether WASM Internals

This document explains the internals of the Aether WebAssembly module (`crates/aether-wasm/src/lib.rs`), its linear-memory buffers, error handling, and how `web/app.js` consumes the exported C ABI. For the concise contract see [`wasm-abi.md`](./wasm-abi.md).

## Build & Instantiation

- Build: `cargo build --release --target wasm32-unknown-unknown -p aether-wasm`, copied to `web/aether_core.wasm` (`tools/build-wasm.ps1`).
- The module has no imports; `web/app.js` and `tests/wasm_abi.mjs` both call `WebAssembly.instantiate(bytes, {})`.
- Linear memory is the exported `WebAssembly.Memory` named `memory`.

## Module State

Three statics live in `crates/aether-wasm/src/lib.rs`:

| Static | Type | Purpose |
|---|---|---|
| `ENGINE` | `OnceLock<Mutex<AetherEngine>>` | One active simulation, pixel buffer, `DrawList`, metrics JSON buffer. |
| `META_BUF` | `OnceLock<Vec<u8>>` | Cached UTF-8 JSON array built once by `list_meta_json()`. |
| `SCRATCH` | `OnceLock<Mutex<AlignedScratch>>` | 4096-byte staging buffer, `#[repr(align(16))]`. |

Every export that touches engine state acquires the mutex (`engine().lock().unwrap()`). One module instance hosts exactly one `AetherEngine`; there is no multi-simulation state.

## Exported Functions (26)

### Lifecycle and simulation control
| Export | WASM signature | Behavior |
|---|---|---|
| `aether_ping` | `() -> i32` | Liveness probe; always returns `1`. |
| `aether_create` | `(id_ptr, id_len, width: u32, height: u32, seed: u32) -> u32` | Calls `AetherEngine::create(id, width, height, seed as u64)`. Clamps width/height to `>= 64`. Returns `1` on success, `0` if `create_sim` rejects the id. |
| `aether_resize` | `(width: u32, height: u32)` | Clamps to `>= 64` and forwards to the active sim. |
| `aether_reset` | `()` | Resets the active sim. |
| `aether_apply_preset` | `(id_ptr, id_len)` | Applies a preset id to the active sim. |
| `aether_step` | `(dt: f32)` | Advances the active sim by `dt` seconds. |

### Parameters and pointer input
| Export | WASM signature | Behavior |
|---|---|---|
| `aether_set_param_f64` | `(key_ptr, key_len, value: f64)` | Sets `ParamValue::Float`. |
| `aether_set_param_bool` | `(key_ptr, key_len, value: u32)` | Sets `ParamValue::Bool(value != 0)`. |
| `aether_set_param_str` | `(key_ptr, key_len, val_ptr, val_len)` | Sets `ParamValue::Str`; key and value can sit at different scratch offsets. |
| `aether_pointer` | `(kind: u32, x: f32, y: f32, buttons: u32)` | `0` Down, `1` Move, `2` Up, any other value Wheel. |

### Rendering and buffers
| Export | WASM signature | Behavior |
|---|---|---|
| `aether_render` | `(colormap_id: i32) -> u32` | Maps the id with `colormap_name` and calls `AetherEngine::render`. Returns `0` (field RGBA) or `1` (drawlist); `0` if no sim is active. |
| `aether_pixel_ptr` / `aether_pixel_len` | `() -> *const u8` / `() -> usize` | Pointer and byte length of `pixel_buf` (RGBA8). |
| `aether_pixel_width` / `aether_pixel_height` | `() -> u32` | Dimensions of the last successful field render (`0` before any field render). |
| `aether_segments_ptr` / `aether_segments_len` | `() -> *const f32` / `() -> usize` | Flat segment array and its **f32 element** count (`len % 8 == 0`). |
| `aether_circles_ptr` / `aether_circles_len` | `() -> *const f32` / `() -> usize` | Flat circle array and its **f32 element** count (`len % 7 == 0`). |
| `aether_background` | `(out_ptr: *mut f32)` | Writes 3 `f32` RGB channels; no-op when `out_ptr` is null. |

### Scratch, metadata, and metrics
| Export | WASM signature | Behavior |
|---|---|---|
| `aether_scratch_ptr` / `aether_scratch_len` | `() -> *mut u8` / `() -> usize` | Scratch pointer and capacity (always `4096`). |
| `aether_list_meta_ptr` / `aether_list_meta_len` | `() -> *const u8` / `() -> usize` | Pointer and byte length of the cached meta JSON. |
| `aether_metrics_ptr` | `() -> *const u8` | Calls `AetherEngine::metrics_json()`, re-serializing into `json_buf`, and returns its pointer. |
| `aether_metrics_len` | `() -> usize` | Returns `json_buf.len()` from the most recent `aether_metrics_ptr` call. |

## Memory Layout

### Scratch buffer (4096 bytes, 16-byte aligned)
`AlignedScratch([u8; 4096])` with `#[repr(align(16))]`. Holds UTF-8 input strings (`id`, `key`, `val`) passed as `(ptr, len)` pairs, and receives the 3-float background output from `aether_background`. `web/app.js` clamps encoded strings to `aether_scratch_len()`; `tests/wasm_abi.mjs` asserts no overflow and checks `scratchPtr % 16 === 0`.

### Meta JSON (`aether_list_meta_ptr` / `aether_list_meta_len`)
Built once by `aether_core::engine::list_meta_json()` into `META_BUF`. Array of objects:
`id`, `name`, `category`, `description`, `equation`, `defaultColormap`, `controls[]` (`key`, `label`, `type` = `range|select|toggle|button`, `min`, `max`, `step`, `default`, `unit`, `options[]` of `{value, label}`), and `presets[]` of `{id, name}`. All strings are escaped by `json_escape` (`"`, `\`, `\n`, `\r`, `\t`, and `< 0x20` as `\uXXXX`).

### Field buffer — render mode 0
`AetherEngine::render` sizes `pixel_buf` to `width * height * 4` bytes (zero-filled on resize) and calls `sim.render_field(&mut pixel_buf, w, h, colormap)`. On `true` it records `pixel_w = w`, `pixel_h = h`, `render_mode = 0`. The buffer is packed RGBA8, row-major, 4 bytes per pixel; alpha is `255`.

### DrawList buffers — render mode 1
When `render_field` returns `false`, `render` calls `drawlist.clear([0.043, 0.055, 0.067])` then `sim.render_drawlist(&mut drawlist, w, h)` and sets `render_mode = 1`.
- `segments`: `Vec<f32>`, **8 floats per segment**: `x1, y1, x2, y2, r, g, b, a` (color channels in `0.0..=1.0`).
- `circles`: `Vec<f32>`, **7 floats per circle**: `x, y, radius, r, g, b, a`.
- `background`: `[f32; 3]`, read through `aether_background(out_ptr)`; default `[0.043, 0.055, 0.067]`.

`aether_segments_len` / `aether_circles_len` return float element counts, not byte counts. `_ptr()` points into the `Vec<f32>` storage and stays valid until the next `aether_render`.

### Metrics JSON (`aether_metrics_ptr` / `aether_metrics_len`)
Re-serialized on each `aether_metrics_ptr()` call into `AetherEngine::json_buf`:
`{"metrics":[["Label","value"],...],"plotKey":"name"|null,"plotValue":number|null}`.
With no active sim it returns `{"metrics":[],"plotKey":null,"plotValue":null}`. Non-finite `plotValue` is emitted as `null`.

## Error Handling

- No export throws JS exceptions or returns error structs. `aether_create` signals failure with `0`; `aether_render` returns `0` when no sim is active; all other mutators are silent no-ops when `sim` is `None` or the key/preset is unknown.
- `slice_from_ptr` returns `&[]` for null pointers or zero lengths; `str_from_ptr` decodes UTF-8 with `unwrap_or("")`, so invalid UTF-8 becomes an empty string.
- `aether_background` returns immediately on a null `out_ptr`.
- `aether_create` updates `width`, `height`, `seed` (clamped) before trying `create_sim`; on failure it returns `0` and leaves the previous `sim` in place.
- Rust panics (including mutex poisoning via `.lock().unwrap()`) are not caught and trap the module instance.
- **Memory growth**: `aether_list_meta_ptr` (first-time init), `aether_render` (pixel buffer resize, drawlist pushes), and `aether_metrics_ptr` (JSON string growth) may grow linear memory and detach existing JS typed-array views. Always fetch `_ptr()` / `_len()` first, then build a fresh view; note `aether_metrics_len` only reflects the buffer after `aether_metrics_ptr` has serialized it.

## How `web/app.js` Consumes the ABI

1. **Boot (`initWasm`)**: fetches `./aether_core.wasm`, instantiates with `{}`, verifies `aether_create`, caches `scratchPtr = aether_scratch_ptr()`, and parses meta JSON using fresh `memoryU8(aether_list_meta_ptr(), aether_list_meta_len())`.
2. **String inputs**: `writeScratch` UTF-8 encodes with `TextEncoder`, clamps to `aether_scratch_len()`, writes at `scratchPtr`. `setParamF64` / `setParamBool` rewrite the key and call the matching export; `setParamStr` packs key at `scratchPtr` and value at `scratchPtr + klen`, splitting the 4096-byte capacity.
3. **Simulation selection (`selectSim`)**: calls `aether_create(scratchPtr, writeScratch(meta.id), stageW, stageH, 1337)`; on `0` shows a retryable loading error. Default colormap index comes from `meta.defaultColormap`, presets/controls are driven via `applyPreset` and the `setParam*` exports.
4. **Resize (`resizeCanvas`)**: canvas backing store scales by `devicePixelRatio` (capped at 2); `aether_resize(stageW, stageH)` receives logical CSS pixels (JS min 200, engine min 64).
5. **Pointer events**: `pointerdown` → `0`, `pointermove` → `1`, `pointerup` → `2`, `wheel` → `3` with `e.offsetX`, `e.offsetY`, and `e.buttons` (wheel passes `e.deltaY > 0 ? 1 : 0`).
6. **Frame loop**: `dt = min(0.05, (ts - lastTs) / 1000)`, `aether_step(dt)` while running, then `renderFrame()`:
   - Mode `0`: reads pixel width/height/ptr/len, resizes an offscreen canvas and `ImageData`, copies bytes via `imageData.data.set(memoryU8(ptr, len))`, then `drawImage` scales to `stageW × stageH`.
   - Mode `1`: `aether_background(scratchPtr)` → `memoryF32(scratchPtr, 3)` fill; segments are bucketed by `rgba(r,g,b,a)` into `Path2D` strokes (1 px, round cap); circles are bucketed into `Path2D` arcs (radius `max(0.5, r)`) filled with `globalCompositeOperation = "lighter"`.
7. **Metrics (`updateMetrics`)**: throttled to 160 ms; decodes JSON from fresh `memoryU8(aether_metrics_ptr(), aether_metrics_len())` (JS evaluates `aether_metrics_ptr()` before `aether_metrics_len()`, so the length matches the just-serialized buffer), updates metric pills/table, and appends `plotValue` to the sparkline and 300-point history when `plotKey` is a string.
8. **Colormaps**: `web/app.js` sends the index of its `COLORMAPS` array (`0` viridis … `9` copper … `11` grayscale); out-of-range ids fall back to viridis inside `colormap_name`.

## ABI Test (`tests/wasm_abi.mjs`)

Node 22+ ESM (`node tests/wasm_abi.mjs`) loads `web/aether_core.wasm`, checks `memory` and all 26 exports, `aether_ping() === 1`, 16-byte scratch alignment, meta JSON shape (`>= 89` unique sims, non-empty controls and presets), then runs every simulation through create/resize/reset/preset/params/pointer/step/render/metrics, validating pixel length `width * height * 4`, segment/circle finiteness and stride, background finiteness, and metrics JSON shape.
