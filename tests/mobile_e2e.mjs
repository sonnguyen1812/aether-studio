#!/usr/bin/env node
// tests/mobile_e2e.mjs — mobile portrait, small-Android, landscape, and desktop regression test via dev-browser.
// Requires `aether-server` serving web/ at http://127.0.0.1:4173/.
// Usage: node tests/mobile_e2e.mjs

import { spawn } from "node:child_process";
import fs from "node:fs/promises";
import os from "node:os";
import path from "node:path";

const BASE_URL = "http://127.0.0.1:4173/";
const MARKER = "__AETHER_MOBILE_E2E__";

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
    // Resolve on exit (not close) so a detached dev-browser daemon inheriting stdout pipes on Windows cannot hang the runner.
    child.on("exit", (code) => setTimeout(() => finish(code ?? 0, null), 120));
  });
}

const BROWSER_SCRIPT = `const URL = ${JSON.stringify(BASE_URL)};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const fails = [];
const checks = [];
const ok = (m) => checks.push(m);
const fail = (m) => fails.push(m);

const page = await browser.getPage("aether-mobile-e2e");
const errors = [];
try {
  page.on("pageerror", (e) => errors.push("pageerror: " + (e?.message || String(e))));
  page.on("console", (m) => { try { if (m.type() === "error") errors.push("console.error: " + m.text()); } catch {} });
} catch {}

// 1) 390x844 Portrait Mobile
await page.setViewportSize({ width: 390, height: 844 });
await page.goto(URL, { waitUntil: "load" });
await page.waitForFunction(() => window.__aether && window.__aether.sim, { timeout: 15000 });
await sleep(400);

const m390 = await page.evaluate(() => {
  const b = (sel) => document.querySelector(sel)?.getBoundingClientRect();
  const top = b(".topbar");
  const canvas = b("#sim-canvas");
  const bar = b("#mobile-bottom-bar");
  const selFs = parseFloat(getComputedStyle(document.getElementById("sim-select")).fontSize);
  const touchAction = getComputedStyle(document.getElementById("sim-canvas")).touchAction;
  const btns = Array.from(document.querySelectorAll("#mobile-bottom-bar button")).map((n) => {
    const r = n.getBoundingClientRect();
    return { id: n.id, w: Math.round(r.width), h: Math.round(r.height) };
  });
  return {
    scrollW: document.documentElement.scrollWidth,
    innerW: window.innerWidth,
    topbarH: Math.round(top?.height || 0),
    canvasH: Math.round(canvas?.height || 0),
    barY: Math.round(bar?.top || 0),
    barH: Math.round(bar?.height || 0),
    leftCollapsed: document.getElementById("rail-left").classList.contains("rail-collapsed"),
    rightCollapsed: document.getElementById("rail-right").classList.contains("rail-collapsed"),
    helpCount: document.querySelectorAll("#help-overlay").length,
    selFs,
    touchAction,
    btns,
  };
});

if (m390.scrollW <= m390.innerW) ok("390px zero horizontal overflow");
else fail("390px overflow: " + m390.scrollW + " > " + m390.innerW);
if (m390.topbarH <= 66) ok("390px single-row topbar (" + m390.topbarH + "px)");
else fail("390px topbar too tall: " + m390.topbarH);
if (m390.leftCollapsed && m390.rightCollapsed) ok("390px rails collapsed on boot");
else fail("390px rails open on boot");
if (m390.canvasH >= 500) ok("390px canvas dominates screen (" + m390.canvasH + "px)");
else fail("390px canvas too small: " + m390.canvasH);
if (m390.touchAction === "none") ok("canvas touch-action: none");
else fail("canvas touch-action: " + m390.touchAction);
if (m390.selFs >= 16) ok("sim-select >= 16px (no iOS auto-zoom)");
else fail("sim-select font-size: " + m390.selFs);
if (m390.helpCount === 1) ok("single #help-overlay node");
else fail("help-overlay count: " + m390.helpCount);
if (m390.btns.every((x) => x.w >= 44 && x.h >= 44)) ok("bottom bar touch targets >= 44px");
else fail("small bottom bar target: " + JSON.stringify(m390.btns));

// 2) Sims sheet + auto-close on select
await page.click("#btn-toggle-sims");
await sleep(220);
await page.click('.sim-item[data-sim-id="slime_mold"]');
await sleep(260);
const pick = await page.evaluate(() => ({
  sim: window.__aether.sim,
  closed: document.getElementById("rail-left").classList.contains("rail-collapsed"),
}));
if (pick.sim === "slime_mold" && pick.closed) ok("sims sheet auto-closes on pick");
else fail("sims sheet auto-close: " + JSON.stringify(pick));

// 3) Controls half-sheet flush with bottom bar + tabs
await page.click("#btn-toggle-controls");
await sleep(250);
const sheet = await page.evaluate(() => {
  const rr = document.getElementById("rail-right").getBoundingClientRect();
  const bar = document.getElementById("mobile-bottom-bar").getBoundingClientRect();
  return { top: Math.round(rr.top), bottom: Math.round(rr.bottom), barTop: Math.round(bar.top) };
});
if (sheet.top >= 350 && Math.abs(sheet.bottom - sheet.barTop) <= 2) ok("controls half-sheet flush above bottom bar");
else fail("controls half-sheet overlap/pos: " + JSON.stringify(sheet));

await page.click('#mobile-right-tabs button[data-tab="learn"]');
await sleep(150);
const learnOk = await page.evaluate(() => getComputedStyle(document.getElementById("explanation-panel")).display !== "none");
if (learnOk) ok("learn tab displays explanation panel");
else fail("learn tab failed to show explanation panel");
await page.click("#btn-close-controls");
await sleep(150);

// 4) Mobile play/pause SVG swap + touch drag + pinch + pseudo-fullscreen
const gestureOk = await page.evaluate(() => {
  document.getElementById("mob-btn-play").click();
  const pausedSwap = !window.__aether.running && getComputedStyle(document.getElementById("mob-icon-play")).display !== "none" && getComputedStyle(document.getElementById("mob-icon-pause")).display === "none";
  document.getElementById("mob-btn-play").click();
  const resumedSwap = window.__aether.running && getComputedStyle(document.getElementById("mob-icon-play")).display === "none" && getComputedStyle(document.getElementById("mob-icon-pause")).display !== "none";
  const c = document.getElementById("sim-canvas");
  const r = c.getBoundingClientRect();
  const cx = r.left + r.width * 0.5, cy = r.top + r.height * 0.5;
  c.dispatchEvent(new PointerEvent("pointerdown", { pointerId: 1, pointerType: "touch", clientX: cx, clientY: cy, buttons: 0, bubbles: true }));
  c.dispatchEvent(new PointerEvent("pointermove", { pointerId: 1, pointerType: "touch", clientX: cx + 20, clientY: cy + 10, buttons: 0, bubbles: true }));
  c.dispatchEvent(new PointerEvent("pointercancel", { pointerId: 1, pointerType: "touch", clientX: cx + 20, clientY: cy + 10, buttons: 0, bubbles: true }));
  c.dispatchEvent(new PointerEvent("pointerdown", { pointerId: 2, pointerType: "touch", clientX: cx - 30, clientY: cy, buttons: 1, bubbles: true }));
  c.dispatchEvent(new PointerEvent("pointerdown", { pointerId: 3, pointerType: "touch", clientX: cx + 30, clientY: cy, buttons: 1, bubbles: true }));
  c.dispatchEvent(new PointerEvent("pointermove", { pointerId: 3, pointerType: "touch", clientX: cx + 65, clientY: cy, buttons: 1, bubbles: true }));
  c.dispatchEvent(new PointerEvent("pointerup", { pointerId: 2, pointerType: "touch", clientX: cx - 30, clientY: cy, buttons: 0, bubbles: true }));
  c.dispatchEvent(new PointerEvent("pointerup", { pointerId: 3, pointerType: "touch", clientX: cx + 65, clientY: cy, buttons: 0, bubbles: true }));
  document.getElementById("btn-fullscreen").click();
  const entered = document.body.classList.contains("pseudo-fullscreen") && !document.getElementById("btn-exit-fullscreen").hidden;
  document.getElementById("btn-exit-fullscreen").click();
  const exited = !document.body.classList.contains("pseudo-fullscreen") && document.getElementById("btn-exit-fullscreen").hidden;
  return pausedSwap && resumedSwap && entered && exited;
});
if (gestureOk) ok("touch drag/cancel/pinch + pseudo-fullscreen OK");
else fail("touch/fullscreen failed");

// 5) 360x740 Small Android
await page.setViewportSize({ width: 360, height: 740 });
await sleep(250);
const m360 = await page.evaluate(() => ({ scrollW: document.documentElement.scrollWidth, canvasH: Math.round(document.getElementById("sim-canvas").getBoundingClientRect().height) }));
if (m360.scrollW <= 360 && m360.canvasH >= 400) ok("360x740 clean (canvasH=" + m360.canvasH + "px)");
else fail("360x740 issue: " + JSON.stringify(m360));

// 6) 844x390 Landscape side drawer
await page.setViewportSize({ width: 844, height: 390 });
await sleep(280);
await page.click("#btn-toggle-controls");
await sleep(220);
const land = await page.evaluate(() => {
  const rr = document.getElementById("rail-right").getBoundingClientRect();
  return { scrollW: document.documentElement.scrollWidth, railW: Math.round(rr.width) };
});
if (land.scrollW <= 844 && land.railW >= 220 && land.railW <= 440) ok("844x390 landscape side drawer (" + land.railW + "px)");
else fail("844x390 landscape issue: " + JSON.stringify(land));
await page.click("#btn-close-controls");

// 7) 1280x800 Desktop regression check
await page.setViewportSize({ width: 1280, height: 800 });
await sleep(280);
const desk = await page.evaluate(() => ({
  scrollW: document.documentElement.scrollWidth,
  leftOpen: !document.getElementById("rail-left").classList.contains("rail-collapsed"),
  rightOpen: !document.getElementById("rail-right").classList.contains("rail-collapsed"),
  barHidden: getComputedStyle(document.getElementById("mobile-bottom-bar")).display === "none",
}));
if (desk.scrollW <= 1280 && desk.leftOpen && desk.rightOpen && desk.barHidden) ok("1280x800 desktop regression clean");
else fail("1280x800 desktop regression: " + JSON.stringify(desk));

if (errors.length) fail("runtime errors: " + errors.join(" | "));
console.log(${JSON.stringify(MARKER)} + JSON.stringify({ ok: fails.length === 0, checks, fails }));
`;

async function main() {
  try {
    const res = await fetch(BASE_URL, { signal: AbortSignal.timeout(3000) });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    await res.text();
  } catch (err) {
    console.error(`ERROR: aether-server is not reachable at ${BASE_URL} (${err.message})`);
    process.exit(1);
  }

  const tmpPath = path.join(os.tmpdir(), `aether-mobile-e2e-${process.pid}.js`);
  await fs.writeFile(tmpPath, BROWSER_SCRIPT, "utf8");
  let proc;
  try {
    proc = await runDevBrowser(tmpPath, 180000);
  } catch (err) {
    console.error(`ERROR: failed to run dev-browser: ${err.message}`);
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
  const result = JSON.parse(line.slice(line.indexOf(MARKER) + MARKER.length));
  if (!result.ok) {
    for (const f of result.fails) console.error(`FAIL ${f}`);
    process.exit(1);
  }
  console.log(`PASS mobile_e2e: ${result.checks.length} checks passed, 0 failures`);
}

main().catch((err) => {
  console.error(`ERROR: ${err.message}`);
  process.exit(1);
});
