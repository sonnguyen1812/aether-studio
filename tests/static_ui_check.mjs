import { readFile, readdir } from "node:fs/promises";
import path from "node:path";
import vm from "node:vm";
import { fileURLToPath, pathToFileURL } from "node:url";

const webDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "web");
const readWeb = (name) => readFile(path.join(webDir, name), "utf8");

const [indexHtml, appJs, swJs, i18nJs, manifestRaw, webFiles] = await Promise.all([
  readWeb("index.html"),
  readWeb("app.js"),
  readWeb("sw.js"),
  readWeb("i18n.js"),
  readWeb("manifest.webmanifest"),
  readdir(webDir),
]);

const { UI_STRINGS } = await import(pathToFileURL(path.join(webDir, "i18n_ui.js")).href);
const i18nModule = await import(pathToFileURL(path.join(webDir, "i18n.js")).href);

const failures = [];
const check = (condition, message) => {
  if (!condition) failures.push(message);
};

// 1. Required DOM hooks, language attribute, and manifest link in index.html
for (const id of ["lang-toggle-btn", "sim-explanation", "explanation-panel"]) {
  check(new RegExp(`\\bid=["']${id}["']`).test(indexHtml), `index.html missing #${id}`);
}
check(/<html\b[^>]*\blang=["']vi["']/i.test(indexHtml), 'index.html missing <html lang="vi">');
const manifestLink =
  /<link\b[^>]*\brel=["']manifest["'][^>]*\bhref=["']\.\/manifest\.webmanifest["']/i.test(indexHtml) ||
  /<link\b[^>]*\bhref=["']\.\/manifest\.webmanifest["'][^>]*\brel=["']manifest["']/i.test(indexHtml);
check(manifestLink, 'index.html missing manifest link to "./manifest.webmanifest"');

// 2. Every data-i18n* key in index.html exists in both UI_STRINGS.en and UI_STRINGS.vi
const enTable = UI_STRINGS?.en || {};
const viTable = UI_STRINGS?.vi || {};
check(
  Boolean(UI_STRINGS && typeof UI_STRINGS.en === "object" && typeof UI_STRINGS.vi === "object"),
  "i18n_ui.js UI_STRINGS must define en and vi tables"
);
const i18nKeys = new Set(
  [...indexHtml.matchAll(/\bdata-i18n(?:-title|-aria|-placeholder)?=["']([^"']+)["']/g)].map((m) => m[1])
);
check(i18nKeys.size > 0, "index.html has no data-i18n keys");
for (const key of i18nKeys) {
  check(
    Object.prototype.hasOwnProperty.call(enTable, key),
    `UI_STRINGS.en missing key "${key}" (used in index.html)`
  );
  check(
    Object.prototype.hasOwnProperty.call(viTable, key),
    `UI_STRINGS.vi missing key "${key}" (used in index.html)`
  );
}

// 3. app.js imports i18n and references language/explanation hooks
check(/from\s+["']\.\/i18n\.js["']/.test(appJs), 'app.js does not import from "./i18n.js"');
const appJsChecks = [
  ["t(", /\bt\(/],
  ["simText", /\bsimText\b/],
  ["renderExplanation", /\brenderExplanation\b/],
  ["applyLanguage", /\bapplyLanguage\b/],
  ["lang-toggle-btn", /lang-toggle-btn/],
  // New feature handlers and DOM IDs
  ["metric-history-canvas", /metric-history-canvas/],
  ["metric-history-csv-btn", /metric-history-csv-btn/],
  ["drawMetricHistory", /\bdrawMetricHistory\b/],
  ["exportMetricHistoryCsv", /\bexportMetricHistoryCsv\b/],
  ["exportCSV", /\bexportCSV\b/],
  ["export-csv-btn", /export-csv-btn/],
  ["shareLink", /\bshareLink\b/],
  ["share-link-btn", /share-link-btn/],
  ["command-palette", /command-palette/],
  ["commandPalette", /\bcommandPalette/],
  ["paletteOpen", /\bpaletteOpen\b/],
  ["renderCommandPalette", /\brenderCommandPalette\b/],
  ["exportPNG", /\bexportPNG\b/],
  ["toolbar-export-png-btn", /toolbar-export-png-btn/],
  ["export-png-btn", /export-png-btn/],
];
for (const [label, pattern] of appJsChecks) {
  check(pattern.test(appJs), `app.js missing reference to ${label}`);
}
// app.js must parse without obvious syntax breakage (strip static import declarations, then compile as a script).
try {
  const scriptBody = appJs
    .replace(/^\s*import\s+[^\n]*?\s+from\s+["'][^"']+["'];?\s*$/gm, "")
    .replace(/^\s*import\s+["'][^"']+["'];?\s*$/gm, "");
  new vm.Script(scriptBody, { filename: "web/app.js" });
} catch (err) {
  failures.push(`app.js has a syntax error: ${err.message}`);
}

// 4. sw.js CACHE prefix and required precached ASSETS
const cacheMatch = swJs.match(/\bconst\s+CACHE\s*=\s*["']([^"']+)["']/);
check(Boolean(cacheMatch), "sw.js missing CACHE declaration");
if (cacheMatch) {
  check(cacheMatch[1].startsWith("aether-"), `sw.js CACHE "${cacheMatch[1]}" does not start with "aether-"`);
  const versionMatch = cacheMatch[1].match(/^aether-v(\d+)$/);
  check(Boolean(versionMatch), `sw.js CACHE "${cacheMatch[1]}" does not match "aether-v<N>"`);
  if (versionMatch) {
    check(
      Number(versionMatch[1]) >= 24,
      `sw.js CACHE "${cacheMatch[1]}" is older than aether-v24`
    );
  }
}
const assetsMatch = swJs.match(/\bconst\s+ASSETS\s*=\s*\[([\s\S]*?)\]/);
check(Boolean(assetsMatch), "sw.js missing ASSETS array");
if (assetsMatch) {
  const assets = new Set([...assetsMatch[1].matchAll(/["']([^"']+)["']/g)].map((m) => m[1]));
  const requiredAssets = [
    "./i18n.js",
    "./i18n_ui.js",
    ...Array.from({ length: 6 }, (_, i) => `./i18n_sims_${i + 1}.js`),
    "./manifest.webmanifest",
    "./aether_core.wasm",
  ];
  for (const asset of requiredAssets) {
    check(assets.has(asset), `sw.js ASSETS missing ${asset}`);
  }
  // Every i18n*.js file present in web/ must be precached.
  const i18nFiles = webFiles.filter((f) => /^i18n.*\.js$/.test(f)).sort();
  check(
    i18nFiles.length >= 8,
    `web/ should contain i18n.js, i18n_ui.js and i18n_sims_*.js (found ${i18nFiles.length})`
  );
  for (const file of i18nFiles) {
    check(assets.has(`./${file}`), `sw.js ASSETS missing ./${file}`);
  }
}

// 5. manifest.webmanifest is valid JSON with required fields
let manifest = null;
try {
  manifest = JSON.parse(manifestRaw);
} catch (err) {
  failures.push(`manifest.webmanifest is not valid JSON: ${err.message}`);
}
if (manifest) {
  for (const field of ["name", "short_name", "start_url", "display"]) {
    check(
      typeof manifest[field] === "string" && manifest[field].trim().length > 0,
      `manifest.webmanifest missing non-empty "${field}"`
    );
  }
  check(
    Array.isArray(manifest.icons) && manifest.icons.length > 0,
    "manifest.webmanifest missing non-empty icons array"
  );
}

// 6. i18n.js exports required functions and SIM_TRANSLATIONS
for (const fn of ["t", "getLang", "setLang", "getSimText"]) {
  const declared = new RegExp(`export\\s+(?:async\\s+)?function\\s+${fn}\\b`).test(i18nJs);
  check(declared && typeof i18nModule[fn] === "function", `i18n.js does not export function ${fn}`);
}
check(
  /export\s+const\s+SIM_TRANSLATIONS\b/.test(i18nJs) &&
    i18nModule.SIM_TRANSLATIONS !== null &&
    typeof i18nModule.SIM_TRANSLATIONS === "object",
  "i18n.js does not export SIM_TRANSLATIONS object"
);

// 7. New feature DOM hooks in index.html
const featureHooks = {
  "metric-history-panel": "metrics history panel",
  "metric-history-canvas": "metrics history canvas",
  "metric-history-csv-btn": "metrics history export CSV button",
  "metric-history-empty": "metrics history empty state",
  "share-link-btn": "share / copy-link button",
  "toolbar-export-png-btn": "toolbar export PNG button",
  "export-png-status": "export PNG status",
  "command-palette": "command palette overlay",
  "command-palette-dialog": "command palette dialog",
  "command-palette-input": "command palette input",
  "command-palette-list": "command palette list",
  "command-palette-empty": "command palette empty state",
  "command-palette-btn": "command palette open button",
  "command-palette-close": "command palette close button",
};
for (const [id, label] of Object.entries(featureHooks)) {
  check(new RegExp(`\\bid=["']${id}["']`).test(indexHtml), `index.html missing #${id} (${label})`);
}
check(
  /<canvas\b[^>]*\bid=["']metric-history-canvas["']/.test(indexHtml) ||
    /\bid=["']metric-history-canvas["'][^>]*>/.test(indexHtml),
  "index.html #metric-history-canvas must be a canvas element"
);
check(
  /<div\b[^>]*\bid=["']command-palette["']/.test(indexHtml),
  "index.html #command-palette must be a container element"
);

// 8. i18n_ui.js has matching en/vi keys and the new UI strings
check(Object.keys(enTable).length > 0, "UI_STRINGS.en is empty");
check(Object.keys(viTable).length > 0, "UI_STRINGS.vi is empty");
const enKeys = Object.keys(enTable).sort();
const viKeys = Object.keys(viTable).sort();
check(
  enKeys.length === viKeys.length,
  `UI_STRINGS en/vi key count mismatch (en=${enKeys.length}, vi=${viKeys.length})`
);
const enKeySet = new Set(enKeys);
const viKeySet = new Set(viKeys);
for (const key of enKeySet) {
  check(viKeySet.has(key), `UI_STRINGS.vi missing key "${key}" (present in en)`);
}
for (const key of viKeySet) {
  check(enKeySet.has(key), `UI_STRINGS.en missing key "${key}" (present in vi)`);
}
for (const subTable of ["metrics", "shortcuts"]) {
  const enSub = enTable[subTable];
  const viSub = viTable[subTable];
  check(
    Boolean(enSub && viSub && typeof enSub === "object" && typeof viSub === "object"),
    `UI_STRINGS en/vi missing "${subTable}" sub-table`
  );
  if (enSub && viSub) {
    const a = Object.keys(enSub).sort();
    const b = Object.keys(viSub).sort();
    check(
      a.length === b.length,
      `UI_STRINGS.${subTable} en/vi key count mismatch (en=${a.length}, vi=${b.length})`
    );
    const aSet = new Set(a);
    const bSet = new Set(b);
    for (const key of aSet) {
      check(bSet.has(key), `UI_STRINGS.${subTable}.vi missing key "${key}"`);
    }
    for (const key of bSet) {
      check(aSet.has(key), `UI_STRINGS.${subTable}.en missing key "${key}"`);
    }
  }
}
const newUiKeys = [
  "metricHistoryTitle",
  "metricHistoryExportCsv",
  "metricHistoryExportCsvTitle",
  "metricHistoryChartAria",
  "metricHistoryEmpty",
  "toastMetricHistoryExported",
  "shareLink",
  "shareLinkTitle",
  "shareCopied",
  "commandPaletteButton",
  "commandPaletteButtonTitle",
  "commandPaletteAria",
  "commandPalettePlaceholder",
  "commandPaletteClose",
  "commandPaletteListAria",
  "commandPaletteEmpty",
  "cmdGroupSimulations",
  "cmdGroupActions",
  "cmdToggleLang",
  "cmdExportState",
  "cmdCopyShare",
  "cmdResetSim",
  "cmdToggleTheme",
  "cmdToggleHelp",
  "cmdToggleMetrics",
  "cmdTogglePlay",
  "cmdExportPng",
  "exportPng",
  "exportPngTitle",
  "langToggleLabel",
  "explanationTitle",
];
for (const key of newUiKeys) {
  check(
    typeof enTable[key] === "string" && enTable[key].trim().length > 0,
    `UI_STRINGS.en missing non-empty new key "${key}"`
  );
  check(
    typeof viTable[key] === "string" && viTable[key].trim().length > 0,
    `UI_STRINGS.vi missing non-empty new key "${key}"`
  );
}

if (failures.length > 0) {
  console.error(`FAIL static UI check (${failures.length} failure${failures.length === 1 ? "" : "s"}):`);
  for (const failure of failures) console.error(`  - ${failure}`);
  process.exit(1);
}

console.log("PASS static UI check");
process.exit(0);
