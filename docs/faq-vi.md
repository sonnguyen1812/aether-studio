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


---

## 13. Các mô phỏng được kiểm chứng độ chính xác và tính đúng vật lý ra sao?

Aether kiểm chứng qua nhiều tầng từ Rust test đến công cụ CLI và kiểm tra trình duyệt:

- **Kiểm thử đơn vị và tích hợp (`cargo test --workspace`):** chạy trên toàn bộ crate, kiểm tra bất biến vật lý và định luật bảo toàn của từng mô phỏng. Ví dụ: `nbody` yêu cầu độ trôi năng lượng `< 2%` trên `figure_eight` (600 bước) và `< 5%` trên `solar_system` (100 bước); `pendulum` `< 1e-3` trong 1000 bước khi không có cản; `quantum` bảo toàn chuẩn xác suất `< 1e-4`; `mhd` kiểm tra `div B` gần 0 (`< 1e-8`); `sandpile` bảo toàn số hạt `grains_added = Σheight + lost_grains`; `cahn_hilliard` bảo toàn thành phần trung bình; `percolation` kiểm tra ngưỡng `p_c ≈ 0.5927`; `fluid` bảo toàn khối lượng; `seismic` kiểm tra tốc độ sóng P nhanh hơn sóng S (`pFront >= sFront`).
- **Nghiên cứu hội tụ số (`aether-cli convergence`):** đo bậc hội tụ quan sát của RK4 (dao động điều hòa), độ trôi năng lượng của Velocity Verlet, sai số khứ hồi và độ phức tạp `ns/(N log N)` của FFT (`256..16384`), độ trôi quỹ đạo figure-8, cùng các nghiên cứu bảo toàn cho `soliton`, `em_wave`, `gpe`, `molecular_dynamics`, `plasma_pic`, `rigid_body`, `elastic_beam`, `spin_wave`, `heat_flow`, `shock_tube`, `cahn_hilliard`, `sine_gordon`, `bloch`, `ocean_wave`, `porous_flow`, `heat_engine`, `relativity`.
- **Kiểm tra toàn bộ mô phỏng (`validate`, `check-all`, `fuzz`):** `validate` (320×240, 20 bước) và `check-all` (480×360, 15 bước) tạo, đặt lại, bước, kết xuất và xác nhận bộ đệm hữu hạn/kích thước hợp lệ cùng chỉ số hữu hạn cho mọi mô phỏng; `fuzz [seeds]` ngẫu nhiên hóa tham số và sự kiện con trỏ để phát hiện `NaN`/`Inf`.
- **Đo chỉ số tái lập (`aether-cli metrics <id> --steps N --preset ... --format json`):** xuất chỉ số bảo toàn ở độ phân giải và `dt` chỉ định mà không phụ thuộc giao diện.
- **Tính xác định (determinism):** cùng hạt giống `seed`, cùng tham số, cùng độ phân giải và cùng chuỗi sự kiện con trỏ cho kết quả trùng khớp trên cùng nền tảng và cấu hình build. Lưu ý: bản native `x86_64` và bản `wasm32-unknown-unknown` có thể khác nhau ở bit cuối cùng do FMA và cách triển khai hàm siêu việt, nên bất biến vật lý và hành vi định tính được giữ trên cả hai nền tảng.

## 14. Vì sao một số mô phỏng dùng lưới nội bộ cố định?

Các mô phỏng trường nặng như FFT, phản ứng–khuếch tán, raymarching hoặc mạng tác nhân dùng lưới nội bộ cố định (hoặc đặt trần kích thước) để giữ chi phí tính toán ổn định khi cửa sổ trình duyệt lớn hoặc màn hình mật độ điểm ảnh cao:

- **Lưới FFT cố định:** `gpe` (`64×64`), `mhd` (`64×64`, tới ~68 FFT 2D/bước khi tối đa 8 substep), `cahn_hilliard` (`64×64`, 3 FFT/bước), `fourier_optics` (`64×64`), `quantum` (`128×128`).
- **Phản ứng–khuếch tán / trường sinh học / thống kê:** `turing` (`128×128`), `bz_reaction` (`128×128`), `fitzhugh_nagumo` (`96×96`), `rayleigh_benard` và `rayleigh_taylor` (`96×64`), `slime_mold` (`160×120` trail, `48×32` maze, `16×12` streaming), `physarum` (`160×120`), `electrostatic` (`128×96`), `celauto` (`140×100`), `porous_flow` (`64×64`), `percolation` (`96×96`).
- **Raymarching / hạt nhân tốn kém:** `blackhole` (lưới kết xuất tối đa `220×400`), `raymarch3d` (tối đa `180` mỗi trục), `mandelbulb` (`160×120`), `reaction`/`lenia` giới hạn cạnh lớn nhất `180`/`150`.
- **Ngược lại, các mô phỏng giải theo kích thước hiển thị:** `seismic`, `wave`, `erosion`, `chladni` và các lưới CA phụ thuộc `width × height`, nên kéo giãn cửa sổ lớn làm tăng chi phí bước.

Lưới cố định sau đó được phóng to (nearest-neighbor hoặc bilinear) lên khung canvas hiển thị, giúp hình ảnh sắc nét ở mọi độ phân giải màn hình mà không làm bùng nổ thời gian mô phỏng.

## 15. Làm sao chạy Aether ngoại tuyến (offline) hoặc cài như ứng dụng PWA?

- **Tự động cache khi truy cập lần đầu:** khi tải xong (`window.load`), `web/app.js` đăng ký `./sw.js`; service worker (`web/sw.js`, hiện dùng cache `aether-v24`) tải sẵn vỏ ứng dụng (`index.html`, `manifest.webmanifest`, `styles.css`, `app.js`, các tệp `i18n*.js`, `aether_core.wasm`, `favicon.svg` và toàn bộ font self-hosted).
- **Chế độ tải:** **network-first** cho điều hướng, HTML, JS, CSS và WASM (tự cập nhật bản mới khi có mạng, dự phòng bản cache rồi `./index.html` khi mất mạng); **cache-first** cho tài nguyên khác cùng origin và font.
- **Điều kiện hoạt động:** service worker chỉ đăng ký trên `https://` hoặc `http://127.0.0.1` / `localhost`. Mở qua `aether-server` (`http://127.0.0.1:4173/`) rồi tải trang một lần để cache đầy đủ trước khi rút mạng.
- **Cài đặt PWA:** `web/manifest.webmanifest` khai báo `display: "standalone"`, `start_url: "./"` và biểu tượng SVG (`favicon.svg`), cho phép dùng nút **Install app** / **Cài đặt ứng dụng** trên thanh địa chỉ Chromium/Edge.
- **Lưu ý ngoại tuyến:** `/credit.json` bị service worker bỏ qua có chủ đích, nên badge tín dụng sẽ đứng ở `Credit —` khi offline; các thao tác tính toán, xuất PNG/CSV/JSON và sổ thí nghiệm vẫn chạy bình thường. Khi thêm hoặc sửa tệp tĩnh, cập nhật `ASSETS` và tăng `CACHE` trong `web/sw.js`.

## 16. Làm sao chuyển đổi giữa Tiếng Việt và Tiếng Anh (phím `L`)?

- Nhấn phím **`L`** bất cứ lúc nào (trừ khi đang nhập liệu trong ô `input`/`select`/`textarea` hoặc giữ `Ctrl`/`Meta`/`Alt`) hoặc bấm nút `#lang-toggle-btn` ở thanh trên cùng (hiển thị ngôn ngữ đích: `EN` khi đang ở `vi`, `VI` khi đang ở `en`).
- Trang mặc định là tiếng Việt (`vi`). Thứ tự ưu tiên khi tải (`readInitialLang()`): tham số URL `?lang=vi` hoặc `?lang=en`, rồi `localStorage["aether-lang"]`, cuối cùng mặc định `vi`.
- Khi chuyển đổi, Aether cập nhật `<html lang>`, lưu lựa chọn vào `localStorage`, làm mới nhãn giao diện, tên/mô tả/giải thích mô phỏng, tham số, chỉ số và đồ thị. Có thể gọi trực tiếp trong Console qua `window.__aether.setLang("en")` hoặc `window.__aether.toggleLang()`.

