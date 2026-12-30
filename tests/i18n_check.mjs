#!/usr/bin/env node
// tests/i18n_check.mjs — zero-dependency i18n coverage and UI strings check for Aether (Node 22+ ESM).
// Usage: node tests/i18n_check.mjs

import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const WASM_PATH = path.join(ROOT, "web", "aether_core.wasm");
const I18N_PATH = path.join(ROOT, "web", "i18n.js");
const MIN_SIM_COUNT = 89;
const REQUIRED_SIM_IDS = [
  "slime_mold",
  "double_pendulum",
  "bz_reaction",
  "kelvin_helmholtz",
  "turing",
  "hopfield",
  "rayleigh_benard",
  "ising_3d",
  "lotka_volterra",
  "chua_circuit",
  "coupled_pendulums",
  "izhikevich_network",
  "three_body",
  "fitzhugh_nagumo",
  "mandelbulb",
  "rossler_attractor",
  "rayleigh_taylor",
  "maxwell_2d",
  "orbital_resonance",
  "fpu_chain",
  "quantum_walk",
];

const REQUIRED_UI_KEYS = [
  "brandSub",
  "simulation",
  "presets",
  "parameters",
  "telemetry",
  "explanationTitle",
  "helpTitle",
  "langToggleLabel",
  "searchPlaceholder",
  "export",
  "labNotebook",
  "creditRemaining",
  "shortcuts",
  "metrics",
];

const SLIME_MOLD_KEYWORDS = ["Tero", "Jones", "shuttle", "con ch", "quen", "dự đoán", "mạch"];

const decoder = new TextDecoder();

function fail(message) {
  throw new Error(message);
}

function assert(condition, message) {
  if (!condition) fail(message);
}

function isNonEmptyString(value) {
  return typeof value === "string" && value.trim().length > 0;
}

async function loadMeta() {
  const bytes = await fs.readFile(WASM_PATH);
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const wasm = instance.exports;

  assert(wasm.memory instanceof WebAssembly.Memory, "missing wasm export: memory");
  assert(typeof wasm.aether_list_meta_ptr === "function", "missing wasm export: aether_list_meta_ptr");
  assert(typeof wasm.aether_list_meta_len === "function", "missing wasm export: aether_list_meta_len");

  // Call ptr/len BEFORE creating Uint8Array view (serializing meta may grow memory).
  const metaPtr = wasm.aether_list_meta_ptr();
  const metaLen = wasm.aether_list_meta_len();
  assert(metaLen > 0, "meta JSON is empty");

  const metaText = decoder.decode(new Uint8Array(wasm.memory.buffer, metaPtr, metaLen));
  let metaList;
  try {
    metaList = JSON.parse(metaText);
  } catch (err) {
    fail(`meta JSON parse failed: ${err.message}`);
  }

  assert(Array.isArray(metaList), "meta JSON is not an array");
  assert(metaList.length >= MIN_SIM_COUNT, `expected >= ${MIN_SIM_COUNT} simulations, got ${metaList.length}`);
  for (const id of REQUIRED_SIM_IDS) {
    assert(
      metaList.some((m) => m && m.id === id),
      `meta JSON is missing required simulation: ${id}`
    );
  }

  return metaList;
}

function checkSimTranslations(metaList, SIM_TRANSLATIONS) {
  for (const id of REQUIRED_SIM_IDS) {
    const tr = SIM_TRANSLATIONS[id];
    assert(tr && typeof tr === "object", `${id}: missing SIM_TRANSLATIONS entry`);
  }
  for (const meta of metaList) {
    const id = meta.id;
    assert(isNonEmptyString(id), "simulation entry missing id");

    const tr = SIM_TRANSLATIONS[id];
    assert(tr && typeof tr === "object", `${id}: missing SIM_TRANSLATIONS entry`);
    assert(isNonEmptyString(tr.name_vi), `${id}: missing or empty name_vi`);
    assert(isNonEmptyString(tr.category_vi), `${id}: missing or empty category_vi`);
    assert(isNonEmptyString(tr.desc_vi), `${id}: missing or empty desc_vi`);
    assert(typeof tr.explain_vi === "string" && tr.explain_vi.length >= 100, `${id}: explain_vi too short (${tr.explain_vi?.length ?? 0} < 100)`);
    assert(typeof tr.explain_en === "string" && tr.explain_en.length >= 50, `${id}: explain_en too short (${tr.explain_en?.length ?? 0} < 50)`);

    assert(tr.controls_vi && typeof tr.controls_vi === "object", `${id}: missing controls_vi`);
    const nonButtonControls = (meta.controls || []).filter((c) => c && c.type !== "button");
    for (const control of nonButtonControls) {
      assert(isNonEmptyString(control.key), `${id}: control missing key`);
      assert(
        isNonEmptyString(tr.controls_vi[control.key]),
        `${id}: controls_vi missing key "${control.key}"`
      );
    }

    assert(tr.presets_vi && typeof tr.presets_vi === "object", `${id}: missing presets_vi`);
    for (const preset of meta.presets || []) {
      const presetId = typeof preset === "string" ? preset : preset?.id;
      assert(isNonEmptyString(presetId), `${id}: preset missing id`);
      assert(
        isNonEmptyString(tr.presets_vi[presetId]),
        `${id}: presets_vi missing preset id "${presetId}"`
      );
    }

    const selectControls = (meta.controls || []).filter(
      (c) => c && c.type === "select" && Array.isArray(c.options)
    );
    for (const control of selectControls) {
      assert(tr.options_vi && typeof tr.options_vi === "object", `${id}: missing options_vi`);
      const optionMap = tr.options_vi[control.key];
      assert(
        optionMap && typeof optionMap === "object",
        `${id}: options_vi missing select control "${control.key}"`
      );
      for (const opt of control.options) {
        const value = typeof opt === "string" ? opt : opt?.value;
        assert(isNonEmptyString(value), `${id}: select control "${control.key}" has option without value`);
        assert(
          isNonEmptyString(optionMap[value]),
          `${id}: options_vi["${control.key}"] missing option value "${value}"`
        );
      }
    }
  }
}

