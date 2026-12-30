#!/usr/bin/env node
// tests/wasm_abi.mjs — zero-dependency ABI + smoke test for web/aether_core.wasm (Node 22+ ESM).
// Usage: node tests/wasm_abi.mjs

import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const WASM_PATH = path.join(ROOT, "web", "aether_core.wasm");

const WIDTH = 640;
const HEIGHT = 480;
const SEED = 1337;
const COLORMAP_ID = 9; // "copper"
const STEP_COUNT = 20;
const DT = 1 / 60;

const REQUIRED_FUNCTIONS = [
  "aether_ping",
  "aether_list_meta_ptr", "aether_list_meta_len",
  "aether_scratch_ptr", "aether_scratch_len",
  "aether_create", "aether_resize", "aether_reset", "aether_apply_preset",
  "aether_step",
  "aether_set_param_f64", "aether_set_param_bool", "aether_set_param_str",
  "aether_pointer", "aether_render",
  "aether_pixel_ptr", "aether_pixel_len", "aether_pixel_width", "aether_pixel_height",
  "aether_segments_ptr", "aether_segments_len",
  "aether_circles_ptr", "aether_circles_len",
  "aether_background",
  "aether_metrics_ptr", "aether_metrics_len",
];

const encoder = new TextEncoder();
const decoder = new TextDecoder();

function fail(message) { throw new Error(message); }
function assert(condition, message) { if (!condition) fail(message); }

let wasm;
let scratchPtr = 0;
let scratchCap = 0;

// Always create fresh views: wasm calls (meta init, render, metrics) may grow memory and detach old buffers.
const memU8 = (ptr, len) => new Uint8Array(wasm.memory.buffer, ptr, len);
const memF32 = (ptr, len) => new Float32Array(wasm.memory.buffer, ptr, len);

function writeScratch(text) {
  const bytes = encoder.encode(text);
  assert(bytes.length <= scratchCap, `scratch overflow for "${text}" (${bytes.length} > ${scratchCap})`);
  memU8(scratchPtr, bytes.length).set(bytes);
  return bytes.length;
}

function applyPreset(id) {
  const len = writeScratch(id);
  wasm.aether_apply_preset(scratchPtr, len);
}

function setParamF64(key, value) {
  const len = writeScratch(key);
  wasm.aether_set_param_f64(scratchPtr, len, value);
}

function setParamBool(key, value) {
  const len = writeScratch(key);
  wasm.aether_set_param_bool(scratchPtr, len, value ? 1 : 0);
}

function setParamStr(key, value) {
  const kb = encoder.encode(key);
  const vb = encoder.encode(String(value));
  assert(kb.length + vb.length <= scratchCap, `scratch overflow for ${key}=${value}`);
  const buf = memU8(scratchPtr, kb.length + vb.length);
  buf.set(kb, 0);
  buf.set(vb, kb.length);
  wasm.aether_set_param_str(scratchPtr, kb.length, scratchPtr + kb.length, vb.length);
}

function pickRangeValue(control, fraction) {
  const min = Number(control.min), max = Number(control.max);
  if (Number.isFinite(min) && Number.isFinite(max) && max > min) {
    return Number((min + (max - min) * fraction).toFixed(4));
  }
  const def = Number(control.default);
  return Number.isFinite(def) ? def : 1;
}