## 17. Xuất và nhập trạng thái JSON cũng như chỉ số CSV thế nào?

- **Xuất trạng thái JSON (`Export State`):** tải tệp `aether-state-<sim>-<timestamp>.json` gồm `{ sim, preset, colormap, seed, params, notebook }`.
- **Nhập trạng thái JSON (`Import State`):** đọc tệp JSON, kiểm tra `sim` và các tùy chọn `select`, kẹp giá trị `range` vào miền hợp lệ, báo số giá trị không hợp lệ qua toast, gộp `notebook` (tối đa 40 mục) rồi đặt lại mô phỏng và đồng bộ URL.
- **Xuất CSV chỉ số (nhóm Export):**
  - **Export CSV:** tải `aether-<sim>-telemetry.csv` với cột `timestamp_ms,iso_timestamp,<plotKey>` cho tối đa 90 mẫu gần nhất của chuỗi chỉ số chính.
  - **Copy metrics:** sao chép bảng chỉ số hiện tại dạng `key,value` vào bộ nhớ tạm.
  - **Record:** ghi mẫu mỗi 200 ms vào `aether-recording-<sim>-<timestamp>.csv` với cột `time_s,metric_key,value` (gồm cả chỉ số chính lẫn toàn bộ chỉ số hiện tại); bấm lần nữa để dừng và tải tệp.
- **Xuất CSV lịch sử chỉ số (`Xuất CSV` / `metric-history-csv-btn`):** tải `metric-history-<sim>.csv` với cột `step,metric,value` cho tối đa 300 mẫu của đồ thị Lịch sử chỉ số.

## 18. Cách đọc đồ thị "Lịch sử chỉ số" mới?

- Nằm ở cuối cột phải trong `section#metric-history-panel` (`Lịch sử chỉ số` / `Metric History`), ngay dưới panel `Hiện tượng & Giải thích`.
- `#metric-history-canvas` (kích thước logic `260×96`) vẽ chuỗi chỉ số chính (`plotKey` / `plotValue`) theo từng lần cập nhật đo lường (chu kỳ làm mới tối đa mỗi 160 ms, `METRIC_HISTORY_MAX = 300` mẫu gần nhất), tự co giãn theo `min`/`max` của cửa sổ dữ liệu và hiển thị giá trị lớn nhất/nhỏ nhất ở góc trái.
- Khi chưa có mẫu hợp lệ (hoặc sau khi đặt lại/đổi mô phỏng/preset), vùng `#metric-history-empty` hiển thị `Chưa có mẫu chỉ số`.
- Nút **Xuất CSV** (`#metric-history-csv-btn`) tải `metric-history-<sim>.csv` (`step,metric,value`). Có thể đọc mảng mẫu trong Console qua `window.__aether.getMetricHistory()`.

## 19. Mô hình nấm nhầy *Physarum polycephalum* (`slime_mold`) khác gì mô phỏng `physarum` cũ?

Cả hai đều dùng lưới toroidal `160×120` và chế độ trường (field), nhưng phạm vi mô hình khác nhau:

