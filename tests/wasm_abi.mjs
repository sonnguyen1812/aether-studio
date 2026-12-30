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

function createSim(id, presetId) {
  const idLen = writeScratch(id);
  const created = wasm.aether_create(scratchPtr, idLen, WIDTH, HEIGHT, SEED);
  assert(created === 1, `aether_create(${id}) returned ${created}`);
  wasm.aether_resize(WIDTH, HEIGHT);
  if (presetId) applyPreset(presetId);
}

function readMetrics() {
  const ptr = wasm.aether_metrics_ptr();
  const len = wasm.aether_metrics_len();
  assert(len > 0, "metrics JSON is empty");
  const text = decoder.decode(memU8(ptr, len));
  try { return JSON.parse(text); }
  catch (err) { fail(`metrics JSON parse failed: ${err.message}`); }
}

function metricMap(metrics) {
  const map = new Map();
  for (const entry of metrics.metrics) map.set(entry[0], entry[1]);
  return map;
}

function assertDrawlistFinite(label) {
  const mode = wasm.aether_render(COLORMAP_ID);
  assert(mode === 1, `${label}: expected drawlist mode 1, got ${mode}`);
  const segPtr = wasm.aether_segments_ptr();
  const segLen = wasm.aether_segments_len();
  const circPtr = wasm.aether_circles_ptr();
  const circLen = wasm.aether_circles_len();
  assert(segLen % 8 === 0, `${label}: segments len ${segLen} is not a multiple of 8`);
  assert(circLen % 7 === 0, `${label}: circles len ${circLen} is not a multiple of 7`);
  const segments = segLen > 0 ? memF32(segPtr, segLen) : new Float32Array(0);
  for (let i = 0; i < segments.length; i++) {
    assert(Number.isFinite(segments[i]), `${label}: non-finite segment value at ${i}`);
  }
  const circles = circLen > 0 ? memF32(circPtr, circLen) : new Float32Array(0);
  for (let i = 0; i < circles.length; i++) {
    assert(Number.isFinite(circles[i]), `${label}: non-finite circle value at ${i}`);
  }
  wasm.aether_background(scratchPtr);
  const bg = memF32(scratchPtr, 3);
  for (let i = 0; i < 3; i++) {
    assert(Number.isFinite(bg[i]), `${label}: non-finite background channel ${i}`);
  }
  return { segCount: segLen / 8, circleCount: circLen / 7 };
}

function deepCheckFpuChain() {
  createSim("fpu_chain", "alpha_chain");
  for (let i = 0; i < 60; i++) wasm.aether_step(DT);
  const metrics = readMetrics();
  const map = metricMap(metrics);
  assert(map.has("Mode Energy Spread"), "fpu_chain: missing metric \"Mode Energy Spread\"");
  assert(map.has("Recurrence"), "fpu_chain: missing metric \"Recurrence\"");
  const spread = Number(map.get("Mode Energy Spread"));
  const recurrence = Number(map.get("Recurrence"));
  assert(Number.isFinite(spread), `fpu_chain: Mode Energy Spread is not finite: ${map.get("Mode Energy Spread")}`);
  assert(Number.isFinite(recurrence), `fpu_chain: Recurrence is not finite: ${map.get("Recurrence")}`);
  assert(spread >= 0 && spread <= 1, `fpu_chain: Mode Energy Spread out of [0,1]: ${spread}`);
  assert(recurrence >= -1 && recurrence <= 1, `fpu_chain: Recurrence out of [-1,1]: ${recurrence}`);
  assert(metrics.plotKey === "Recurrence", `fpu_chain: unexpected plotKey ${metrics.plotKey}`);
  assert(typeof metrics.plotValue === "number" && Number.isFinite(metrics.plotValue),
    `fpu_chain: plotValue is not finite: ${metrics.plotValue}`);
  const dl = assertDrawlistFinite("fpu_chain");
  assert(dl.segCount > 0 && dl.circleCount > 0, "fpu_chain: empty drawlist");
  return `alpha_chain x60 | spread=${map.get("Mode Energy Spread")} rec=${map.get("Recurrence")} | dl ${dl.segCount}s/${dl.circleCount}c`;
}

function deepCheckQuantumWalk() {
  createSim("quantum_walk", "hadamard_ballistic");
  for (let i = 0; i < 40; i++) wasm.aether_step(DT);
  const metrics = readMetrics();
  const map = metricMap(metrics);
  assert(map.has("Spread (σ)"), "quantum_walk: missing metric \"Spread (σ)\"");
  assert(map.has("Norm"), "quantum_walk: missing metric \"Norm\"");
  const spread = Number(map.get("Spread (σ)"));
  const norm = Number(map.get("Norm"));
  assert(Number.isFinite(spread) && spread > 2, `quantum_walk: Spread (σ) not > 2: ${map.get("Spread (σ)")}`);
  assert(Number.isFinite(norm) && Math.abs(norm - 1) < 0.05, `quantum_walk: Norm not ~1: ${map.get("Norm")}`);
  assert(metrics.plotKey === "Spread (σ)", `quantum_walk: unexpected plotKey ${metrics.plotKey}`);
  assert(typeof metrics.plotValue === "number" && Number.isFinite(metrics.plotValue) && metrics.plotValue > 2,
    `quantum_walk: bad plotValue ${metrics.plotValue}`);
  const dl = assertDrawlistFinite("quantum_walk");
  assert(dl.segCount > 0, "quantum_walk: empty drawlist");
  return `hadamard_ballistic x40 | spread=${map.get("Spread (σ)")} norm=${map.get("Norm")} | dl ${dl.segCount}s/${dl.circleCount}c`;
}

