# Installing & Running Aether

This guide covers local setup, building the WebAssembly engine and native binaries, serving and installing the browser studio as a PWA, running the CLI, and verifying the build.

## Prerequisites

- **Rust toolchain** (`rustup`, `cargo`, `rustc`) with the WebAssembly target installed once:
  ```powershell
  rustup target add wasm32-unknown-unknown
  ```
- **Node.js 22+** for the ESM checks (`tests/wasm_abi.mjs`, `tests/i18n_check.mjs`, and optional `tests/ui_e2e.mjs`).
- **PowerShell on Windows** (`powershell` or PowerShell 7+ `pwsh`). `tools/check-all.ps1` invokes `pwsh`, so PowerShell 7+ is recommended. If Cargo is not on `PATH`, add it for the session:
  ```powershell
  $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
  ```
- **Optional**: the `dev-browser` CLI for the browser end-to-end test (`tests/ui_e2e.mjs`).

## 1. Build the WASM Engine

Build the `aether-wasm` crate for `wasm32-unknown-unknown` and copy the artifact to `web/aether_core.wasm`:

```powershell
powershell -NoProfile -File tools/build-wasm.ps1
```

`tools/build-wasm.ps1` prepends `C:\Users\AvadaGroup\.cargo\bin` to `PATH`, runs `cargo build --release --target wasm32-unknown-unknown -p aether-wasm`, and copies `target\wasm32-unknown-unknown\release\aether_wasm.wasm` to `web\aether_core.wasm`. If your Cargo lives in a different directory, run the `cargo build` command directly and copy the resulting `.wasm` file to `web\aether_core.wasm` manually.

## 2. Build the Native CLI and Server

Build the zero-dependency native binaries in release mode:

```powershell
cargo build --release -p aether-cli -p aether-server
```

This produces `target\release\aether-cli.exe` and `target\release\aether-server.exe` on Windows (omit `.exe` on Linux/macOS).

## 3. Serve the Studio Locally

Start the built-in static server from the repository root:

```powershell
.\target\release\aether-server.exe 4173 web
```

Arguments are optional: the defaults are port `4173` and web root `web`. The server binds `127.0.0.1:<port>`, accepts only `GET` and `HEAD`, maps `/` to `/index.html`, exposes `/health` (`{"status":"ok","sims":N}`) and `/api/sims`, serves `/credit.json` from `.audit/credit_latest.json` (404 if missing), and restricts static reads to `web_root`.

You can also use any other static HTTP server pointed at `web/`, provided it sends `.wasm` as `application/wasm`, `.webmanifest` as `application/manifest+json`, and `.js`/`.mjs` as JavaScript. Do not open `web/index.html` via `file://`, because ES modules, `fetch`, and `WebAssembly.instantiate` require HTTP.

Open the studio in a modern browser at:

```text
http://127.0.0.1:4173/
```

## 4. Install as a PWA & Offline Behavior

- **Manifest & icon**: `web/manifest.webmanifest` sets `display: "standalone"`, `start_url: "./"`, theme colors, and `./favicon.svg` icons. Use the browser's Install App / Add to Home Screen prompt to install it.
- **Service worker**: the studio registers `web/sw.js` (cache name `aether-v27`). Service workers require a secure context (`http://127.0.0.1`, `http://localhost`, or HTTPS).
- **Precaching**: on `install`, `web/sw.js` caches the app shell (`index.html`, `styles.css`, `app.js`, `i18n*.js`, `aether_core.wasm`, `manifest.webmanifest`, `favicon.svg`, and self-hosted `.woff2` fonts).
- **Fetch strategy**: navigation, document, script, and style requests (and `.html`/`.js`/`.css`/`.wasm` URLs) use network-first with cache fallback (falling back to `./index.html` for navigations). Other same-origin and font assets use cache-first. `/credit.json` is never cached.
- **Cache version bump**: whenever you change any cached file under `web/` (especially `aether_core.wasm`), increment `CACHE` in `web/sw.js` (for example, `"aether-v27"` to `"aether-v28"`). On `activate`, the worker deletes old caches and calls `clients.claim()`.

## 5. Run the CLI

`aether-cli` runs simulations natively without a browser:

```powershell
.\target\release\aether-cli.exe list
.\target\release\aether-cli.exe info nbody
.\target\release\aether-cli.exe run nbody 120 figure_eight
.\target\release\aether-cli.exe metrics nbody --steps 600 --preset figure_eight --format json
.\target\release\aether-cli.exe bench 60
.\target\release\aether-cli.exe validate
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
```

See [cli-server-guide.md](cli-server-guide.md) for the full command and route reference.

## 6. Verify the Installation

Run the repository check script from the root:

```powershell
pwsh -NoProfile -File tools/check-all.ps1
```

It executes four steps in order and exits `0` only if all pass:

1. `cargo test --workspace`
2. `pwsh -NoProfile -File tools/build-wasm.ps1`
3. `node tests/wasm_abi.mjs`
4. `node tests/i18n_check.mjs`

To run the optional browser UI smoke test, keep `aether-server` running on port `4173` serving `web/` and run `node tests/ui_e2e.mjs` (requires the `dev-browser` CLI).
