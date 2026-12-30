# Hướng dẫn bản địa hóa (i18n) — Aether

Tài liệu thực hành về cơ chế chuyển ngôn ngữ Việt/Anh, cấu trúc dữ liệu bắt buộc và quy trình kiểm tra bản địa hóa cho Aether. Toàn bộ chuỗi UI và mô tả mô phỏng nằm trong các ES module thuần ở `web/`, không cần bước build.

## 1. Cơ chế chuyển ngôn ngữ

- **Mặc định**: `vi` (`let currentLang = "vi"` trong `web/i18n.js`; giá trị không hợp lệ luôn quay về `"vi"`).
- **Thứ tự chọn ngôn ngữ ban đầu** (`readInitialLang()`):
  1. Query URL `?lang=vi` hoặc `?lang=en` (không phân biệt hoa thường, phải thuộc `LANGS = ["vi", "en"]`).
  2. `localStorage["aether-lang"]` (hằng `LANG_KEY = "aether-lang"`).
  3. Dự phòng `"vi"`.
- **Lưu & đổi runtime**:
  - `setLang(lang, persist = true)` chuẩn hóa mã ngôn ngữ, gán `document.documentElement.lang` và ghi `localStorage["aether-lang"]` khi `persist` đúng.
  - `toggleLang()` đảo giữa `vi` ↔ `en` qua `setLang`.
  - Nút `#lang-toggle-btn` ở thanh trên cùng (`web/index.html`) gọi `toggleLang(); applyLanguage();`. Nhãn nút hiển thị mã ngôn ngữ *kế tiếp* viết hoa (`EN` khi đang `vi`, `VI` khi đang `en`); `aria-label` lấy từ `langToggleToEn` / `langToggleToVi`.
- **Gỡ lỗi trong console**: `window.__aether.lang`, `setLang(lang)`, `toggleLang()`, `getExplanation()`.

## 2. Hàm cốt lõi (`web/i18n.js`)

| Hàm / hằng | Vai trò |
|---|---|
| `LANGS` | Danh sách mã hỗ trợ: `["vi", "en"]`. |
| `getLang()`, `setLang()`, `toggleLang()` | Đọc/ghi/chuyển ngôn ngữ hiện tại. |
| `t(key, vars)` | Tra khóa phẳng trong `UI_STRINGS[currentLang]`, dự phòng `UI_STRINGS.en`, cuối cùng trả lại `key`. Nội suy `{ten}` bằng `vars` (dấu `$` giữ nguyên). |
| `tShortcut(action)` | Tra `shortcuts[action]` theo ngôn ngữ hiện tại → `en` → trả lại `action`. |
| `translateMetric(label, lang)` | Tra `metrics[label]` theo `lang` → `en` → chuỗi gốc. |
| `getSimTranslation(id)` | Trả về `SIM_TRANSLATIONS[id]` thô hoặc `{}`. |
| `getSimText(meta, lang)` | Với `vi`: lấy `name_vi`, `category_vi`, `desc_vi`, `explain_vi` (dự phòng `explain_en`), `controls_vi`, `options_vi`, `presets_vi` (tên/lĩnh vực/mô tả dự phòng về `meta`). Với `en`: lấy `meta.name`, `meta.category`, `meta.description`, `explain_en`; `controls`/`options`/`presets` để rỗng vì nhãn tiếng Anh đến từ metadata WASM. |
| `getSimSearchHaystack(meta)` | Ghép `meta.name`, `meta.category`, `meta.id`, `name_vi`, `category_vi`, `desc_vi` (chữ thường) để tìm kiếm chạy được bằng cả hai ngôn ngữ. |
| `getTranslationCoverage(metaList)` | Trả về danh sách ID thiếu một trong `name_vi`, `explain_vi`, `controls_vi`, `presets_vi`. |

## 3. Trường bắt buộc cho từng mô phỏng (`SIM_TRANSLATIONS`)