| Đặc điểm | `physarum` (cũ, mục Emergence) | `slime_mold` (mới, mục Biology) |
| --- | --- | --- |
| Số chế độ | 1 chế độ (PTS đa tác nhân đơn giản) | 4 chế độ (`behavior_mode`): `foraging`, `maze`, `streaming`, `memory` |
| Thuật toán | Tác nhân cảm biến 3 góc, lắng đọng vết, khuếch tán và phân rã | `foraging`: Jones (2010) 3 cảm biến + thức ăn/chất đẩy; `maze`: mạng dòng Tero–Nakagaki (`48×32`, 30 vòng SOR, `dD/dt = \|Q\|^γ − μD`); `streaming`: lưới `16×12` (356 cạnh), nguồn áp actomyosin, 20 vòng SOR, ghép Kuramoto `K=0.8`, thích nghi bán kính theo ứng suất cắt; `memory`: quen (`Habituation`) và dự đoán chu kỳ (`Anticipation`) |
| Preset | Mặc định | 5 preset: `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation` |
| Tương tác chuột | Chỉ tác nhân cơ bản | Chuột trái đóng dấu thức ăn (bán kính 8 ô), chuột phải đóng dấu chất đẩy (bỏ qua ở `maze`/`streaming`) |
| Chỉ số | Đơn giản | `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation` |

Tài liệu chi tiết và thí nghiệm kiểm chứng nằm ở `docs/slime-mold.md` và `docs/slime-mold-vi.md`.

## 20. Cách dùng `aether-cli` và `aether-server`?

Sau khi build release (`cargo build --release -p aether-cli -p aether-server`):

```powershell
# CLI
.\target\release\aether-cli.exe list
.\target\release\aether-cli.exe meta
.\target\release\aether-cli.exe run nbody 120 figure_eight
.\target\release\aether-cli.exe metrics slime_mold --steps 60 --preset foraging_network --format json
.\target\release\aether-cli.exe bench-suite 60
.\target\release\aether-cli.exe convergence
.\target\release\aether-cli.exe validate
.\target\release\aether-cli.exe fuzz 8
.\target\release\aether-cli.exe render fluid 120 fluid.ppm

# Server (mặc định cổng 4173, web_root web/)
.\target\release\aether-server.exe 4173 web
```

- `aether-server [port] [web_root]` lắng nghe `127.0.0.1:<port>`, chỉ chấp nhận `GET`/`HEAD` (phương thức khác trả `405`), phục vụ tệp tĩnh trong `web/`, cùng các endpoint `GET /api/sims` (JSON metadata mọi mô phỏng), `GET /health` (`{"status":"ok","sims":<số mô phỏng>}`) và `GET /credit.json` (ánh xạ tới `.audit/credit_latest.json`).
- `aether-cli render` chỉ xuất được mô phỏng chế độ trường (RGBA sang PPM P6); mô phỏng DrawList không có bộ đệm điểm ảnh nên lệnh sẽ từ chối.

## 21. Mẹo tăng hiệu năng trình duyệt khi chạy mô phỏng nặng?

- **Theo dõi FPS và nút tạm dừng:** badge `#fps-badge` hiển thị FPS trực tiếp; nhấn `Space` để tạm dừng hoặc `.` để tiến từng khung khi thay đổi tham số.
- **Giảm tham số nặng trước:** với `seismic` giảm `time_scale`, `vp`, `layer_contrast` (giảm số substep CFL); với `slime_mold` giảm `agents` (mặc định 3500, tối đa 8000); với mô phỏng DrawList (`percolation`, `boids`, `hard_disks`, `kelvin_helmholtz`, `molecular_dynamics`, `plasma_pic`, `lorenz`, `chua_circuit`, `rossler_attractor`, `lotka_volterra`) giảm số hạt/vortex hoặc độ dài vết (`trail_length`); với `raymarch3d`/`blackhole`/`mandelbulb` giảm `detail_steps`/số bước hoặc thu nhỏ vùng hiển thị.
- **Thu nhỏ khung hiển thị hoặc đóng panel phụ:** `web/app.js` giới hạn `devicePixelRatio` ở tối đa `2` và gửi kích thước CSS `stageW × stageH` vào `aether_resize`; với các mô phỏng giải theo kích thước canvas (`seismic`, `wave`, `erosion`, `chladni`), thu nhỏ cửa sổ hoặc thoát toàn màn hình (`F`) giúp giảm trực tiếp chi phí mỗi bước.
- **Phân tách chi phí:** đo native bằng `aether-cli bench-suite` (chỉ tính phần Rust) rồi đối chiếu Chrome DevTools Performance (WASM step + render + upload `ImageData`/Path2D + poll metrics 160 ms) để biết nghẽn nằm ở Rust hay Canvas2D.

