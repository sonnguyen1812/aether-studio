# Kiến trúc i18n của Aether (Tiếng Việt mặc định)

Tài liệu này giải thích cơ chế đa ngôn ngữ `vi`/`en` trong Aether: kiến trúc runtime, cấu trúc dữ liệu dịch, panel "Hiện tượng & Giải thích", quy trình thêm bản dịch cho mô phỏng mới và cách chạy kiểm tra `tests/i18n_check.mjs`. Toàn bộ i18n là ES module thuần trong `web/`, không có bước build.

## 1. Kiến trúc runtime (`web/i18n.js`)

- **Ngôn ngữ mặc định**: `vi`. Biến `let currentLang = "vi"` và mọi giá trị không hợp lệ đều rơi về `"vi"`.
- **Danh sách hỗ trợ**: `export const LANGS = ["vi", "en"]`.
- **Thứ tự xác định ngôn ngữ ban đầu** (`readInitialLang()`):
  1. Query URL `?lang=en` hoặc `?lang=vi` — không phân biệt hoa thường, phải nằm trong `LANGS`.
  2. `localStorage["aether-lang"]` (hằng `LANG_KEY = "aether-lang"`).
  3. Mặc định `"vi"`.
- **Thuộc tính tài liệu**: lúc nạp module và mỗi lần gọi `setLang()`, `document.documentElement.lang` được gán theo mã ngôn ngữ hiện tại (bọc `try/catch` cho môi trường không có DOM).
- **Nút VI/EN (`#lang-toggle-btn`)**: nằm ở thanh trên cùng (`web/index.html`). Khi bấm, `wireEvents()` trong `web/app.js` gọi `toggleLang(); applyLanguage();`. Nhãn nút hiển thị mã ngôn ngữ *kế tiếp* viết hoa (`EN` khi đang `vi`, `VI` khi đang `en`); `aria-label` lấy từ `langToggleToEn` / `langToggleToVi` (còn `title`/`aria-label` tĩnh ban đầu dùng `langToggleLabel`).
- **Phím tắt `L`**: trong `wireEvents()` (`web/app.js`), `keydown` bắt `e.key === "l" || e.key === "L"` để gọi `toggleLang(); applyLanguage();`. Phím tắt bị bỏ qua khi focus đang ở `INPUT`/`SELECT`/`TEXTAREA` hoặc có `Ctrl`/`Meta`/`Alt`.
- **API gỡ lỗi**: `window.__aether.lang` (getter), `setLang(l)`, `toggleLang()`, `getExplanation()` (trả về `textContent` của `#sim-explanation`).

### Hàm cốt lõi (`web/i18n.js`)

| Export | Vai trò |
|---|---|
| `LANGS` | `["vi", "en"]`. |
| `getLang()` / `setLang(lang, persist = true)` / `toggleLang()` | Đọc/đổi ngôn ngữ; `setLang` ép giá trị lạ về `"vi"`, cập nhật `document.documentElement.lang`, và ghi `localStorage` khi `persist` đúng. |
| `t(key, vars)` | Tra khóa phẳng trong `UI_STRINGS[currentLang]`, dự phòng `UI_STRINGS.en`, cuối cùng trả chính `key`. Thay `{tên}` bằng `vars` (ví dụ `t("creditRemaining", { usd, hours })`; `$` giữ nguyên). |
| `tShortcut(action)` | Tra `shortcuts[action]` theo ngôn ngữ hiện tại → `en` → `action`. |
| `translateMetric(label, lang = currentLang)` | Tra `metrics[label]` theo `lang` → `en` → chuỗi gốc. |
| `getSimTranslation(id)` | Trả object thô `SIM_TRANSLATIONS[id]` hoặc `{}`. |
| `getSimText(meta, lang = currentLang)` | Với `vi`: `name_vi`→`meta.name`, `category_vi`→`meta.category`, `desc_vi`→`meta.description`, `explain_vi`→`explain_en`, cùng `controls`/`options`/`presets` từ `controls_vi`/`options_vi`/`presets_vi`. Với `en`: dùng `meta.name/category/description`, `explain_en`, còn `controls`/`options`/`presets` là `{}` (nhãn tiếng Anh lấy từ metadata WASM). |
| `getSimSearchHaystack(meta)` | Ghép `meta.name`, `meta.category`, `meta.id`, `name_vi`, `category_vi`, `desc_vi` (chữ thường) để tìm kiếm cột trái hoạt động bằng cả hai ngôn ngữ. |
| `getTranslationCoverage(metaList)` | Trả mảng ID mô phỏng thiếu một trong `name_vi`, `explain_vi`, `controls_vi`, `presets_vi`. |

## 2. Cấu trúc dữ liệu

