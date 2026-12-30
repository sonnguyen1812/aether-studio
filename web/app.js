const COLORMAPS = [
  "viridis", "inferno", "plasma", "magma", "turbo", "coolwarm",
  "ocean", "fire", "neon", "copper", "cyanotype", "grayscale",
];

const $ = (id) => document.getElementById(id);

let wasm = null;
let metaList = [];
let currentMeta = null;
let currentSim = null;
let running = true;
let colormapId = 9;
let lastTs = 0;
let fps = 60;
let lastMetricsAt = 0;
let plotHistory = [];
let plotKey = null;
let stageW = 800;
let stageH = 600;
let scratchPtr = 0;

const els = {
  canvas: $("sim-canvas"),
  stage: $("stage"),
  loading: $("loading-overlay"),
  simSelect: $("sim-select"),
  simCategory: $("sim-category"),
  simList: $("sim-list"),
  creditText: $("credit-text"),
  equation: $("equation"),
  metricStrip: $("metric-strip"),
  metricsTable: $("metrics-table"),
  presetList: $("preset-list"),
  controlsList: $("controls-list"),
  colormapSelect: $("colormap-select"),
  plotHeader: $("plot-header"),
  plotCanvas: $("plot-canvas"),
  simDescription: $("sim-description"),
  btnPlay: $("btn-play"),
  btnStep: $("btn-step"),
  btnReset: $("btn-reset"),
  btnFullscreen: $("btn-fullscreen"),
  iconPause: $("icon-pause"),
  iconPlay: $("icon-play"),
};

const ctx = els.canvas.getContext("2d", { alpha: false });
const plotCtx = els.plotCanvas.getContext("2d");
let offscreen = document.createElement("canvas");
let offCtx = offscreen.getContext("2d");
let imageData = null;

function memoryU8(ptr, len) {
  return new Uint8Array(wasm.memory.buffer, ptr, len);
}
function memoryF32(ptr, len) {
  return new Float32Array(wasm.memory.buffer, ptr, len);
}
function writeScratch(str) {
  const bytes = new TextEncoder().encode(str);
  const len = Math.min(bytes.length, wasm.aether_scratch_len());
  memoryU8(scratchPtr, len).set(bytes.subarray(0, len));
  return len;
}
function setParamF64(key, val) {
  const len = writeScratch(key);
  wasm.aether_set_param_f64(scratchPtr, len, val);
}
function setParamBool(key, val) {
  const len = writeScratch(key);
  wasm.aether_set_param_bool(scratchPtr, len, val ? 1 : 0);
}
function setParamStr(key, val) {
  const klen = writeScratch(key);
  const vlen = writeScratch(val);
  wasm.aether_set_param_str(scratchPtr, klen, scratchPtr, vlen);
}
function applyPreset(id) {
  const len = writeScratch(id);
  wasm.aether_apply_preset(scratchPtr, len);
}

async function initWasm() {
  const res = await fetch("./aether_core.wasm");
  const bytes = await res.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  wasm = instance.exports;
  scratchPtr = wasm.aether_scratch_ptr();
  const metaPtr = wasm.aether_list_meta_ptr();
  const metaLen = wasm.aether_list_meta_len();
  const metaText = new TextDecoder().decode(memoryU8(metaPtr, metaLen));
  metaList = JSON.parse(metaText);
  els.loading.classList.add("hidden");
}

function resizeCanvas() {
  const rect = els.stage.getBoundingClientRect();
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  stageW = Math.max(200, Math.floor(rect.width));
  stageH = Math.max(200, Math.floor(rect.height));
  els.canvas.width = Math.floor(stageW * dpr);
  els.canvas.height = Math.floor(stageH * dpr);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  if (wasm) wasm.aether_resize(stageW, stageH);
}

function buildSelectors() {
  els.simSelect.innerHTML = "";
  els.simList.innerHTML = "";
  const groups = new Map();
  for (const meta of metaList) {
    const opt = document.createElement("option");
    opt.value = meta.id;
    opt.textContent = meta.name;
    els.simSelect.appendChild(opt);
    if (!groups.has(meta.category)) groups.set(meta.category, []);
    groups.get(meta.category).push(meta);
  }
  for (const [cat, items] of groups) {
    const lbl = document.createElement("div");
    lbl.className = "sim-group-label";
    lbl.textContent = cat;
    els.simList.appendChild(lbl);
    for (const m of items) {
      const btn = document.createElement("button");
      btn.className = "sim-item";
      btn.dataset.simId = m.id;
      btn.innerHTML = `<span>${m.name}</span><span class="sim-item-dot"></span>`;
      btn.addEventListener("click", () => selectSim(m.id));
      els.simList.appendChild(btn);
    }
  }
  for (const cm of COLORMAPS) {
    const opt = document.createElement("option");
    opt.value = cm;
    opt.textContent = cm[0].toUpperCase() + cm.slice(1);
    els.colormapSelect.appendChild(opt);
  }
}

