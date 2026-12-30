# Localization / Đa ngôn ngữ

Aether's UI and simulation descriptions are bilingual (Vietnamese `vi` default, English `en`), implemented as plain ES modules under `web/` with no build step.

Giao diện và phần mô tả mô phỏng của Aether hỗ trợ song ngữ (Tiếng Việt `vi` mặc định, Tiếng Anh `en`), viết bằng ES module thuần trong `web/`, không cần bước build.

---

## English

### Runtime behavior

- **Default language**: `vi`. The module starts with `let currentLang = "vi"` and falls back to `"vi"` whenever nothing valid is found.
- **Initial language resolution** (`readInitialLang()` in `web/i18n.js`):
  1. URL query `?lang=en` or `?lang=vi` (case-insensitive; must be in `LANGS = ["vi", "en"]`).
  2. `localStorage["aether-lang"]` (key constant `LANG_KEY = "aether-lang"`).
  3. Fallback `"vi"`.
- **Document language**: `setLang()` and module init set `document.documentElement.lang` to the active code (wrapped in `try/catch` for non-DOM environments).
- **Toggle button**: `#lang-toggle-btn` in `web/index.html` (top bar). On click, `wireEvents()` in `web/app.js` runs `toggleLang(); applyLanguage();`. The button text shows the *next* language code uppercased (`EN` while in `vi`, `VI` while in `en`), with `aria-label` from `langToggleToEn` / `langToggleToVi`.
- **Debug API**: `window.__aether.lang` (getter), `setLang(lang)`, `toggleLang()`, and `getExplanation()` (returns `#sim-explanation` text).

### Core functions (`web/i18n.js`)

| Export | Purpose |
|---|---|
| `LANGS` | Supported codes: `["vi", "en"]`. |
| `getLang()` / `setLang(lang, persist = true)` / `toggleLang()` | Read/update active language; `setLang` persists to `localStorage` when `persist` is true and coerces unknown values to `"vi"`. |
| `t(key, vars)` | Looks up a flat UI key in `UI_STRINGS[currentLang]`, falls back to `UI_STRINGS.en`, then returns `key` itself. Replaces `{name}` placeholders from `vars` (e.g. `t("creditRemaining", { usd, hours })`; `$` is literal). |
| `tShortcut(action)` | Looks up `shortcuts[action]` in current language then `en`, else returns `action`. |
| `translateMetric(label, lang = currentLang)` | Maps a metric label via `UI_STRINGS[lang].metrics[label]`, falling back to `en`, then the original string. |
| `getSimTranslation(id)` | Returns the raw `SIM_TRANSLATIONS[id]` object or `{}`. |
| `getSimText(meta, lang = currentLang)` | Resolves simulation text. For `vi`: `name` (`name_vi` → `meta.name`), `category` (`category_vi` → `meta.category`), `description` (`desc_vi` → `meta.description`), `explanation` (`explain_vi` → `explain_en`), plus `controls`, `options`, `presets` from `controls_vi`, `options_vi`, `presets_vi`. For `en`: `meta.name`, `meta.category`, `meta.description`, `explain_en`, and empty `controls`/`options`/`presets` (English labels come from the WASM metadata). |
| `getSimSearchHaystack(meta)` | Joins `meta.name`, `meta.category`, `meta.id`, `name_vi`, `category_vi`, `desc_vi` (lowercased) for sidebar search, so search works in both languages. |
| `getTranslationCoverage(metaList)` | Returns IDs missing any of `name_vi`, `explain_vi`, `controls_vi`, `presets_vi`. |

### Schemas

**`UI_STRINGS`** (`web/i18n_ui.js`): `{ en: {...}, vi: {...} }`. Each language object holds flat string keys (e.g. `explanationTitle`, `searchPlaceholder`, `toastExportedState`) plus two nested maps:
- `shortcuts`: keys are the English action names from `HELP_SHORTCUTS` in `web/app.js` (e.g. `"Play / pause"`, `"Reset"`).
- `metrics`: metric label → localized label (e.g. `"Trail Mass": "Khối lượng vết"`).

Placeholders use `{var}` syntax (e.g. `initFailedTitle: "Failed to initialize {name}"`). Static DOM strings in `web/index.html` use `data-i18n` (textContent), `data-i18n-title` (title), and `data-i18n-aria` (aria-label), applied by `applyStaticI18n()`.

