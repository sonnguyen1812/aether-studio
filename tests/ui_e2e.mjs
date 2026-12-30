#!/usr/bin/env node
// tests/ui_e2e.mjs — zero-dependency UI smoke test via dev-browser (Node 22+ ESM).
// Requires `aether-server` serving web/ at http://127.0.0.1:4173/.
// Usage: node tests/ui_e2e.mjs

import { spawn } from "node:child_process";
import fs from "node:fs/promises";
import os from "node:os";
import path from "node:path";

const BASE_URL = "http://127.0.0.1:4173/";
const MARKER = "__AETHER_E2E__";

function runDevBrowser(scriptPath, timeoutMs = 180000) {
  return new Promise((resolve, reject) => {
    const isWin = process.platform === "win32";
    const cmd = isWin ? "cmd.exe" : "dev-browser";
    const args = isWin
      ? ["/d", "/c", "dev-browser", "--timeout", "120", "run", scriptPath]
      : ["--timeout", "120", "run", scriptPath];
    const child = spawn(cmd, args, { stdio: ["ignore", "pipe", "pipe"], windowsHide: true });
    let stdout = "";
    let stderr = "";
    let done = false;
    const finish = (status, err) => {
      if (done) return;
      done = true;
      clearTimeout(timer);
      try { child.stdout.destroy(); } catch {}
      try { child.stderr.destroy(); } catch {}
      if (err) reject(err);
      else resolve({ status, stdout, stderr });
    };
    const timer = setTimeout(() => {
      try { child.kill(); } catch {}
      finish(1, new Error(`dev-browser timed out after ${timeoutMs}ms`));
    }, timeoutMs);
    child.stdout.setEncoding("utf8");
    child.stderr.setEncoding("utf8");
    child.stdout.on("data", (d) => { stdout += d; });
    child.stderr.on("data", (d) => { stderr += d; });
    child.on("error", (err) => finish(1, err));
    child.on("exit", (code) => setTimeout(() => finish(code ?? 0, null), 120));
  });
}