`SIM_TRANSLATIONS` là object theo `id` mô phỏng, ghép bằng `Object.assign` từ `SIM_TRANSLATIONS_1..6` (`web/i18n_sims_1.js` … `web/i18n_sims_6.js`) và `SLIME_MOLD_I18N` (cho `slime_mold`) trong `web/i18n.js`.

Mỗi mục theo `id` phải có đủ các trường sau (kiểm bởi `tests/i18n_check.mjs`):

- `name_vi`: chuỗi không rỗng — tên mô phỏng tiếng Việt.
- `category_vi`: chuỗi không rỗng — lĩnh vực tiếng Việt.
- `desc_vi`: chuỗi không rỗng — mô tả ngắn một dòng.
- `explain_vi`: chuỗi tiếng Việt **tối thiểu 100 ký tự**; dùng `\n\n` để ngăn đoạn (`renderExplanation()` tách theo `/\n\n+/` thành từng thẻ `<p>` trong `#sim-explanation`).
- `explain_en`: chuỗi tiếng Anh **tối thiểu 50 ký tự** (bắt buộc cho mọi mô phỏng).
- `controls_vi`: object `{ paramKey: "Nhãn tiếng Việt" }` — phải có khóa cho **mọi** control không phải `type === "button"` trong `meta.controls`.
- `presets_vi`: object `{ presetId: "Tên preset tiếng Việt" }` — phải có mục cho **mọi** preset trong `meta.presets`.
- `options_vi`: object `{ paramKey: { optionValue: "Nhãn tiếng Việt" } }` — bắt buộc với **mọi** control `type === "select"`; mỗi giá trị option trong `control.options` phải có nhãn không rỗng. Có thể để `{}` nếu mô phỏng không có control `select`.

Riêng `slime_mold`: `explain_vi` phải chứa `"Physarum"` và ít nhất 3 trong các từ khóa `Tero`, `Jones`, `shuttle`, `con ch`, `quen`, `dự đoán`, `mạch`.

Khi thêm mô phỏng mới:
1. Thêm mục vào một trong `web/i18n_sims_1.js` … `web/i18n_sims_6.js` (hoặc `SLIME_MOLD_I18N` trong `web/i18n.js`) theo đúng `id` từ metadata WASM.
2. Nếu tạo file `web/i18n_sims_N.js` mới: import trong `web/i18n.js`, gộp vào `Object.assign` của `SIM_TRANSLATIONS`, và thêm vào `ASSETS` trong `web/sw.js` (tăng `CACHE`).

## 4. `UI_STRINGS` và nguyên tắc đồng bộ khóa

`UI_STRINGS` (`web/i18n_ui.js`) gồm `{ en: {...}, vi: {...} }`. Mỗi bảng chứa khóa chuỗi phẳng (`explanationTitle`, `searchPlaceholder`, `toastExportedState`, …) cùng hai map lồng nhau: `shortcuts` và `metrics`.

- **Đồng bộ khóa tuyệt đối**: tập khóa của `UI_STRINGS.vi` và `UI_STRINGS.en` phải khớp nhau 100% (không thiếu ở `vi`, không thừa ở `en`).
- **Khóa UI bắt buộc**: `brandSub`, `simulation`, `presets`, `parameters`, `telemetry`, `explanationTitle`, `helpTitle`, `langToggleLabel`, `searchPlaceholder`, `export`, `labNotebook`, `creditRemaining`, `shortcuts`, `metrics`.
- **Nội suy placeholder**: dùng cú pháp `{ten}` (ví dụ `creditRemaining: "${usd} · {hours}h left"` / `"${usd} · còn {hours}h"`). Không để sót dấu `{}` sau khi thay.
- **Phím tắt (`shortcuts`)**: khóa là tên hành động tiếng Anh trong `HELP_SHORTCUTS` (`web/app.js`), ví dụ `"Play / pause"`, `"Reset"`, `"Toggle language"`, `"Close overlay"`. Cả hai ngôn ngữ cần **≥ 12** hành động, phải có `"Toggle language"`, và mọi khóa `shortcuts` của `en` phải có mặt trong `vi` (`tShortcut()` dự phòng về `en`).
- **Chỉ số (`metrics`)**: ánh xạ nhãn chỉ số tiếng Anh từ WASM sang bản địa hóa (`"Trail Mass": "Khối lượng vết"`, `"Steps": "Bước"`, …). Thiếu khóa sẽ hiển thị nguyên nhãn tiếng Anh gốc.
- **Chuỗi tĩnh trong DOM**: `web/index.html` gắn `data-i18n` (textContent), `data-i18n-title` (title), `data-i18n-aria` (aria-label); `applyStaticI18n()` và `applyLanguage()` trong `web/app.js` áp dụng khi đổi ngôn ngữ và làm mới danh sách mô phỏng, preset, control, chỉ số, đồ thị và lớp trợ giúp.