**`SIM_TRANSLATIONS`** (`web/i18n.js`): object keyed by simulation `id`, assembled with `Object.assign` from `SIM_TRANSLATIONS_1..6` (`web/i18n_sims_1.js` … `i18n_sims_6.js`) plus the inline `SLIME_MOLD_I18N` entry for `slime_mold`. Each entry may contain:
- `name_vi`, `category_vi`, `desc_vi` — Vietnamese name, category, one-line description.
- `explain_vi` — Vietnamese long-form explanation (paragraphs separated by `\n\n`).
- `explain_en` — English explanation.
- `controls_vi` — `{ paramKey: "Vietnamese label" }`.
- `options_vi` — `{ paramKey: { optionValue: "Vietnamese label" } }` for `select` controls.
- `presets_vi` — `{ presetId: "Vietnamese preset name" }`.

### "Hiện tượng & Giải thích" panel

In `web/index.html` the right rail contains `section#explanation-panel.explanation-block` with a title carrying `data-i18n="explanationTitle"` (`Hiện tượng & Giải thích` / `Phenomenon & Explanation`) and `div#sim-explanation[aria-live="polite"]`. `renderExplanation()` in `web/app.js`:
1. If no simulation is selected, shows `t("explanationEmpty")`.
2. Otherwise takes `simText(currentMeta).explanation` (falling back to `t("explanationEmpty")`).
3. Splits the text on `/\n\n+/` and replaces children with one `<p>` per paragraph.

It is called from `selectSim()` and `applyLanguage()`. `applyLanguage()` also refreshes static labels, sidebar list, sim select options, category/description, presets, controls, metric labels, plot header, export/notebook buttons, and help overlay.

### Adding a new simulation translation

1. Add an entry keyed by the simulation `id` to one of `web/i18n_sims_1.js` … `web/i18n_sims_6.js` (or `SLIME_MOLD_I18N` in `web/i18n.js`), following the schema above. Use `\n\n` between paragraphs in `explain_vi` / `explain_en`.
2. Cover at minimum `name_vi`, `category_vi`, `desc_vi`, `explain_vi`, `explain_en`, `controls_vi`, `options_vi` (for every `select` control), and `presets_vi`.
3. If you add a new `i18n_sims_N.js` file, import it in `web/i18n.js`, merge it into `SIM_TRANSLATIONS`, and add it to `ASSETS` in `web/sw.js` (bump `CACHE`).

### Adding a new language

1. Add the code to `LANGS` in `web/i18n.js`.
2. Add a matching language table to `UI_STRINGS` in `web/i18n_ui.js`.
3. Extend `getSimText()` (it currently branches on `lang === "vi"` vs English), `setLang()` (fallback `"vi"`), and `toggleLang()` (currently toggles `vi` ↔ `en`). Missing keys fall back to `en` in `t()`, `tShortcut()`, and `translateMetric()`.
4. Add fields to `SIM_TRANSLATIONS` entries and update `#lang-toggle-btn` label/aria logic in `applyStaticI18n()`.

### Running checks

- Localization check: `node tests/i18n_check.mjs` from the repository root.
- End-to-end smoke check (language toggle, `document.documentElement.lang === "vi"`, `#sim-explanation` content in `vi`/`en`): `node tests/ui_e2e.mjs`, or `pwsh tools/check-all.ps1 -Ui`.

### File list

- `web/i18n.js` — runtime, `t()`, `getSimText()`, `translateMetric()`, `SIM_TRANSLATIONS` assembly.
- `web/i18n_ui.js` — `UI_STRINGS` (`en`, `vi`, `shortcuts`, `metrics`).
- `web/i18n_sims_1.js` … `web/i18n_sims_6.js` — per-simulation translations.
- `web/app.js` — `applyStaticI18n()`, `applyLanguage()`, `renderExplanation()`, `#lang-toggle-btn` wiring.
- `web/index.html` — `html lang="vi"`, `data-i18n*` attributes, `#lang-toggle-btn`, `#explanation-panel` / `#sim-explanation`.
- `web/sw.js` — service worker asset list (`i18n*.js`).
- `tests/i18n_check.mjs`, `tests/ui_e2e.mjs` — localization checks.

---

## Tiếng Việt

### Hành vi lúc chạy

- **Ngôn ngữ mặc định**: `vi`. Biến `currentLang` khởi tạo `"vi"` và mọi giá trị không hợp lệ đều quay về `"vi"`.
- **Thứ tự chọn ngôn ngữ ban đầu** (`readInitialLang()` trong `web/i18n.js`):
  1. Query URL `?lang=en` hoặc `?lang=vi` (không phân biệt hoa thường, phải nằm trong `LANGS = ["vi", "en"]`).
  2. `localStorage["aether-lang"]` (hằng `LANG_KEY = "aether-lang"`).
  3. Mặc định `"vi"`.