const BROWSER_SCRIPT = `const page = await browser.getPage("aether-e2e");
const errors = [];
if (typeof page.evaluateOnNewDocument === "function") {
  await page.evaluateOnNewDocument(() => {
    window.__e2eErrors = [];
    window.addEventListener("error", (e) => window.__e2eErrors.push("error: " + (e.message || e.type)));
    window.addEventListener("unhandledrejection", (e) => window.__e2eErrors.push("rejection: " + (e.reason && e.reason.message ? e.reason.message : String(e.reason))));
  });
}
if (typeof page.on === "function") {
  try {
    page.on("pageerror", (e) => errors.push("pageerror: " + (e && e.message ? e.message : String(e))));
    page.on("console", (m) => { try { if (m.type() === "error") errors.push("console.error: " + m.text()); } catch {} });
  } catch {}
}
await page.goto(${JSON.stringify(BASE_URL)}, { waitUntil: "load" });
const result = await page.evaluate(async () => {
  const fails = [];
  const fail = (m) => fails.push(m);
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const waitFor = async (fn, ms) => {
    const t0 = Date.now();
    while (Date.now() - t0 < ms) { try { if (fn()) return true; } catch {} await sleep(50); }
    return false;
  };
  if (!(await waitFor(() => window.__aether && window.__aether.meta && window.__aether.sim, 15000))) {
    return { ok: false, fails: ["app did not boot: window.__aether unavailable"], sims: 0 };
  }
  const A = window.__aether;
  const wasRunning = A.running;
  // Pause the continuous rAF loop so heavy drawlist sims don't stall headless software rendering.
  if (A.running) {
    const playBtn = document.getElementById("btn-play");
    if (playBtn) playBtn.click(); else if (A.togglePlay) A.togglePlay();
  }
  const ids = Array.from(document.querySelectorAll("#sim-select option")).map((o) => o.value).filter(Boolean);
  if (!ids.length) fail("no simulations in #sim-select");

  for (const btnId of ["btn-play", "btn-step", "btn-reset", "btn-fullscreen", "export-png-btn", "export-csv-btn", "copy-url-btn", "random-seed-btn", "random-params-btn", "next-preset-btn"]) {
    if (!document.getElementById(btnId)) fail("missing #" + btnId);
  }
  for (const btnId of ["export-png-btn", "export-csv-btn", "copy-url-btn"]) {
    const btn = document.getElementById(btnId);
    if (btn && (btn.disabled || btn.hidden || btn.getAttribute("aria-disabled") === "true")) fail("#" + btnId + " is disabled");
  }

  let simsOk = 0;
  let testedControls = false;
  for (const id of ids) {
    try {
      if (!A.selectSim(id)) { fail(id + ": selectSim returned false"); continue; }
      if (A.sim !== id) fail(id + ": active sim is " + A.sim);
      await sleep(30);
      const presets = document.querySelectorAll("#preset-list .preset-btn").length;
      const controls = document.querySelectorAll("#controls-list input, #controls-list select").length;
      const metrics = document.querySelectorAll("#metric-strip .metric-pill").length;
      const rows = document.querySelectorAll("#metrics-table .metric-row").length;
      if (presets < 1) fail(id + ": no preset buttons");
      if (controls < 1) fail(id + ": no controls");
      if (metrics < 1) fail(id + ": no metrics in strip");
      if (rows < 1) fail(id + ": no metrics rows");
      A.stepOnce();
      if (!testedControls) {
        testedControls = true;
        const before = A.running;
        document.getElementById("btn-play").click();
        if (A.running === before) fail("play/pause did not toggle running");
        document.getElementById("btn-play").click();
        if (A.running !== before) fail("play/pause did not restore running");
        if (A.running) document.getElementById("btn-play").click();
        document.getElementById("btn-step").click();
        document.getElementById("btn-reset").click();
        const pb = document.querySelector("#preset-list .preset-btn");
        if (pb) pb.click();
        document.getElementById("random-seed-btn")?.click();
        document.getElementById("random-params-btn")?.click();
        document.getElementById("next-preset-btn")?.click();
      }
      if (fails.length === 0) simsOk++;
    } catch (err) {
      fail(id + ": threw " + (err && err.message ? err.message : String(err)));
    }
  }

  // Restore play state after all simulations have been exercised.
  if (A.running !== wasRunning) {
    const playBtn = document.getElementById("btn-play");
    if (playBtn) playBtn.click(); else if (A.togglePlay) A.togglePlay();
  }
  if (A.running !== wasRunning) fail("play state was not restored after sims loop (expected " + wasRunning + ", got " + A.running + ")");

  const key = (k, code) => window.dispatchEvent(new KeyboardEvent("keydown", { key: k, code: code || "", bubbles: true, cancelable: true }));
  key("?");
  await sleep(60);
  const help = document.getElementById("help-overlay");
  if (!help) fail("help overlay not created after pressing ?");
  else {
    if (help.style.display === "none") fail("help overlay did not open on ?");
    const helpText = (help.textContent || "").toLowerCase();
    const hasHelpKeywords =
      (helpText.includes("shortcut") || helpText.includes("phím tắt")) &&
      (helpText.includes("play") || helpText.includes("chạy")) &&
      (helpText.includes("reset") || helpText.includes("đặt lại")) &&
      (helpText.includes("step") || helpText.includes("bước")) &&
      (helpText.includes("fullscreen") || helpText.includes("toàn màn hình")) &&
      (helpText.includes("controls") || helpText.includes("điều khiển") || helpText.includes("mô phỏng"));
    if (!hasHelpKeywords) {
      fail("help overlay content missing shortcuts/features: " + JSON.stringify((help.textContent || "").slice(0, 120)));
    }
    key("Escape");
    await sleep(60);
    if (help.style.display !== "none") fail("help overlay did not close on Escape");
  }

  // T/S keyboard shortcuts smoke check: must not throw, toggle and restore state.
  {
    const root = document.documentElement;
    const beforeTheme = root.dataset.theme || "dark";
    const favToggle = document.getElementById("fav-toggle-btn");
    const beforeFav = favToggle?.getAttribute("aria-pressed") === "true";
    const errCountBefore = (window.__e2eErrors || []).length;
    try {
      key("t", "KeyT");
      await sleep(20);
      if ((root.dataset.theme || "dark") === beforeTheme) fail("T shortcut did not toggle theme");
      key("t", "KeyT");
      await sleep(20);
      if ((root.dataset.theme || "dark") !== beforeTheme) fail("T shortcut did not restore theme");
      key("s", "KeyS");
      await sleep(20);
      if (favToggle && (favToggle.getAttribute("aria-pressed") === "true") === beforeFav) fail("S shortcut did not toggle favorite");
      key("s", "KeyS");
      await sleep(20);
      if (favToggle && (favToggle.getAttribute("aria-pressed") === "true") !== beforeFav) fail("S shortcut did not restore favorite");
    } catch (err) {
      fail("T/S shortcuts threw: " + (err && err.message ? err.message : String(err)));
    }
    if ((window.__e2eErrors || []).length > errCountBefore) {
      fail("T/S shortcuts produced page errors: " + (window.__e2eErrors || []).slice(errCountBefore).join("; "));
    }
  }

  // "/" and "P" keyboard shortcuts smoke check: focus search input, cycle colormap, restore state.
  {
    const search = document.getElementById("sim-search");
    if (!search) fail("missing #sim-search");
    else {
      const wasFocused = document.activeElement === search;
      const errCountBefore = (window.__e2eErrors || []).length;
      try {
        if (document.activeElement && document.activeElement !== search && typeof document.activeElement.blur === "function") document.activeElement.blur();
        key("/", "Slash");
        await sleep(20);
        if (document.activeElement !== search) fail("/ shortcut did not focus #sim-search");
        search.blur();
        if (wasFocused) search.focus();
      } catch (err) {
        fail("/ shortcut threw: " + (err && err.message ? err.message : String(err)));
      }
      if ((window.__e2eErrors || []).length > errCountBefore) {
        fail("/ shortcut produced page errors: " + (window.__e2eErrors || []).slice(errCountBefore).join("; "));
      }
    }
    const cmSel = document.getElementById("colormap-select");
    if (!cmSel) fail("missing #colormap-select");
    else {
      const beforeCm = cmSel.value;
      const errCountBefore = (window.__e2eErrors || []).length;
      try {
        key("c", "KeyC");
        await sleep(20);
        if (cmSel.value === beforeCm) fail("C shortcut did not cycle colormap");
        cmSel.value = beforeCm;
        cmSel.dispatchEvent(new Event("change", { bubbles: true }));
        await sleep(20);
        if (cmSel.value !== beforeCm) fail("C shortcut did not restore colormap " + beforeCm);
      } catch (err) {
        fail("P shortcut threw: " + (err && err.message ? err.message : String(err)));
      }
      if ((window.__e2eErrors || []).length > errCountBefore) {
        fail("P shortcut produced page errors: " + (window.__e2eErrors || []).slice(errCountBefore).join("; "));
      }
    }
  }

  const plotCanvas = document.getElementById("plot-canvas");
  if (!plotCanvas || plotCanvas.tagName !== "CANVAS" || plotCanvas.width < 1 || plotCanvas.height < 1) {
    fail("missing or invalid #plot-canvas telemetry plot canvas");
  }

  const snapBtn = document.getElementById("notebook-save-btn");
  const notebookList = document.getElementById("notebook-list");
  if (!snapBtn) fail("missing #notebook-save-btn");
  else if (!notebookList) fail("missing #notebook-list");
  else {
    const beforeItems = notebookList.querySelectorAll(".notebook-item").length;
    snapBtn.click();
    await sleep(30);
    const afterItems = notebookList.querySelectorAll(".notebook-item").length;
    if (beforeItems < 40 && afterItems <= beforeItems) {
      fail("notebook snapshot button did not create an item in #notebook-list (before=" + beforeItems + ", after=" + afterItems + ")");
    } else if (afterItems < 1) {
      fail("notebook list empty after snapshot click");
    } else {
      const delBtn = notebookList.querySelector('.notebook-item button[data-action="delete"]') ||
        notebookList.querySelector('.notebook-item button[aria-label="Delete snapshot"]');
      if (delBtn) delBtn.click();
    }
  }

  // Notebook export/import buttons smoke check (existence only; avoid triggering file dialogs).
  const exportNotebookBtn = document.getElementById("notebook-export-btn") ||
    Array.from(document.querySelectorAll("#notebook-panel button, .notebook-actions button")).find((b) => /export/i.test((b.textContent || "").trim()));
  if (!exportNotebookBtn) fail("missing notebook export button");
  else if (exportNotebookBtn.disabled || exportNotebookBtn.hidden || exportNotebookBtn.getAttribute("aria-disabled") === "true") fail("notebook export button is disabled");
  const importNotebookBtn = document.getElementById("notebook-import-btn") ||
    document.getElementById("notebook-import-input") ||
    Array.from(document.querySelectorAll("#notebook-panel button, #notebook-panel label, .notebook-actions button, .notebook-actions label, button")).find((b) => /import/i.test((b.textContent || "").trim())) ||
    document.querySelector('#notebook-panel input[type="file"], .notebook-actions input[type="file"]');
  if (!importNotebookBtn) fail("missing notebook import button");
  else if (importNotebookBtn.tagName === "BUTTON" && (importNotebookBtn.disabled || importNotebookBtn.hidden || importNotebookBtn.getAttribute("aria-disabled") === "true")) fail("notebook import button is disabled");

  // Copy Metrics CSV button smoke check (added dynamically in the Telemetry section).
  const copyMetricsBtn =
    document.getElementById("copy-metrics-btn") ||
    document.querySelector(".copy-metrics-btn") ||
    Array.from(document.querySelectorAll("button")).find((b) => /copy\s*metrics/i.test((b.textContent || "").trim()));
  if (!copyMetricsBtn) fail("missing Copy Metrics button");
  else {
    try {
      copyMetricsBtn.click();
      await sleep(20);
    } catch (err) {
      fail("Copy Metrics button threw on click: " + (err && err.message ? err.message : String(err)));
    }
  }

  // Export State button smoke check (dynamically added).
  const exportStateBtn =
    document.getElementById("export-state-btn") ||
    document.querySelector(".export-state-btn") ||
    Array.from(document.querySelectorAll("button")).find((b) =>
      /export\s*state/i.test(((b.textContent || "") + " " + (b.getAttribute("aria-label") || "") + " " + (b.getAttribute("title") || "")).trim())
    );
  if (!exportStateBtn) fail("missing Export State button");
  else {
    const origAnchorClick = HTMLAnchorElement.prototype.click;
    HTMLAnchorElement.prototype.click = function () { if (this.download) return; return origAnchorClick.call(this); };
    try {
      exportStateBtn.click();
      await sleep(20);
    } catch (err) {
      fail("Export State button threw on click: " + (err && err.message ? err.message : String(err)));
    } finally {
      HTMLAnchorElement.prototype.click = origAnchorClick;
    }
  }

  // Wave 9/10 UI smoke checks: favorites, theme, recording, mobile rail toggles, FPS badge.
  const favBtn = document.getElementById("fav-toggle-btn");
  if (!favBtn) fail("missing #fav-toggle-btn");
  else {
    const beforeFav = favBtn.getAttribute("aria-pressed") === "true";
    const beforeCount = A.getFavorites ? A.getFavorites().length : 0;
    favBtn.click();
    const midFav = favBtn.getAttribute("aria-pressed") === "true";
    const midCount = A.getFavorites ? A.getFavorites().length : 0;
    if (midFav === beforeFav) fail("favorite star did not toggle aria-pressed");
    if (midCount === beforeCount) fail("favorite star did not change favorites list");
    favBtn.click();
    const afterFav = favBtn.getAttribute("aria-pressed") === "true";
    if (afterFav !== beforeFav) fail("favorite star did not restore aria-pressed");
  }

  // Favorites-only filter button smoke check: must exist, toggle without throwing, and restore state.
  {
    const favFilterBtn =
      document.getElementById("fav-filter-btn") ||
      document.getElementById("fav-only-btn") ||
      document.getElementById("favorites-only-btn") ||
      document.getElementById("favorites-filter-btn") ||
      document.getElementById("btn-fav-filter") ||
      document.getElementById("btn-fav-only") ||
      document.getElementById("filter-favorites-btn") ||
      document.getElementById("fav-filter-toggle") ||
      document.getElementById("sim-fav-filter") ||
      Array.from(document.querySelectorAll("button, [role='button'], input[type='checkbox']")).find((b) =>
        b.id !== "fav-toggle-btn" && (
          /fav.*(filter|only)|(filter|only).*fav/i.test(b.id || "") ||
          /fav.*(filter|only)|(filter|only).*fav/i.test(typeof b.className === "string" ? b.className : "") ||
          /favorites?.*(only|filter)|(only|filter).*favorites?|show\s*(only\s*)?favorites?/i.test(
            ((b.getAttribute("aria-label") || "") + " " + (b.getAttribute("title") || "") + " " + (b.textContent || "")).trim()
          )
        )
      );
    if (!favFilterBtn) fail("missing favorites-only filter button");
    else {
      const snapshot = () => {
        const simList = document.getElementById("sim-list");
        const visibleSims = Array.from(document.querySelectorAll("#sim-list .sim-item"))
          .filter((n) => n.style.display !== "none" && !n.hidden && getComputedStyle(n).display !== "none").length;
        return {
          pressed: favFilterBtn.getAttribute("aria-pressed"),
          checked: favFilterBtn.checked,
          cls: typeof favFilterBtn.className === "string" ? favFilterBtn.className : "",
          hidden: favFilterBtn.hidden,
          visibleSims,
          listText: simList ? (simList.textContent || "") : "",
        };
      };
      const same = (a, b) => a.pressed === b.pressed && a.checked === b.checked && a.cls === b.cls && a.hidden === b.hidden && a.visibleSims === b.visibleSims && a.listText === b.listText;
      const errCountBefore = (window.__e2eErrors || []).length;
      try {
        const before = snapshot();
        favFilterBtn.click();
        await sleep(30);
        const mid = snapshot();
        if (same(before, mid)) fail("favorites-only filter button did not toggle state");
        favFilterBtn.click();
        await sleep(30);
        const after = snapshot();
        if (!same(before, after)) fail("favorites-only filter button did not restore state");
      } catch (err) {
        fail("favorites-only filter button threw: " + (err && err.message ? err.message : String(err)));
      }
      if ((window.__e2eErrors || []).length > errCountBefore) {
        fail("favorites-only filter button produced page errors: " + (window.__e2eErrors || []).slice(errCountBefore).join("; "));
      }
    }
  }

  const themeBtn = document.getElementById("theme-toggle-btn");
  if (!themeBtn) fail("missing #theme-toggle-btn");
  else {
    const root = document.documentElement;
    const beforeTheme = root.dataset.theme || "dark";
    themeBtn.click();
    const midTheme = root.dataset.theme || "dark";
    if (midTheme === beforeTheme) fail("theme toggle did not switch data-theme from " + beforeTheme);
    themeBtn.click();
    const afterTheme = root.dataset.theme || "dark";
    if (afterTheme !== beforeTheme) fail("theme toggle did not restore data-theme " + beforeTheme + " (got " + afterTheme + ")");
  }

  const recBtn = document.getElementById("record-telemetry-btn");
  if (!recBtn) fail("missing #record-telemetry-btn");
  else {
    const origAnchorClick = HTMLAnchorElement.prototype.click;
    HTMLAnchorElement.prototype.click = function () { if (this.download) return; return origAnchorClick.call(this); };
    try {
      recBtn.click();
      if (recBtn.getAttribute("aria-pressed") !== "true") fail("record button did not toggle on");
      if (A.recording !== true) fail("recording state did not turn on");
      await sleep(30);
      recBtn.click();
      if (recBtn.getAttribute("aria-pressed") !== "false") fail("record button did not toggle off");
      if (A.recording !== false) fail("recording state did not turn off");
    } finally {
      HTMLAnchorElement.prototype.click = origAnchorClick;
    }
  }

  for (const [btnId, railSel] of [["btn-toggle-sims", ".rail-left"], ["btn-toggle-controls", ".rail-right"]]) {
    const btn = document.getElementById(btnId);
    const rail = document.querySelector(railSel);
    if (!btn) { fail("missing #" + btnId); continue; }
    if (!rail) { fail("missing " + railSel); continue; }
    const wasCollapsed = rail.classList.contains("rail-collapsed");
    btn.click();
    if (rail.classList.contains("rail-collapsed") === wasCollapsed) fail("#" + btnId + " did not toggle rail-collapsed on " + railSel);
    btn.click();
    if (rail.classList.contains("rail-collapsed") !== wasCollapsed) fail("#" + btnId + " did not restore " + railSel);
  }

  const fpsBadge = document.getElementById("fps-badge");
  if (!fpsBadge) fail("missing #fps-badge");
  else {
    const hasNumericFps = await waitFor(() => /\\d+(\\.\\d+)?/.test(fpsBadge.textContent || ""), 1500);
    if (!hasNumericFps) fail("#fps-badge has no numeric text: " + JSON.stringify(fpsBadge.textContent));
    else {
      const m = (fpsBadge.textContent || "").match(/\\d+(\\.\\d+)?/);
      if (!m || !Number.isFinite(Number(m[0]))) fail("#fps-badge text is not numeric: " + JSON.stringify(fpsBadge.textContent));
    }
  }

  // i18n / language toggle + simulation explanation smoke check.
  {
    const langBtn = document.getElementById("lang-toggle-btn");
    const expEl = document.getElementById("sim-explanation");
    if (!langBtn) fail("missing #lang-toggle-btn");
    if (!expEl) fail("missing #sim-explanation");
    if (document.documentElement.lang !== "vi") fail("default documentElement.lang is " + JSON.stringify(document.documentElement.lang) + ", expected 'vi'");
    if (expEl && !(expEl.textContent || "").trim()) fail("#sim-explanation has empty text");
    const prevSim = A.sim;
    try {
      if (!A.selectSim("slime_mold")) fail("selectSim('slime_mold') returned false");
      else {
        await sleep(30);
        const viText = (expEl?.textContent || "").trim();
        const viCat = (document.getElementById("sim-category")?.textContent || "").trim();
        if (!viText.includes("Physarum")) fail("slime_mold explanation missing 'Physarum': " + JSON.stringify(viText.slice(0, 120)));
        if (!viCat.includes("Sinh học") && !viText.includes("Sinh học")) fail("slime_mold missing Vietnamese category 'Sinh học': cat=" + JSON.stringify(viCat));
        if (typeof A.setLang !== "function") fail("missing window.__aether.setLang");
        else {
          A.setLang("en");
          await sleep(30);
          const enText = (expEl?.textContent || "").trim();
          const enCat = (document.getElementById("sim-category")?.textContent || "").trim();
          if (enText === viText || enCat.includes("Sinh học")) fail("setLang('en') did not change explanation to English: " + JSON.stringify(enText.slice(0, 120)));
          const enLabel = (langBtn?.textContent || "").trim();
          if (enLabel.toUpperCase() !== "VI") fail("lang button label after setLang('en') is " + JSON.stringify(enLabel) + ", expected 'VI'");
          A.setLang("vi");
          await sleep(30);
          const restoredText = (expEl?.textContent || "").trim();
          const restoredCat = (document.getElementById("sim-category")?.textContent || "").trim();
          if (restoredText !== viText || !restoredText.includes("Physarum") || (!restoredCat.includes("Sinh học") && !restoredText.includes("Sinh học"))) {
            fail("setLang('vi') did not restore Vietnamese explanation: " + JSON.stringify(restoredText.slice(0, 120)));
          }
          if (document.documentElement.lang !== "vi") fail("documentElement.lang after setLang('vi') is " + JSON.stringify(document.documentElement.lang));
        }
      }
    } catch (err) {
      fail("i18n check threw: " + (err && err.message ? err.message : String(err)));
    } finally {
      if (prevSim && A.sim !== prevSim) A.selectSim(prevSim);
    }
  }

  let minFont = Infinity, minTag = "";
  const small = [];
  const skipTags = new Set(["SCRIPT", "STYLE", "NOSCRIPT", "HEAD", "META", "LINK", "OPTION", "svg", "path"]);
  for (const el of document.querySelectorAll("body *")) {
    if (skipTags.has(el.tagName) || el.closest(".hidden")) continue;
    let hasText = false;
    for (const n of el.childNodes) if (n.nodeType === 3 && n.textContent.trim()) { hasText = true; break; }
    if (!hasText) continue;
    const cs = getComputedStyle(el);
    if (cs.display === "none" || cs.visibility === "hidden" || Number(cs.opacity) === 0) continue;
    if (!el.getClientRects().length) continue;
    const fs = parseFloat(cs.fontSize);
    if (!Number.isFinite(fs)) continue;
    if (fs < minFont) {
      minFont = fs;
      minTag = el.tagName + (el.id ? "#" + el.id : "") + (typeof el.className === "string" && el.className ? "." + el.className.split(" ")[0] : "");
    }
    if (fs < 11) small.push((el.tagName + (el.id ? "#" + el.id : "")) + " " + fs + "px");
  }
  if (small.length) fail("computed font-size < 11px: " + small.slice(0, 8).join(", "));

  const pageErrs = (window.__e2eErrors || []).slice();
  if (pageErrs.length) fail("page errors: " + pageErrs.join("; "));
  return { ok: fails.length === 0, fails, sims: ids.length, simsOk, minFont: minFont === Infinity ? null : minFont, minTag };
});
result.pageErrors = errors.slice();
if (errors.length) { result.fails = (result.fails || []).concat(errors); result.ok = false; }
console.log(${JSON.stringify(MARKER)} + JSON.stringify(result));
`;

