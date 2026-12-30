# Aether CLI (`aether-cli`)

`crates/aether-cli` is a workspace member of the Aether Rust + WebAssembly computational physics studio (`Cargo.toml`, workspace version `0.1.0`, edition `2021`, MIT). It depends only on `aether-core` and exposes a headless command-line interface for inspecting simulations, running metrics, rendering frames, benchmarking, and checking invariants.

## Build & Invocation

```sh
cargo build -p aether-cli --release
aether-cli [command] [args...]
```

Running `aether-cli` with no arguments defaults to `list`. Running an unrecognized command prints the built-in help text and exits `0`.

```text
Aether CLI — Rust computational physics engine

Usage:
  aether-cli list [--category <cat>] | meta | validate | check-all
  aether-cli info <sim_id>
  aether-cli run <sim_id> [steps] [preset]
  aether-cli bench [steps] | bench-suite [steps] | convergence
  aether-cli report [out.json]
  aether-cli fuzz [seeds]
  aether-cli gallery [out_dir]
  aether-cli render <sim> <steps> <out.ppm> [preset] [width] [height] [colormap]
  aether-cli metrics <sim_id> [--steps N] [--dt D] [--format csv|json] [--width W] [--height H] [--preset ID]
```

## Commands

### `list [--category <cat>]`
Lists all registered simulations with ID, category, name, and preset count. `--category <cat>` or `--category=<cat>` filters case-insensitively by category; missing a value after `--category` prints an error and exits `1`. Note: `list` does **not** accept `--json` (use `meta` for JSON metadata); other arguments are ignored.

```text
ID           CATEGORY         NAME                               PRESETS
```

### `meta`
Prints the full simulation metadata catalog as JSON (`list_meta_json()`).

### `info <sim_id>`
Prints metadata for one simulation: `id`, `name`, `category`, `description`, `equation`, `colormap`, controls (with `key`, `type` = `range|select|toggle|button`, `default`, `min`, `max`, `step`, `label`, optional `unit` and `options`), presets, and initial metrics sampled at `160x120` (seed `1337`; steps once by `1/60` if the initial metric list is empty). Missing `<sim_id>` or unknown ID exits `1`.

```text
id:          <id>
name:        <name>
category:    <category>
description: <description>
equation:    <equation>
colormap:    <default_colormap>
controls (N):
  - key=<key> type=<kind> default=<val> min=<min> max=<max> step=<step> label="<label>"
presets (N):
  - <preset_id> (<preset_name>)
metrics (N):
  - <metric_key>: <metric_value>
```

### `run [sim_id] [steps] [preset]`
Creates `<sim_id>` (default `nbody`) at `800x600`, seed `1337`, optionally applies `<preset>`, runs `steps` steps (default `120`) at `dt = 1/60`, renders with `copper`, and prints one JSON line:

```json
{"sim":"nbody","steps":120,"ms":12.345,"msPerStep":0.1029,"renderMode":0,"metrics":{...}}
```

`metrics` is the raw `metrics_json()` payload embedded in the object. Unknown simulation exits `1`.

### `bench [steps]`
Benchmarks every simulation at `640x480`, seed `1337`, for `steps` steps (default `60`) at `dt = 1/60`, plus one render using `colormap_name(0)`. Prints a JSON array (`sim`, `steps`, `simMs`, `msPerStep`, `renderMs`, `renderMode`) followed by a blank line and an aligned table:

```text
SIM           STEPS    SIM_MS   MS/STEP  RENDER_MS  MODE
```

### `bench-suite [steps]`
Runs `steps` (default `60`, minimum `1`) at `640x480`, seed `1337`, repeated `3` times per simulation. Prints one JSON array with `sim`, `category`, `steps`, `repeats`, `minMsPerStep`, `medianMsPerStep`, `meanMsPerStep`, `renderMs` (median render time), `renderMode`, and `outputBufferBytes` (`pixel_len` for field mode `0`, `(segments_len + circles_len) * 4` for drawlist mode).

### `convergence`
Runs numerical convergence and invariant studies with no arguments: RK4 and velocity Verlet harmonic oscillators (`dt = 0.2, 0.1, 0.05, 0.025`, `omega = 1`, `T = 10`), FFT round-trip accuracy/scaling (`256, 1024, 4096, 16384`), N-body figure-8 energy drift (`600` steps), and per-simulation physics studies (soliton, EM wave, hydrogen, Brownian, crystal growth, seismic, rigid body, percolation, GPE, elastic beam, spin wave, molecular dynamics, plasma PIC, quasicrystal, airfoil, slime mold, plus conservation studies for 25+ additional sims). Prints a single-line JSON report starting with `{"tool":"aether-cli convergence",...}`, followed by human-readable tables for RK4, Velocity Verlet, FFT, figure-8 drift, and `Recent simulation convergence/invariants (JSON):` lines.