- **Thuộc tính ngôn ngữ tài liệu**: `setLang()` và lúc khởi tạo gán `document.documentElement.lang` theo mã đang dùng.
- **Nút chuyển ngôn ngữ**: `#lang-toggle-btn` ở thanh trên cùng (`web/index.html`). Khi bấm, `wireEvents()` trong `web/app.js` gọi `toggleLang(); applyLanguage();`. Nhãn nút hiển thị mã ngôn ngữ *kế tiếp* viết hoa (`EN` khi đang `vi`, `VI` khi đang `en`), `aria-label` lấy từ `langToggleToEn` / `langToggleToVi`.
- **API gỡ lỗi**: `window.__aether.lang`, `setLang(lang)`, `toggleLang()`, `getExplanation()`.

### Hàm cốt lõi (`web/i18n.js`)

| Hàm | Vai trò |
|---|---|
| `LANGS` | Danh sách mã hỗ trợ: `["vi", "en"]`. |
| `getLang()` / `setLang(lang, persist = true)` / `toggleLang()` | Đọc/đổi ngôn ngữ hiện tại; `setLang` lưu vào `localStorage` khi `persist` đúng và ép giá trị lạ về `"vi"`. |
| `t(key, vars)` | Tra khóa UI phẳng trong `UI_STRINGS[currentLang]`, dự phòng `UI_STRINGS.en`, cuối cùng trả lại chính `key`. Thay `{tên}` bằng giá trị trong `vars` (ví dụ `t("creditRemaining", { usd, hours })`; dấu `$` giữ nguyên). |
| `tShortcut(action)` | Tra `shortcuts[action]` theo ngôn ngữ hiện tại rồi `en`, nếu không có trả lại `action`. |
| `translateMetric(label, lang = currentLang)` | Dịch nhãn chỉ số qua `UI_STRINGS[lang].metrics[label]`, dự phòng `en`, rồi trả chuỗi gốc. |
| `getSimTranslation(id)` | Trả về object thô `SIM_TRANSLATIONS[id]` hoặc `{}`. |
| `getSimText(meta, lang = currentLang)` | Lấy văn bản mô phỏng. Với `vi`: `name` (`name_vi` → `meta.name`), `category` (`category_vi` → `meta.category`), `description` (`desc_vi` → `meta.description`), `explanation` (`explain_vi` → `explain_en`), cùng `controls`, `options`, `presets` từ `controls_vi`, `options_vi`, `presets_vi`. Với `en`: dùng `meta.name`, `meta.category`, `meta.description`, `explain_en`, còn `controls`/`options`/`presets` rỗng (nhãn tiếng Anh lấy từ metadata WASM). |
| `getSimSearchHaystack(meta)` | Ghép `meta.name`, `meta.category`, `meta.id`, `name_vi`, `category_vi`, `desc_vi` (chữ thường) để tìm kiếm ở cột trái hoạt động bằng cả hai ngôn ngữ. |
| `getTranslationCoverage(metaList)` | Trả về các ID thiếu một trong `name_vi`, `explain_vi`, `controls_vi`, `presets_vi`. |

### Cấu trúc dữ liệu

**`UI_STRINGS`** (`web/i18n_ui.js`): `{ en: {...}, vi: {...} }`. Mỗi ngôn ngữ gồm các khóa chuỗi phẳng (`explanationTitle`, `searchPlaceholder`, `toastExportedState`, …) và hai map lồng nhau:
- `shortcuts`: khóa là tên hành động tiếng Anh trong `HELP_SHORTCUTS` (`web/app.js`).
- `metrics`: nhãn chỉ số → nhãn bản địa hóa.

Chỗ trống dùng cú pháp `{biến}`. Chuỗi tĩnh trong `web/index.html` dùng `data-i18n` (textContent), `data-i18n-title` (title), `data-i18n-aria` (aria-label), được áp dụng bởi `applyStaticI18n()`.