function deepCheckRayleighTaylor() {
  createSim("rayleigh_taylor", "single_mode");
  for (let i = 0; i < 20; i++) wasm.aether_step(DT);
  const metrics = readMetrics();
  const map = metricMap(metrics);
  assert(map.has("Mixing Fraction"), "rayleigh_taylor: missing metric \"Mixing Fraction\"");
  const mixing = Number(map.get("Mixing Fraction"));
  assert(Number.isFinite(mixing) && mixing >= 0 && mixing <= 1,
    `rayleigh_taylor: Mixing Fraction not finite in [0,1]: ${map.get("Mixing Fraction")}`);
  assert(metrics.plotKey === "Mixing Fraction", `rayleigh_taylor: unexpected plotKey ${metrics.plotKey}`);
  assert(typeof metrics.plotValue === "number" && Number.isFinite(metrics.plotValue) && metrics.plotValue >= 0 && metrics.plotValue <= 1,
    `rayleigh_taylor: bad plotValue ${metrics.plotValue}`);
  const mode = wasm.aether_render(COLORMAP_ID);
  assert(mode === 0, `rayleigh_taylor: expected field render mode 0, got ${mode}`);
  const ptr = wasm.aether_pixel_ptr();
  const len = wasm.aether_pixel_len();
  const pw = wasm.aether_pixel_width();
  const ph = wasm.aether_pixel_height();
  assert(pw === WIDTH && ph === HEIGHT, `rayleigh_taylor: pixel dims ${pw}x${ph} != ${WIDTH}x${HEIGHT}`);
  assert(len === WIDTH * HEIGHT * 4, `rayleigh_taylor: pixel len ${len} != ${WIDTH * HEIGHT * 4}`);
  const pixels = memU8(ptr, len);
  let nonZero = 0;
  for (let i = 0; i < pixels.length; i++) if (pixels[i] !== 0) nonZero++;
  assert(nonZero > 0, "rayleigh_taylor: pixel buffer is all zeros");
  return `single_mode x20 | mixing=${map.get("Mixing Fraction")} | pixel ${WIDTH}x${HEIGHT} (${nonZero} non-zero)`;
}

function deepCheckIzhikevich() {
  createSim("izhikevich_network", "tonic_spiking");
  for (let i = 0; i < 60; i++) wasm.aether_step(DT);
  const metrics = readMetrics();
  const map = metricMap(metrics);
  assert(map.has("Firing Rate"), "izhikevich_network: missing metric \"Firing Rate\"");
  const rate = Number(map.get("Firing Rate"));
  assert(Number.isFinite(rate) && rate >= 0 && rate <= 1,
    `izhikevich_network: Firing Rate not finite in [0,1]: ${map.get("Firing Rate")}`);
  assert(metrics.plotKey === "Firing Rate", `izhikevich_network: unexpected plotKey ${metrics.plotKey}`);
  assert(typeof metrics.plotValue === "number" && Number.isFinite(metrics.plotValue) && metrics.plotValue >= 0 && metrics.plotValue <= 1,
    `izhikevich_network: bad plotValue ${metrics.plotValue}`);
  const dl = assertDrawlistFinite("izhikevich_network");
  assert(dl.segCount > 0 || dl.circleCount > 0, "izhikevich_network: empty drawlist");
  return `tonic_spiking x60 | rate=${map.get("Firing Rate")} | dl ${dl.segCount}s/${dl.circleCount}c`;
}

function primaryAfterSteps(id, presetId, steps) {
  createSim(id, presetId);
  for (let i = 0; i < steps; i++) wasm.aether_step(DT);
  const metrics = readMetrics();
  assert(typeof metrics.plotKey === "string" && metrics.plotKey.length > 0,
    `${id}: missing plotKey for determinism check`);
  assert(typeof metrics.plotValue === "number" && Number.isFinite(metrics.plotValue),
    `${id}: non-finite plotValue for determinism check`);
  return { key: metrics.plotKey, value: metrics.plotValue };
}

function checkDeterminism() {
  for (const [id, presetId] of [["fpu_chain", "alpha_chain"], ["quantum_walk", "hadamard_ballistic"]]) {
    const a = primaryAfterSteps(id, presetId, 30);
    const b = primaryAfterSteps(id, presetId, 30);
    assert(a.key === b.key, `${id}: primary_metric key mismatch (${a.key} vs ${b.key})`);
    assert(a.value === b.value, `${id}: non-deterministic primary_metric (${a.value} vs ${b.value})`);
  }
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
  assert(metaList.length >= 89, `expected >= 89 simulations, got ${metaList.length}`);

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

  const deepChecks = [
    ["fpu_chain", deepCheckFpuChain],
    ["quantum_walk", deepCheckQuantumWalk],
    ["rayleigh_taylor", deepCheckRayleighTaylor],
    ["izhikevich_network", deepCheckIzhikevich],
  ];
  let deepFailures = 0;
  for (const [id, fn] of deepChecks) {
    try {
      console.log(`PASS ${id.padEnd(18)} ${fn()}`);
    } catch (err) {
      deepFailures++;
      console.error(`FAIL ${id.padEnd(18)} ${err.message}`);
    }
  }
  try {
    checkDeterminism();
    console.log(`PASS ${"determinism".padEnd(18)} fpu_chain + quantum_walk identical primary_metric after 30 steps`);
  } catch (err) {
    deepFailures++;
    console.error(`FAIL ${"determinism".padEnd(18)} ${err.message}`);
  }
  if (deepFailures > 0) fail(`${deepFailures} deep check(s) failed`);
  console.log("ALL DEEP CHECKS PASS");
}

main().catch((err) => {
  console.error(`ERROR: ${err.message}`);
  process.exitCode = 1;
});
