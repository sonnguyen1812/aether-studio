# Aether CLI & Server Practical Guide

This guide covers day-to-day use of the `aether-cli` binary and the zero-dependency `aether-server` HTTP server. All commands reflect the current Rust sources in `crates/aether-cli/src/main.rs` and `crates/aether-server/src/main.rs`.

## Build

```powershell
# On Windows, ensure Cargo is on PATH if needed
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

cargo build --release -p aether-cli -p aether-server
```

Binaries are written to `target\release\aether-cli.exe` and `target\release\aether-server.exe` (drop `.exe` on Unix). Build in release mode for meaningful timings; the workspace profile enables `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, and `strip = true`.

## `aether-cli` Commands

Running `aether-cli` with no arguments defaults to `list`. An unrecognized command prints the built-in help text and exits `0`.

```text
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

### Inspect simulations

- `list [--category <cat>]` — prints `ID`, `CATEGORY`, `NAME`, `PRESETS`. Both `--category <cat>` and `--category=<cat>` work (case-insensitive). A missing value after `--category` exits `1`.
- `info <sim_id>` — prints id, name, category, description, equation, default colormap, controls (`key`, `type` = `range|select|toggle|button`, default, min, max, step, label, optional unit/options), presets, and initial metrics sampled at `160x120`, seed `1337` (steps once by `1/60` if initial metrics are empty).
- `meta` — prints the full simulation metadata catalog as JSON (`list_meta_json()`).

```powershell
.\target\release\aether-cli.exe list
.\target\release\aether-cli.exe list --category Gravity
.\target\release\aether-cli.exe info nbody
.\target\release\aether-cli.exe meta
```

### Run and inspect metrics

- `run [sim_id] [steps] [preset]` — defaults: `sim_id = nbody`, `steps = 120`, `800x600`, seed `1337`, `dt = 1/60`, renders with `copper`. Prints one JSON line with `sim`, `steps`, `ms`, `msPerStep`, `renderMode`, and embedded `metrics`.
- `metrics <sim_id> [--steps N] [--dt D] [--format csv|json] [--width W] [--height H] [--preset ID]` — defaults: `nbody`, `120` steps, `dt = 1/60`, `csv`, `800x600`, no preset. CSV prints `key,value` lines; JSON prints `{"sim":...,"steps":...,"metrics":[["key","value"],...],"plotValue":<number|null>}`. Invalid/missing numeric flag values keep defaults; any `--format` other than `json` outputs CSV.

```powershell
.\target\release\aether-cli.exe run nbody 120 figure_eight
.\target\release\aether-cli.exe metrics nbody --steps 600 --preset figure_eight --format json
.\target\release\aether-cli.exe metrics seismic --steps 60 --width 640 --height 480 --format json
```

### Benchmarks and convergence

- `bench [steps]` — default `60` steps at `640x480`, seed `1337`, `dt = 1/60`, plus one render using `colormap_name(0)` (`viridis`). Prints a JSON array (`sim`, `steps`, `simMs`, `msPerStep`, `renderMs`, `renderMode`) and an aligned table.
- `bench-suite [steps]` — default `60` steps, `640x480`, seed `1337`, repeated `3` times per simulation. Reports `minMsPerStep`, `medianMsPerStep`, `meanMsPerStep`, `renderMs` (median), `renderMode`, and `outputBufferBytes`.
- `convergence` — runs numerical order and invariant studies (RK4 order, Velocity Verlet drift, FFT round-trip/scaling `256..16384`, figure-8 drift, and per-simulation conservation studies). Prints JSON followed by readable tables.

```powershell
.\target\release\aether-cli.exe bench 60
.\target\release\aether-cli.exe bench-suite 60
.\target\release\aether-cli.exe convergence
```

### Validation, fuzzing, and reports