function checkSlimeMold(SIM_TRANSLATIONS) {
  const tr = SIM_TRANSLATIONS.slime_mold;
  assert(tr && typeof tr.explain_vi === "string", "slime_mold: missing explain_vi");
  assert(tr.explain_vi.includes("Physarum"), "slime_mold: explain_vi must include 'Physarum'");
  const matched = SLIME_MOLD_KEYWORDS.filter((term) => tr.explain_vi.includes(term));
  assert(
    matched.length >= 3,
    `slime_mold: explain_vi must mention >= 3 of ${JSON.stringify(SLIME_MOLD_KEYWORDS)}, matched ${matched.length}`
  );
}

function checkUiStrings(i18n) {
  const { UI_STRINGS, t, setLang } = i18n;
  assert(UI_STRINGS && typeof UI_STRINGS === "object", "UI_STRINGS export is missing");
  assert(UI_STRINGS.en && typeof UI_STRINGS.en === "object", "UI_STRINGS.en is missing");
  assert(UI_STRINGS.vi && typeof UI_STRINGS.vi === "object", "UI_STRINGS.vi is missing");

  const enKeys = Object.keys(UI_STRINGS.en);
  const viKeys = Object.keys(UI_STRINGS.vi);
  const viSet = new Set(viKeys);
  const enSet = new Set(enKeys);

  const missingInVi = enKeys.filter((k) => !viSet.has(k));
  const missingInEn = viKeys.filter((k) => !enSet.has(k));
  assert(missingInVi.length === 0, `UI_STRINGS: keys missing in vi: ${missingInVi.join(", ")}`);
  assert(missingInEn.length === 0, `UI_STRINGS: keys missing in en: ${missingInEn.join(", ")}`);

  for (const lang of ["en", "vi"]) {
    for (const key of REQUIRED_UI_KEYS) {
      assert(key in UI_STRINGS[lang] && UI_STRINGS[lang][key] !== undefined, `UI_STRINGS.${lang}: missing required key "${key}"`);
    }
    const shortcuts = UI_STRINGS[lang].shortcuts;
    assert(shortcuts && typeof shortcuts === "object", `UI_STRINGS.${lang}.shortcuts is not an object`);
    const count = Object.keys(shortcuts).length;
    assert(count >= 12 && Boolean(shortcuts["Toggle language"]), `UI_STRINGS.${lang}.shortcuts: expected >= 12 actions including "Toggle language", got ${count}`);
  }

  const viShortcuts = new Set(Object.keys(UI_STRINGS.vi.shortcuts));
  const missingShortcutKeys = Object.keys(UI_STRINGS.en.shortcuts).filter((k) => !viShortcuts.has(k));
  assert(
    missingShortcutKeys.length === 0,
    `UI_STRINGS.shortcuts: action keys missing in vi: ${missingShortcutKeys.join(", ")}`
  );

  for (const lang of ["en", "vi"]) {
    setLang(lang, false);
    const rendered = t("creditRemaining", { usd: "1.00", hours: "2.0" });
    assert(isNonEmptyString(rendered), `t("creditRemaining") returned empty for ${lang}`);
    assert(!/[{}]/.test(rendered), `t("creditRemaining") left braces for ${lang}: ${rendered}`);
    assert(
      rendered.includes("1.00") && rendered.includes("2.0"),
      `t("creditRemaining") missing interpolated values for ${lang}: ${rendered}`
    );
  }
}

function checkViExplanations(metaList, getSimText) {
  for (const meta of metaList) {
    const text = getSimText(meta, "vi");
    assert(
      text && isNonEmptyString(text.explanation),
      `${meta.id}: getSimText(meta, "vi").explanation is empty`
    );
  }
}

async function main() {
  const metaList = await loadMeta();
  const i18n = await import(pathToFileURL(I18N_PATH).href);

  checkSimTranslations(metaList, i18n.SIM_TRANSLATIONS);
  checkSlimeMold(i18n.SIM_TRANSLATIONS);
  checkUiStrings(i18n);
  checkViExplanations(metaList, i18n.getSimText);

  console.log(`PASS i18n check: ${metaList.length} simulations`);
}

main().catch((err) => {
  console.error(`FAIL i18n check: ${err.message}`);
  process.exit(1);
});
