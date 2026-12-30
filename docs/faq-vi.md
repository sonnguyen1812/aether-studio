# Câu hỏi thường gặp (FAQ) — Aether

Tài liệu giải đáp nhanh các thắc mắc thường gặp khi sử dụng và phát triển studio vật lý tính toán **Aether** (`web/` + engine Rust/WASM). Nội dung đối chiếu trực tiếp với mã nguồn hiện tại trong `web/index.html`, `web/app.js`, `web/sw.js`, `web/i18n.js` và `docs/localization.md`.

---

## 1. Làm sao đổi ngôn ngữ giữa Tiếng Việt và Tiếng Anh?

- **Mặc định:** giao diện dùng tiếng Việt (`vi`).
- **Nút VI/EN trên thanh trên cùng** (`#lang-toggle-btn`): hiển thị mã ngôn ngữ *kế tiếp* viết hoa — `EN` khi đang ở `vi` và `VI` khi đang ở `en`. Bấm nút để chuyển đổi ngay lập tức.
- **Phím tắt `L`:** chuyển đổi ngôn ngữ mà không cần dùng chuột (bị bỏ qua khi đang gõ trong ô nhập liệu).
- **Tham số URL `?lang=en` hoặc `?lang=vi`:** ép ngôn ngữ khi tải trang. Thứ tự ưu tiên (`readInitialLang()` trong `web/i18n.js`):
  1. Query URL `?lang=...` (không phân biệt hoa thường, chỉ nhận `vi` hoặc `en`);
  2. `localStorage["aether-lang"]` (khóa `aether-lang`);
  3. Mặc định `vi`.
- Khi chuyển ngôn ngữ, Aether cập nhật `document.documentElement.lang`, lưu lựa chọn vào `localStorage` và làm mới nhãn giao diện, danh sách mô phỏng, mô tả, tham số, chỉ số, bảng giải thích cùng nút xuất/sổ thí nghiệm (`applyLanguage()`).

## 2. Panel "Hiện tượng & Giải thích" hoạt động ra sao?

- Nằm ở cuối cột phải: `section#explanation-panel` với tiêu đề `Hiện tượng & Giải thích` (`data-i18n="explanationTitle"`) và vùng nội dung `div#sim-explanation[aria-live="polite"]`.
- `renderExplanation()` trong `web/app.js` lấy văn bản từ `simText(currentMeta).explanation`:
  - Ở chế độ `vi`: ưu tiên `explain_vi`, nếu thiếu thì dự phòng `explain_en`.
  - Ở chế độ `en`: dùng `explain_en`.
- Văn bản được tách đoạn theo `/\n\n+/` và dựng thành các thẻ `<p>`. Nếu chưa có mô phỏng hoặc thiếu dữ liệu, hiển thị thông báo `explanationEmpty`.
- Panel tự cập nhật mỗi khi chọn mô phỏng khác (`selectSim()`) hoặc đổi ngôn ngữ (`applyLanguage()`).

## 3. Chia sẻ trạng thái mô phỏng bằng Copy URL và Xuất JSON thế nào?

- **Sao chép URL (`Copy URL` / `copyURL()`):**
  - Mọi thay đổi về mô phỏng, bảng màu, cấu hình mẫu và tham số tự đồng bộ vào hash URL (`#sim=...&colormap=...&preset=...&p.<khóa>=...`, gộp sau 120 ms).
  - Bấm nút sẽ gọi `syncUrlNow()` rồi sao chép `location.href` vào bộ nhớ tạm; người nhận mở liên kết sẽ khôi phục đúng trạng thái nhờ `applyHashState()`.
- **Xuất trạng thái JSON (`exportStateJson()`):**
  - Tải tệp `aether-state-<id>-<thời-gian>.json` gồm `sim`, `preset`, `colormap`, `seed`, `params` và toàn bộ `notebook`.
  - Khôi phục bằng nút **Nhập trạng thái JSON** (`importStateData()`): kiểm tra mã mô phỏng, bảng màu, preset và tham số hợp lệ, kẹp giá trị `range` trong miền cho phép, gộp sổ thí nghiệm theo `id` (tối đa 40 mục).