### `UI_STRINGS` (`web/i18n_ui.js`)
- Dạng `{ en: {...}, vi: {...} }`; mỗi bảng gồm các khóa chuỗi phẳng (`brandSub`, `explanationTitle`, `searchPlaceholder`, `toastExportedState`, …) và hai map lồng nhau:
  - `shortcuts`: khóa là tên hành động tiếng Anh trong `HELP_SHORTCUTS` (`web/app.js`), ví dụ `"Play / pause"`, `"Toggle language"`.
  - `metrics`: nhãn chỉ số → nhãn bản địa hóa, ví dụ `"Trail Mass": "Khối lượng vết"`.
- Chỗ trống dùng cú pháp `{biến}`. Chuỗi tĩnh trong `web/index.html` đánh dấu bằng `data-i18n` (`textContent`), `data-i18n-title` (`title`), `data-i18n-aria` (`aria-label`), được `applyStaticI18n()` trong `web/app.js` áp dụng.
- `applyLanguage()` làm mới toàn bộ UI động: nhãn nút, ô tìm kiếm, nút yêu thích/giao diện, nút xuất/sổ thí nghiệm, danh sách và hộp chọn mô phỏng, lĩnh vực/mô tả, preset, control, bảng chỉ số, tiêu đề đồ thị và panel giải thích.
- Lưu ý: trong object literal JS, khóa trùng tên sẽ bị khóa sau ghi đè (hiện `UI_STRINGS.vi` có `initFailedTitle`/`initFailedDetail` lặp lại) — không khai báo trùng khóa.

### `SIM_TRANSLATIONS` (`web/i18n.js`)
- Object khóa theo `id` mô phỏng, ghép bằng `Object.assign` từ `SIM_TRANSLATIONS_1..6` (`web/i18n_sims_1.js` … `web/i18n_sims_6.js`) và mục inline `SLIME_MOLD_I18N` cho `slime_mold`.
- Mỗi mục có thể gồm:
  - `name_vi`, `category_vi`, `desc_vi` — tên, lĩnh vực, mô tả ngắn tiếng Việt.
  - `explain_vi` — giải thích dài tiếng Việt (các đoạn cách nhau `\n\n`).
  - `explain_en` — giải thích dài tiếng Anh (cũng dùng `\n\n`).
  - `controls_vi` — `{ paramKey: "nhãn tiếng Việt" }` cho control `range`, `toggle`, `select`.
  - `options_vi` — `{ paramKey: { optionValue: "nhãn tiếng Việt" } }` cho control `select`.
  - `presets_vi` — `{ presetId: "tên preset tiếng Việt" }`.

## 3. Panel "Hiện tượng & Giải thích"

- Markup trong `web/index.html` (cột phải): `section#explanation-panel.explanation-block` chứa `.block-title[data-i18n="explanationTitle"]` (`Hiện tượng & Giải thích` / `Phenomenon & Explanation`) và `div#sim-explanation[aria-live="polite"]`.
- `renderExplanation()` trong `web/app.js`:
  1. Nếu chưa có `currentMeta`, gán `#sim-explanation` bằng `t("explanationEmpty")`.
  2. Nếu có, lấy `simText(currentMeta).explanation || t("explanationEmpty")`.
  3. Tách chuỗi theo `/\n\n+/`, tạo mỗi đoạn một thẻ `<p>` (đã `trim()`) và gán bằng `replaceChildren()`.
- Hàm được gọi trong `selectSim()` và `applyLanguage()`. Các nhãn khác cũng dùng bản dịch tương ứng: `renderControls()` lấy `controls[key] || c.label` và với `select` lấy `options[key][opt.value] || opt.label`; `renderPresets()` lấy `presets[p.id] || p.name`.

## 4. Quy trình thêm bản dịch cho mô phỏng mới

1. Thêm một mục khóa theo `id` mô phỏng vào một trong `web/i18n_sims_1.js` … `web/i18n_sims_6.js` (hoặc `SLIME_MOLD_I18N` trong `web/i18n.js`). Dùng `\n\n` giữa các đoạn trong `explain_vi` và `explain_en`.
2. Điền tối thiểu:
   - `name_vi`, `category_vi`, `desc_vi` (chuỗi không rỗng).
   - `explain_vi` (≥ 100 ký tự), `explain_en` (≥ 50 ký tự).
   - `controls_vi`: phủ **mọi** control không phải `type: "button"` trong metadata WASM của mô phỏng.
   - `options_vi`: với **mọi** control `type: "select"`, có map theo `paramKey` và phủ **mọi** `value` trong `control.options`.
   - `presets_vi`: phủ **mọi** `id` preset của mô phỏng.
3. Nếu thêm chỉ số (metric) mới, khai báo nhãn ở cả `UI_STRINGS.en.metrics` và `UI_STRINGS.vi.metrics`; nếu thêm khóa UI mới, thêm đồng thời ở cả `en` và `vi` (kiểm tra yêu cầu hai bên khớp khóa).
4. Nếu tạo file `web/i18n_sims_N.js` mới: import trong `web/i18n.js`, gộp vào `SIM_TRANSLATIONS` bằng `Object.assign`, rồi thêm file vào danh sách `ASSETS` trong `web/sw.js` và tăng `CACHE`.