- `validate` — all sims at `320x240`, seed `1337`: `reset()`, 20 steps at `1/60`, default-colormap render, buffer checks (field `len == w*h*4`; drawlist segments `% 8 == 0`, circles `% 7 == 0`, finite values/background), and finite non-empty metrics. Exits `1` on failure.
- `check-all` — same checks at `480x360` and 15 steps. Exits `1` on failure.
- `fuzz [seeds]` — default `4` (minimum `1`) deterministic seeds (`1000 + s`) at `160x120`; runs 12 random parameter/pointer/step ops plus 4 steps, render, buffer, and finite-metric checks. Exits `1` on failure.
- `report [out.json]` — 30 steps at `640x480` for every sim with `default` plus its first preset; extracts energy/norm metrics. Writes JSON to `out.json` when supplied.

```powershell
.\target\release\aether-cli.exe validate
.\target\release\aether-cli.exe check-all
.\target\release\aether-cli.exe fuzz 8
.\target\release\aether-cli.exe report bench_report.json
```

### Rendering and gallery

- `render <sim> <steps> <out.ppm> [preset] [width] [height] [colormap]` — defaults: `fluid`, `60`, `frame.ppm`, no preset (empty or `-` skips), `640`, `480`, `copper`. Writes binary PPM (`P6`). Rejects drawlist simulations with exit code `1` because they do not produce RGBA pixel buffers.
- `gallery [out_dir]` — default `gallery`. Runs every sim at `480x360`, seed `1337`, first preset if present, 45 steps; writes `<id>.ppm` (field) or `<id>.json` (drawlist) plus `index.html`.

```powershell
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
.\target\release\aether-cli.exe render quantum 60 quantum.ppm double_slit 320 240 cyanotype
.\target\release\aether-cli.exe gallery gallery
```

### Internal helper

- `pointer` — not listed in help; creates `nbody` at `800x600`, seed `1337`, sends one `PointerKind::Down` event at `(0.0, 0.0)` with button `1`, and prints nothing.

## `aether-server` Usage

```powershell
# Defaults: port 4173, web_root "web", bound to 127.0.0.1
.\target\release\aether-server.exe

# Explicit port and static directory
.\target\release\aether-server.exe 4173 web
.\target\release\aether-server.exe 8080 web
```

The server binds `127.0.0.1:<port>`, accepts only `GET` and `HEAD` (other methods return `405 Method Not Allowed`), maps `/` to `/index.html`, and checks canonical paths to keep static reads inside `web_root`.

### Routes

| Route | Behavior | `Cache-Control` |
| --- | --- | --- |
| `/health` | JSON `{"status":"ok","sims":N}` | `no-store` |
| `/api/sims` | Full simulation metadata JSON array (`list_meta_json()`) | `no-cache` |
| `/credit.json` | Serves `.audit/credit_latest.json` as `application/json; charset=utf-8` (404 if missing) | `no-store` |
| `/*` | Static files from `web_root` (404 if missing or outside root) | `no-cache` for html/css/js/mjs/wasm; `no-store` otherwise |

### MIME types

| Extension | `Content-Type` |
| --- | --- |
| `.html` | `text/html; charset=utf-8` |
| `.css` | `text/css; charset=utf-8` |
| `.js`, `.mjs` | `text/javascript; charset=utf-8` |
| `.json` | `application/json; charset=utf-8` |
| `.webmanifest` | `application/manifest+json; charset=utf-8` |
| `.wasm` | `application/wasm` |
| `.woff2` | `font/woff2` |
| `.svg` | `image/svg+xml` |
| `.png` | `image/png` |
| `.ppm` | `image/x-portable-pixmap` |
| `.md` | `text/markdown; charset=utf-8` |
| Other | `application/octet-stream` |

### Health and API checks

```powershell
# PowerShell
Invoke-RestMethod http://127.0.0.1:4173/health
Invoke-RestMethod http://127.0.0.1:4173/api/sims

# curl (inspect status, headers, and cache-control)
curl.exe -i http://127.0.0.1:4173/health
curl.exe -i http://127.0.0.1:4173/api/sims
```

### Optional UI smoke test

With `aether-server` serving `web/` on port `4173` and Node 22+ available:

```powershell
node tests/ui_e2e.mjs
```

The script expects `http://127.0.0.1:4173/` and checks the browser studio end to end (requires the `dev-browser` CLI).
