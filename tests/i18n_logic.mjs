// Node ESM logic tests for web/i18n.js and web/i18n_ui.js.
// Zero external dependencies; uses node:assert/strict.
import assert from "node:assert/strict";

// Minimal browser stubs must be installed before importing i18n.js, because it
// reads location/localStorage/document at module evaluation time.
const storage = new Map();
globalThis.localStorage = {
  getItem: (key) => (storage.has(key) ? storage.get(key) : null),
  setItem: (key, value) => {
    storage.set(key, String(value));
  },
};
globalThis.window = { location: { search: "" } };
globalThis.location = { search: "" };
globalThis.document = { documentElement: { lang: "" } };

const i18n = await import(new URL("../web/i18n.js", import.meta.url));
const {
  LANGS,
  UI_STRINGS,
  SIM_TRANSLATIONS,
  getLang,
  setLang,
  toggleLang,
  t,
  tShortcut,
  translateMetric,
  getSimTranslation,
  getSimText,
  getSimSearchHaystack,
  getTranslationCoverage,
} = i18n;

// 1. Default language is Vietnamese, and the document lang reflects it.
assert.deepEqual(LANGS, ["vi", "en"]);
assert.equal(getLang(), "vi");
assert.equal(document.documentElement.lang, "vi");

// UI_STRINGS exposes both language tables with metrics and shortcuts.
for (const lang of LANGS) {
  assert.equal(typeof UI_STRINGS[lang], "object");
  assert.ok(Object.keys(UI_STRINGS[lang].metrics).length > 0);
  assert.ok(Object.keys(UI_STRINGS[lang].shortcuts).length > 0);
}

// 2. t() returns Vietnamese and English strings for known UI keys.
const uiCases = [
  ["simulations", "Mô phỏng", "Simulations"],
  ["controls", "Điều khiển", "Controls"],
  ["palette", "Bảng màu", "Palette"],
  ["export", "Xuất", "Export"],
  ["helpTitle", "Trợ giúp & Phím tắt Aether", "Aether Help & Shortcuts"],
  ["metricsAria", "Chỉ số trực tiếp", "Live metrics"],
];

setLang("vi", false);
for (const [key, vi, en] of uiCases) {
  assert.equal(UI_STRINGS.vi[key], vi, `UI_STRINGS.vi.${key}`);
  assert.equal(UI_STRINGS.en[key], en, `UI_STRINGS.en.${key}`);
  assert.equal(t(key), vi, `t(${key}) in vi`);
}

setLang("en", false);
for (const [key, , en] of uiCases) {
  assert.equal(t(key), en, `t(${key}) in en`);
}

// Interpolation and missing-key fallback.
setLang("vi", false);
assert.equal(t("exportPngStarted", { name: "Lorenz" }), "Đã lưu Lorenz");
assert.equal(t("initFailedTitle", { name: "Fluid" }), "Không thể khởi tạo Fluid");
setLang("en", false);
assert.equal(t("exportPngStarted", { name: "Lorenz" }), "Saved Lorenz");
assert.equal(t("initFailedTitle", { name: "Fluid" }), "Failed to initialize Fluid");
assert.equal(t("definitelyNotAUIKey"), "definitelyNotAUIKey");

// Shortcut lookup in both languages.
setLang("vi", false);
assert.equal(tShortcut("Reset"), "Đặt lại");
assert.equal(tShortcut("Play / pause"), "Chạy / tạm dừng");
setLang("en", false);
assert.equal(tShortcut("Reset"), "Reset");
assert.equal(tShortcut("Play / pause"), "Play / pause");

// 3. translateMetric translates metric names in both languages and falls back.
assert.equal(translateMetric("Steps", "vi"), "Bước");
assert.equal(translateMetric("Steps", "en"), "Steps");
assert.equal(translateMetric("Energy", "vi"), "Năng lượng");
assert.equal(translateMetric("Energy", "en"), "Energy");
assert.equal(translateMetric("Temperature", "vi"), "Nhiệt độ");
assert.equal(translateMetric("Temperature", "en"), "Temperature");
assert.equal(translateMetric("Sync Order", "vi"), "Độ đồng bộ");
assert.equal(translateMetric("Sync Order", "en"), "Sync Order");
assert.equal(translateMetric("Not A Real Metric", "vi"), "Not A Real Metric");

setLang("vi", false);
assert.equal(translateMetric("Steps"), "Bước");
setLang("en", false);
assert.equal(translateMetric("Steps"), "Steps");

// 4. SIM_TRANSLATIONS has at least 89 entries, and sample entries have the
// required name_vi / explain_vi / explain_en keys.
const simIds = Object.keys(SIM_TRANSLATIONS);
assert.ok(simIds.length >= 89, `expected >= 89 SIM_TRANSLATIONS entries, got ${simIds.length}`);

const requiredSims = ["slime_mold", "lorenz", "fpu_chain", "quantum_walk"];
for (const id of requiredSims) {
  const tr = SIM_TRANSLATIONS[id];
  assert.ok(tr, `missing SIM_TRANSLATIONS[${id}]`);
  for (const key of ["name_vi", "explain_vi", "explain_en"]) {
    assert.equal(typeof tr[key], "string", `${id}.${key} should be a string`);
    assert.ok(tr[key].trim().length > 0, `${id}.${key} should be non-empty`);
  }
  assert.deepEqual(getTranslationCoverage([{ id }]), [], `coverage for ${id}`);
}