## 5. Chạy kiểm tra và xử lý thiếu khóa

- **Chạy kiểm tra**: từ thư mục gốc repo, chạy `node tests/i18n_check.mjs` (Node 22+ ESM). Script cần bản build `web/aether_core.wasm` vì nó instantiate WASM, gọi `aether_list_meta_ptr`/`aether_list_meta_len` để đọc JSON metadata.
- **Những gì script kiểm tra**:
  - Metadata WASM có ≥ 80 mô phỏng và chứa các ID bắt buộc (`slime_mold`, `double_pendulum`, `bz_reaction`, `kelvin_helmholtz`, `turing`, `hopfield`, `rayleigh_benard`, `ising_3d`, `lotka_volterra`, `chua_circuit`, `coupled_pendulums`, `izhikevich_network`).
  - Mọi mô phỏng có mục `SIM_TRANSLATIONS`: `name_vi`, `category_vi`, `desc_vi` không rỗng; `explain_vi` ≥ 100 ký tự; `explain_en` ≥ 50 ký tự; `controls_vi` phủ đủ control; `presets_vi` phủ đủ preset; `options_vi` phủ đủ option của mọi `select`.
  - Riêng `slime_mold`: `explain_vi` chứa `"Physarum"` và khớp ≥ 3 từ khóa trong `["Tero", "Jones", "shuttle", "con ch", "quen", "dự đoán", "mạch"]`.
  - `UI_STRINGS`: tồn tại `en` và `vi`; tập khóa phẳng của hai bên khớp nhau; có đủ khóa bắt buộc (`brandSub`, `simulation`, `presets`, `parameters`, `telemetry`, `explanationTitle`, `helpTitle`, `langToggleLabel`, `searchPlaceholder`, `export`, `labNotebook`, `creditRemaining`, `shortcuts`, `metrics`); `shortcuts` có ≥ 12 hành động gồm `"Toggle language"` và khóa hành động khớp giữa `en`/`vi`; `t("creditRemaining", ...)` nội suy đúng `usd`/`hours` và không còn dấu `{` `}`.
  - `getSimText(meta, "vi").explanation` không rỗng với mọi mô phỏng.
- **Khi thiếu khóa**:
  - Lúc chạy: `t()` tự dự phòng `UI_STRINGS.en` rồi trả lại tên `key`; `translateMetric()`/`tShortcut()` dự phòng `en` rồi chuỗi gốc; `getSimText("vi")` dự phòng `name_vi`/`category_vi`/`desc_vi` về trường metadata và `explain_vi` về `explain_en`; `controls`/`options`/`presets` dự phòng nhãn WASM hoặc bị rỗng gây hiện tên control/preset gốc tiếng Anh. Vì vậy thiếu `controls_vi`/`options_vi`/`presets_vi` không làm sập UI nhưng hiển thị lẫn tiếng Anh và sẽ **fail** ở `i18n_check.mjs`.
  - Khi chạy test: script dừng ngay và in `FAIL i18n check: <thông báo>` (thoát mã 1), ví dụ `<id>: controls_vi missing key "<key>"`, `<id>: options_vi["<key>"] missing option value "<value>"`, `<id>: presets_vi missing preset id "<id>"`, hoặc `UI_STRINGS: keys missing in vi: ...`. Cách sửa: bổ sung đúng khóa còn thiếu vào cả `en`/`vi` trong `UI_STRINGS` hoặc vào mục mô phỏng trong `SIM_TRANSLATIONS`, rồi chạy lại test.
- **Kiểm tra đầu-cuối (tùy chọn)**: `node tests/ui_e2e.mjs` hoặc `pwsh tools/check-all.ps1 -Ui` (kiểm tra nút đổi ngôn ngữ, `document.documentElement.lang === "vi"`, nội dung `#sim-explanation` ở `vi`/`en`).

## 6. Danh sách tệp liên quan

- `web/i18n.js` — runtime i18n, `t()`, `getSimText()`, `translateMetric()`, ghép `SIM_TRANSLATIONS`.
- `web/i18n_ui.js` — `UI_STRINGS` (`en`, `vi`, `shortcuts`, `metrics`).
- `web/i18n_sims_1.js` … `web/i18n_sims_6.js` — bản dịch từng mô phỏng.
- `web/app.js` — `applyStaticI18n()`, `applyLanguage()`, `renderExplanation()`, gắn sự kiện `#lang-toggle-btn` và phím `L`.
- `web/index.html` — `html lang="vi"`, thuộc tính `data-i18n*`, `#lang-toggle-btn`, `#explanation-panel` / `#sim-explanation`.
- `web/sw.js` — danh sách asset service worker (`i18n*.js`).
- `tests/i18n_check.mjs`, `tests/ui_e2e.mjs` — kiểm tra bản địa hóa.
- `docs/localization.md` — tài liệu song ngữ Anh/Việt của dự án.
