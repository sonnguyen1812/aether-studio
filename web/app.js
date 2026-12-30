import { t, tShortcut, getLang, setLang, toggleLang, getSimText, getSimSearchHaystack, translateMetric } from "./i18n.js";
const COLORMAPS = [
  "viridis", "inferno", "plasma", "magma", "turbo", "coolwarm",
  "ocean", "fire", "neon", "copper", "cyanotype", "grayscale",
];
const $ = (id) => document.getElementById(id);
const THEME_KEY = "aether-theme";
const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder();
const compactQuery = window.matchMedia("(max-width: 760px), (max-height: 500px) and (max-width: 960px)");
const coarseQuery = window.matchMedia("(pointer: coarse)");
const isCompactViewport = () => compactQuery.matches || window.innerWidth <= 760;
const ICON_SUN = '<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>';
const ICON_MOON = '<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>';
const ICON_STAR = '<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>';
const FAV_KEY = "aether-favorites-v1", RECENT_KEY = "aether-recent-v1";
function loadIdList(key, max) { try { const a = JSON.parse(localStorage.getItem(key) || "[]"); return Array.isArray(a) ? a.filter((x) => typeof x === "string").slice(0, max) : []; } catch { return []; } }
function saveIdList(key, arr) { try { localStorage.setItem(key, JSON.stringify(arr)); } catch {} }
let favorites = loadIdList(FAV_KEY, 64), recents = loadIdList(RECENT_KEY, 6), favFilter = false;
let recording = false, recordStart = 0, recordTimer = null, recordSim = null, recordRows = [];
const simText = (meta) => getSimText(meta);
const metricLabel = (k) => translateMetric(k);
function applyStaticI18n() {
  document.querySelectorAll("[data-i18n]").forEach((n) => { n.textContent = t(n.dataset.i18n); });
  document.querySelectorAll("[data-i18n-title]").forEach((n) => { n.setAttribute("title", t(n.dataset.i18nTitle)); });
  document.querySelectorAll("[data-i18n-aria]").forEach((n) => { n.setAttribute("aria-label", t(n.dataset.i18nAria)); });
  document.querySelectorAll("[data-i18n-placeholder]").forEach((n) => { n.setAttribute("placeholder", t(n.dataset.i18nPlaceholder)); });
  const langBtn = $("lang-toggle-btn");
  if (langBtn) {
    const next = getLang() === "vi" ? "en" : "vi";
    langBtn.textContent = next.toUpperCase();
    langBtn.setAttribute("aria-label", next === "en" ? t("langToggleToEn") : t("langToggleToVi"));
  }
}
const isPaperTheme = () => document.documentElement.dataset.theme === "paper";
let plotThemeCache = null;
function refreshPlotThemeCache() {
  const cs = getComputedStyle(document.documentElement);
  const v = (name, fallback) => (cs.getPropertyValue(name) || "").trim() || fallback;
  const paper = isPaperTheme();
  plotThemeCache = {
    plotBg: v("--plot-bg", v("--surface", paper ? "#f4efe4" : "#0b0e11")),
    plotGrid: v("--plot-grid", v("--line", paper ? "rgba(42, 36, 28, 0.16)" : "rgba(154, 164, 160, 0.14)")),
    plotLine: v("--plot-line", v("--cyanotype", paper ? "#1f6f8b" : "#6fb3c8")),
    plotLabel: v("--muted", paper ? "rgba(42, 36, 28, 0.85)" : "rgba(154, 164, 160, 0.85)"),
    histBg: v("--ink", paper ? "#f2ede2" : "#111417"),
    histGrid: v("--line", paper ? "rgba(42, 36, 28, 0.18)" : "rgba(154, 164, 160, 0.16)"),
    histLine: v("--cyanotype", paper ? "#226c82" : "#6fb3c8"),
    histLabel: v("--muted", paper ? "#5d6668" : "#9aa4a0"),
  };
  const metaTheme = document.querySelector('meta[name="theme-color"]');
  if (metaTheme) metaTheme.setAttribute("content", paper ? "#e8e1d3" : "#161a1e");
}
function initTheme() {
  let saved = null;
  try { saved = localStorage.getItem(THEME_KEY); } catch {}
  if (saved === "paper") document.documentElement.dataset.theme = "paper";
  else document.documentElement.removeAttribute("data-theme");
  refreshPlotThemeCache();
}
function applyTheme(theme, persist = true) {
  const paper = theme === "paper";
  if (paper) document.documentElement.dataset.theme = "paper";
  else document.documentElement.removeAttribute("data-theme");
  if (persist) { try { localStorage.setItem(THEME_KEY, paper ? "paper" : "dark"); } catch {} }
  refreshPlotThemeCache();
  const btn = $("theme-toggle-btn");
  if (btn) { btn.innerHTML = paper ? ICON_MOON : ICON_SUN; btn.setAttribute("aria-pressed", String(paper)); }
  drawPlot();
  drawMetricHistory();
}
function toggleTheme() { applyTheme(isPaperTheme() ? "dark" : "paper", true); }
function buildThemeToggle() {
  const topbarRight = document.querySelector(".topbar-right");
  if (!topbarRight || $("theme-toggle-btn")) return;
  const btn = el("button", {
    id: "theme-toggle-btn", type: "button", className: "preset-btn theme-toggle-btn",
    html: isPaperTheme() ? ICON_MOON : ICON_SUN,
    attrs: { "aria-label": t("themeToggleLabel"), title: t("themeToggleLabel"), "aria-pressed": String(isPaperTheme()) },
  });
  btn.addEventListener("click", toggleTheme);
  const transport = topbarRight.querySelector(".transport");
  if (transport) topbarRight.insertBefore(btn, transport); else topbarRight.prepend(btn);
}
initTheme();

let wasm = null, metaList = [], currentMeta = null, currentSim = null;
let running = true, frameDirty = true, colormapId = 9, lastTs = 0, fps = 60, lastMetricsAt = 0, lastFpsUiAt = 0;
let plotHistory = [], plotTimes = [], plotKey = null;
const METRIC_HISTORY_MAX = 300;
let metricHistory = [], metricHistoryName = null, metricHistoryStep = 0;
let stageW = 800, stageH = 600, stageDpr = 1, resizeRaf = 0, scratchPtr = 0;
let paramState = {}, activePresetId = null, urlTimer = null;
let loopStarted = false, eventsWired = false, helpOverlay = null, helpPrevFocus = null, lastMetrics = [];
let mobileRightTab = "tune", touchSecondary = false, pseudoFullscreen = false;

const els = {
  canvas: $("sim-canvas"), stage: $("stage"), loading: $("loading-overlay"),
  simSelect: $("sim-select"), simCategory: $("sim-category"), simList: $("sim-list"),
  fpsVal: $("fps-val"), equation: $("equation"), metricStrip: $("metric-strip"),
  metricsTable: $("metrics-table"), presetList: $("preset-list"), controlsList: $("controls-list"),
  colormapSelect: $("colormap-select"), plotHeader: $("plot-header"), plotCanvas: $("plot-canvas"),
  metricHistoryCanvas: $("metric-history-canvas"), metricHistoryCsvBtn: $("metric-history-csv-btn"), metricHistoryEmpty: $("metric-history-empty"),
  simDescription: $("sim-description"), btnPlay: $("btn-play"), btnStep: $("btn-step"),
  btnReset: $("btn-reset"), btnFullscreen: $("btn-fullscreen"),
  iconPause: $("icon-pause"), iconPlay: $("icon-play"),
  mobBtnPlay: $("mob-btn-play"), mobIconPause: $("mob-icon-pause"), mobIconPlay: $("mob-icon-play"),
  mobPlayLabel: $("mob-play-label"), mobBtnReset: $("mob-btn-reset"), mobBtnMore: $("mob-btn-more"),
  sheetBackdrop: $("mobile-sheet-backdrop"), mobileRightTabs: $("mobile-right-tabs"),
  btnCloseSims: $("btn-close-sims"), btnCloseControls: $("btn-close-controls"), btnExpandControls: $("btn-expand-controls"),
  btnTouchSecondary: $("btn-touch-secondary"), btnTouchZoomIn: $("btn-touch-zoom-in"),
  btnTouchZoomOut: $("btn-touch-zoom-out"), btnExitFullscreen: $("btn-exit-fullscreen"),
  commandPalette: $("command-palette"), commandPaletteDialog: $("command-palette-dialog"),
  commandPaletteInput: $("command-palette-input"), commandPaletteList: $("command-palette-list"),
  commandPaletteEmpty: $("command-palette-empty"), commandPaletteBtn: $("command-palette-btn"),
  commandPaletteClose: $("command-palette-close"),
  toolbarExportPngBtn: $("toolbar-export-png-btn"), exportStatusEl: $("export-png-status"),
};
const ctx = els.canvas.getContext("2d", { alpha: false });
const plotCtx = els.plotCanvas.getContext("2d");
const metricHistoryCtx = els.metricHistoryCanvas ? els.metricHistoryCanvas.getContext("2d") : null;
const offscreen = document.createElement("canvas");
const offCtx = offscreen.getContext("2d");
let imageData = null;

function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  if (props.className) node.className = props.className;
  if (props.id) node.id = props.id;
  if (props.type) node.type = props.type;
  if (props.text !== undefined) node.textContent = props.text;
  if (props.html !== undefined) node.innerHTML = props.html;
  if (props.style) node.style.cssText = props.style;
  if (props.attrs) for (const [k, v] of Object.entries(props.attrs)) node.setAttribute(k, v);
  for (const c of children) if (c) node.appendChild(c);
  return node;
}

const memoryU8 = (ptr, len) => new Uint8Array(wasm.memory.buffer, ptr, len);
const memoryF32 = (ptr, len) => new Float32Array(wasm.memory.buffer, ptr, len);

function writeScratch(str) {
  const bytes = textEncoder.encode(str);
  const len = Math.min(bytes.length, wasm.aether_scratch_len());
  memoryU8(scratchPtr, len).set(bytes.subarray(0, len));
  return len;
}
const setParamF64 = (key, val) => { wasm.aether_set_param_f64(scratchPtr, writeScratch(key), val); frameDirty = true; };
const setParamBool = (key, val) => { wasm.aether_set_param_bool(scratchPtr, writeScratch(key), val ? 1 : 0); frameDirty = true; };
function setParamStr(key, val) {
  const kb = textEncoder.encode(key), vb = textEncoder.encode(val);
  const max = wasm.aether_scratch_len();
  const klen = Math.min(kb.length, max);
  const vlen = Math.min(vb.length, Math.max(0, max - klen));
  const buf = memoryU8(scratchPtr, klen + vlen);
  buf.set(kb.subarray(0, klen), 0);
  buf.set(vb.subarray(0, vlen), klen);
  wasm.aether_set_param_str(scratchPtr, klen, scratchPtr + klen, vlen);
  frameDirty = true;
}
const applyPreset = (id) => { wasm.aether_apply_preset(scratchPtr, writeScratch(id)); frameDirty = true; };

function hideLoading() {
  els.loading.classList.add("hidden");
  els.loading.textContent = t("loading");
}
function showLoadingError(title, detail, onRetry) {
  const box = el("div", { style: "max-width:440px;text-align:center;display:flex;flex-direction:column;align-items:center;gap:10px;" },
    el("div", { text: title, style: "font-family:var(--font-sans);font-size:14px;color:var(--terracotta);font-weight:600;" }),
    el("div", { text: detail, style: "font-size:12px;line-height:1.5;color:var(--muted);" })
  );
  if (onRetry) {
    const btn = el("button", { type: "button", className: "preset-btn", text: t("retry"), style: "font-size:12px;padding:6px 14px;border-color:var(--copper);color:#fbead6;" });
    btn.addEventListener("click", onRetry);
    box.appendChild(btn);
  }
  els.loading.replaceChildren(box);
  els.loading.classList.remove("hidden");
}

async function initWasm() {
  const res = await fetch("./aether_core.wasm");
  if (!res.ok) throw new Error(`WASM fetch failed (${res.status} ${res.statusText || "error"})`);
  const bytes = await res.arrayBuffer();
  if (!bytes.byteLength) throw new Error("WASM binary is empty");
  const { instance } = await WebAssembly.instantiate(bytes, {});
  if (typeof instance.exports?.aether_create !== "function") throw new Error("Invalid WASM module: missing aether exports");
  wasm = instance.exports;
  scratchPtr = wasm.aether_scratch_ptr();
  metaList = JSON.parse(textDecoder.decode(memoryU8(wasm.aether_list_meta_ptr(), wasm.aether_list_meta_len())));
  if (!Array.isArray(metaList) || !metaList.length) throw new Error("Simulation metadata is empty");
  hideLoading();
}

