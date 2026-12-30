import { readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const webDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "web");
const readWeb = (name) => readFile(path.join(webDir, name), "utf8");

const [indexHtml, appJs, swJs, i18nJs, manifestRaw] = await Promise.all([
  readWeb("index.html"),
  readWeb("app.js"),
  readWeb("sw.js"),
  readWeb("i18n.js"),
  readWeb("manifest.webmanifest"),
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
  [...indexHtml.matchAll(/\bdata-i18n(?:-title|-aria)?=["']([^"']+)["']/g)].map((m) => m[1])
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
];
for (const [label, pattern] of appJsChecks) {
  check(pattern.test(appJs), `app.js missing reference to ${label}`);
}

// 4. sw.js CACHE prefix and required precached ASSETS
const cacheMatch = swJs.match(/\bconst\s+CACHE\s*=\s*["']([^"']+)["']/);
check(Boolean(cacheMatch), "sw.js missing CACHE declaration");
if (cacheMatch) {
  check(cacheMatch[1].startsWith("aether-"), `sw.js CACHE "${cacheMatch[1]}" does not start with "aether-"`);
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

if (failures.length > 0) {
  console.error(`FAIL static UI check (${failures.length} failure${failures.length === 1 ? "" : "s"}):`);
  for (const failure of failures) console.error(`  - ${failure}`);
  process.exit(1);
}

console.log("PASS static UI check");
process.exit(0);