### `validate`
Checks every simulation at `320x240`, seed `1337`: `reset()`, `20` steps at `1/60`, render with default colormap, buffer validation (field pixel length `w*h*4`; drawlist `segments % 8 == 0`, `circles % 7 == 0`, finite values; finite background), and metric validation (non-empty, no `nan`/`inf`, finite `plotValue`). Prints `PASS <id>` or `FAIL <id>: <errors>`, then:

```json
{"status":"PASS","sims":N,"passed":N,"failures":0,"failedSims":[]}
```

Exits `1` if any simulation fails.

### `check-all`
Same checks as `validate`, using `480x360` and `15` steps at `1/60`. Exits `1` on failure.

### `report [out.json]`
Runs every simulation for `30` steps at `640x480`, seed `1337`, with `default` plus its first preset (if different from `default`), rendering with each simulation's default colormap and collecting `energy`/`norm`/`hamiltonian`/`kinetic e`/`potential e` metrics into `energyNorm`. Prints a summary and, if `out.json` is provided, writes the JSON report (`{"tool":"aether-cli report","steps":30,"width":640,"height":480,"sims":[...]}`) and prints `Wrote JSON report to <path>`. Write errors exit `1`.

### `fuzz [seeds]`
For every simulation, runs `seeds` fuzz iterations (default `4`, minimum `1`) at `160x120` with seed `1000 + s`, performing `12` deterministic random operations (parameter change, pointer down/move/up/wheel, or step), `4` additional steps at `1/60`, default-colormap render, buffer check, and finite-metric check. Prints one JSON object:

```json
{"status":"PASS","seeds":4,"sims":N,"checks":M,"failures":0,"failedSims":[],"results":[...]}
```

Exits `1` if any check fails.

### `render [sim_id] [steps] [out.ppm] [preset] [width] [height] [colormap]`
Defaults: `sim_id = fluid`, `steps = 60`, `out.ppm = frame.ppm`, `preset = none` (empty or `-` skips), `width = 640`, `height = 480`, `colormap = copper`. Creates the sim at `width x height`, seed `1337`, applies the preset if set, steps at `1/60`, renders, and writes a binary `P6` PPM (`P6\n<w> <h>\n255\n` + RGB bytes). Prints `wrote <out.ppm> (<w>x<h>)`. Exits `1` on unknown simulation, drawlist-only rendering, invalid pixel buffer, or write failure.

### `gallery [out_dir]`
Defaults to `gallery`. Creates the directory, runs every simulation at `480x360`, seed `1337`, with its first preset for `45` steps at `1/60`, renders with the default colormap, writes `<id>.ppm` for field mode `0` or `<id>.json` for drawlist mode (`renderMode: 1`, buffer lengths, background RGB, metrics), and writes `<out_dir>/index.html`. Prints `wrote <out_dir>/index.html (N sims)`. Directory/index write failures exit `1`.

### `metrics [sim_id] [--steps N] [--dt D] [--format csv|json] [--width W] [--height H] [--preset ID]`
Defaults: `sim_id = nbody`, `--steps 120`, `--dt 0.016666666666666666` (`1/60`), `--format csv`, `--width 800`, `--height 600`, no preset. Flags are parsed from argument 3 onward; invalid/missing numeric values are ignored and keep defaults. `--format` is lowercased, and anything other than `json` outputs CSV. Creates at `width x height`, seed `1337`, steps `steps` times by `dt as f32`, then prints metrics:

- CSV (`--format csv`, default): one `key,value` pair per line (no header).
- JSON (`--format json`): `{"sim":"nbody","steps":120,"metrics":[["key","value"],...],"plotValue":<number|null>}`.

Exits `1` on unknown simulation or metric parse failure.

### `pointer`
Internal helper not listed in help: creates `nbody` at `800x600`, seed `1337`, sends one `PointerKind::Down` event at `(0.0, 0.0)` with button `1`, and prints nothing.

## Exit Codes

| Code | Meaning |
| --- | --- |
| `0` | Command succeeded (also returned for unrecognized commands after printing help). |
| `1` | Invalid/missing required argument (`list --category`, `info`), unknown simulation (`info`, `run`, `render`, `metrics`), `render` on a drawlist sim or invalid pixel buffer, file write/create errors (`report`, `render`, `gallery`), metric parse errors (`metrics`), or failed checks (`fuzz`, `validate`, `check-all`). |