function resizeCanvas(force = false) {
  const rect = els.canvas.getBoundingClientRect();
  const rawW = rect.width > 0 ? rect.width : els.stage.clientWidth;
  const rawH = rect.height > 0 ? rect.height : els.stage.clientHeight;
  const nextW = Math.max(120, Math.floor(rawW));
  const nextH = Math.max(120, Math.floor(rawH));
  const dprCap = isCompactViewport() ? 1.5 : 2;
  const nextDpr = Math.min(window.devicePixelRatio || 1, dprCap);
  if (!force && nextW === stageW && nextH === stageH && nextDpr === stageDpr && els.canvas.width === Math.floor(nextW * nextDpr)) return;
  stageW = nextW;
  stageH = nextH;
  stageDpr = nextDpr;
  els.canvas.width = Math.floor(stageW * stageDpr);
  els.canvas.height = Math.floor(stageH * stageDpr);
  ctx.setTransform(stageDpr, 0, 0, stageDpr, 0, 0);
  if (wasm) wasm.aether_resize(stageW, stageH);
  frameDirty = true;
}
function scheduleResizeCanvas() {
  if (resizeRaf) return;
  resizeRaf = requestAnimationFrame(() => { resizeRaf = 0; resizeCanvas(false); });
}

function buildSidebarSearch() {
  if ($("sim-search")) return;
  const rail = document.querySelector(".rail-left");
  if (!rail || !els.simList) return;
  const input = el("input", {
    id: "sim-search", type: "search", className: "sim-search-input",
    attrs: { placeholder: t("searchPlaceholder"), "aria-label": t("searchAria") },
  });
  input.addEventListener("input", () => filterSimList(input.value));
  els.simList.parentNode.insertBefore(input, els.simList);
}

function updateSimEmptyState(visible, needle) {
  if (!els.simList) return;
  let empty = $("sim-empty");
  let msg = "";
  if (favFilter && !favorites.length) msg = t("noFavoritesStar");
  else if (favFilter && !visible) msg = needle ? t("noMatchingFavorites") : t("noFavoritesYet");
  if (!msg) { if (empty) empty.remove(); return; }
  if (!empty) {
    empty = el("div", { id: "sim-empty", className: "sim-empty", attrs: { role: "status" },
      style: "padding:10px 8px;font-size:11.5px;color:var(--muted);line-height:1.45;" });
    els.simList.appendChild(empty);
  }
  empty.textContent = msg;
}

function filterSimList(query) {
  const needle = String(query || "").trim().toLowerCase();
  let label = null, hasMatch = false, visible = 0;
  for (const node of Array.from(els.simList.children)) {
    if (node.classList.contains("sim-group-label")) {
      if (label) label.style.display = hasMatch ? "" : "none";
      label = node; hasMatch = false;
    } else if (node.classList.contains("sim-item")) {
      const meta = metaList.find((m) => m.id === node.dataset.simId);
      const hay = meta ? getSimSearchHaystack(meta) : "";
      const match = (!needle || hay.includes(needle)) && (!favFilter || favorites.includes(node.dataset.simId));
      node.style.display = match ? "" : "none";
      if (match) { hasMatch = true; visible++; }
    }
  }
  if (label) label.style.display = hasMatch ? "" : "none";
  updateSimEmptyState(visible, needle);
}

function setFavFilter(active) {
  favFilter = Boolean(active);
  const btn = $("fav-filter-btn");
  if (btn) {
    btn.setAttribute("aria-pressed", String(favFilter));
    btn.classList.toggle("active", favFilter);
    btn.style.color = favFilter ? "var(--copper, #e0a458)" : "";
    const svg = btn.querySelector("svg");
    if (svg) svg.style.fill = favFilter ? "currentColor" : "none";
  }
  const search = $("sim-search");
  filterSimList(search ? search.value : "");
}
function toggleFavFilter() { setFavFilter(!favFilter); }
function buildFavFilterToggle() {
  if ($("fav-filter-btn") || !els.simList) return;
  const search = $("sim-search");
  const btn = el("button", {
    id: "fav-filter-btn", type: "button", className: "preset-btn fav-filter-toggle",
    html: `${ICON_STAR}<span>${t("favoritesOnly")}</span>`,
    attrs: { "aria-label": t("favoritesOnly"), title: t("favoritesOnlyTitle"), "aria-pressed": "false" },
  });
  btn.addEventListener("click", toggleFavFilter);
  if (search) search.parentNode.insertBefore(btn, search.nextSibling);
  else els.simList.parentNode.insertBefore(btn, els.simList);
  if (favFilter) setFavFilter(true);
}

function renderSimList() {
  if (!els.simList) return;
  els.simList.innerHTML = "";
  const addGroup = (label, items) => {
    if (!items.length) return;
    els.simList.appendChild(el("div", { className: "sim-group-label", text: label }));
    for (const m of items) {
      const btn = el("button", { className: "sim-item" + (m.id === currentSim ? " active" : "") }, el("span", { text: simText(m).name }), el("span", { className: "sim-item-dot" }));
      btn.dataset.simId = m.id;
      btn.addEventListener("click", () => {
        selectSim(m.id);
        if (isCompactViewport()) setRailCollapsed("rail-left", true);
      });
      els.simList.appendChild(btn);
    }
  };
  const byId = (ids) => ids.map((id) => metaList.find((m) => m.id === id)).filter(Boolean);
  addGroup(t("recent"), byId(recents));
  addGroup(t("favorites"), byId(favorites));
  const groups = new Map();
  for (const meta of metaList) {
    if (!groups.has(meta.category)) groups.set(meta.category, []);
    groups.get(meta.category).push(meta);
  }
  for (const [cat, items] of groups) addGroup(simText(items[0]).category || cat, items);
  const search = $("sim-search");
  filterSimList(search ? search.value : "");
}
function updateFavToggle() {
  const btn = $("fav-toggle-btn");
  if (!btn) return;
  const on = Boolean(currentSim && favorites.includes(currentSim));
  btn.setAttribute("aria-pressed", String(on));
  btn.style.color = on ? "var(--copper, #e0a458)" : "";
  const svg = btn.querySelector("svg");
  if (svg) svg.style.fill = on ? "currentColor" : "none";
}
function toggleFavorite(id = currentSim) {
  if (!id) return;
  favorites = favorites.includes(id) ? favorites.filter((x) => x !== id) : [id, ...favorites];
  saveIdList(FAV_KEY, favorites);
  renderSimList(); updateFavToggle();
}
function buildFavToggle() {
  if ($("fav-toggle-btn") || !els.simCategory?.parentNode) return;
  const btn = el("button", { id: "fav-toggle-btn", type: "button", className: "preset-btn fav-toggle", html: ICON_STAR,
    attrs: { "aria-label": t("favToggleLabel"), title: t("favToggleLabel"), "aria-pressed": "false" } });
  btn.addEventListener("click", () => toggleFavorite());
  els.simCategory.insertAdjacentElement("afterend", btn);
  updateFavToggle();
}

function buildSelectors() {
  els.simSelect.innerHTML = "";
  for (const meta of metaList) els.simSelect.appendChild(el("option", { text: simText(meta).name, attrs: { value: meta.id } }));
  renderSimList();
  for (const cm of COLORMAPS) {
    els.colormapSelect.appendChild(el("option", { text: cm[0].toUpperCase() + cm.slice(1), attrs: { value: cm } }));
  }
  const search = $("sim-search");
  if (search && search.value) filterSimList(search.value);
}

function buildExportGroup() {
  const rail = document.querySelector(".rail-right");
  if (!rail || $("export-png-btn")) return;
  const svg = (body) =>
    `<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`;
  const iconPng = svg('<rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/>');
  const iconCsv = svg('<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="8" y1="13" x2="16" y2="13"/><line x1="8" y1="17" x2="16" y2="17"/>');
  const iconLink = svg('<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>');
  const iconShuffle = svg('<polyline points="16 3 21 3 21 8"/><line x1="4" y1="20" x2="21" y2="3"/><polyline points="21 16 21 21 16 21"/><line x1="15" y1="15" x2="21" y2="21"/><line x1="4" y1="4" x2="9" y2="9"/>');
  const iconCycle = svg('<polyline points="17 1 21 5 17 9"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><polyline points="7 23 3 19 7 15"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/>');
  const iconRec = svg('<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="3" fill="currentColor"/>');
  const iconDownload = svg('<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/>');
  const iconUpload = svg('<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" y1="3" x2="12" y2="15"/>');
  const stateInput = el("input", { id: "state-import-file", type: "file", attrs: { accept: "application/json,.json", "aria-label": t("importStateAria") }, style: "display:none;" });
  stateInput.addEventListener("change", async () => {
    const file = stateInput.files?.[0];
    stateInput.value = "";
    if (file) await importStateFile(file);
  });
  const mkBtn = (id, label, icon, handler) => {
    const btn = el("button", { id, type: "button", className: "preset-btn export-action-btn", html: `${icon}<span>${label}</span>` });
    btn.addEventListener("click", handler);
    return btn;
  };
  let actions = rail.querySelector(".export-actions");
  if (!actions) {
    actions = el("div", { className: "export-actions" });
    const section = el("section", { id: "export-panel", className: "panel-block", attrs: { "data-mobile-tab": "tools" } }, el("div", { className: "block-title", text: t("export") }), actions);
    const desc = rail.querySelector(".desc-block");
    if (desc) rail.insertBefore(section, desc); else rail.appendChild(section);
  }
  actions.append(mkBtn("export-png-btn", t("exportPng"), iconPng, exportPNG), mkBtn("export-csv-btn", t("exportCsv"), iconCsv, exportCSV),
    mkBtn("export-state-btn", t("exportState"), iconDownload, exportStateJson),
    mkBtn("import-state-btn", t("importState"), iconUpload, () => stateInput.click()), stateInput,
    mkBtn("record-telemetry-btn", t("record"), iconRec, toggleRecording),
    mkBtn("copy-url-btn", t("copyUrl"), iconLink, copyURL), mkBtn("random-seed-btn", t("randomizeSeed"), iconShuffle, randomizeSeed),
    mkBtn("random-params-btn", t("randomizeParams"), iconShuffle, randomizeParams), mkBtn("next-preset-btn", t("nextPreset"), iconCycle, () => cyclePreset(1)));
}