function selectSim(id) {
  const meta = metaList.find((m) => m.id === id) || metaList[0];
  if (!meta) return;
  currentMeta = meta;
  const created = wasm.aether_create(scratchPtr, writeScratch(meta.id), stageW, stageH, 1337);
  if (!created) {
    els.loading.textContent = `Failed to initialize ${meta.name}`;
    els.loading.classList.remove("hidden");
    return;
  }
  currentSim = meta.id;
  plotHistory = [];
  plotKey = null;
  els.simSelect.value = meta.id;
  els.simCategory.textContent = meta.category;
  els.equation.textContent = meta.equation || "";
  els.simDescription.textContent = meta.description || "";
  colormapId = Math.max(0, COLORMAPS.indexOf(meta.defaultColormap || "viridis"));
  els.colormapSelect.value = COLORMAPS[colormapId];
  document.querySelectorAll(".sim-item").forEach((el) => {
    el.classList.toggle("active", el.dataset.simId === meta.id);
  });
  renderPresets();
  renderControls();
  updateMetrics(true);
  updateUrl();
}

function renderPresets() {
  els.presetList.innerHTML = "";
  for (const p of currentMeta.presets || []) {
    const btn = document.createElement("button");
    btn.className = "preset-btn";
    if (p.id === (currentMeta.presets[0]?.id) && plotHistory.length === 0) btn.classList.add("active");
    btn.textContent = p.name;
    btn.addEventListener("click", () => {
      applyPreset(p.id);
      plotHistory = [];
      renderControls();
      els.presetList.querySelectorAll(".preset-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      updateMetrics(true);
      updateUrl();
    });
    els.presetList.appendChild(btn);
  }
}

function renderControls() {
  els.controlsList.innerHTML = "";
  for (const c of currentMeta.controls || []) {
    if (c.key === "preset" || c.type === "button") continue;
    if (c.type === "range") {
      const row = document.createElement("label");
      row.className = "control-row";
      const head = document.createElement("div");
      head.className = "control-head";
      const label = document.createElement("span");
      label.textContent = c.label;
      const val = document.createElement("span");
      val.className = "control-val";
      val.textContent = fmtNum(c.default);
      head.append(label, val);
      const input = document.createElement("input");
      input.type = "range";
      input.min = c.min; input.max = c.max; input.step = c.step; input.value = c.default;
      input.addEventListener("input", () => {
        const v = Number(input.value);
        val.textContent = fmtNum(v);
        setParamF64(c.key, v);
        updateUrl();
      });
      row.append(head, input);
      els.controlsList.appendChild(row);
    } else if (c.type === "toggle") {
      const row = document.createElement("label");
      row.className = "select-row";
      const span = document.createElement("span");
      span.textContent = c.label;
      const input = document.createElement("input");
      input.type = "checkbox";
      input.checked = Boolean(c.default);
      input.addEventListener("change", () => {
        setParamBool(c.key, input.checked);
        updateUrl();
      });
      row.append(span, input);
      els.controlsList.appendChild(row);
    } else if (c.type === "select") {
      const row = document.createElement("label");
      row.className = "control-row";
      const span = document.createElement("span");
      span.textContent = c.label;
      const sel = document.createElement("select");
      for (const opt of c.options || []) {
        const o = document.createElement("option");
        o.value = opt.value; o.textContent = opt.label;
        if (opt.value === c.default) o.selected = true;
        sel.appendChild(o);
      }
      sel.addEventListener("change", () => {
        setParamStr(c.key, sel.value);
        updateUrl();
      });
      row.append(span, sel);
      els.controlsList.appendChild(row);
    }
  }
}

function fmtNum(v) {
  if (typeof v !== "number") return String(v);
  if (Number.isInteger(v)) return String(v);
  return Math.abs(v) < 0.01 ? v.toFixed(4) : v.toFixed(2);
}

function updateUrl() {
  if (!currentMeta) return;
  const p = new URLSearchParams();
  p.set("sim", currentMeta.id);
  history.replaceState(null, "", "#" + p.toString());
}

function renderFrame() {
  const mode = wasm.aether_render(colormapId);
  if (mode === 0) {
    const pw = wasm.aether_pixel_width();
    const ph = wasm.aether_pixel_height();
    const ptr = wasm.aether_pixel_ptr();
    const len = wasm.aether_pixel_len();
    if (!pw || !ph || !len) return;
    if (offscreen.width !== pw || offscreen.height !== ph) {
      offscreen.width = pw;
      offscreen.height = ph;
      imageData = offCtx.createImageData(pw, ph);
    }
    const src = memoryU8(ptr, len);
    imageData.data.set(src);
    offCtx.putImageData(imageData, 0, 0);
    ctx.imageSmoothingEnabled = true;
    ctx.drawImage(offscreen, 0, 0, pw, ph, 0, 0, stageW, stageH);
  } else {
    const bgPtr = scratchPtr;
    wasm.aether_background(bgPtr);
    const bg = memoryF32(bgPtr, 3);
    ctx.fillStyle = `rgb(${Math.round(bg[0] * 255)},${Math.round(bg[1] * 255)},${Math.round(bg[2] * 255)})`;
    ctx.fillRect(0, 0, stageW, stageH);

    const segPtr = wasm.aether_segments_ptr();
    const segLen = wasm.aether_segments_len();
    if (segLen > 0) {
      const segs = memoryF32(segPtr, segLen);
      ctx.lineCap = "round";
      for (let i = 0; i + 7 < segLen; i += 8) {
        ctx.strokeStyle = `rgba(${Math.round(segs[i + 4] * 255)},${Math.round(segs[i + 5] * 255)},${Math.round(segs[i + 6] * 255)},${segs[i + 7].toFixed(3)})`;
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.moveTo(segs[i], segs[i + 1]);
        ctx.lineTo(segs[i + 2], segs[i + 3]);
        ctx.stroke();
      }
    }

    const circPtr = wasm.aether_circles_ptr();
    const circLen = wasm.aether_circles_len();
    if (circLen > 0) {
      const circs = memoryF32(circPtr, circLen);
      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      for (let i = 0; i + 6 < circLen; i += 7) {
        ctx.fillStyle = `rgba(${Math.round(circs[i + 3] * 255)},${Math.round(circs[i + 4] * 255)},${Math.round(circs[i + 5] * 255)},${circs[i + 6].toFixed(3)})`;
        ctx.beginPath();
        ctx.arc(circs[i], circs[i + 1], Math.max(0.5, circs[i + 2]), 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }
  }
}

function updateMetrics(force = false) {
  const now = performance.now();
  if (!force && now - lastMetricsAt < 160) return;
  lastMetricsAt = now;
  const ptr = wasm.aether_metrics_ptr();
  const len = wasm.aether_metrics_len();
  const text = new TextDecoder().decode(memoryU8(ptr, len));
  let data;
  try { data = JSON.parse(text); } catch { return; }
  els.metricStrip.innerHTML = "";
  els.metricsTable.innerHTML = "";
  (data.metrics || []).forEach(([k, v], idx) => {
    const pill = document.createElement("span");
    pill.className = "metric-pill";
    pill.innerHTML = `<span class="k">${k}</span><span class="v">${v}</span>`;
    els.metricStrip.appendChild(pill);

    const row = document.createElement("div");
    row.className = "metric-row";
    row.innerHTML = `<span class="mk">${k}</span><span class="mv">${v}</span>`;
    els.metricsTable.appendChild(row);
  });
  if (data.plotKey && typeof data.plotValue === "number") {
    plotKey = data.plotKey;
    plotHistory.push(data.plotValue);
    if (plotHistory.length > 90) plotHistory.shift();
    els.plotHeader.innerHTML = `<span class="plot-name">${plotKey}</span><span class="plot-val">${fmtNum(data.plotValue)}</span>`;
    drawPlot();
  } else {
    els.plotHeader.innerHTML = `<span class="plot-name">No plot series</span>`;
  }
}

function drawPlot() {
  const w = els.plotCanvas.width;
  const h = els.plotCanvas.height;
  plotCtx.clearRect(0, 0, w, h);
  plotCtx.fillStyle = "#0b0e11";
  plotCtx.fillRect(0, 0, w, h);
  // calibrated grid
  plotCtx.strokeStyle = "rgba(154, 164, 160, 0.14)";
  plotCtx.lineWidth = 1;
  for (let i = 1; i < 4; i++) {
    const y = (h / 4) * i + 0.5;
    plotCtx.beginPath(); plotCtx.moveTo(0, y); plotCtx.lineTo(w, y); plotCtx.stroke();
  }
  if (plotHistory.length < 2) return;
  let min = Math.min(...plotHistory);
  let max = Math.max(...plotHistory);
  if (min === max) { min -= 1; max += 1; }
  const pad = 14;
  plotCtx.strokeStyle = "#6fb3c8";
  plotCtx.lineWidth = 2;
  plotCtx.beginPath();
  plotHistory.forEach((v, i) => {
    const x = pad + (i / (plotHistory.length - 1)) * (w - pad * 2);
    const y = h - pad - ((v - min) / (max - min)) * (h - pad * 2);
    if (i === 0) plotCtx.moveTo(x, y); else plotCtx.lineTo(x, y);
  });
  plotCtx.stroke();
  plotCtx.fillStyle = "rgba(154, 164, 160, 0.85)";
  plotCtx.font = "11px 'IBM Plex Mono', monospace";
  plotCtx.fillText(fmtNum(max), 6, 12);
  plotCtx.fillText(fmtNum(min), 6, h - 4);
}

function togglePlay() {
  running = !running;
  els.iconPause.hidden = !running;
  els.iconPlay.hidden = running;
}

function resetSim() {
  if (!wasm) return;
  wasm.aether_reset();
  plotHistory = [];
  updateMetrics(true);
}

function stepOnce() {
  if (!wasm) return;
  wasm.aether_step(1 / 60);
  renderFrame();
  updateMetrics(true);
}

function loop(ts) {
  const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 1 / 60;
  lastTs = ts;
  if (dt > 0) fps = fps * 0.92 + (1 / dt) * 0.08;
  if (wasm && currentMeta) {
    if (running) wasm.aether_step(dt);
    renderFrame();
    updateMetrics(false);
  }
  requestAnimationFrame(loop);
}

async function fetchCredit() {
  try {
    const res = await fetch("/credit.json", { cache: "no-store" });
    if (!res.ok) return;
    const d = await res.json();
    els.creditText.textContent = `$${Number(d.balanceUsd ?? 0).toFixed(2)} · ${Number(d.remainingHours ?? 0).toFixed(1)}h left`;
  } catch {}
}

function wireEvents() {
  els.simSelect.addEventListener("change", () => selectSim(els.simSelect.value));
  els.btnPlay.addEventListener("click", togglePlay);
  els.btnStep.addEventListener("click", stepOnce);
  els.btnReset.addEventListener("click", resetSim);
  els.btnFullscreen.addEventListener("click", () => {
    if (document.fullscreenElement) document.exitFullscreen();
    else els.stage.requestFullscreen?.();
  });
  els.colormapSelect.addEventListener("change", () => {
    colormapId = Math.max(0, COLORMAPS.indexOf(els.colormapSelect.value));
  });
  els.canvas.addEventListener("pointerdown", (e) => wasm?.aether_pointer(0, e.offsetX, e.offsetY, e.buttons));
  els.canvas.addEventListener("pointermove", (e) => wasm?.aether_pointer(1, e.offsetX, e.offsetY, e.buttons));
  els.canvas.addEventListener("pointerup", (e) => wasm?.aether_pointer(2, e.offsetX, e.offsetY, e.buttons));
  els.canvas.addEventListener("wheel", (e) => {
    if (!wasm) return;
    e.preventDefault();
    wasm.aether_pointer(3, e.offsetX, e.offsetY, e.deltaY > 0 ? 1 : 0);
  }, { passive: false });
  window.addEventListener("resize", resizeCanvas);
  window.addEventListener("keydown", (e) => {
    if (["INPUT", "SELECT", "TEXTAREA"].includes(e.target.tagName)) return;
    if (e.code === "Space") { e.preventDefault(); togglePlay(); }
    else if (e.key === "r" || e.key === "R") resetSim();
    else if (e.key === ".") stepOnce();
    else if (e.key === "f" || e.key === "F") els.btnFullscreen.click();
  });
}

async function main() {
  wireEvents();
  try {
    await initWasm();
  } catch (err) {
    els.loading.textContent = "Failed to load WebAssembly engine. Run `cargo build --release --target wasm32-unknown-unknown -p aether-wasm` and copy to web/aether_core.wasm.";
    return;
  }
  buildSelectors();
  resizeCanvas();
  const hash = new URLSearchParams(location.hash.replace(/^#/, ""));
  selectSim(hash.get("sim") || metaList[0]?.id || "nbody");
  fetchCredit();
  setInterval(fetchCredit, 15000);
  requestAnimationFrame(loop);
  window.__aether = {
    get sim() { return currentSim; },
    get meta() { return currentMeta; },
    selectSim, stepOnce, resetSim, togglePlay,
    get running() { return running; },
    get fps() { return fps; },
  };
}

main();