async function main() {
  try {
    const res = await fetch(BASE_URL, { signal: AbortSignal.timeout(3000) });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    await res.text();
  } catch (err) {
    console.error(`ERROR: aether-server is not reachable at ${BASE_URL} (${err.message})`);
    console.error("Start it first, e.g.: cargo run --release -p aether-server");
    process.exit(1);
  }

  const tmpPath = path.join(os.tmpdir(), `aether-ui-e2e-${process.pid}.js`);
  await fs.writeFile(tmpPath, BROWSER_SCRIPT, "utf8");
  let proc;
  try {
    proc = await runDevBrowser(tmpPath, 180000);
  } catch (err) {
    console.error(`ERROR: failed to run dev-browser: ${err.message}`);
    console.error("Install it with: npm install -g dev-browser && dev-browser install");
    process.exit(1);
  } finally {
    await fs.rm(tmpPath, { force: true }).catch(() => {});
  }

  const line = (proc.stdout || "").split(/\r?\n/).filter((l) => l.includes(MARKER)).pop();
  if (!line) {
    console.error(`ERROR: no result marker in dev-browser output (exit ${proc.status})`);
    if (proc.stdout) console.error(proc.stdout.trim());
    if (proc.stderr) console.error(proc.stderr.trim());
    process.exit(1);
  }

  let result;
  try {
    result = JSON.parse(line.slice(line.indexOf(MARKER) + MARKER.length));
  } catch (err) {
    console.error(`ERROR: could not parse dev-browser result: ${err.message}`);
    process.exit(1);
  }

  if (!result.ok) {
    for (const f of result.fails || ["unknown failure"]) console.error(`FAIL ${f}`);
    process.exit(1);
  }
  const fontNote = result.minFont != null ? `${result.minFont}px (${result.minTag})` : "n/a";
  console.log(`PASS ui_e2e: ${result.simsOk}/${result.sims} sims, controls/play/step/reset/help/notebook/plot/export/fps OK, min font ${fontNote}, 0 errors`);
}

main().catch((err) => {
  console.error(`ERROR: ${err.message}`);
  process.exit(1);
});