function triggerDownload(blob, filename) {
  const url = URL.createObjectURL(blob);
  const a = el("a", { attrs: { href: url, download: filename } });
  document.body.appendChild(a); a.click(); a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
let exportStatusTimer = null;
function setExportStatus(msg, isError = false) {
  const node = els.exportStatusEl || $("export-png-status");
  if (!node) return;
  node.textContent = msg || "";
  node.classList.toggle("error", Boolean(isError));
  clearTimeout(exportStatusTimer);
  if (msg) exportStatusTimer = setTimeout(() => { node.textContent = ""; node.classList.remove("error"); }, 2200);
}
function exportPNG() {
  if (!currentSim) {
    setExportStatus(t("exportPngNoSim"), true);
    showToast(t("exportPngNoSim"), true);
    return false;
  }
  const name = `aether-${currentSim}.png`;
  const onSuccess = () => {
    setExportStatus(t("exportPngStarted", { name }), false);
    showToast(t("exportPngStarted", { name }), false);
    return true;
  };
  const onError = () => {
    setExportStatus(t("exportPngFailed"), true);
    showToast(t("exportPngFailed"), true);
    return false;
  };
  try {
    if (wasm) renderFrame();
    const saveUrl = () => {
      const dataUrl = els.canvas.toDataURL("image/png");
      if (!dataUrl || !dataUrl.startsWith("data:image/png")) throw new Error("empty png data");
      const a = el("a", { attrs: { href: dataUrl, download: name } });
      document.body.appendChild(a); a.click(); a.remove();
    };
    if (els.canvas.toBlob) {
      els.canvas.toBlob((blob) => {
        try {
          if (blob) triggerDownload(blob, name);
          else saveUrl();
          onSuccess();
        } catch { onError(); }
      }, "image/png");
      return true;
    }
    saveUrl();
    return onSuccess();
  } catch {
    return onError();
  }
}
function exportCSV() {
  if (!currentSim) return;
  const col = (plotKey || "value").replace(/[",\n]/g, "_");
  const lines = [`timestamp_ms,iso_timestamp,${col}`];
  for (let i = 0; i < plotHistory.length; i++) {
    const ms = plotTimes[i] ?? Date.now();
    lines.push(`${ms},${new Date(ms).toISOString()},${plotHistory[i]}`);
  }
  triggerDownload(new Blob([lines.join("\n") + "\n"], { type: "text/csv;charset=utf-8" }), `aether-${currentSim}-telemetry.csv`);
}
function recordSample() {
  const t = ((performance.now() - recordStart) / 1000).toFixed(3);
  if (plotKey && plotHistory.length) recordRows.push(`${t},${String(plotKey).replace(/[",\n]/g, "_")},${plotHistory[plotHistory.length - 1]}`);
  for (const [k, v] of lastMetrics) recordRows.push(`${t},${String(k).replace(/[",\n]/g, "_")},${v}`);
}
function updateRecordButton() {
  const btn = $("record-telemetry-btn");
  if (!btn) return;
  const label = btn.querySelector("span");
  if (label) label.textContent = recording ? t("stopRecording") : t("record");
  btn.setAttribute("aria-pressed", String(recording));
  btn.classList.toggle("active", recording);
}
function stopRecording() {
  if (!recording) return;
  recording = false; clearInterval(recordTimer); recordTimer = null; recordSample();
  const sim = recordSim || currentSim || "sim";
  const ts = new Date().toISOString().replace(/[:.]/g, "-");
  const csv = `time_s,metric_key,value\n${recordRows.join("\n")}${recordRows.length ? "\n" : ""}`;
  triggerDownload(new Blob([csv], { type: "text/csv;charset=utf-8" }), `aether-recording-${sim}-${ts}.csv`);
  updateRecordButton();
}
function toggleRecording() {
  if (recording) { stopRecording(); return; }
  recording = true; recordSim = currentSim; recordStart = performance.now(); recordRows = [];
  recordSample(); recordTimer = setInterval(recordSample, 200); updateRecordButton();
}
async function copyURL() {
  clearTimeout(urlTimer); urlTimer = null; syncUrlNow();
  const shareUrl = buildShareUrl();
  let ok = false;
  try { if (navigator.clipboard?.writeText) { await navigator.clipboard.writeText(shareUrl); ok = true; } } catch {}
  if (!ok) {
    const ta = el("textarea", { attrs: { readonly: "" }, style: "position:fixed;left:-9999px;top:0;font-size:16px;" });
    ta.value = shareUrl; document.body.appendChild(ta); ta.select();
    try { ok = document.execCommand("copy"); } catch { ok = false; }
    ta.remove();
  }
  const label = $("copy-url-btn")?.querySelector("span");
  if (label) { const prev = label.textContent; label.textContent = ok ? t("copied") : t("copyFailed"); setTimeout(() => { label.textContent = prev; }, 1400); }
  showToast(ok ? t("shareCopied") : t("copyFailed"), !ok);
  return ok;
}
async function shareLink() {
  const ok = await copyURL();
  const btn = $("share-link-btn");
  if (btn) {
    const prev = btn.textContent;
    btn.textContent = ok ? t("copied") : t("copyFailed");
    setTimeout(() => { btn.textContent = prev; }, 1400);
  }
  return ok;
}
let toastNode = null, toastTimer = null;
function showToast(msg, isError = false) {
  if (!toastNode) {
    toastNode = el("div", { id: "aether-toast", className: "toast", attrs: { role: "status", "aria-live": "polite" } });
    document.body.appendChild(toastNode);
  }
  toastNode.textContent = msg;
  toastNode.classList.toggle("error", Boolean(isError));
  toastNode.classList.add("visible");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { if (toastNode) toastNode.classList.remove("visible"); }, isError ? 3000 : 1900);
}
function buildCopyMetricsButton() {
  if ($("copy-metrics-btn") || !els.plotHeader?.parentNode) return;
  const btn = el("button", { id: "copy-metrics-btn", type: "button", className: "preset-btn copy-metrics-btn",
    attrs: { title: t("copyMetricsTitle"), "aria-label": t("copyMetricsTitle") } },
    el("span", { text: t("copyMetrics") }));
  btn.addEventListener("click", copyMetricsCsv);
  els.plotHeader.insertAdjacentElement("afterend", btn);
}
async function copyMetricsCsv() {
  if (wasm) updateMetrics(true);
  const esc = (x) => { const s = String(x); return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s; };
  const csv = lastMetrics.map(([k, v]) => `${esc(k)},${esc(v)}`).join("\n");
  if (!csv) { showToast(t("noMetrics"), true); return false; }
  let ok = false;
  try { if (navigator.clipboard?.writeText) { await navigator.clipboard.writeText(csv); ok = true; } } catch {}
  if (!ok) {
    const ta = el("textarea", { attrs: { readonly: "" }, style: "position:fixed;left:-9999px;top:0;font-size:16px;" });
    ta.value = csv; document.body.appendChild(ta); ta.select();
    try { ok = document.execCommand("copy"); } catch { ok = false; }
    ta.remove();
  }
  showToast(ok ? t("metricsCopied") : t("copyFailed"), !ok);
  const label = $("copy-metrics-btn")?.querySelector("span");
  if (label) { const prev = label.textContent; label.textContent = ok ? t("copied") : t("copyFailed"); setTimeout(() => { label.textContent = prev; }, 1400); }
  return ok;
}
function randomizeSeed() {
  if (!wasm || !currentMeta) return;
  const c = (currentMeta.controls || []).find((x) => x.key === "seed");
  let v = Math.floor(Math.random() * 9999) + 1;
  if (c) { if (Number.isFinite(c.min)) v = Math.max(c.min, v); if (Number.isFinite(c.max)) v = Math.min(c.max, v); }
  paramState.seed = v; setParamF64("seed", v);
  const input = els.controlsList.querySelector('input[data-key="seed"]');
  if (input) {
    input.value = String(v);
    const val = input.closest(".control-row")?.querySelector(".control-val");
    if (val) val.textContent = fmtNum(v);
  }
  clearActivePreset(); resetSim(); scheduleUrlUpdate();
}
function randomizeParams() {
  if (!wasm || !currentMeta) return;
  for (const c of currentMeta.controls || []) {
    if (c.type !== "range" || c.key === "seed") continue;
    const min = Number.isFinite(Number(c.min)) ? Number(c.min) : 0, max = Number.isFinite(Number(c.max)) ? Number(c.max) : min + 1;
    const step = Number(c.step) > 0 ? Number(c.step) : 0.01, steps = Math.max(0, Math.round((max - min) / step));
    const v = Number(Math.min(max, min + Math.round(Math.random() * steps) * step).toFixed(6));
    paramState[c.key] = v; setParamF64(c.key, v);
    const input = els.controlsList.querySelector(`input[data-key="${c.key}"]`);
    if (input) { input.value = String(v); const val = input.closest(".control-row")?.querySelector(".control-val"); if (val) val.textContent = fmtNum(v); }
  }
  clearActivePreset(); resetSim(); scheduleUrlUpdate();
}
function cyclePreset(delta = 1) {
  if (!wasm || !currentMeta) return;
  const presets = currentMeta.presets || [];
  if (!presets.length) return;
  const idx = presets.findIndex((p) => p.id === activePresetId);
  activePresetId = presets[(idx + delta + presets.length) % presets.length].id;
  applyPreset(activePresetId); plotHistory = []; plotTimes = []; resetMetricHistory();
  paramState = defaultParamsFor(currentMeta);
  renderControls(); updatePresetHighlight(); updateMetrics(true); scheduleUrlUpdate();
}
function cycleColormap(delta = 1) {
  colormapId = (colormapId + delta + COLORMAPS.length) % COLORMAPS.length;
  if (els.colormapSelect) els.colormapSelect.value = COLORMAPS[colormapId];
  scheduleUrlUpdate();
}
const NOTEBOOK_KEY = "aether-notebook-v1";
function loadNotebook() {
  try { const raw = JSON.parse(localStorage.getItem(NOTEBOOK_KEY) || "[]"); return Array.isArray(raw) ? raw : []; } catch { return []; }
}
function saveNotebook(items) {
  let ok = true;
  try { localStorage.setItem(NOTEBOOK_KEY, JSON.stringify(items)); } catch { ok = false; }
  renderNotebook();
  return ok;
}
function saveSnapshot() {
  if (!currentMeta) return;
  const tail = plotHistory.slice(-12), items = loadNotebook();
  items.unshift({
    id: `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`, timestamp: Date.now(), sim: currentSim, simName: simText(currentMeta).name,
    preset: activePresetId, colormap: COLORMAPS[colormapId] || "viridis", params: { ...paramState },
    plot: tail.length ? { key: plotKey, count: plotHistory.length, latest: plotHistory[plotHistory.length - 1], min: Math.min(...tail), max: Math.max(...tail), tail } : null,
    metrics: lastMetrics.map(([k, v]) => [k, v]),
  });
  if (items.length > 40) items.length = 40;
  saveNotebook(items);
}
function restoreSnapshot(item) {
  if (!item || !wasm) return;
  const meta = metaList.find((m) => m.id === item.sim);
  if (!meta) return;
  const cm = COLORMAPS.includes(item.colormap) ? item.colormap : (meta.defaultColormap || "viridis");
  const preset = item.preset && (meta.presets || []).some((p) => p.id === item.preset) ? item.preset : null;
  if (!selectSim(meta.id, { colormap: cm, preset })) return;
  for (const c of meta.controls || []) {
    const v = item.params?.[c.key];
    if (c.key === "preset" || c.type === "button" || v === undefined) continue;
    paramState[c.key] = v;
    c.type === "range" ? setParamF64(c.key, Number(v)) : c.type === "toggle" ? setParamBool(c.key, Boolean(v)) : c.type === "select" && setParamStr(c.key, String(v));
  }
  renderControls(); updatePresetHighlight(); resetSim(); syncUrlNow();
}
function exportNotebook() {
  try {
    const items = loadNotebook();
    triggerDownload(new Blob([JSON.stringify(items, null, 2)], { type: "application/json" }), "aether-notebook.json");
    showToast(items.length ? t("toastExportedNotebook", { n: items.length }) : t("toastExportedEmpty"));
    return true;
  } catch (err) {
    showToast(t("toastExportFailed", { msg: err?.message || "unknown error" }), true);
    return false;
  }
}
function importNotebookData(data) {
  try {
    const list = Array.isArray(data) ? data : (data && typeof data === "object" && Array.isArray(data.snapshots) ? data.snapshots : Array.isArray(data?.items) ? data.items : null);
    if (!list) throw new Error("expected an array of snapshots");
    const existing = loadNotebook(), byId = new Map();
    for (const item of existing) if (item && item.id) byId.set(item.id, item);
    let imported = 0, skipped = 0;
    for (const raw of list) {
      if (!raw || typeof raw !== "object" || Array.isArray(raw) || typeof raw.sim !== "string" || !raw.sim.trim()) { skipped++; continue; }
      const ts = Number.isFinite(Number(raw.timestamp)) ? Number(raw.timestamp) : Date.now();
      const id = typeof raw.id === "string" && raw.id.trim() ? raw.id.trim() : `${ts}-${Math.random().toString(36).slice(2, 7)}`;
      const params = raw.params && typeof raw.params === "object" && !Array.isArray(raw.params) ? raw.params : {};
      byId.set(id, { ...raw, id, timestamp: ts, sim: raw.sim.trim(), simName: typeof raw.simName === "string" && raw.simName.trim() ? raw.simName.trim() : raw.sim.trim(), params });
      imported++;
    }
    if (!imported) throw new Error("no valid snapshots found");
    const merged = Array.from(byId.values()).sort((a, b) => (Number(b.timestamp) || 0) - (Number(a.timestamp) || 0)).slice(0, 40);
    if (!saveNotebook(merged)) throw new Error("could not save to localStorage");
    showToast(t("toastImportedNotebook", { n: imported, skipped: skipped ? t("toastSkipped", { skipped }) : "" }));
    return true;
  } catch (err) {
    showToast(t("toastImportFailed", { msg: err?.message || "invalid notebook" }), true);
    return false;
  }
}
async function importNotebookFile(file) {
  if (!file) return false;
  try {
    return importNotebookData(JSON.parse(await file.text()));
  } catch (err) {
    showToast(t("toastImportFailed", { msg: err?.message || "invalid JSON" }), true);
    return false;
  }
}
function exportStateJson() {
  if (!currentMeta) { showToast(t("toastNoActiveSim"), true); return false; }
  try {
    const state = {
      sim: currentMeta.id, preset: activePresetId || null, colormap: COLORMAPS[colormapId] || "viridis",
      seed: paramState.seed ?? null, params: { ...paramState }, notebook: loadNotebook(),
    };
    const ts = new Date().toISOString().replace(/[:.]/g, "-");
    triggerDownload(new Blob([JSON.stringify(state, null, 2)], { type: "application/json" }), `aether-state-${currentMeta.id}-${ts}.json`);
    showToast(t("toastExportedState", { name: simText(currentMeta).name }));
    return true;
  } catch (err) {
    showToast(t("toastExportFailed", { msg: err?.message || "unknown error" }), true);
    return false;
  }
}
function importStateData(data) {
  if (!wasm) { showToast(t("toastEngineNotReady"), true); return false; }
  try {
    if (!data || typeof data !== "object" || Array.isArray(data)) throw new Error("expected a state JSON object");
    if (typeof data.sim !== "string" || !data.sim.trim()) throw new Error("missing sim id");
    const meta = metaList.find((m) => m.id === data.sim.trim());
    if (!meta) throw new Error(`unknown simulation "${data.sim}"`);
    const cm = typeof data.colormap === "string" && COLORMAPS.includes(data.colormap) ? data.colormap : (meta.defaultColormap || "viridis");
    const preset = typeof data.preset === "string" && (meta.presets || []).some((p) => p.id === data.preset) ? data.preset : null;
    if (data.params !== undefined && (data.params === null || typeof data.params !== "object" || Array.isArray(data.params))) throw new Error("params must be an object");
    const rawParams = { ...(data.params || {}) };
    if ((rawParams.seed === undefined || rawParams.seed === null) && data.seed !== undefined && data.seed !== null) rawParams.seed = data.seed;
    if (!selectSim(meta.id, { colormap: cm, preset })) throw new Error("failed to initialize simulation");
    if (preset) { activePresetId = preset; applyPreset(preset); updatePresetHighlight(); }
    let invalid = 0;
    for (const c of meta.controls || []) {
      if (c.key === "preset" || c.type === "button" || !(c.key in rawParams)) continue;
      const raw = rawParams[c.key];
      if (c.type === "range") {
        let v = Number(raw);
        if (!Number.isFinite(v)) { invalid++; continue; }
        if (Number.isFinite(Number(c.min))) v = Math.max(Number(c.min), v);
        if (Number.isFinite(Number(c.max))) v = Math.min(Number(c.max), v);
        paramState[c.key] = v; setParamF64(c.key, v);
      } else if (c.type === "toggle") {
        const v = typeof raw === "string" ? (raw === "true" || raw === "1" || raw === "on") : Boolean(raw);
        paramState[c.key] = v; setParamBool(c.key, v);
      } else if (c.type === "select") {
        const v = String(raw);
        if ((c.options || []).length && !c.options.some((o) => String(o.value) === v)) { invalid++; continue; }
        paramState[c.key] = v; setParamStr(c.key, v);
      }
    }
    if (Array.isArray(data.notebook) && data.notebook.length) {
      const byId = new Map();
      for (const item of loadNotebook()) if (item && item.id) byId.set(item.id, item);
      for (const item of data.notebook) {
        if (!item || typeof item !== "object" || Array.isArray(item) || typeof item.sim !== "string" || !item.sim.trim()) continue;
        const ts = Number.isFinite(Number(item.timestamp)) ? Number(item.timestamp) : Date.now();
        const id = typeof item.id === "string" && item.id.trim() ? item.id.trim() : `${ts}-${Math.random().toString(36).slice(2, 7)}`;
        const params = item.params && typeof item.params === "object" && !Array.isArray(item.params) ? item.params : {};
        byId.set(id, { ...item, id, timestamp: ts, sim: item.sim.trim(), params });
      }
      const merged = Array.from(byId.values()).sort((a, b) => (Number(b.timestamp) || 0) - (Number(a.timestamp) || 0)).slice(0, 40);
      saveNotebook(merged);
    }
    renderControls(); updatePresetHighlight(); resetSim(); syncUrlNow();
    showToast(invalid ? t("toastImportedStateInvalid", { name: simText(meta).name, n: invalid }) : t("toastImportedState", { name: simText(meta).name }));
    return true;
  } catch (err) {
    showToast(t("toastStateImportFailed", { msg: err?.message || "invalid state" }), true);
    return false;
  }
}
async function importStateFile(file) {
  if (!file) return false;
  try {
    return importStateData(JSON.parse(await file.text()));
  } catch (err) {
    showToast(t("toastStateImportFailed", { msg: err?.message || "invalid JSON" }), true);
    return false;
  }
}
function renderNotebook() {
  const list = $("notebook-list");
  if (!list) return;
  const items = loadNotebook();
  list.innerHTML = "";
  if (!items.length) { list.appendChild(el("div", { className: "notebook-empty", text: t("noSnapshots") })); return; }
  const btn = (text, fn, attrs) => { const b = el("button", { type: "button", className: "preset-btn notebook-item-btn", text, attrs }); b.addEventListener("click", fn); return b; };
  for (const item of items) {
    const meta = metaList.find((m) => m.id === item.sim);
    const title = meta ? simText(meta).name : (item.simName || item.sim || t("snapshot"));
    const info = el("div", { className: "notebook-item-info" },
      el("div", { className: "notebook-item-title", text: title }),
      el("div", { className: "notebook-item-time", text: item.timestamp ? new Date(item.timestamp).toLocaleString() : "" }));
    list.appendChild(el("div", { className: "notebook-item" },
      info, el("div", { className: "notebook-item-actions" },
        btn(t("restore"), () => restoreSnapshot(item), { "data-action": "restore" }),
        btn(t("delete"), () => saveNotebook(loadNotebook().filter((x) => x.id !== item.id)), { "data-action": "delete", "aria-label": t("deleteSnapshotAria") }))));
  }
}
function buildNotebookSection() {
  const rail = document.querySelector(".rail-right");
  if (!rail || $("notebook-panel")) return;
  const mk = (id, label, fn) => { const b = el("button", { id, type: "button", className: "preset-btn notebook-btn", text: label }); b.addEventListener("click", fn); return b; };
  const fileInput = el("input", { id: "notebook-import-file", type: "file", attrs: { accept: "application/json,.json", "aria-label": t("importNotebookAria") }, style: "display:none;" });
  fileInput.addEventListener("change", async () => {
    const file = fileInput.files?.[0];
    fileInput.value = "";
    if (file) await importNotebookFile(file);
  });
  const section = el("section", { id: "notebook-panel", className: "panel-block", attrs: { "data-mobile-tab": "tools" } },
    el("div", { className: "block-title", text: t("labNotebook") }),
    el("div", { className: "notebook-actions" },
      mk("notebook-save-btn", t("saveSnapshot"), saveSnapshot),
      mk("notebook-export-btn", t("exportNotebook"), exportNotebook),
      mk("notebook-import-btn", t("importNotebook"), () => fileInput.click()),
      mk("notebook-clear-btn", t("clear"), () => { if (saveNotebook([])) showToast(t("notebookCleared")); }),
      fileInput),
    el("div", { id: "notebook-list", className: "notebook-list" }));
  const exp = $("export-panel");
  if (exp) rail.insertBefore(section, exp.nextSibling); else rail.appendChild(section);
  renderNotebook();
}
function defaultParamsFor(meta) {
  const out = {};
  for (const c of meta.controls || []) if (c.key !== "preset" && c.type !== "button") out[c.key] = c.default;
  return out;
}
function clearActivePreset() {
  if (!activePresetId) return;
  activePresetId = null;
  updatePresetHighlight();
}
function updatePresetHighlight() {
  els.presetList.querySelectorAll(".preset-btn").forEach((b) => {
    const on = b.dataset.presetId === activePresetId;
    b.classList.toggle("active", on); b.setAttribute("aria-pressed", String(on));
  });
}

function selectSim(id, opts = {}) {
  if (!wasm) return false;
  const meta = metaList.find((m) => m.id === id) || metaList[0];
  if (!meta) return false;
  if (!wasm.aether_create(scratchPtr, writeScratch(meta.id), stageW, stageH, 1337)) {
    showLoadingError(
      t("initFailedTitle", { name: simText(meta).name }),
      t("initFailedDetail"),
      () => selectSim(meta.id)
    );
    return false;
  }
  hideLoading();
  currentMeta = meta;
  currentSim = meta.id;
  recents = [meta.id, ...recents.filter((x) => x !== meta.id)].slice(0, 6);
  saveIdList(RECENT_KEY, recents);
  renderSimList(); updateFavToggle();
  plotHistory = []; plotTimes = []; plotKey = null; resetMetricHistory();
  paramState = defaultParamsFor(meta);
  activePresetId = opts.preset !== undefined ? opts.preset : (meta.presets?.[0]?.id ?? null);
  els.simSelect.value = meta.id;
  els.simCategory.textContent = simText(meta).category;
  els.equation.textContent = meta.equation || "";
  els.simDescription.textContent = simText(meta).description || "";
  const cmIdx = COLORMAPS.indexOf(opts.colormap || meta.defaultColormap || "viridis");
  colormapId = cmIdx >= 0 ? cmIdx : Math.max(0, COLORMAPS.indexOf(meta.defaultColormap || "viridis"));
  els.colormapSelect.value = COLORMAPS[colormapId];
  document.querySelectorAll(".sim-item").forEach((n) => n.classList.toggle("active", n.dataset.simId === meta.id));
  renderPresets(); renderControls(); renderExplanation(); frameDirty = true; updateMetrics(true); scheduleUrlUpdate();
  return true;
}

function renderExplanation() {
  const box = $("sim-explanation");
  if (!box) return;
  if (!currentMeta) { box.textContent = t("explanationEmpty"); return; }
  const text = simText(currentMeta).explanation || t("explanationEmpty");
  box.replaceChildren(...text.split(/\n\n+/).map((para) => el("p", { text: para.trim() })));
}

function renderPresets() {
  els.presetList.innerHTML = "";
  for (const p of currentMeta.presets || []) {
    const pnames = simText(currentMeta).presets || {};
    const btn = el("button", { className: "preset-btn", text: pnames[p.id] || p.name });
    btn.dataset.presetId = p.id;
    if (p.id === activePresetId) { btn.classList.add("active"); btn.setAttribute("aria-pressed", "true"); }
    else btn.setAttribute("aria-pressed", "false");
    btn.addEventListener("click", () => {
      activePresetId = p.id;
      applyPreset(p.id);
      plotHistory = []; plotTimes = []; resetMetricHistory();
      paramState = defaultParamsFor(currentMeta);
      renderControls(); updatePresetHighlight(); updateMetrics(true); scheduleUrlUpdate();
    });
    els.presetList.appendChild(btn);
  }
}

function renderControls() {
  els.controlsList.innerHTML = "";
  const ctext = simText(currentMeta);
  for (const c of currentMeta.controls || []) {
    if (c.key === "preset" || c.type === "button") continue;
    const cur = c.key in paramState ? paramState[c.key] : c.default;
    const clabel = ctext.controls[c.key] || c.label;
    if (c.type === "range") {
      const val = el("span", { className: "control-val", text: fmtNum(Number(cur)) });
      const head = el("div", { className: "control-head" }, el("span", { text: clabel }), val);
      const input = el("input", { type: "range", attrs: { min: c.min, max: c.max, step: c.step } });
      input.dataset.key = c.key;
      input.value = cur;
      input.addEventListener("input", () => {
        const v = Number(input.value);
        paramState[c.key] = v; val.textContent = fmtNum(v);
        setParamF64(c.key, v); clearActivePreset(); scheduleUrlUpdate();
      });
      els.controlsList.appendChild(el("label", { className: "control-row" }, head, input));
    } else if (c.type === "toggle") {
      const input = el("input", { type: "checkbox" });
      input.checked = Boolean(cur);
      input.addEventListener("change", () => {
        paramState[c.key] = input.checked;
        setParamBool(c.key, input.checked); clearActivePreset(); scheduleUrlUpdate();
      });
      els.controlsList.appendChild(el("label", { className: "select-row" }, el("span", { text: clabel }), input));
    } else if (c.type === "select") {
      const sel = el("select");
      const opts = ctext.options[c.key] || {};
      for (const opt of c.options || []) {
        const o = el("option", { text: opts[opt.value] || opt.label, attrs: { value: opt.value } });
        if (opt.value === cur) o.selected = true;
        sel.appendChild(o);
      }
      sel.addEventListener("change", () => {
        paramState[c.key] = sel.value;
        setParamStr(c.key, sel.value); clearActivePreset(); scheduleUrlUpdate();
      });
      els.controlsList.appendChild(el("label", { className: "control-row" }, el("span", { text: clabel }), sel));
    }
  }
}

function fmtNum(v) {
  if (typeof v !== "number") return String(v);
  if (Number.isInteger(v)) return String(v);
  return Math.abs(v) < 0.01 ? v.toFixed(4) : v.toFixed(2);
}

function serializeState() {
  if (!currentMeta) return "";
  const p = new URLSearchParams();
  p.set("sim", currentMeta.id);
  p.set("colormap", COLORMAPS[colormapId] || "viridis");
  if (activePresetId) p.set("preset", activePresetId);
  for (const c of currentMeta.controls || []) {
    if (c.key === "preset" || c.type === "button" || !(c.key in paramState)) continue;
    const v = paramState[c.key];
    if (activePresetId && (c.type === "toggle" ? Boolean(v) === Boolean(c.default) : String(v) === String(c.default))) continue;
    p.set("p." + c.key, c.type === "toggle" ? String(Boolean(v)) : String(v));
  }
  return p.toString();
}

function buildQueryState() {
  const p = new URLSearchParams();
  if (currentMeta) p.set("sim", currentMeta.id);
  if (activePresetId) p.set("preset", activePresetId);
  p.set("lang", getLang());
  return p;
}
function buildShareUrl() {
  return `${location.origin}${location.pathname}?${buildQueryState().toString()}`;
}
function applyQueryState() {
  if (!wasm || !metaList.length) return false;
  const p = new URLSearchParams(location.search);
  const langParam = p.get("lang");
  if (langParam && ["vi", "en"].includes(langParam.toLowerCase())) { setLang(langParam); applyLanguage(); }
  const simParam = p.get("sim");
  const meta = simParam ? metaList.find((m) => m.id === simParam) : null;
  if (!meta) return false;
  const presetParam = p.get("preset");
  const presetValid = Boolean(presetParam && (meta.presets || []).some((pr) => pr.id === presetParam));
  if (!selectSim(meta.id, { preset: presetValid ? presetParam : undefined })) return false;
  if (presetValid) { activePresetId = presetParam; applyPreset(presetParam); updatePresetHighlight(); renderControls(); updateMetrics(true); }
  return true;
}
function syncUrlNow() {
  if (!currentMeta) return;
  const next = `?${buildQueryState().toString()}#${serializeState()}`;
  if (location.search + location.hash !== next) history.replaceState(null, "", next);
}
function scheduleUrlUpdate() {
  if (!currentMeta) return;
  clearTimeout(urlTimer);
  urlTimer = setTimeout(() => { urlTimer = null; syncUrlNow(); }, 120);
}

function applyHashState(rawHash = location.hash) {
  if (!wasm || !metaList.length) return;
  clearTimeout(urlTimer); urlTimer = null;
  const p = new URLSearchParams(rawHash.replace(/^#/, ""));
  const meta = metaList.find((m) => m.id === p.get("sim")) || metaList.find((m) => m.id === currentSim) || metaList[0];
  if (!meta) return;
  const cmParam = p.get("colormap") || p.get("cm");
  const presetParam = p.has("preset") ? p.get("preset") : undefined;
  const presetValid = Boolean(presetParam && (meta.presets || []).some((pr) => pr.id === presetParam));
  const hasParamKeys = Array.from(p.keys()).some((k) => k.startsWith("p.") || (meta.controls || []).some((c) => c.key === k));
  const initialPreset = presetParam !== undefined ? (presetValid ? presetParam : null) : (hasParamKeys ? null : (meta.presets?.[0]?.id ?? null));
  const cmName = cmParam && COLORMAPS.includes(cmParam) ? cmParam : (meta.defaultColormap || "viridis");
  if (!selectSim(meta.id, { colormap: cmName, preset: initialPreset })) return;
  if (presetValid) { activePresetId = presetParam; applyPreset(presetParam); updatePresetHighlight(); }
  let overridden = false;
  for (const c of meta.controls || []) {
    if (c.key === "preset" || c.type === "button") continue;
    const raw = p.has("p." + c.key) ? p.get("p." + c.key) : (p.has(c.key) ? p.get(c.key) : null);
    if (raw === null) continue;
    let v = raw;
    if (c.type === "range") {
      v = Number(raw);
      if (!Number.isFinite(v)) continue;
      v = Math.min(c.max, Math.max(c.min, v));
    } else if (c.type === "toggle") {
      v = raw === "true" || raw === "1" || raw === "on";
    } else if (c.type === "select" && (c.options || []).length && !c.options.some((o) => o.value === v)) continue;
    paramState[c.key] = v;
    overridden = true;
    if (c.type === "range") setParamF64(c.key, v);
    else if (c.type === "toggle") setParamBool(c.key, v);
    else if (c.type === "select") setParamStr(c.key, v);
  }
  if (overridden && presetParam) { activePresetId = null; updatePresetHighlight(); }
  els.simSelect.value = meta.id;
  els.colormapSelect.value = COLORMAPS[colormapId];
  renderControls(); renderPresets(); updatePresetHighlight(); updateMetrics(true); scheduleUrlUpdate();
}

function renderFrame() {
  const mode = wasm.aether_render(colormapId);
  if (mode === 0) {
    const pw = wasm.aether_pixel_width(), ph = wasm.aether_pixel_height();
    const ptr = wasm.aether_pixel_ptr(), len = wasm.aether_pixel_len();
    if (!pw || !ph || !len) return;
    if (offscreen.width !== pw || offscreen.height !== ph) {
      offscreen.width = pw; offscreen.height = ph;
      imageData = offCtx.createImageData(pw, ph);
    }
    imageData.data.set(memoryU8(ptr, len));
    offCtx.putImageData(imageData, 0, 0);
    ctx.imageSmoothingEnabled = true;
    ctx.drawImage(offscreen, 0, 0, pw, ph, 0, 0, stageW, stageH);
  } else {
    wasm.aether_background(scratchPtr);
    const bg = memoryF32(scratchPtr, 3);
    ctx.fillStyle = `rgb(${Math.round(bg[0] * 255)},${Math.round(bg[1] * 255)},${Math.round(bg[2] * 255)})`;
    ctx.fillRect(0, 0, stageW, stageH);
    const segPtr = wasm.aether_segments_ptr(), segLen = wasm.aether_segments_len();
    if (segLen > 0) {
      const segs = memoryF32(segPtr, segLen);
      const buckets = new Map();
      for (let i = 0; i + 7 < segLen; i += 8) {
        const style = `rgba(${Math.round(segs[i + 4] * 255)},${Math.round(segs[i + 5] * 255)},${Math.round(segs[i + 6] * 255)},${segs[i + 7].toFixed(3)})`;
        let path = buckets.get(style);
        if (!path) { path = new Path2D(); buckets.set(style, path); }
        path.moveTo(segs[i], segs[i + 1]);
        path.lineTo(segs[i + 2], segs[i + 3]);
      }
      ctx.lineCap = "round";
      ctx.lineWidth = 1;
      for (const [style, path] of buckets) {
        ctx.strokeStyle = style;
        ctx.stroke(path);
      }
    }
    const circPtr = wasm.aether_circles_ptr(), circLen = wasm.aether_circles_len();
    if (circLen > 0) {
      const circs = memoryF32(circPtr, circLen);
      const buckets = new Map();
      for (let i = 0; i + 6 < circLen; i += 7) {
        const style = `rgba(${Math.round(circs[i + 3] * 255)},${Math.round(circs[i + 4] * 255)},${Math.round(circs[i + 5] * 255)},${circs[i + 6].toFixed(3)})`;
        let path = buckets.get(style);
        if (!path) { path = new Path2D(); buckets.set(style, path); }
        const r = Math.max(0.5, circs[i + 2]);
        path.moveTo(circs[i] + r, circs[i + 1]);
        path.arc(circs[i], circs[i + 1], r, 0, Math.PI * 2);
      }
      ctx.save(); ctx.globalCompositeOperation = "lighter";
      for (const [style, path] of buckets) {
        ctx.fillStyle = style;
        ctx.fill(path);
      }
      ctx.restore();
    }
  }
}

let metricKeys = null, metricCache = [], plotHeaderState = null;
function rebuildMetricsDom(metrics) {
  const pills = [], rows = [];
  metricKeys = []; metricCache = [];
  for (const [k, v] of metrics) {
    const ks = String(k), vs = String(v);
    const valNode = el("span", { className: "v", text: vs });
    const rowVal = el("span", { className: "mv", text: vs });
    pills.push(el("span", { className: "metric-pill" }, el("span", { className: "k", text: metricLabel(ks) }), valNode));
    rows.push(el("div", { className: "metric-row" }, el("span", { className: "mk", text: metricLabel(ks) }), rowVal));
    metricKeys.push(k);
    metricCache.push({ valNode, rowVal, text: vs });
  }
  els.metricStrip.replaceChildren(...pills);
  els.metricsTable.replaceChildren(...rows);
}
function updatePlotHeader(plotName, plotValueText) {
  if (plotName === null) {
    const text = t("noPlotSeries");
    if (plotHeaderState?.mode === "none" && plotHeaderState.text === text) return;
    els.plotHeader.replaceChildren(el("span", { className: "plot-name", text }));
    plotHeaderState = { mode: "none", text };
    return;
  }
  if (plotHeaderState?.mode !== "series") {
    const nameNode = el("span", { className: "plot-name", text: plotName });
    const valNode = el("span", { className: "plot-val", text: plotValueText });
    els.plotHeader.replaceChildren(nameNode, valNode);
    plotHeaderState = { mode: "series", name: plotName, val: plotValueText, nameNode, valNode };
    return;
  }
  if (plotHeaderState.name !== plotName) {
    plotHeaderState.name = plotName;
    plotHeaderState.nameNode.textContent = plotName;
  }
  if (plotHeaderState.val !== plotValueText) {
    plotHeaderState.val = plotValueText;
    plotHeaderState.valNode.textContent = plotValueText;
  }
}
function updateMetrics(force = false) {
  const now = performance.now();
  if (!force && now - lastMetricsAt < 160) return;
  lastMetricsAt = now;
  const text = textDecoder.decode(memoryU8(wasm.aether_metrics_ptr(), wasm.aether_metrics_len()));
  let data;
  try { data = JSON.parse(text); } catch { return; }
  const metrics = data.metrics || [];
  lastMetrics = metrics;
  let labelsChanged = metricKeys === null || metrics.length !== metricKeys.length;
  if (!labelsChanged) {
    for (let i = 0; i < metrics.length; i++) {
      if (metrics[i][0] !== metricKeys[i]) { labelsChanged = true; break; }
    }
  }
  if (labelsChanged) {
    rebuildMetricsDom(metrics);
  } else {
    for (let i = 0; i < metrics.length; i++) {
      const vs = String(metrics[i][1]);
      const cached = metricCache[i];
      if (cached.text !== vs) {
        cached.text = vs;
        cached.valNode.textContent = vs;
        cached.rowVal.textContent = vs;
      }
    }
  }
  const rightVisible = !document.getElementById("rail-right")?.classList.contains("rail-collapsed");
  if (data.plotKey && typeof data.plotValue === "number") {
    plotKey = data.plotKey;
    plotHistory.push(data.plotValue);
    plotTimes.push(Date.now());
    if (plotHistory.length > 90) { plotHistory.shift(); plotTimes.shift(); }
    if (Number.isFinite(data.plotValue)) {
      metricHistoryName = data.plotKey;
      metricHistoryStep += 1;
      metricHistory.push({ step: metricHistoryStep, metric: metricHistoryName, value: data.plotValue });
      if (metricHistory.length > METRIC_HISTORY_MAX) metricHistory.shift();
      if (rightVisible) drawMetricHistory();
    }
    updatePlotHeader(metricLabel(plotKey), fmtNum(data.plotValue));
    if (rightVisible) drawPlot();
  } else {
    updatePlotHeader(null, "");
  }
}

function drawPlot() {
  if (!els.plotCanvas || els.plotCanvas.hidden || els.plotCanvas.offsetParent === null) return;
  if (!plotThemeCache) refreshPlotThemeCache();
  const w = els.plotCanvas.width, h = els.plotCanvas.height;
  const { plotBg: bg, plotGrid: grid, plotLine: line, plotLabel: label } = plotThemeCache;
  plotCtx.clearRect(0, 0, w, h);
  plotCtx.fillStyle = bg; plotCtx.fillRect(0, 0, w, h);
  plotCtx.strokeStyle = grid; plotCtx.lineWidth = 1;
  for (let i = 1; i < 4; i++) {
    const y = (h / 4) * i + 0.5;
    plotCtx.beginPath(); plotCtx.moveTo(0, y); plotCtx.lineTo(w, y); plotCtx.stroke();
  }
  if (plotHistory.length < 2) return;
  let min = Math.min(...plotHistory), max = Math.max(...plotHistory);
  if (min === max) { min -= 1; max += 1; }
  const pad = 14;
  plotCtx.strokeStyle = line; plotCtx.lineWidth = 2;
  plotCtx.beginPath();
  plotHistory.forEach((v, i) => {
    const x = pad + (i / (plotHistory.length - 1)) * (w - pad * 2);
    const y = h - pad - ((v - min) / (max - min)) * (h - pad * 2);
    if (i === 0) plotCtx.moveTo(x, y); else plotCtx.lineTo(x, y);
  });
  plotCtx.stroke();
  plotCtx.fillStyle = label;
  plotCtx.font = "11px 'IBM Plex Mono', monospace";
  plotCtx.fillText(fmtNum(max), 6, 12);
  plotCtx.fillText(fmtNum(min), 6, h - 4);
}

function resetMetricHistory() {
  metricHistory = [];
  metricHistoryName = null;
  metricHistoryStep = 0;
  drawMetricHistory();
}

function drawMetricHistory() {
  if (!metricHistoryCtx || !els.metricHistoryCanvas) return;
  if (els.metricHistoryEmpty) els.metricHistoryEmpty.hidden = metricHistory.length > 0;
  if (els.metricHistoryCanvas.hidden || els.metricHistoryCanvas.offsetParent === null) return;
  if (!plotThemeCache) refreshPlotThemeCache();
  const w = els.metricHistoryCanvas.width, h = els.metricHistoryCanvas.height;
  const { histBg: bg, histGrid: grid, histLine: line, histLabel: label } = plotThemeCache;
  metricHistoryCtx.clearRect(0, 0, w, h);
  metricHistoryCtx.fillStyle = bg;
  metricHistoryCtx.fillRect(0, 0, w, h);
  metricHistoryCtx.strokeStyle = grid;
  metricHistoryCtx.lineWidth = 1;
  const padL = 6, padR = 6, padT = 14, padB = 14;
  for (let i = 0; i <= 3; i++) {
    const y = Math.round(padT + ((h - padT - padB) / 3) * i) + 0.5;
    metricHistoryCtx.beginPath();
    metricHistoryCtx.moveTo(padL, y);
    metricHistoryCtx.lineTo(w - padR, y);
    metricHistoryCtx.stroke();
  }
  for (let i = 0; i <= 2; i++) {
    const x = Math.round(padL + ((w - padL - padR) / 2) * i) + 0.5;
    metricHistoryCtx.beginPath();
    metricHistoryCtx.moveTo(x, padT);
    metricHistoryCtx.lineTo(x, h - padB);
    metricHistoryCtx.stroke();
  }
  if (els.metricHistoryEmpty) els.metricHistoryEmpty.hidden = metricHistory.length > 0;
  if (!metricHistory.length) return;
  let min = Infinity, max = -Infinity;
  for (const p of metricHistory) {
    if (p.value < min) min = p.value;
    if (p.value > max) max = p.value;
  }
  if (!Number.isFinite(min) || !Number.isFinite(max)) return;
  if (min === max) { min -= 1; max += 1; }
  metricHistoryCtx.fillStyle = label;
  metricHistoryCtx.font = "11px 'IBM Plex Mono', monospace";
  metricHistoryCtx.textBaseline = "alphabetic";
  metricHistoryCtx.fillText(fmtNum(max), padL + 2, 11);
  metricHistoryCtx.fillText(fmtNum(min), padL + 2, h - 3);
  const plotW = w - padL - padR;
  const plotH = h - padT - padB;
  metricHistoryCtx.strokeStyle = line;
  metricHistoryCtx.lineWidth = 1.6;
  metricHistoryCtx.lineJoin = "round";
  metricHistoryCtx.beginPath();
  if (metricHistory.length === 1) {
    const y = padT + plotH - ((metricHistory[0].value - min) / (max - min)) * plotH;
    metricHistoryCtx.moveTo(padL, y);
    metricHistoryCtx.lineTo(w - padR, y);
  } else {
    metricHistory.forEach((p, i) => {
      const x = padL + (i / (metricHistory.length - 1)) * plotW;
      const y = padT + plotH - ((p.value - min) / (max - min)) * plotH;
      if (i === 0) metricHistoryCtx.moveTo(x, y);
      else metricHistoryCtx.lineTo(x, y);
    });
  }
  metricHistoryCtx.stroke();
}

function exportMetricHistoryCsv() {
  if (!metricHistory.length) {
    showToast(t("metricHistoryEmpty"), true);
    return false;
  }
  const sim = currentSim || "sim";
  const esc = (x) => {
    const s = String(x);
    return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };
  const lines = ["step,metric,value"];
  for (const row of metricHistory) lines.push(`${row.step},${esc(row.metric)},${row.value}`);
  triggerDownload(new Blob([lines.join("\n") + "\n"], { type: "text/csv;charset=utf-8" }), `metric-history-${sim}.csv`);
  showToast(t("toastMetricHistoryExported"));
  return true;
}

function syncPlayUi() {
  // SVGElement does not reflect HTMLElement.prototype.hidden; toggle the DOM attribute directly.
  els.iconPause?.toggleAttribute("hidden", !running);
  els.iconPlay?.toggleAttribute("hidden", running);
  els.mobIconPause?.toggleAttribute("hidden", !running);
  els.mobIconPlay?.toggleAttribute("hidden", running);
  if (els.mobPlayLabel) els.mobPlayLabel.textContent = running ? t("mobilePause") : t("mobilePlay");
  els.mobBtnPlay?.setAttribute("aria-pressed", String(running));
}
function togglePlay() {
  running = !running;
  syncPlayUi();
  frameDirty = true;
}
function resetSim() {
  if (!wasm) return;
  wasm.aether_reset(); plotHistory = []; plotTimes = []; resetMetricHistory(); frameDirty = true; updateMetrics(true);
}
function stepOnce() {
  if (!wasm) return;
  wasm.aether_step(1 / 60); frameDirty = true; renderFrame(); updateMetrics(true);
}
function syncSheetBackdrop() {
  if (!els.sheetBackdrop) return;
  const compact = isCompactViewport();
  const leftOpen = compact && !$("rail-left")?.classList.contains("rail-collapsed");
  const rightRail = $("rail-right");
  const rightExpandedOpen = compact && rightRail && !rightRail.classList.contains("rail-collapsed") && rightRail.classList.contains("sheet-expanded");
  const show = Boolean(leftOpen || rightExpandedOpen);
  els.sheetBackdrop.hidden = !show;
  els.sheetBackdrop.classList.toggle("visible", show);
}
function setMobileRightTab(tab) {
  const valid = ["tune", "data", "learn", "tools"];
  mobileRightTab = valid.includes(tab) ? tab : "tune";
  const right = $("rail-right");
  if (right) right.dataset.mobileTab = mobileRightTab;
  els.mobileRightTabs?.querySelectorAll(".sheet-tab").forEach((btn) => {
    const on = btn.dataset.tab === mobileRightTab;
    btn.classList.toggle("active", on);
    btn.setAttribute("aria-selected", String(on));
  });
  if (mobileRightTab === "data") {
    requestAnimationFrame(() => { drawPlot(); drawMetricHistory(); });
  }
}
function setControlsExpanded(expanded) {
  const right = $("rail-right");
  if (!right) return;
  const on = Boolean(expanded);
  right.classList.toggle("sheet-expanded", on);
  if (els.btnExpandControls) {
    els.btnExpandControls.setAttribute("aria-pressed", String(on));
    const lbl = on ? t("sheetCollapse") : t("sheetExpand");
    els.btnExpandControls.setAttribute("aria-label", lbl);
    els.btnExpandControls.setAttribute("title", lbl);
  }
  syncSheetBackdrop();
}
function setRailCollapsed(targetId, collapsed) {
  const rail = document.getElementById(targetId);
  if (!rail) return;
  const isCollapsed = Boolean(collapsed);
  rail.classList.toggle("rail-collapsed", isCollapsed);
  document.querySelectorAll(`[data-rail-target="${targetId}"]`).forEach((btn) => {
    btn.setAttribute("aria-expanded", String(!isCollapsed));
  });
  if (!isCollapsed && isCompactViewport()) {
    const otherId = targetId === "rail-left" ? "rail-right" : "rail-left";
    const other = document.getElementById(otherId);
    if (other && !other.classList.contains("rail-collapsed")) {
      other.classList.add("rail-collapsed");
      document.querySelectorAll(`[data-rail-target="${otherId}"]`).forEach((b) => b.setAttribute("aria-expanded", "false"));
    }
  }
  if (isCollapsed && targetId === "rail-right") setControlsExpanded(false);
  if (!isCollapsed && targetId === "rail-right") {
    requestAnimationFrame(() => { drawPlot(); drawMetricHistory(); });
  }
  syncSheetBackdrop();
  scheduleResizeCanvas();
}
function toggleRail(targetId) {
  const rail = document.getElementById(targetId);
  if (!rail) return;
  setRailCollapsed(targetId, !rail.classList.contains("rail-collapsed"));
}
function closeAllMobileSheets() {
  if (!isCompactViewport()) return;
  setRailCollapsed("rail-left", true);
  setRailCollapsed("rail-right", true);
}
function wireSheetSwipe(headerEl, railId) {
  if (!headerEl) return;
  let startY = 0, tracking = false;
  headerEl.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "mouse" || e.target.closest("button")) return;
    startY = e.clientY; tracking = true;
  });
  headerEl.addEventListener("pointerup", (e) => {
    if (!tracking) return;
    tracking = false;
    const dy = e.clientY - startY;
    if (dy > 48) {
      if (railId === "rail-right" && $("rail-right")?.classList.contains("sheet-expanded")) setControlsExpanded(false);
      else setRailCollapsed(railId, true);
    } else if (dy < -42 && railId === "rail-right") {
      setControlsExpanded(true);
    }
  });
  headerEl.addEventListener("pointercancel", () => { tracking = false; });
}
let lastCompactState = null;
function syncCompactRails(forceInit = false) {
  const compact = isCompactViewport();
  if (!forceInit && compact === lastCompactState) return;
  lastCompactState = compact;
  if (compact) {
    setRailCollapsed("rail-left", true);
    setRailCollapsed("rail-right", true);
  } else {
    setRailCollapsed("rail-left", false);
    setRailCollapsed("rail-right", false);
  }
}
function wireRailToggles() {
  document.querySelectorAll("[data-rail-target]").forEach((btn) => {
    const targetId = btn.dataset.railTarget;
    const rail = document.getElementById(targetId);
    if (!rail) return;
    btn.setAttribute("aria-expanded", String(!rail.classList.contains("rail-collapsed")));
    btn.addEventListener("click", () => toggleRail(targetId));
  });
  els.btnCloseSims?.addEventListener("click", () => setRailCollapsed("rail-left", true));
  els.btnCloseControls?.addEventListener("click", () => setRailCollapsed("rail-right", true));
  els.btnExpandControls?.addEventListener("click", () => {
    const right = $("rail-right");
    setControlsExpanded(!right?.classList.contains("sheet-expanded"));
  });
  els.sheetBackdrop?.addEventListener("click", closeAllMobileSheets);
  els.mobileRightTabs?.addEventListener("click", (e) => {
    const tabBtn = e.target.closest(".sheet-tab");
    if (tabBtn?.dataset.tab) setMobileRightTab(tabBtn.dataset.tab);
  });
  wireSheetSwipe(document.querySelector('.sheet-header[data-sheet="rail-left"]'), "rail-left");
  wireSheetSwipe(document.querySelector('.sheet-header[data-sheet="rail-right"]'), "rail-right");
}
function syncFullscreenUi() {
  const active = Boolean(document.fullscreenElement || pseudoFullscreen);
  document.body.classList.toggle("pseudo-fullscreen", pseudoFullscreen);
  if (els.btnExitFullscreen) els.btnExitFullscreen.hidden = !active;
  scheduleResizeCanvas();
}
function toggleFullscreen() {
  if (document.fullscreenElement) {
    document.exitFullscreen?.();
    return;
  }
  if (pseudoFullscreen) {
    pseudoFullscreen = false;
    syncFullscreenUi();
    return;
  }
  if (document.fullscreenEnabled && typeof els.stage.requestFullscreen === "function" && !isCompactViewport()) {
    els.stage.requestFullscreen().catch(() => { pseudoFullscreen = true; syncFullscreenUi(); });
  } else {
    pseudoFullscreen = true;
    syncFullscreenUi();
  }
}
function syncVisualViewport() {
  const h = window.visualViewport?.height || window.innerHeight;
  document.documentElement.style.setProperty("--vvh", `${Math.round(h)}px`);
}
function syncBodyModalLock() {
  const helpOpen = Boolean(helpOverlay && !helpOverlay.hidden && helpOverlay.style.display !== "none");
  document.body.classList.toggle("modal-open", Boolean(paletteOpen || helpOpen));
}
function loop(ts) {
  if (!document.hidden) {
    const dt = lastTs ? Math.min(0.05, (ts - lastTs) / 1000) : 1 / 60;
    lastTs = ts;
    if (dt > 0) fps = fps * 0.92 + (1 / dt) * 0.08;
    if (ts - lastFpsUiAt >= 500) {
      lastFpsUiAt = ts;
      if (els.fpsVal) els.fpsVal.textContent = String(Math.max(0, Math.round(fps)));
    }
    if (wasm && currentMeta) {
      if (running) {
        wasm.aether_step(dt);
        frameDirty = true;
      }
      if (frameDirty) {
        frameDirty = false;
        renderFrame();
      }
      if (running) updateMetrics(false);
    }
  }
  requestAnimationFrame(loop);
}

function wireCanvasGestures() {
  const activePointers = new Map();
  let primaryId = null;
  let pinching = false;
  let pinchRefDist = 0;

  const canvasCoords = (e) => {
    const r = els.canvas.getBoundingClientRect();
    const sx = r.width > 0 ? stageW / r.width : 1;
    const sy = r.height > 0 ? stageH / r.height : 1;
    return [(e.clientX - r.left) * sx, (e.clientY - r.top) * sy];
  };
  const normButtons = (e, kind) => {
    if (kind === 2) return 0;
    if (e.pointerType === "touch") return touchSecondary ? 2 : 1;
    return e.buttons || (kind === 0 ? 1 : 0);
  };
  const endPrimaryDrag = (x, y) => {
    if (primaryId === null) return;
    primaryId = null;
    if (wasm) { wasm.aether_pointer(2, x, y, 0); frameDirty = true; }
  };

  els.canvas.addEventListener("contextmenu", (e) => e.preventDefault());
  els.canvas.addEventListener("pointerdown", (e) => {
    if (!wasm) return;
    const [x, y] = canvasCoords(e);
    activePointers.set(e.pointerId, { x, y });
    try { els.canvas.setPointerCapture(e.pointerId); } catch {}
    if (activePointers.size === 1) {
      pinching = false;
      primaryId = e.pointerId;
      wasm.aether_pointer(0, x, y, normButtons(e, 0));
      frameDirty = true;
    } else if (activePointers.size === 2) {
      endPrimaryDrag(x, y);
      pinching = true;
      const pts = Array.from(activePointers.values());
      pinchRefDist = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y) || 1;
    }
  });
  els.canvas.addEventListener("pointermove", (e) => {
    if (!wasm) return;
    const [x, y] = canvasCoords(e);
    if (activePointers.has(e.pointerId)) activePointers.set(e.pointerId, { x, y });
    if (pinching && activePointers.size >= 2) {
      const pts = Array.from(activePointers.values());
      const dist = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y);
      if (pinchRefDist > 0 && dist > 4) {
        const ratio = dist / pinchRefDist;
        if (ratio >= 1.12 || ratio <= 0.89) {
          const mx = (pts[0].x + pts[1].x) * 0.5;
          const my = (pts[0].y + pts[1].y) * 0.5;
          wasm.aether_pointer(3, mx, my, ratio < 1 ? 1 : 0);
          pinchRefDist = dist;
          frameDirty = true;
        }
      }
      return;
    }
    if (e.pointerType === "mouse" && activePointers.size === 0) {
      wasm.aether_pointer(1, x, y, e.buttons);
      if (e.buttons) frameDirty = true;
      return;
    }
    if (e.pointerId === primaryId) {
      wasm.aether_pointer(1, x, y, normButtons(e, 1));
      frameDirty = true;
    }
  });
  const finishPointer = (e) => {
    const prev = activePointers.get(e.pointerId);
    const [x, y] = prev ? [prev.x, prev.y] : canvasCoords(e);
    activePointers.delete(e.pointerId);
    if (e.pointerId === primaryId) endPrimaryDrag(x, y);
    if (activePointers.size < 2) { pinching = false; pinchRefDist = 0; }
  };
  els.canvas.addEventListener("pointerup", finishPointer);
  els.canvas.addEventListener("pointercancel", finishPointer);
  els.canvas.addEventListener("lostpointercapture", finishPointer);
  els.canvas.addEventListener("wheel", (e) => {
    if (!wasm) return;
    e.preventDefault();
    const [x, y] = canvasCoords(e);
    wasm.aether_pointer(3, x, y, e.deltaY > 0 ? 1 : 0);
    frameDirty = true;
  }, { passive: false });

  els.btnTouchSecondary?.addEventListener("click", () => {
    touchSecondary = !touchSecondary;
    els.btnTouchSecondary.classList.toggle("active", touchSecondary);
    els.btnTouchSecondary.setAttribute("aria-pressed", String(touchSecondary));
  });
  const triggerCenterZoom = (dir) => {
    if (!wasm) return;
    wasm.aether_pointer(3, stageW * 0.5, stageH * 0.5, dir);
    frameDirty = true;
  };
  els.btnTouchZoomIn?.addEventListener("click", () => triggerCenterZoom(0));
  els.btnTouchZoomOut?.addEventListener("click", () => triggerCenterZoom(1));
  els.btnExitFullscreen?.addEventListener("click", toggleFullscreen);
}