function testSim(meta) {
  const id = meta.id;
  const idLen = writeScratch(id);
  const created = wasm.aether_create(scratchPtr, idLen, WIDTH, HEIGHT, SEED);
  assert(created === 1, `aether_create returned ${created}`);
  wasm.aether_resize(WIDTH, HEIGHT);
  wasm.aether_reset();

  const preset = meta.presets[0];
  assert(preset && typeof preset.id === "string" && preset.id.length > 0, "first preset has no id");
  applyPreset(preset.id);

  const controls = meta.controls;
  const ranges = controls.filter((c) => c.type === "range");
  assert(ranges.length > 0, "no range (f64) control to exercise");
  setParamF64(ranges[0].key, pickRangeValue(ranges[0], 0.65));
  const setKeys = [ranges[0].key];

  const toggle = controls.find((c) => c.type === "toggle");
  const select = controls.find((c) => c.type === "select" && Array.isArray(c.options) && c.options.length > 0);
  if (toggle) {
    setParamBool(toggle.key, !toggle.default);
    setKeys.push(toggle.key);
  } else if (ranges.length > 1) {
    setParamF64(ranges[1].key, pickRangeValue(ranges[1], 0.35));
    setKeys.push(ranges[1].key);
  }
  if (select) {
    const option = select.options.find((o) => o.value !== select.default) || select.options[0];
    setParamStr(select.key, option.value);
    setKeys.push(select.key);
  }
  assert(setKeys.length >= 2, `expected >= 2 params set, got ${setKeys.length}`);

  const cx = WIDTH / 2, cy = HEIGHT / 2;
  wasm.aether_pointer(0, cx, cy, 1);           // Down
  wasm.aether_pointer(1, cx + 48, cy - 24, 1); // Move
  wasm.aether_pointer(3, cx, cy, 1);           // Wheel
  wasm.aether_pointer(2, cx + 48, cy - 24, 0); // Up

  for (let i = 0; i < STEP_COUNT; i++) wasm.aether_step(DT);

  const mode = wasm.aether_render(COLORMAP_ID);
  let renderNote;
  if (mode === 0) {
    const ptr = wasm.aether_pixel_ptr();
    const len = wasm.aether_pixel_len();
    const pw = wasm.aether_pixel_width();
    const ph = wasm.aether_pixel_height();
    assert(pw === WIDTH && ph === HEIGHT, `pixel dims ${pw}x${ph} != ${WIDTH}x${HEIGHT}`);
    assert(len === WIDTH * HEIGHT * 4, `pixel len ${len} != ${WIDTH * HEIGHT * 4}`);
    const pixels = memU8(ptr, len);
    let nonZero = 0;
    for (let i = 0; i < pixels.length; i++) if (pixels[i] !== 0) nonZero++;
    assert(nonZero > 0, "pixel buffer is all zeros");
    renderNote = `pixel ${WIDTH}x${HEIGHT} (${nonZero}/${len} non-zero)`;
  } else {
    const segPtr = wasm.aether_segments_ptr();
    const segLen = wasm.aether_segments_len();
    const circPtr = wasm.aether_circles_ptr();
    const circLen = wasm.aether_circles_len();
    assert(segLen % 8 === 0, `segments len ${segLen} is not a multiple of 8`);
    assert(circLen % 7 === 0, `circles len ${circLen} is not a multiple of 7`);
    assert(segLen > 0 || circLen > 0, `drawlist mode ${mode} produced no segments or circles`);
    const segments = segLen > 0 ? memF32(segPtr, segLen) : new Float32Array(0);
    for (let i = 0; i < segments.length; i++) assert(Number.isFinite(segments[i]), `non-finite segment value at ${i}`);
    const circles = circLen > 0 ? memF32(circPtr, circLen) : new Float32Array(0);
    for (let i = 0; i < circles.length; i++) assert(Number.isFinite(circles[i]), `non-finite circle value at ${i}`);
    wasm.aether_background(scratchPtr);
    const bg = memF32(scratchPtr, 3);
    for (let i = 0; i < 3; i++) assert(Number.isFinite(bg[i]), `non-finite background channel ${i}`);
    renderNote = `drawlist mode ${mode} (${segLen / 8} segs, ${circLen / 7} circles)`;
  }

  // Getters before views: aether_metrics_ptr serializes JSON and may grow memory.
  const metricsPtr = wasm.aether_metrics_ptr();
  const metricsLen = wasm.aether_metrics_len();
  assert(metricsLen > 0, "metrics JSON is empty");
  const metricsText = decoder.decode(memU8(metricsPtr, metricsLen));
  let metrics;
  try { metrics = JSON.parse(metricsText); }
  catch (err) { fail(`metrics JSON parse failed: ${err.message}`); }
  assert(metrics && Array.isArray(metrics.metrics), "metrics.metrics is not an array");
  assert(metrics.metrics.length > 0, "metrics array is empty");
  for (const entry of metrics.metrics) {
    assert(Array.isArray(entry) && entry.length === 2 && typeof entry[0] === "string" && typeof entry[1] === "string",
      `malformed metric entry: ${JSON.stringify(entry)}`);
  }
  if (metrics.plotValue !== null && metrics.plotValue !== undefined) {
    assert(typeof metrics.plotValue === "number" && Number.isFinite(metrics.plotValue),
      `plotValue is not finite: ${metrics.plotValue}`);
  }

  const plotNote = metrics.plotValue != null ? `, plot=${metrics.plotValue}` : "";
  return `${setKeys.join("+")} | ${renderNote} | ${metrics.metrics.length} metrics${plotNote}`;
}

