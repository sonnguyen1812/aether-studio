# Aether WebAssembly ABI

This document specifies the C-ABI exports and memory layout of the Aether WASM module (`aether-wasm`), built to `web/aether_core.wasm`.

## Build

Build with `tools/build-wasm.ps1` (PowerShell):

```powershell
cargo build --release --target wasm32-unknown-unknown -p aether-wasm
Copy-Item "target\wasm32-unknown-unknown\release\aether_wasm.wasm" "web\aether_core.wasm" -Force
```

The module has no WASI imports; instantiate with `WebAssembly.instantiate(bytes, {})` and read `instance.exports`.

## Memory Safety & Buffer Rules

- Every call that may allocate (`aether_list_meta_ptr`, `aether_render`, `aether_metrics_ptr`) can grow linear memory and detach existing JS views.
- Always call the `_ptr()` / `_len()` getters **first**, then construct fresh `Uint8Array(wasm.memory.buffer, ptr, len)` or `Float32Array(wasm.memory.buffer, ptr, len)` views.
- Strings passed from JS are UTF-8 encoded into the scratch buffer and passed as `(ptr, len)` pairs. Invalid UTF-8 decodes to `""`.

## Memory Layout Conventions

### Scratch Buffer (4096 bytes, 16-byte aligned)
- Exported via `aether_scratch_ptr()` / `aether_scratch_len()` (always `4096`).
- Backed by a `#[repr(align(16))]` static array.
- Used for input strings (`id`, `key`, `val`) and for `aether_background` output (3 × `f32`, 12 bytes).
- `web/app.js` clamps string lengths to `aether_scratch_len()`; `tests/wasm_abi.mjs` asserts non-overflow.

### Pixel Buffer (Render Mode 0)
- Exported via `aether_pixel_ptr()`, `aether_pixel_len()`, `aether_pixel_width()`, `aether_pixel_height()`.
- Packed RGBA8, length = `width * height * 4` bytes; alpha is always `255`.
- Sized to the engine's logical `width × height` (clamped to `>= 64` on create/resize).

### Drawlist Buffers (Render Mode 1)
- **Segments**: `aether_segments_ptr()` / `aether_segments_len()` returns `Float32Array` element count (`len % 8 === 0`). Each segment is 8 `f32`:
  `x1, y1, x2, y2, r, g, b, a` (color channels in `0.0..=1.0`).
- **Circles**: `aether_circles_ptr()` / `aether_circles_len()` returns `Float32Array` element count (`len % 7 === 0`). Each circle is 7 `f32`:
  `x, y, radius, r, g, b, a`.
- **Background**: `aether_background(out_ptr)` writes 3 `f32` (`r, g, b` in `0.0..=1.0`) to `out_ptr`. Default clear is `[0.043, 0.055, 0.067]`.

### Meta JSON (`aether_list_meta_ptr` / `aether_list_meta_len`)
Cached once in a static `OnceLock<Vec<u8>>`. UTF-8 JSON array of simulation descriptors:
```json
[{
  "id": "string", "name": "string", "category": "string",
  "description": "string", "equation": "string", "defaultColormap": "viridis",
  "controls": [{
    "key": "string", "label": "string", "type": "range|toggle|select|button",
    "min": 0.0, "max": 1.0, "step": 0.01, "default": 0.5, "unit": "",
    "options": [{"value": "string", "label": "string"}]
  }],
  "presets": [{"id": "string", "name": "string"}]
}]
```

### Metrics JSON (`aether_metrics_ptr` / `aether_metrics_len`)
Re-serialized on each `aether_metrics_ptr()` call into `AetherEngine::json_buf`:
```json
{"metrics": [["Label", "formatted value"]], "plotKey": "series" | null, "plotValue": 0.0 | null}
```
With no active simulation it returns `{"metrics":[],"plotKey":null,"plotValue":null}`. Non-finite `plotValue` serializes as `null`.

## Exported Functions