## 22. Làm sao đóng góp và chạy kiểm tra với `tools/check-all.ps1`?

- **Bộ kiểm tra tổng hợp (`tools/check-all.ps1`):** tự thêm Cargo vào `PATH` nếu có, rồi chạy lần lượt 4 bước và dừng với mã lỗi `1` nếu bất kỳ bước nào thất bại:
  1. `cargo test --workspace`
  2. `pwsh -NoProfile -File tools/build-wasm.ps1`
  3. `node tests/wasm_abi.mjs`
  4. `node tests/i18n_check.mjs`
- **Kiểm tra giao diện đầu-cuối:** khởi động `aether-server` ở cổng `4173` phục vụ `web/`, sau đó chạy `node tests/ui_e2e.mjs`.
- **Quy trình thêm mô phỏng mới:** tạo `crates/aether-core/src/sims/<id>.rs` triển khai `Simulation` (có `render_field` hoặc `render_drawlist`, chỉ số hữu hạn, `ParamSpec` và preset), đăng ký trong `crates/aether-core/src/sims/mod.rs` (`pub mod`, `create_sim`, `all_meta`), bổ sung bản dịch vào `web/i18n_sims_*.js`, chạy lại `tools/build-wasm.ps1`, tăng `CACHE` trong `web/sw.js` nếu thay đổi tài nguyên tĩnh, rồi chạy `tools/check-all.ps1` và kiểm tra CLI `validate`/`fuzz`.

## 23. Gặp lỗi không tải được WASM hoặc engine khởi tạo thất bại thì xử lý thế nào?

- `initWasm()` trong `web/app.js` tải `./aether_core.wasm`, kiểm tra phản hồi HTTP, dữ liệu không rỗng, gọi `WebAssembly.instantiate(bytes, {})`, xác nhận export `aether_create` và metadata JSON không rỗng. Nếu lỗi, màn hình hiển thị tiêu đề lỗi, chi tiết lỗi và nút **Thử lại** (`Retry` gọi lại `boot()`).
- **Nguyên nhân thường gặp và cách khắc phục:**
  1. **Mở trực tiếp bằng `file://`:** trình duyệt chặn ES module và `fetch("./aether_core.wasm")`. Hãy phục vụ thư mục `web/` qua `aether-server` (`http://127.0.0.1:4173/`) hoặc HTTP server cục bộ.
  2. **Thiếu tệp hoặc tệp rỗng/sai phiên bản:** chạy `rustup target add wasm32-unknown-unknown` (một lần) rồi `powershell -NoProfile -File tools/build-wasm.ps1` để tạo `web/aether_core.wasm`.
  3. **Service worker giữ bản cache cũ:** tăng `CACHE` trong `web/sw.js`, hoặc trong DevTools → Application → Service Workers chọn *Unregister* và xóa site data rồi tải lại.
  4. **Server trả về HTML 404 thay vì WASM:** kiểm tra đường dẫn `web_root` truyền cho `aether-server` và xác nhận `web/aether_core.wasm` tồn tại; thử `node tests/wasm_abi.mjs` để kiểm tra ABI trực tiếp.
  5. **Lỗi khi chọn mô phỏng cụ thể (`aether_create` trả `0`):** overlay hiển thị lỗi khởi tạo kèm nút thử lại; kiểm tra Console và thử đặt lại hoặc chọn mô phỏng khác.