async function main() {
  const bytes = await fs.readFile(WASM_PATH);
  const { instance } = await WebAssembly.instantiate(bytes, {});
  wasm = instance.exports;

  assert(wasm.memory instanceof WebAssembly.Memory, "missing wasm export: memory");
  for (const name of REQUIRED_FUNCTIONS) {
    assert(typeof wasm[name] === "function", `missing wasm export: ${name}`);
  }

  const ping = wasm.aether_ping();
  assert(ping === 1, `aether_ping() returned ${ping}, expected 1`);

  scratchPtr = wasm.aether_scratch_ptr();
  scratchCap = wasm.aether_scratch_len();
  assert(scratchPtr % 16 === 0, `scratch ptr 0x${scratchPtr.toString(16)} is not 16-byte aligned`);
  assert(scratchCap >= 64, `scratch buffer too small: ${scratchCap}`);

  // Getters before views: initializing the meta buffer may grow memory.
  const metaPtr = wasm.aether_list_meta_ptr();
  const metaLen = wasm.aether_list_meta_len();
  assert(metaLen > 0, "meta JSON is empty");
  let metaList;
  try { metaList = JSON.parse(decoder.decode(memU8(metaPtr, metaLen))); }
  catch (err) { fail(`meta JSON parse failed: ${err.message}`); }
  assert(Array.isArray(metaList), "meta JSON is not an array");
  assert(metaList.length >= 49, `expected >= 49 simulations, got ${metaList.length}`);

  const seen = new Set();
  for (const meta of metaList) {
    assert(meta && typeof meta.id === "string" && meta.id.length > 0, "simulation entry missing id");
    assert(!seen.has(meta.id), `duplicate sim id: ${meta.id}`);
    seen.add(meta.id);
    assert(Array.isArray(meta.controls) && meta.controls.length > 0, `${meta.id}: no controls in meta`);
    assert(Array.isArray(meta.presets) && meta.presets.length > 0, `${meta.id}: no presets in meta`);
  }
  console.log(`ABI OK: ${metaList.length} sims | scratch ${scratchCap}B @ 0x${scratchPtr.toString(16)} (16-byte aligned)`);

  let failures = 0;
  for (const meta of metaList) {
    try {
      console.log(`PASS ${meta.id.padEnd(12)} ${testSim(meta)}`);
    } catch (err) {
      failures++;
      console.error(`FAIL ${meta.id.padEnd(12)} ${err.message}`);
    }
  }
  if (failures > 0) fail(`${failures}/${metaList.length} simulations failed`);
  console.log(`ALL PASS: ${metaList.length}/${metaList.length} simulations`);
}

main().catch((err) => {
  console.error(`ERROR: ${err.message}`);
  process.exitCode = 1;
});