// 5. getSimText / getSimSearchHaystack work for every exported simulation entry,
// including the four named ones.
for (const id of simIds) {
  const meta = {
    id,
    name: `English ${id}`,
    category: "Test Category",
    description: "Test description",
  };
  const tr = getSimTranslation(id);
  assert.equal(tr, SIM_TRANSLATIONS[id], `getSimTranslation(${id})`);

  const viText = getSimText(meta, "vi");
  assert.equal(viText.name, tr.name_vi || meta.name, `vi name for ${id}`);
  assert.equal(viText.category, tr.category_vi || meta.category, `vi category for ${id}`);
  assert.equal(viText.description, tr.desc_vi || meta.description, `vi desc for ${id}`);
  assert.ok(viText.name.length > 0, `vi name non-empty for ${id}`);
  assert.ok(viText.explanation.length > 0, `vi explanation non-empty for ${id}`);
  assert.equal(viText.controls, tr.controls_vi || {}, `vi controls for ${id}`);
  assert.equal(viText.options, tr.options_vi || {}, `vi options for ${id}`);
  assert.equal(viText.presets, tr.presets_vi || {}, `vi presets for ${id}`);

  const enText = getSimText(meta, "en");
  assert.equal(enText.name, meta.name, `en name for ${id}`);
  assert.equal(enText.category, meta.category, `en category for ${id}`);
  assert.equal(enText.description, meta.description, `en desc for ${id}`);
  assert.equal(enText.explanation, tr.explain_en || "", `en explanation for ${id}`);
  assert.ok(enText.explanation.length > 0, `en explanation non-empty for ${id}`);

  const haystack = getSimSearchHaystack(meta);
  assert.equal(typeof haystack, "string", `haystack type for ${id}`);
  assert.equal(haystack, haystack.toLowerCase(), `haystack lowercased for ${id}`);
  assert.ok(haystack.includes(id.toLowerCase()), `haystack includes id for ${id}`);
  if (tr.name_vi) {
    assert.ok(
      haystack.includes(tr.name_vi.toLowerCase()),
      `haystack includes vi name for ${id}`
    );
  }
  if (tr.category_vi) {
    assert.ok(
      haystack.includes(tr.category_vi.toLowerCase()),
      `haystack includes vi category for ${id}`
    );
  }
  if (tr.desc_vi) {
    assert.ok(
      haystack.includes(tr.desc_vi.toLowerCase()),
      `haystack includes vi description for ${id}`
    );
  }
}

// Specific sample text and search checks.
const sampleMeta = (id) => ({
  id,
  name: id,
  category: "Sample",
  description: "Sample description",
});
assert.equal(
  getSimText(sampleMeta("slime_mold"), "vi").name,
  "Nấm nhầy Physarum polycephalum"
);
assert.equal(getSimText(sampleMeta("lorenz"), "vi").name, "Hấp dẫn lạ");
assert.equal(getSimText(sampleMeta("fpu_chain"), "vi").name, "Chuỗi Phi Tuyến FPU");
assert.equal(
  getSimText(sampleMeta("quantum_walk"), "vi").name,
  "Bước Ngẫu Nhiên Lượng Tử Rời Rạc"
);
assert.ok(getSimSearchHaystack(sampleMeta("slime_mold")).includes("nấm nhầy"));
assert.ok(getSimSearchHaystack(sampleMeta("lorenz")).includes("hấp dẫn lạ"));
assert.ok(getSimSearchHaystack(sampleMeta("fpu_chain")).includes("chuỗi phi tuyến fpu"));
assert.ok(getSimSearchHaystack(sampleMeta("quantum_walk")).includes("lượng tử"));

// getSimText defaults to the active language.
setLang("vi", false);
assert.equal(getSimText(sampleMeta("lorenz")).name, "Hấp dẫn lạ");
setLang("en", false);
assert.equal(getSimText(sampleMeta("lorenz")).name, "lorenz");

// 6. toggleLang switches vi <-> en, updates documentElement.lang, and persists.
setLang("vi", false);
storage.clear();
assert.equal(getLang(), "vi");
assert.equal(document.documentElement.lang, "vi");

assert.equal(toggleLang(), "en");
assert.equal(getLang(), "en");
assert.equal(document.documentElement.lang, "en");
assert.equal(t("simulations"), "Simulations");
assert.equal(storage.get("aether-lang"), "en");

assert.equal(toggleLang(), "vi");
assert.equal(getLang(), "vi");
assert.equal(document.documentElement.lang, "vi");
assert.equal(t("simulations"), "Mô phỏng");
assert.equal(storage.get("aether-lang"), "vi");

// Invalid language falls back to vi.
assert.equal(setLang("fr", false), "vi");
assert.equal(getLang(), "vi");
assert.equal(document.documentElement.lang, "vi");

console.log(`i18n logic tests passed (${simIds.length} simulation translations)`);
