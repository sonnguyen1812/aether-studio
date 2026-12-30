# Data Formats

Exact serialization formats used by the Aether Studio web client (`web/app.js`), service worker (`web/sw.js`), WASM engine (`crates/aether-wasm/src/lib.rs`, `crates/aether-core/src/engine/mod.rs`), and `aether-server` (`crates/aether-server/src/main.rs`).

## URL Hash State

`serializeState()` builds a `URLSearchParams` string written as `#<query>` via `history.replaceState(null, "", "#" + serializeState())` (debounced 120 ms by `scheduleUrlUpdate()`):

```
#sim=pendulum&colormap=neon&preset=classic&p.gravity=9.81&p.damping=0.12
```

- Key order: `sim`, `colormap`, optional `preset`, then `p.<key>` in `meta.controls` order.
- `colormap` is one of: `viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`.
- `preset` is included only when `activePresetId` is truthy.
- Parameter keys skip `key === "preset"`, `type === "button"`, and entries not in `paramState`. When a preset is active, keys equal to `c.default` (string compare, boolean compare for toggles) are omitted. Toggles serialize as `"true"`/`"false"`; ranges/selects use `String(v)`.

`applyHashState(rawHash = location.hash)` strips the leading `#` and parses with `URLSearchParams`:

- `sim`: matched against `metaList` ids; falls back to current sim, then `metaList[0]`.
- `colormap` (fallback alias `cm`): accepted only if in `COLORMAPS`, else `meta.defaultColormap || "viridis"`.
- `preset`: a valid preset id applies that preset; an invalid id yields `null`. If `preset` is absent and no param keys (`p.*` or bare control keys) exist, the first preset (`meta.presets[0]`) is selected; otherwise no preset is selected.
- Params read `p.<key>` first, falling back to legacy bare `<key>`. `range`: `Number(raw)`, ignores non-finite values, clamps to `[min, max]`; `toggle`: `true` only for `"true"`, `"1"`, or `"on"`, else `false`; `select`: ignored if options exist and no option matches.
- If any parameter was overridden while `preset` was present in the hash, `activePresetId` is cleared to `null`.

## State JSON (`aether-state-<sim>-<timestamp>.json`)

Exported by `exportStateJson()` as 2-space pretty JSON:

```json
{"sim":"pendulum","preset":"classic","colormap":"neon","seed":1337,
 "params":{"gravity":9.81,"damping":0.12,"mode":"linear"},
 "notebook":[]}
```

- `sim` (string, required): simulation id in `metaList`.
- `preset` (string | null): active preset id or `null`.
- `colormap` (string): active colormap; invalid values fall back to `meta.defaultColormap || "viridis"`.
- `seed` (number | null): `paramState.seed ?? null`; on import, copied into `params.seed` when missing/null.
- `params` (object): copy of `paramState` (range → number, toggle → boolean, select → string). Must be a plain object if present (not `null`/array).
- `notebook` (array): Lab Notebook snapshot array (below); non-empty arrays are merged into localStorage on import.

`importStateData()` requires an object with a non-empty string `sim` matching a known simulation. An invalid/unknown `preset` becomes `null`. For each non-`preset`, non-button control present in `params`: `range` must be finite and clamps to `[min, max]`; `toggle` converts `"true"`/`"1"`/`"on"` to `true`, else `Boolean(raw)`; `select` must match an option when options exist (invalid values are counted and skipped). A valid `preset` is applied before params.

## Lab Notebook Snapshot

Stored in `localStorage["aether-notebook-v1"]` as a JSON array (newest first, max 40 entries). Exported as `aether-notebook.json` (2-space JSON array); import accepts an array, `{ "snapshots": [...] }`, or `{ "items": [...] }`.

```json
{"id":"1710000000000-ab12c","timestamp":1710000000000,
 "sim":"pendulum","simName":"Pendulum","preset":"classic","colormap":"neon",
 "params":{"gravity":9.81},
 "plot":{"key":"energy","count":42,"latest":0.998,"min":0.95,"max":1.0,"tail":[0.997,0.998]},
 "metrics":[["energy","0.998"],["angle","0.12"]]}
```

- `id`: `${Date.now()}-${randomBase36(5)}` on save; preserved on import if present.
- `timestamp`: Unix epoch milliseconds (`Date.now()`).
- `sim` / `simName`: simulation id and localized display name at save time.
- `preset`: preset id or `null`; `colormap`: colormap name; `params`: snapshot of `paramState`.
- `plot`: `null` when `plotHistory` is empty; otherwise `key` = `plotKey`, `count` = full `plotHistory.length`, `latest` = last value, `min`/`max`/`tail` (last up to 12 values).
- `metrics`: array of `[key, value]` string pairs from `lastMetrics`.
- Import merge: entries keyed by `id` (existing kept unless overwritten), entries without plain-object shape or non-empty `sim` skipped, sorted by `timestamp` descending, truncated to 40.