function wireEvents() {
  if (eventsWired) return;
  eventsWired = true;
  buildThemeToggle();
  $("lang-toggle-btn")?.addEventListener("click", () => { toggleLang(); applyLanguage(); });
  $("share-link-btn")?.addEventListener("click", shareLink);
  els.toolbarExportPngBtn?.addEventListener("click", exportPNG);
  els.commandPaletteBtn?.addEventListener("click", () => toggleCommandPalette());
  els.mobBtnMore?.addEventListener("click", () => toggleCommandPalette());
  els.commandPaletteClose?.addEventListener("click", () => closeCommandPalette());
  els.commandPalette?.addEventListener("click", (e) => { if (e.target === els.commandPalette) closeCommandPalette(); });
  els.commandPaletteInput?.addEventListener("input", () => {
    paletteQuery = els.commandPaletteInput.value;
    paletteIndex = 0;
    renderCommandPalette();
  });
  els.metricHistoryCsvBtn?.addEventListener("click", exportMetricHistoryCsv);
  wireRailToggles();
  els.simSelect.addEventListener("change", () => {
    selectSim(els.simSelect.value);
    if (isCompactViewport()) setRailCollapsed("rail-left", true);
  });
  els.btnPlay.addEventListener("click", togglePlay);
  els.mobBtnPlay?.addEventListener("click", togglePlay);
  els.btnStep.addEventListener("click", stepOnce);
  els.btnReset.addEventListener("click", resetSim);
  els.mobBtnReset?.addEventListener("click", resetSim);
  els.btnFullscreen.addEventListener("click", toggleFullscreen);
  els.colormapSelect.addEventListener("change", () => {
    colormapId = Math.max(0, COLORMAPS.indexOf(els.colormapSelect.value));
    frameDirty = true;
    scheduleUrlUpdate();
  });
  wireCanvasGestures();
  window.addEventListener("resize", () => { syncVisualViewport(); syncCompactRails(false); scheduleResizeCanvas(); });
  compactQuery.addEventListener?.("change", () => { syncCompactRails(false); scheduleResizeCanvas(); });
  if (typeof ResizeObserver === "function" && els.stage) {
    new ResizeObserver(() => scheduleResizeCanvas()).observe(els.stage);
  }
  window.visualViewport?.addEventListener("resize", syncVisualViewport);
  document.addEventListener("fullscreenchange", syncFullscreenUi);
  document.addEventListener("webkitfullscreenchange", syncFullscreenUi);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) { lastTs = 0; frameDirty = true; }
  });
  syncVisualViewport();
  window.addEventListener("hashchange", () => applyHashState(location.hash));
  window.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === "k") {
      e.preventDefault();
      toggleCommandPalette();
      return;
    }
    if (paletteOpen) {
      if (e.key === "Escape") { e.preventDefault(); closeCommandPalette(); return; }
      if (e.key === "ArrowDown") { e.preventDefault(); movePaletteSelection(1); return; }
      if (e.key === "ArrowUp") { e.preventDefault(); movePaletteSelection(-1); return; }
      if (e.key === "Enter") { e.preventDefault(); runPaletteSelection(); return; }
      if (e.key === "Tab") { trapPaletteFocus(e); return; }
      return;
    }
    if (e.key === "Escape") {
      if (helpOverlay && !helpOverlay.hidden && helpOverlay.style.display !== "none") { toggleHelp(false); return; }
      if (pseudoFullscreen) { toggleFullscreen(); return; }
      if (isCompactViewport()) { closeAllMobileSheets(); return; }
    }
    if (["INPUT", "SELECT", "TEXTAREA"].includes(e.target.tagName)) return;
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.key === "?") { e.preventDefault(); toggleHelp(); }
    else if (e.code === "Space") { e.preventDefault(); togglePlay(); }
    else if (e.key === "/") {
      const search = $("sim-search");
      if (search) { e.preventDefault(); search.focus(); search.select(); }
    }
    else if (e.key === "p" || e.key === "P") exportPNG();
    else if (e.key === "c" || e.key === "C") cycleColormap(1);
    else if (e.key === "r" || e.key === "R") resetSim();
    else if (e.key === ".") stepOnce();
    else if (e.key === "f" || e.key === "F") els.btnFullscreen.click();
    else if (e.key === "t" || e.key === "T") toggleTheme();
    else if (e.key === "s" || e.key === "S") toggleFavorite();
    else if (e.key === "l" || e.key === "L") { toggleLang(); applyLanguage(); }
    else if (e.key === "[" || e.key === "]") { e.preventDefault(); cyclePreset(e.key === "]" ? 1 : -1); }
    else if (e.key >= "1" && e.key <= "9") {
      const idx = Number(e.key) - 1;
      if (metaList[idx]) selectSim(metaList[idx].id);
    }
  });
}

