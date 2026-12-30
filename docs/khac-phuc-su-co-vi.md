# Khắc phục sự cố Aether Studio (Tiếng Việt)

Hướng dẫn xử lý nhanh các sự cố thường gặp khi build, chạy CLI/server và mở giao diện web của Aether.

## 1. WASM không tải được hoặc lỗi MIME type

Triệu chứng: console báo lỗi tải `aether_core.wasm`, `WebAssembly.instantiate` thất bại, hoặc trình duyệt từ chối biên dịch WASM.

- Kiểm tra file `web/aether_core.wasm` có tồn tại và không rỗng (0 byte thường do build lỗi rồi copy đè).
- `aether-server` phục vụ `.wasm` với `Content-Type: application/wasm` và `.js`/`.mjs` với `text/javascript; charset=utf-8`. Nếu dùng server tĩnh khác (nginx, Python `http.server`, Live Server), hãy cấu hình MIME `application/wasm` cho `.wasm` hoặc chuyển sang dùng `aether-server`.
- Mở DevTools → Network, tải lại trang và kiểm tra:
  - `aether_core.wasm` trả `200 OK` với `Content-Type: application/wasm`.
  - Không có lỗi 404 cho `app.js`, `i18n*.js` hoặc font trong `web/fonts/`.
- Nếu mới sửa mã Rust, phải build lại WASM (xem mục 6) trước khi tải lại trang.

## 2. Trình duyệt cache bản cũ và Service Worker

`web/sw.js` đăng ký service worker với cache `aether-v25`, ưu tiên network-first cho `.html`, `.js`, `.css`, `.wasm` và bỏ qua `/credit.json`. Dù vậy, khi vừa cập nhật giao diện hoặc WASM, trình duyệt có thể vẫn giữ bundle cũ.

Cách xử lý:

1. Nhấn `Ctrl+Shift+R` (hard reload) hoặc bật DevTools → Network → Disable cache.
2. Vào DevTools → Application → Service Workers → **Unregister**, sau đó xóa cache trong **Cache Storage** (`aether-v25`).
3. Khi phát hành thay đổi lớn về asset shell, tăng số phiên bản `CACHE` trong `web/sw.js` (ví dụ `aether-v26`) và đảm bảo mọi file mới được thêm vào `ASSETS`.
4. Lưu ý: `aether-server` trả `Cache-Control: no-cache` cho `html`, `css`, `js`, `mjs`, `wasm` và `no-store` cho các file khác; `/health` dùng `no-store`, `/api/sims` dùng `no-cache`.

## 3. Canvas trống hoặc giao diện không render

Triệu chứng: trang đã tải nhưng vùng canvas đen/trống, không có hoạt ảnh hoặc không đổi khi chọn mô phỏng.

- Kiểm tra DevTools → Console xem có lỗi khởi tạo WASM hay lỗi `WebAssembly` không.
- Xác nhận server đang chạy đúng thư mục: `aether-server.exe 4173 web` (tham số thứ hai là `web_root`, mặc định `web`). Nếu chạy từ thư mục khác mà không truyền `web`, server sẽ trả 404 cho `index.html`.
- Thử chọn một mô phỏng field đơn giản như `wave` hoặc `fluid`, rồi bấm **Reset**:
  - Nếu các mô phỏng field vẫn trống: nhiều khả năng WASM chưa nạp hoặc lỗi trong vòng lặp `requestAnimationFrame`.
  - Nếu field chạy nhưng drawlist trống: kiểm tra lỗi Canvas2D hoặc dữ liệu `DrawList` (segments 8 float, circles 7 float).
- Kích thước canvas tối thiểu là `200x200` CSS pixel và DPR bị giới hạn tối đa `2`; cửa sổ quá nhỏ có thể làm vùng vẽ bị ép nhỏ.
- Kiểm tra tab Network: nếu `aether_core.wasm` bị chặn hoặc 404, quay lại mục 1.

## 4. Frame rate chậm và các mô phỏng nặng

Một số mô phỏng có chi phí tính toán hoặc vẽ lớn hơn hẳn phần còn lại:

- **`seismic`**: không có giới hạn độ phân giải nội bộ; chạy tới 8 substep CFL mỗi frame trên toàn bộ `width × height` (~41 lượt quét lưới/frame ở mặc định). Giảm `time_scale`, `vp`, `layer_contrast` hoặc thu nhỏ canvas.
- **`mhd`**: lưới `64x64` nhưng có thể tới ~68 phép biến đổi FFT 2D mỗi step kèm cấp phát bộ nhớ; giảm `time_scale`/`dt` để giảm số substep.
- **`gpe`**: 4 FFT/step cộng lượng lớn hàm siêu việt (`sin_cos`, `atan2`, `sqrt`, `powi`) và đếm xoáy.
- **`cahn_hilliard`**: 3 FFT/step và flood fill `domain_count()` khi UI lấy metrics (chu kỳ 160 ms).
- **`slime_mold`**: lưới vết `160x120` (19.200 ô), chế độ `foraging`/`memory` mặc định 3.500 agent; `maze`/`streaming` chạy 30/20 vòng SOR mỗi step. Giảm `agents` hoặc `time_scale`.
- **`percolation`**: tối đa ~27,6 nghìn primitive mỗi frame ở chế độ drawlist; chi phí JS dựng chuỗi `rgba(...)` và `Path2D` thường chiếm ưu thế hơn cả bước Rust.
- **`quantum`** (FFT `128x128`), **`fluid`**, **`wave`**, **`turing`**, **`rayleigh_benard`**, **`ising_3d`**, **`hopfield`**, **`izhikevich_network`** và các mô phỏng raymarch **`blackhole`**, **`raymarch3d`**, **`mandelbulb`** cũng dễ tăng tải khi tăng tham số.

Cách giảm tải chung: giảm `time_scale`/`dt`, giảm số hạt/agent/độ dài vệt, thu nhỏ cửa sổ trình duyệt, tắt bớt bảng telemetry nếu không cần, và đo lại bằng `aether-cli bench-suite 60` ở bản release để phân biệt chi phí Rust với chi phí Canvas2D/JS.

## 5. Lỗi `cargo` PATH và toolchain trên Windows