## 4. Sổ thí nghiệm (Lab Notebook) lưu gì và dùng thế nào?

- **Lưu ảnh chụp (`saveSnapshot()`):** lưu mô phỏng hiện tại, preset, bảng màu, toàn bộ tham số, 12 mẫu cuối của đồ thị chính và bảng chỉ số vào `localStorage` với khóa `aether-notebook-v1` (tối đa 40 ảnh chụp).
- **Xuất / Nhập / Xóa:**
  - **Xuất sổ thí nghiệm:** tải tệp `aether-notebook.json`.
  - **Nhập sổ thí nghiệm:** đọc tệp JSON dạng mảng hoặc `{ snapshots }` / `{ items }`, gộp theo `id` và giữ tối đa 40 mục mới nhất.
  - **Xóa:** xóa toàn bộ sổ; từng mục có nút **Khôi phục** (áp dụng lại cấu hình rồi đặt lại mô phỏng) và **Xóa**.

## 5. Các phím tắt bàn phím hiện có là gì?

Phím tắt bị bỏ qua khi đang gõ trong `input`, `select`, `textarea` hoặc khi giữ `Ctrl` / `Meta` / `Alt`:

| Phím | Chức năng |
|---|---|
| `Space` | Chạy / tạm dừng mô phỏng |
| `R` | Đặt lại mô phỏng |
| `.` | Tiến một khung (single step) |
| `F` | Bật / tắt toàn màn hình |
| `T` | Đổi giao diện (nền tối / nền giấy) |
| `L` | Đổi ngôn ngữ (VI / EN) |
| `S` | Bật / tắt yêu thích mô phỏng hiện tại |
| `1`–`9` | Chọn nhanh mô phỏng theo thứ tự đăng ký |
| `[` / `]` | Chuyển cấu hình mẫu trước / sau |
| `/` | Đưa con trỏ vào ô tìm kiếm mô phỏng |
| `P` | Chuyển sang bảng màu trường tiếp theo |
| `?` | Mở / đóng hộp thoại Trợ giúp & Phím tắt |
| `Esc` | Đóng hộp thoại trợ giúp |

## 6. Thêm bản dịch cho một mô phỏng mới như thế nào?

1. Thêm mục với khóa là `id` mô phỏng vào một trong các tệp `web/i18n_sims_1.js` … `web/i18n_sims_6.js` (hoặc `SLIME_MOLD_I18N` trong `web/i18n.js`).
2. Điền tối thiểu các trường: `name_vi`, `category_vi`, `desc_vi`, `explain_vi` (các đoạn cách nhau bởi `\n\n`), `explain_en`, `controls_vi`, `options_vi` (cho mọi điều khiển `select`) và `presets_vi`.
3. Nếu tạo tệp `web/i18n_sims_N.js` mới: import trong `web/i18n.js`, gộp vào `SIM_TRANSLATIONS`, đồng thời thêm tệp vào danh sách `ASSETS` trong `web/sw.js` và tăng hằng `CACHE`.
4. Kiểm tra lại bằng lệnh `node tests/i18n_check.mjs` từ thư mục gốc dự án.

## 7. Có thể thêm ngôn ngữ thứ ba ngoài Tiếng Việt và Tiếng Anh không?

Có, nhưng cần mở rộng mã nguồn theo các bước trong `docs/localization.md`:

1. Thêm mã ngôn ngữ vào `LANGS` trong `web/i18n.js`.
2. Thêm bảng chuỗi tương ứng vào `UI_STRINGS` trong `web/i18n_ui.js`.
3. Cập nhật `getSimText()`, `setLang()` và `toggleLang()` (hiện chỉ đảo `vi` ↔ `en`).
4. Bổ sung trường vào các mục `SIM_TRANSLATIONS` và chỉnh logic nhãn/aria của `#lang-toggle-btn` trong `applyStaticI18n()`.

## 8. Vì sao Aether dùng WebAssembly (WASM)?