## Telemetry CSV (`aether-<sim>-telemetry.csv`)

Exported by `exportCSV()` (`text/csv;charset=utf-8`, LF line endings, trailing newline):

```csv
timestamp_ms,iso_timestamp,<plotKey-or-value>
1710000000000,2024-03-09T16:00:00.000Z,0.998
```

- Third column header: `(plotKey || "value").replace(/[",\n]/g, "_")`.
- One row per `plotHistory` point (rolling max 90 samples): `timestamp_ms` = `plotTimes[i]` epoch ms (`Date.now()` fallback), `iso_timestamp` = `new Date(ms).toISOString()`, value = raw JS stringification of `plotHistory[i]`.
- "Copy metrics" instead copies `lastMetrics` as headerless `key,value` lines (RFC-4180 quoting when a field contains `"`, `,`, or newline).

## Recording CSV (`aether-recording-<sim>-<timestamp>.csv`)

Created by `toggleRecording()`: samples immediately on start, every 200 ms via `recordSample()`, and once more on stop (`text/csv;charset=utf-8`, LF endings):

```csv
time_s,metric_key,value
0.000,energy,0.998
0.000,angle,0.12
0.200,energy,0.997
```

- `time_s`: `((performance.now() - recordStart) / 1000).toFixed(3)`.
- `metric_key`: sanitized `plotKey` (when `plotKey` and `plotHistory.length`) followed by every `[key, value]` in `lastMetrics`; `"`, `,`, and newline replaced with `_`.
- `value`: latest plot value or metric string value; multiple rows emitted per timestamp sample.

## WASM Metrics JSON

Read from WASM memory via `aether_metrics_ptr()` + `aether_metrics_len()` (UTF-8 bytes), produced by `AetherEngine::metrics_json()` and polled at most every 160 ms (or forced):

```json
{"metrics":[["energy","0.998"],["angle","0.12"]],"plotKey":"energy","plotValue":0.998}
```

- `metrics`: array of `[key, value]` pairs where both are JSON-escaped strings (values are pre-formatted strings).
- `plotKey` / `plotValue`: from `Simulation::primary_metric()`; when absent both are `null`; a non-finite `plotValue` is emitted as `null`.
- With no simulation loaded, the payload is `{"metrics":[],"plotKey":null,"plotValue":null}`.
- The client pushes `plotValue` into `plotHistory` only when `plotKey` is truthy and `plotValue` is a number, capping history at 90 points.

## Server JSON Endpoints

Served by `crates/aether-server/src/main.rs` (GET/HEAD only; non-GET/HEAD returns 405; default port 4173, web root `web`).

### `GET /api/sims`

`200 OK`, `Content-Type: application/json; charset=utf-8`, `Cache-Control: no-cache`. Body is `list_meta_json()` (identical bytes to WASM `aether_list_meta_ptr()`/`aether_list_meta_len()`): a JSON array of simulation metadata objects (76+ entries):

```json
{"id":"pendulum","name":"Pendulum","category":"Classical Mechanics",
 "description":"...","equation":"...","defaultColormap":"viridis",
 "controls":[{"key":"gravity","label":"Gravity","type":"range","min":0,"max":20,
   "step":0.1,"default":9.81,"unit":"m/s²","options":[]}],
 "presets":[{"id":"classic","name":"Classic"}]}
```

- Control `type` is `range` | `select` | `toggle` | `button`; `default` is number (`range`/`button`), boolean (`toggle`), or string (`select`); `options` is `[{ "value", "label" }]`.
- `GET /health` returns `{"status":"ok","sims":<count>}` with `Cache-Control: no-store`.

### `GET /credit.json`

Mapped to `.audit/credit_latest.json` (relative to server cwd) with `Content-Type: application/json; charset=utf-8` and `Cache-Control: no-store`; returns 404 if missing. Written by `tools/credit_watch.ps1`:

```json
{"checkedAt":"2026-12-30T16:00:00.0000000+00:00","latestEntryAt":"...",
 "balanceUsd":12.3456,"planName":"...","planCode":"...","expiry":"2026-12-31T11:17:00.0000000+07:00",
 "remainingHours":19.283,"spent15mUsd":0.1234,"spent60mUsd":0.5678,
 "burnPerHour15m":0.4936,"burnPerHour60m":0.5678,"targetBurnPerHour":0.6103,
 "projectedExhaustHours":25.01,"tokens15m":120000,"tokens60m":450000,
 "requests15m":12,"requests60m":45,"latestPromptTokens":9000,
 "latestCompletionTokens":1200,"latestDeltaUsd":-0.0123}
```

- `projectedExhaustHours` is `number | null`; all other numeric fields are numbers.
- The client fetches with `cache: "no-store"` on boot and every 15 s, using `balanceUsd` and `remainingHours` (defaulting missing values to `0`). `sw.js` bypasses service-worker caching for paths ending `/credit.json`.