| Function | Signature (WASM) | Behavior |
|---|---|---|
| `aether_ping` | `() -> i32` | Liveness check; returns `1`. |
| `aether_scratch_ptr` | `() -> *mut u8` | Pointer to 16-byte-aligned scratch buffer. |
| `aether_scratch_len` | `() -> usize` | Scratch capacity (`4096`). |
| `aether_list_meta_ptr` | `() -> *const u8` | Pointer to cached meta JSON bytes. |
| `aether_list_meta_len` | `() -> usize` | Byte length of meta JSON. |
| `aether_create` | `(id_ptr, id_len, width: u32, height: u32, seed: u32) -> u32` | Creates simulation by id; returns `1` on success, `0` if unknown. Clamps width/height to `>= 64`. |
| `aether_resize` | `(width: u32, height: u32)` | Resizes active simulation (min `64`). |
| `aether_reset` | `()` | Resets active simulation. |
| `aether_apply_preset` | `(id_ptr, id_len)` | Applies preset id to active simulation. |
| `aether_step` | `(dt: f32)` | Advances physics by `dt` seconds. |
| `aether_set_param_f64` | `(key_ptr, key_len, value: f64)` | Sets `ParamValue::Float`. |
| `aether_set_param_bool` | `(key_ptr, key_len, value: u32)` | Sets `ParamValue::Bool(value != 0)`. |
| `aether_set_param_str` | `(key_ptr, key_len, val_ptr, val_len)` | Sets `ParamValue::Str` (key and value may sit at different scratch offsets). |
| `aether_pointer` | `(kind: u32, x: f32, y: f32, buttons: u32)` | Dispatches pointer event. |
| `aether_render` | `(colormap_id: i32) -> u32` | Renders frame; returns mode `0` (field RGBA) or `1` (drawlist). |
| `aether_pixel_ptr` | `() -> *const u8` | Pointer to RGBA8 pixel buffer. |
| `aether_pixel_len` | `() -> usize` | Byte length of pixel buffer. |
| `aether_pixel_width` | `() -> u32` | Last rendered field width (0 before field render). |
| `aether_pixel_height` | `() -> u32` | Last rendered field height. |
| `aether_segments_ptr` | `() -> *const f32` | Pointer to segment float array. |
| `aether_segments_len` | `() -> usize` | Float count (`8` per segment). |
| `aether_circles_ptr` | `() -> *const f32` | Pointer to circle float array. |
| `aether_circles_len` | `() -> usize` | Float count (`7` per circle). |
| `aether_background` | `(out_ptr: *mut f32)` | Writes RGB background (3 floats); no-op if null. |
| `aether_metrics_ptr` | `() -> *const u8` | Serializes and returns metrics JSON pointer. |
| `aether_metrics_len` | `() -> usize` | Byte length of metrics JSON. |

## Enumerations

### Render Modes
- `0`: Field RGBA. Simulation implemented `render_field`; read pixel buffer (`width * height * 4` RGBA8 bytes).
- `1`: Drawlist. Simulation implemented `render_drawlist`; read `segments`, `circles`, and `background`. If no simulation is active, `aether_render` returns `0`.

### Pointer Kinds (`aether_pointer` `kind`)
- `0`: `Down`
- `1`: `Move`
- `2`: `Up`
- `3` (or any other value): `Wheel`

Coordinates `(x, y)` are in logical CSS pixels relative to the canvas. For `Wheel`, `buttons` is used as a binary direction flag (`1` when `deltaY > 0`, else `0`).

### Param Types
- Metadata control types: `range` (set via `aether_set_param_f64`), `toggle` (set via `aether_set_param_bool` with `0`/`1`), `select` (set via `aether_set_param_str`), `button` (not sent by UI controls).
- `web/app.js` also drives `seed` as an f64 via `aether_set_param_f64`.

### Colormaps (`aether_render` `colormap_id`)
`0` viridis, `1` inferno, `2` plasma, `3` magma, `4` turbo, `5` coolwarm, `6` ocean, `7` fire, `8` neon, `9` copper, `10` cyanotype, `11` grayscale. Out-of-range ids fall back to `viridis`.

## How `web/app.js` Calls the ABI

1. **Boot**: fetches `./aether_core.wasm`, instantiates, caches `scratchPtr`, and parses meta JSON from `aether_list_meta_ptr()`/`aether_list_meta_len()`.
2. **Select sim**: writes sim id to scratch, calls `aether_create(scratchPtr, len, stageW, stageH, 1337)`, applies presets/params via `setParamF64`/`setParamBool`/`setParamStr` (writing key and value into scratch), and calls `aether_reset()` on reset.
3. **Resize**: updates canvas backing store and calls `aether_resize(stageW, stageH)`.
4. **Pointer events**: maps `pointerdown` → `0`, `pointermove` → `1`, `pointerup` → `2`, `wheel` → `3` with `e.offsetX/e.offsetY`.
5. **Frame loop**: calls `aether_step(dt)` (clamped `<= 0.05s`), then `renderFrame()`:
   - Mode `0`: copies `aether_pixel_ptr()`/`aether_pixel_len()` bytes into an offscreen `ImageData` and scales onto the main canvas.
   - Mode `1`: calls `aether_background(scratchPtr)`, fills canvas background, buckets segments by `rgba(r*255,g*255,b*255,a)` into `Path2D` strokes (1px, round cap), then buckets circles into `Path2D` fills using `globalCompositeOperation = "lighter"`.
6. **Metrics**: throttled to 160 ms (`updateMetrics`), decodes metrics JSON from `aether_metrics_ptr()`/`aether_metrics_len()`, updates metric pills/table, and appends `plotValue` to the sparkline when `plotKey` is a string.

## ABI Test

`tests/wasm_abi.mjs` (Node 22+ ESM, `node tests/wasm_abi.mjs`) verifies all 26 exports, 16-byte scratch alignment, meta JSON shape, and runs every simulation through create/resize/reset/preset/params/pointer/step/render/metrics.