- Engine vật lý được viết bằng **Rust an toàn** (`crates/aether-core`) và dùng chung cho cả CLI, HTTP server lẫn trình duyệt.
- `crates/aether-wasm` biên dịch sang `wasm32-unknown-unknown` với ABI C đơn giản (không dùng `wasm-bindgen`, một `Mutex<AetherEngine>` toàn cục), ghi trực tiếp pixel RGBA hoặc bộ đệm `DrawList` vào bộ nhớ tuyến tính của WASM.
- Nhờ vậy mô phỏng chạy trực tiếp trong trình duyệt với tốc độ gần như native, không cần backend tính toán, đồng thời giữ kết quả nhất quán với chế độ chạy headless của CLI.
- Phía JavaScript tải `./aether_core.wasm`, gọi `WebAssembly.instantiate(bytes, {})` và đọc buffer qua con trỏ/độ dài.

## 9. Build và chạy Aether cục bộ thế nào?

```powershell
# (Một lần) thêm target WASM cho Rust
rustup target add wasm32-unknown-unknown

# Build engine WASM và chép sang web/aether_core.wasm
powershell -NoProfile -File tools/build-wasm.ps1

# Build CLI và server native (release)
cargo build --release -p aether-cli -p aether-server

# Chạy server cục bộ (mặc định cổng 4173, thư mục web/)
.\target\release\aether-server.exe 4173 web
```

Mở trình duyệt tại `http://127.0.0.1:4173/`. Để chạy toàn bộ kiểm tra (Rust test, build WASM, kiểm tra ABI, build release), dùng `powershell -NoProfile -File tools/check-all.ps1` (thêm `-Ui` nếu muốn chạy cả kiểm tra giao diện).

## 10. Service worker làm gì và khi nào cần cập nhật?

- Khi trang tải xong (`window.load`), `web/app.js` đăng ký `./sw.js` qua `navigator.serviceWorker.register("./sw.js")`.
- Service worker dùng cache `aether-v23` để lưu sẵn vỏ ứng dụng (`index.html`, `styles.css`, `app.js`, các tệp `i18n*.js`, `aether_core.wasm`, font, biểu tượng), cho phép mở lại studio khi mất mạng.
- Chiến lược tải: **network-first** cho HTML, JS, CSS và WASM (tự cập nhật bản mới, dự phòng bản cache rồi `./index.html` khi ngoại tuyến); **cache-first** cho tài nguyên khác; bỏ qua `/credit.json`.
- Mỗi khi thêm tệp tĩnh mới hoặc sửa danh sách tài nguyên, hãy bổ sung vào `ASSETS` trong `web/sw.js` và tăng `CACHE` để trình duyệt xóa cache cũ.

## 11. Badge Credit trên thanh trên cùng lấy dữ liệu từ đâu?

- Phần tử `#credit-badge` (`#credit-text`) hiển thị số dư USD và số giờ còn lại qua chuỗi `creditRemaining`.
- `fetchCredit()` trong `web/app.js` gọi `/credit.json` với `{ cache: "no-store" }`, đọc `balanceUsd` và `remainingHours`.
- Dữ liệu được tải lúc khởi động, tự làm mới mỗi 15 giây (`setInterval(fetchCredit, 15000)`) và làm mới khi đổi ngôn ngữ.
- `aether-server` phục vụ `/credit.json` từ `.audit/credit_latest.json` (do `tools/credit_watch.ps1` tạo). Nếu tệp không có hoặc yêu cầu thất bại, badge giữ mặc định `Credit —`.

## 12. Làm sao kiểm tra bản địa hóa và giao diện?

- Kiểm tra tĩnh dữ liệu dịch: `node tests/i18n_check.mjs` (xác nhận đủ khóa và bao phủ bản dịch mô phỏng).
- Kiểm tra smoke đầu-cuối trên trình duyệt: khởi động `aether-server` ở cổng 4173 rồi chạy `node tests/ui_e2e.mjs` (hoặc `pwsh tools/check-all.ps1 -Ui`).
- Có thể gỡ lỗi nhanh trong Console bằng `window.__aether`: đọc `lang`, gọi `setLang("en")` / `toggleLang()`, hoặc xem nội dung panel giải thích qua `getExplanation()`.