Nếu PowerShell báo `cargo` không được nhận diện:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
```

Hoặc dùng đường dẫn tuyệt đối trên máy hiện tại: `C:\Users\AvadaGroup\.cargo\bin`. `tools/build-wasm.ps1` và `tools/check-all.ps1` đã tự thêm thư mục cargo bin vào `PATH` trong phiên chạy.

Nếu báo thiếu target WASM:

```powershell
rustup target add wasm32-unknown-unknown
```

Nếu vừa cài Rust mà PowerShell cũ chưa nhận, hãy mở cửa sổ PowerShell mới.

## 6. Xung đột cổng và khóa file của `aether-server`

`aether-server` mặc định bind `127.0.0.1:4173` và nhận tham số `[port] [web_root]`.

- **Cổng 4173 đã bị chiếm**: chạy cổng khác, ví dụ `.\target\release\aether-server.exe 4174 web`, hoặc kiểm tra và tắt tiến trình đang giữ cổng:
  ```powershell
  Get-NetTCPConnection -LocalPort 4173 -State Listen
  Stop-Process -Id <OwningProcess>
  ```
- **Binary bị khóa khi build lại** (`Access is denied` / `os error 5` với `aether-server.exe`): trên Windows không thể ghi đè file `.exe` đang chạy. Nhấn `Ctrl+C` để dừng `aether-server`, chạy `cargo build --release -p aether-cli -p aether-server`, rồi khởi động lại server.

## 7. Build lại WASM

Sau mỗi thay đổi trong `crates/aether-core` hoặc `crates/aether-wasm`:

```powershell
powershell -NoProfile -File tools/build-wasm.ps1
```

Script này chạy `cargo build --release --target wasm32-unknown-unknown -p aether-wasm` rồi copy `target\wasm32-unknown-unknown\release\aether_wasm.wasm` sang `web\aether_core.wasm`. Sau đó nên chạy lại:

```powershell
node tests/wasm_abi.mjs
```

## 8. Lỗi `i18n_check` và `static_ui_check`

- **`node tests/i18n_check.mjs` thất bại**:
  - Script đọc metadata từ `web/aether_core.wasm` (yêu cầu >= 89 mô phỏng và các ID bắt buộc). Nếu vừa thêm/sửa mô phỏng, control, preset hoặc option select trong Rust, hãy build lại WASM trước.
  - Kiểm tra `SIM_TRANSLATIONS` trong `web/i18n*.js`: mỗi mô phỏng cần `name_vi`, `category_vi`, `desc_vi`, `explain_vi` >= 100 ký tự, `explain_en` >= 50 ký tự, `controls_vi` cho mọi control không phải `button`, `presets_vi` cho mọi preset và `options_vi` cho mọi option của control `select`.
  - Riêng `slime_mold`: `explain_vi` phải chứa `Physarum` và ít nhất 3 từ khóa trong `["Tero", "Jones", "shuttle", "con ch", "quen", "dự đoán", "mạch"]`.
  - `UI_STRINGS.en` và `UI_STRINGS.vi` phải khớp đủ key, có các key bắt buộc (`brandSub`, `simulation`, `presets`, `parameters`, `telemetry`, `explanationTitle`, `helpTitle`, `langToggleLabel`, `searchPlaceholder`, `export`, `labNotebook`, `creditRemaining`, `shortcuts`, `metrics`), tối thiểu 12 phím tắt gồm `Toggle language`, và `t("creditRemaining", { usd, hours })` phải nội suy được giá trị ở cả hai ngôn ngữ.
- **`node tests/static_ui_check.mjs` thất bại**:
  - Kiểm tra `web/index.html` có `#lang-toggle-btn`, `#sim-explanation`, `#explanation-panel`, `<html lang="vi">`, thẻ `<link rel="manifest" href="./manifest.webmanifest">`, và mọi key `data-i18n`, `data-i18n-title`, `data-i18n-aria` tồn tại trong cả `UI_STRINGS.en` và `UI_STRINGS.vi` (`web/i18n_ui.js`).
  - Kiểm tra `web/app.js` import `./i18n.js` và có các tham chiếu `t(`, `simText`, `renderExplanation`, `applyLanguage`, `lang-toggle-btn`.
  - Kiểm tra `web/sw.js` có `CACHE` bắt đầu bằng `aether-` và `ASSETS` chứa đủ `i18n.js`, `i18n_ui.js`, `i18n_sims_1..6.js`, `manifest.webmanifest`, `aether_core.wasm`.
  - Kiểm tra `web/manifest.webmanifest` là JSON hợp lệ với `name`, `short_name`, `start_url`, `display`, `icons`; và `web/i18n.js` export `t`, `getLang`, `setLang`, `getSimText`, `SIM_TRANSLATIONS`.

## 9. Kiểm thử tính xác định (deterministic tests)

- Chạy toàn bộ kiểm thử Rust: `cargo test --workspace` (gồm `physics_validation`, `convergence`, `property_fuzz`, `slime_mold_behavior`).
- Chạy riêng kiểm thử bất biến/determinism:
  ```powershell
  cargo test -p aether-core --test property_fuzz
  cargo test -p aether-core --test convergence
  ```
- Kiểm tra nhanh mọi mô phỏng bằng CLI release: `.\target\release\aether-cli.exe check-all`, `validate`, `fuzz 8`.
- Kiểm tra ABI WASM: `node tests/wasm_abi.mjs`.
- Cùng seed (mặc định `1337` hoặc `1000 + s`) trên cùng target và build profile phải cho kết quả giống nhau. Giữa native `x86_64` và `wasm32-unknown-unknown` có thể lệch bit cuối do FMA và cách triển khai hàm siêu việt; khi gỡ lỗi hãy so sánh trong cùng target.

## 10. Kiểm tra `/health` của server

Sau khi khởi động server, kiểm tra phản hồi:

```powershell
Invoke-RestMethod http://127.0.0.1:4173/health
# Kết quả mong đợi: @{status=ok; sims=89}

Invoke-RestMethod http://127.0.0.1:4173/api/sims | Select-Object -First 1
curl.exe -i http://127.0.0.1:4173/health
```

`/health` trả `{"status":"ok","sims":N}` với `Cache-Control: no-store`; `/api/sims` trả mảng metadata JSON với `Cache-Control: no-cache`. Nếu kết nối bị từ chối, kiểm tra server còn chạy, đúng cổng và không bị tiến trình khác chiếm cổng.