**`SIM_TRANSLATIONS`** (`web/i18n.js`): object theo `id` mô phỏng, ghép bằng `Object.assign` từ `SIM_TRANSLATIONS_1..6` (`web/i18n_sims_1.js` … `i18n_sims_6.js`) và `SLIME_MOLD_I18N` cho `slime_mold`. Mỗi mục gồm:
- `name_vi`, `category_vi`, `desc_vi` — tên, lĩnh vực, mô tả ngắn tiếng Việt.
- `explain_vi` — giải thích dài tiếng Việt (các đoạn cách nhau bởi `\n\n`).
- `explain_en` — giải thích tiếng Anh.
- `controls_vi` — `{ khóaThamSố: "nhãn tiếng Việt" }`.
- `options_vi` — `{ khóaThamSố: { giáTrịLựaChọn: "nhãn tiếng Việt" } }` cho điều khiển `select`.
- `presets_vi` — `{ idPreset: "tên preset tiếng Việt" }`.

### Bảng "Hiện tượng & Giải thích"

Trong `web/index.html`, cột phải có `section#explanation-panel.explanation-block` với tiêu đề `data-i18n="explanationTitle"` (`Hiện tượng & Giải thích` / `Phenomenon & Explanation`) và `div#sim-explanation[aria-live="polite"]`. `renderExplanation()` trong `web/app.js`:
1. Nếu chưa chọn mô phỏng, hiện `t("explanationEmpty")`.
2. Ngược lại lấy `simText(currentMeta).explanation` (dự phòng `t("explanationEmpty")`).
3. Tách theo `/\n\n+/` và thay nội dung bằng các thẻ `<p>`.

Hàm được gọi trong `selectSim()` và `applyLanguage()`. `applyLanguage()` cũng làm mới nhãn tĩnh, danh sách mô phỏng, option chọn mô phỏng, lĩnh vực/mô tả, preset, điều khiển, nhãn chỉ số, tiêu đề đồ thị, nút xuất/sổ thí nghiệm và lớp trợ giúp.

### Thêm bản dịch cho mô phỏng mới

1. Thêm mục theo `id` mô phỏng vào một trong `web/i18n_sims_1.js` … `web/i18n_sims_6.js` (hoặc `SLIME_MOLD_I18N` trong `web/i18n.js`). Ngăn đoạn bằng `\n\n` trong `explain_vi` / `explain_en`.
2. Tối thiểu phải có `name_vi`, `category_vi`, `desc_vi`, `explain_vi`, `explain_en`, `controls_vi`, `options_vi` (cho mọi điều khiển `select`) và `presets_vi`.
3. Nếu tạo file `i18n_sims_N.js` mới, import trong `web/i18n.js`, gộp vào `SIM_TRANSLATIONS`, và thêm vào `ASSETS` trong `web/sw.js` (tăng `CACHE`).

### Thêm ngôn ngữ mới

1. Thêm mã vào `LANGS` trong `web/i18n.js`.
2. Thêm bảng ngôn ngữ tương ứng vào `UI_STRINGS` trong `web/i18n_ui.js`.
3. Mở rộng `getSimText()` (hiện rẽ nhánh `lang === "vi"` / tiếng Anh), `setLang()` (mặc định `"vi"`), `toggleLang()` (hiện chỉ đảo `vi` ↔ `en`). Khóa thiếu tự dự phòng `en` ở `t()`, `tShortcut()`, `translateMetric()`.
4. Thêm trường vào các mục `SIM_TRANSLATIONS` và cập nhật logic nhãn/aria của `#lang-toggle-btn` trong `applyStaticI18n()`.

### Chạy kiểm tra

- Kiểm tra bản địa hóa: `node tests/i18n_check.mjs` từ thư mục gốc repo.
- Kiểm tra smoke đầu-cuối (nút đổi ngôn ngữ, `document.documentElement.lang === "vi"`, nội dung `#sim-explanation` theo `vi`/`en`): `node tests/ui_e2e.mjs` hoặc `pwsh tools/check-all.ps1 -Ui`.

### Danh sách tệp

- `web/i18n.js` — runtime, `t()`, `getSimText()`, `translateMetric()`, ghép `SIM_TRANSLATIONS`.
- `web/i18n_ui.js` — `UI_STRINGS` (`en`, `vi`, `shortcuts`, `metrics`).
- `web/i18n_sims_1.js` … `web/i18n_sims_6.js` — bản dịch từng mô phỏng.
- `web/app.js` — `applyStaticI18n()`, `applyLanguage()`, `renderExplanation()`, gắn sự kiện `#lang-toggle-btn`.
- `web/index.html` — `html lang="vi"`, thuộc tính `data-i18n*`, `#lang-toggle-btn`, `#explanation-panel` / `#sim-explanation`.
- `web/sw.js` — danh sách asset của service worker (`i18n*.js`).
- `tests/i18n_check.mjs`, `tests/ui_e2e.mjs` — kiểm tra bản địa hóa.