## 5. Thêm ngôn ngữ mới (ngoài `vi` / `en`)

1. Thêm mã ngôn ngữ vào `LANGS` trong `web/i18n.js` (và cập nhật `readInitialLang()` / `setLang()` nếu cần).
2. Thêm bảng ngôn ngữ tương ứng vào `UI_STRINGS` trong `web/i18n_ui.js` với đủ khóa phẳng, `shortcuts`, `metrics`.
3. Mở rộng `getSimText()` (hiện rẽ nhánh `lang === "vi"` và tiếng Anh), `toggleLang()` (hiện đảo `vi` ↔ `en`) và cập nhật logic nhãn/aria của `#lang-toggle-btn` trong `applyStaticI18n()`.
4. Thêm các trường bản dịch vào từng mục `SIM_TRANSLATIONS` (ví dụ `name_<lang>`, `explain_<lang>`, `controls_<lang>`, …) và cập nhật `getSimSearchHaystack()` / `getTranslationCoverage()` / test tương ứng.

## 6. Chạy kiểm tra bản địa hóa

Chạy từ thư mục gốc repo (cần Node 22+ ESM):

- `node tests/i18n_check.mjs` — kiểm tra metadata WASM (`web/aether_core.wasm`, ≥ 89 mô phỏng, 21 ID bắt buộc), đủ trường từng mô phỏng, độ dài `explain_vi`/`explain_en`, `controls_vi`/`presets_vi`/`options_vi`, quy tắc riêng `slime_mold`, đồng bộ khóa `UI_STRINGS`, `shortcuts`, nội suy `creditRemaining`, và `getSimText(meta, "vi").explanation`.
- `node tests/i18n_logic.mjs` — kiểm tra logic `web/i18n.js` / `web/i18n_ui.js` với stub trình duyệt (mặc định `vi`, `t()`, `tShortcut()`, `translateMetric()`, `getSimText()`, `getSimSearchHaystack()`, `getTranslationCoverage()`, `toggleLang()` và lưu `aether-lang`).
- `node tests/ui_e2e.mjs` hoặc `pwsh tools/check-all.ps1 -Ui` — smoke đầu-cuối: nút đổi ngôn ngữ, `document.documentElement.lang === "vi"`, nội dung `#sim-explanation` theo `vi`/`en`.

## 7. Danh sách tệp liên quan

- `web/i18n.js` — runtime, `t()`, `getSimText()`, `translateMetric()`, `SIM_TRANSLATIONS`, `SLIME_MOLD_I18N`.
- `web/i18n_ui.js` — `UI_STRINGS` (`en`, `vi`, `shortcuts`, `metrics`).
- `web/i18n_sims_1.js` … `web/i18n_sims_6.js` — bản dịch từng mô phỏng.
- `web/app.js` — `applyStaticI18n()`, `applyLanguage()`, `renderExplanation()`, gắn sự kiện `#lang-toggle-btn`, `HELP_SHORTCUTS`.
- `web/index.html` — `html lang="vi"`, thuộc tính `data-i18n*`, `#lang-toggle-btn`, `#explanation-panel` / `#sim-explanation`.
- `web/sw.js` — danh sách `ASSETS` của service worker (`i18n*.js`).
- `tests/i18n_check.mjs`, `tests/i18n_logic.mjs`, `tests/ui_e2e.mjs` — kiểm tra bản địa hóa.