function toggleHelp(force) {
  if (!helpOverlay) {
    helpOverlay = $("help-overlay");
    if (!helpOverlay) return;
    helpOverlay.style.display = "none";
    helpOverlay.addEventListener("click", (e) => { if (e.target === helpOverlay) toggleHelp(false); });
    helpOverlay.querySelectorAll("[data-help-close]").forEach((btn) => btn.addEventListener("click", () => toggleHelp(false)));
  }
  const currentlyOpen = !helpOverlay.hidden && helpOverlay.style.display !== "none";
  const show = force !== undefined ? Boolean(force) : !currentlyOpen;
  if (show) {
    helpPrevFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    helpOverlay.hidden = false;
    helpOverlay.style.display = "flex";
    helpOverlay.querySelector(".help-dialog")?.focus?.();
  } else {
    helpOverlay.hidden = true;
    helpOverlay.style.display = "none";
    if (helpPrevFocus && document.contains(helpPrevFocus)) helpPrevFocus.focus?.();
    helpPrevFocus = null;
  }
  syncBodyModalLock();
}
let paletteOpen = false, paletteIndex = 0, paletteItems = [], palettePrevFocus = null, paletteQuery = "";
function toggleMetricsChart() {
  const nodes = [els.plotCanvas, els.metricHistoryCanvas].filter(Boolean);
  if (!nodes.length) return false;
  const hide = !nodes[0].hidden;
  for (const n of nodes) n.hidden = hide;
  if (!hide) { drawPlot(); drawMetricHistory(); }
  return !hide;
}
function buildPaletteCommands() {
  const cmds = [];
  for (const meta of metaList) {
    const txt = simText(meta);
    const hay = [meta.id, meta.name, meta.category, txt.name, txt.category, txt.description, getSimSearchHaystack(meta)].filter(Boolean).join(" ").toLowerCase();
    cmds.push({ kind: "sim", id: meta.id, label: txt.name, sub: txt.category || meta.category, hay, run: () => selectSim(meta.id) });
  }
  const actions = [
    { id: "toggle-play", label: t("cmdTogglePlay"), run: () => togglePlay() },
    { id: "step-once", label: t("cmdStepOnce"), run: () => stepOnce() },
    { id: "reset-simulation", label: t("cmdResetSim"), run: () => resetSim() },
    { id: "toggle-fullscreen", label: t("cmdFullscreen"), run: () => toggleFullscreen() },
    { id: "toggle-language", label: t("cmdToggleLang"), run: () => { toggleLang(); applyLanguage(); } },
    { id: "toggle-theme", label: t("cmdToggleTheme"), run: () => toggleTheme() },
    { id: "copy-share-link", label: t("cmdCopyShare"), run: async () => { await copyURL(); } },
    { id: "export-png", label: t("cmdExportPng"), run: () => exportPNG() },
    { id: "export-state", label: t("cmdExportState"), run: () => exportStateJson() },
    { id: "toggle-metrics", label: t("cmdToggleMetrics"), run: () => toggleMetricsChart() },
    { id: "toggle-help", label: t("cmdToggleHelp"), run: () => toggleHelp(true) },
  ];
  const actionGroup = t("cmdGroupActions");
  const actionCmds = actions.map((a) => ({ kind: "action", id: a.id, label: a.label, sub: actionGroup, hay: `${a.label} ${a.id} ${actionGroup}`.toLowerCase(), run: a.run }));
  return isCompactViewport() ? [...actionCmds, ...cmds] : [...cmds, ...actionCmds];
}
function getFilteredPaletteCommands(query) {
  const q = String(query || "").trim().toLowerCase();
  const all = buildPaletteCommands();
  if (!q) return all;
  const terms = q.split(/\s+/).filter(Boolean);
  return all.filter((c) => terms.every((term) => c.hay.includes(term)));
}
function syncPaletteActive() {
  if (!els.commandPaletteInput) return;
  if (!paletteItems.length) { els.commandPaletteInput.removeAttribute("aria-activedescendant"); return; }
  els.commandPaletteInput.setAttribute("aria-activedescendant", `command-palette-opt-${paletteIndex}`);
}
function setPaletteIndex(i) {
  if (!paletteItems.length) return;
  paletteIndex = ((i % paletteItems.length) + paletteItems.length) % paletteItems.length;
  els.commandPaletteList?.querySelectorAll(".command-palette-item").forEach((node, idx) => {
    const on = idx === paletteIndex;
    node.classList.toggle("active", on);
    node.setAttribute("aria-selected", String(on));
    if (on) node.scrollIntoView?.({ block: "nearest" });
  });
  syncPaletteActive();
}
function renderCommandPalette() {
  if (!els.commandPaletteList) return;
  paletteItems = getFilteredPaletteCommands(paletteQuery);
  if (paletteIndex >= paletteItems.length) paletteIndex = Math.max(0, paletteItems.length - 1);
  if (paletteIndex < 0) paletteIndex = 0;
  els.commandPaletteList.innerHTML = "";
  if (!paletteItems.length) {
    if (els.commandPaletteEmpty) els.commandPaletteEmpty.hidden = false;
    syncPaletteActive();
    return;
  }
  if (els.commandPaletteEmpty) els.commandPaletteEmpty.hidden = true;
  let lastKind = null, group = null;
  paletteItems.forEach((cmd, i) => {
    if (cmd.kind !== lastKind) {
      lastKind = cmd.kind;
      group = el("div", { className: "command-palette-group" });
      group.appendChild(el("div", { className: "command-palette-group-label", text: cmd.kind === "sim" ? t("cmdGroupSimulations") : t("cmdGroupActions") }));
      els.commandPaletteList.appendChild(group);
    }
    const btn = el("button", {
      type: "button",
      className: "command-palette-item" + (i === paletteIndex ? " active" : ""),
      attrs: { role: "option", id: `command-palette-opt-${i}`, "aria-selected": String(i === paletteIndex), tabindex: "-1", "data-index": String(i) },
    },
      el("span", { className: "command-palette-item-label", text: cmd.label }),
      el("span", { className: "command-palette-item-sub", text: cmd.sub || "" })
    );
    btn.addEventListener("click", () => executePaletteItem(i));
    btn.addEventListener("pointermove", (e) => { if (e.pointerType === "mouse" && paletteIndex !== i) setPaletteIndex(i); });
    group.appendChild(btn);
  });
  syncPaletteActive();
}
function executePaletteItem(i) {
  const cmd = paletteItems[i];
  if (!cmd) return;
  closeCommandPalette();
  cmd.run();
}
function runPaletteSelection() { executePaletteItem(paletteIndex); }
function movePaletteSelection(delta) {
  if (!paletteItems.length) return;
  setPaletteIndex(paletteIndex + delta);
}
function trapPaletteFocus(e) {
  if (!els.commandPaletteDialog) return;
  const focusables = Array.from(els.commandPaletteDialog.querySelectorAll('button:not([disabled]):not([tabindex="-1"]), input:not([disabled]), [href], [tabindex]:not([tabindex="-1"])')).filter((n) => !n.hidden && n.offsetParent !== null);
  if (!focusables.length) { e.preventDefault(); els.commandPaletteDialog.focus(); return; }
  const first = focusables[0], last = focusables[focusables.length - 1];
  const active = document.activeElement;
  if (e.shiftKey) {
    if (active === first || !els.commandPaletteDialog.contains(active)) { e.preventDefault(); last.focus(); }
  } else if (active === last || !els.commandPaletteDialog.contains(active)) {
    e.preventDefault(); first.focus();
  }
}
function openCommandPalette() {
  if (!els.commandPalette || paletteOpen) return;
  paletteOpen = true;
  palettePrevFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  paletteQuery = ""; paletteIndex = 0;
  if (els.commandPaletteInput) els.commandPaletteInput.value = "";
  els.commandPalette.hidden = false;
  els.commandPalette.classList.add("open");
  renderCommandPalette();
  syncVisualViewport();
  if (coarseQuery.matches) els.commandPaletteDialog?.focus();
  else els.commandPaletteInput?.focus();
  els.commandPaletteInput?.setAttribute("aria-expanded", "true");
  els.commandPaletteBtn?.setAttribute("aria-expanded", "true");
  syncBodyModalLock();
}
function closeCommandPalette(restoreFocus = true) {
  if (!els.commandPalette || !paletteOpen) return;
  paletteOpen = false;
  els.commandPalette.hidden = true;
  els.commandPalette.classList.remove("open");
  els.commandPaletteInput?.setAttribute("aria-expanded", "false");
  els.commandPaletteBtn?.setAttribute("aria-expanded", "false");
  syncBodyModalLock();
  if (restoreFocus) {
    const target = palettePrevFocus && document.contains(palettePrevFocus) ? palettePrevFocus : els.commandPaletteBtn;
    target?.focus?.();
  }
  palettePrevFocus = null;
}
function toggleCommandPalette(force) {
  const show = force !== undefined ? Boolean(force) : !paletteOpen;
  if (show) openCommandPalette(); else closeCommandPalette();
}
function refreshCommandPaletteLabels() {
  if (els.commandPaletteBtn) {
    const label = t("commandPaletteButton");
    const sp = els.commandPaletteBtn.querySelector("span");
    if (sp) sp.textContent = label; else els.commandPaletteBtn.textContent = label;
    els.commandPaletteBtn.setAttribute("title", t("commandPaletteButtonTitle"));
    els.commandPaletteBtn.setAttribute("aria-label", t("commandPaletteButtonTitle"));
  }
  if (els.commandPaletteInput) {
    els.commandPaletteInput.placeholder = t("commandPalettePlaceholder");
    els.commandPaletteInput.setAttribute("aria-label", t("commandPalettePlaceholder"));
  }
  if (els.commandPaletteClose) els.commandPaletteClose.setAttribute("aria-label", t("commandPaletteClose"));
  if (paletteOpen) renderCommandPalette();
}
function setBtnLabel(id, text) {
  const b = $(id);
  if (!b) return;
  const sp = b.querySelector("span");
  if (sp) sp.textContent = text; else b.textContent = text;
}
function refreshExportLabels() {
  setBtnLabel("export-png-btn", t("exportPng")); setBtnLabel("export-csv-btn", t("exportCsv"));
  const railPngBtn = $("export-png-btn");
  if (railPngBtn) { railPngBtn.title = t("exportPngTitle"); railPngBtn.setAttribute("aria-label", t("exportPngTitle")); }
  setBtnLabel("export-state-btn", t("exportState")); setBtnLabel("import-state-btn", t("importState"));
  setBtnLabel("record-telemetry-btn", recording ? t("stopRecording") : t("record"));
  setBtnLabel("copy-url-btn", t("copyUrl")); setBtnLabel("random-seed-btn", t("randomizeSeed"));
  setBtnLabel("random-params-btn", t("randomizeParams")); setBtnLabel("next-preset-btn", t("nextPreset"));
  setBtnLabel("copy-metrics-btn", t("copyMetrics"));
  const cm = $("copy-metrics-btn");
  if (cm) { cm.title = t("copyMetricsTitle"); cm.setAttribute("aria-label", t("copyMetricsTitle")); }
  const expTitle = $("export-panel")?.querySelector(".block-title");
  if (expTitle) expTitle.textContent = t("export");
  $("state-import-file")?.setAttribute("aria-label", t("importStateAria"));
}
function refreshNotebookLabels() {
  const nb = $("notebook-panel");
  if (!nb) return;
  const bt = nb.querySelector(".block-title");
  if (bt) bt.textContent = t("labNotebook");
  setBtnLabel("notebook-save-btn", t("saveSnapshot")); setBtnLabel("notebook-export-btn", t("exportNotebook"));
  setBtnLabel("notebook-import-btn", t("importNotebook")); setBtnLabel("notebook-clear-btn", t("clear"));
  $("notebook-import-file")?.setAttribute("aria-label", t("importNotebookAria"));
  renderNotebook();
}
function applyLanguage() {
  applyStaticI18n();
  syncPlayUi();
  setControlsExpanded($("rail-right")?.classList.contains("sheet-expanded"));
  if (helpOverlay) {
    helpOverlay.setAttribute("aria-label", t("helpAria"));
  }
  const search = $("sim-search");
  if (search) { search.placeholder = t("searchPlaceholder"); search.setAttribute("aria-label", t("searchAria")); }
  const favFilterBtn = $("fav-filter-btn");
  if (favFilterBtn) {
    favFilterBtn.innerHTML = `${ICON_STAR}<span>${t("favoritesOnly")}</span>`;
    favFilterBtn.setAttribute("aria-label", t("favoritesOnly"));
    favFilterBtn.setAttribute("title", t("favoritesOnlyTitle"));
  }
  const themeBtn = $("theme-toggle-btn");
  if (themeBtn) { themeBtn.setAttribute("aria-label", t("themeToggleLabel")); themeBtn.setAttribute("title", t("themeToggleLabel")); }
  const favBtn = $("fav-toggle-btn");
  if (favBtn) { favBtn.setAttribute("aria-label", t("favToggleLabel")); favBtn.setAttribute("title", t("favToggleLabel")); }
  refreshExportLabels(); refreshNotebookLabels();
  refreshCommandPaletteLabels();
  if (metaList.length) {
    if (els.simSelect) {
      els.simSelect.innerHTML = "";
      for (const meta of metaList) els.simSelect.appendChild(el("option", { text: simText(meta).name, attrs: { value: meta.id } }));
      if (currentMeta) els.simSelect.value = currentMeta.id;
    }
    renderSimList();
    if (currentMeta) {
      els.simCategory.textContent = simText(currentMeta).category;
      els.simDescription.textContent = simText(currentMeta).description || "";
      renderPresets(); renderControls();
      rebuildMetricsDom(lastMetrics);
      if (plotKey) updatePlotHeader(metricLabel(plotKey), fmtNum(plotHistory[plotHistory.length - 1] ?? 0));
      else updatePlotHeader(null, "");
    }
    const s2 = $("sim-search");
    if (s2 && s2.value) filterSimList(s2.value);
  }
  renderExplanation();
  drawPlot();
  drawMetricHistory();
  scheduleUrlUpdate();
}
function exposeDebugApi() {
  window.__aether = {
    get sim() { return currentSim; }, get meta() { return currentMeta; },
    selectSim, stepOnce, resetSim, togglePlay,
    get running() { return running; }, get fps() { return fps; },
    getPlotHistory: () => plotHistory.slice(), getMetricHistory: () => metricHistory.slice(),
    exportMetricHistoryCsv, exportPNG, getParams: () => ({ ...paramState }),
    copyURL, shareLink, copyMetricsCsv, randomizeSeed, randomizeParams, cyclePreset, toggleHelp, toggleTheme, applyHashState, applyQueryState, serializeState,
    getNotebook: loadNotebook, saveSnapshot, restoreSnapshot, exportNotebook, importNotebook: importNotebookFile,
    exportStateJson, importStateJson: importStateFile,
    getFavorites: () => favorites.slice(), getRecents: () => recents.slice(), toggleFavorite,
    get favFilter() { return favFilter; }, setFavFilter, toggleFavFilter,
    toggleRecording, get recording() { return recording; },
    toggleRail,
    get lang() { return getLang(); },
    setLang: (l) => { setLang(l); applyLanguage(); },
    toggleLang: () => { toggleLang(); applyLanguage(); },
    openCommandPalette, closeCommandPalette, toggleCommandPalette,
    get commandPaletteOpen() { return paletteOpen; },
    getExplanation: () => $("sim-explanation")?.textContent || "",
  };
}
async function boot() {
  applyStaticI18n();
  drawMetricHistory();
  try {
    if (!wasm) await initWasm();
  } catch (err) {
    showLoadingError(
      t("loadFailedTitle"),
      (err?.message ? err.message + " — " : "") + t("loadFailedDetail"),
      boot
    );
    return;
  }
  buildSidebarSearch(); buildExportGroup(); buildSelectors(); buildFavToggle(); buildFavFilterToggle(); buildNotebookSection(); buildThemeToggle(); buildCopyMetricsButton();
  setMobileRightTab("tune");
  syncCompactRails(true);
  syncPlayUi();
  resizeCanvas(true);
  const appliedQuery = applyQueryState();
  if (location.hash.length > 1 || !appliedQuery) applyHashState(location.hash);
  exposeDebugApi();
  if (!loopStarted) { loopStarted = true; requestAnimationFrame(loop); }
}
window.addEventListener("load", () => {
  navigator.serviceWorker?.register("./sw.js")?.catch(() => {});
});
wireEvents();
boot();
