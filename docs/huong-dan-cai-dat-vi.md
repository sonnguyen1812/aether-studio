# Hướng dẫn cài đặt và chạy Aether

Tài liệu này hướng dẫn cài đặt môi trường, biên dịch engine WebAssembly và các công cụ native, chạy máy chủ tĩnh để dùng giao diện trình duyệt (kể cả cài đặt PWA và chạy ngoại tuyến), dùng CLI và kiểm tra lại toàn bộ bản cài đặt.

## Yêu cầu hệ thống

- **Bộ công cụ Rust** (`rustup`, `cargo`, `rustc`) và đích biên dịch WebAssembly (cài một lần):
  ```powershell
  rustup target add wasm32-unknown-unknown
  ```
- **Node.js 22+** để chạy các bài kiểm tra ESM (`tests/wasm_abi.mjs`, `tests/i18n_check.mjs` và tùy chọn `tests/ui_e2e.mjs`).
- **PowerShell trên Windows** (`powershell` hoặc PowerShell 7+ `pwsh`). Script `tools/check-all.ps1` gọi `pwsh`, vì vậy nên cài PowerShell 7+. Nếu `cargo` chưa có trong `PATH`, hãy thêm tạm thời cho phiên làm việc:
  ```powershell
  $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
  ```
- **Tùy chọn**: CLI `dev-browser` nếu muốn chạy bài kiểm tra giao diện đầu-cuối (`tests/ui_e2e.mjs`).

## 1. Biên dịch engine WASM

Biên dịch crate `aether-wasm` cho `wasm32-unknown-unknown` và chép sang `web/aether_core.wasm`:

```powershell
powershell -NoProfile -File tools/build-wasm.ps1
```

Script `tools/build-wasm.ps1` thêm `C:\Users\AvadaGroup\.cargo\bin` vào `PATH`, chạy `cargo build --release --target wasm32-unknown-unknown -p aether-wasm`, rồi sao chép `target\wasm32-unknown-unknown\release\aether_wasm.wasm` thành `web\aether_core.wasm`. Nếu Cargo của bạn nằm ở thư mục khác, hãy chạy trực tiếp lệnh `cargo build` trên rồi sao chép thủ công tệp `.wasm` sang `web\aether_core.wasm`.

## 2. Biên dịch CLI và máy chủ native

Biên dịch hai chương trình không phụ thuộc crate ngoài ở chế độ release:

```powershell
cargo build --release -p aether-cli -p aether-server
```

Kết quả trên Windows là `target\release\aether-cli.exe` và `target\release\aether-server.exe` (trên Linux/macOS không có đuôi `.exe`).

## 3. Chạy máy chủ tĩnh cục bộ

Khởi động máy chủ tích hợp sẵn tại thư mục gốc kho mã:

```powershell
.\target\release\aether-server.exe 4173 web
```

Hai tham số đều tùy chọn: mặc định là cổng `4173` và thư mục gốc `web`. Máy chủ lắng nghe tại `127.0.0.1:<cổng>`, chỉ chấp nhận `GET` và `HEAD`, ánh xạ `/` sang `/index.html`, cung cấp `/health` (`{"status":"ok","sims":N}`) và `/api/sims`, phục vụ `/credit.json` từ `.audit/credit_latest.json` (trả 404 nếu chưa có), và giới hạn đọc tệp tĩnh trong `web_root`.

Bạn cũng có thể dùng bất kỳ máy chủ HTTP tĩnh nào khác trỏ vào `web/`, miễn là trả đúng MIME type: `.wasm` là `application/wasm`, `.webmanifest` là `application/manifest+json`, `.js`/`.mjs` là JavaScript. Không mở trực tiếp `web/index.html` qua `file://` vì ES module, `fetch` và `WebAssembly.instantiate` cần giao thức HTTP.

Mở giao diện studio trên trình duyệt hiện đại tại:

```text
http://127.0.0.1:4173/
```

## 4. Cài đặt như PWA và chế độ ngoại tuyến

- **Manifest và biểu tượng**: `web/manifest.webmanifest` đặt `display: "standalone"`, `start_url: "./"`, màu chủ đề và biểu tượng `./favicon.svg`. Dùng nút Cài đặt ứng dụng / Thêm vào màn hình chính của trình duyệt để cài đặt.
- **Service worker**: ứng dụng đăng ký `web/sw.js` (tên cache `aether-v27`). Service worker chỉ hoạt động trong ngữ cảnh bảo mật (`http://127.0.0.1`, `http://localhost` hoặc HTTPS).
- **Lưu đệm trước (precache)**: khi `install`, `web/sw.js` lưu sẵn vỏ ứng dụng (`index.html`, `styles.css`, `app.js`, `i18n*.js`, `aether_core.wasm`, `manifest.webmanifest`, `favicon.svg` và các font `.woff2` tự lưu trữ).
- **Chiến lược tải**: các yêu cầu điều hướng, tài liệu, script, style và tệp `.html`/`.js`/`.css`/`.wasm` dùng ưu tiên mạng (network-first) có dự phòng từ cache (và dự phòng `./index.html` khi điều hướng). Tài nguyên cùng nguồn khác và font dùng ưu tiên cache (cache-first). Riêng `/credit.json` không bao giờ được lưu cache.
- **Tăng phiên bản cache**: mỗi khi sửa bất kỳ tệp nào trong danh sách cache ở `web/` (đặc biệt là `aether_core.wasm`), hãy tăng `CACHE` trong `web/sw.js` (ví dụ từ `"aether-v27"` lên `"aether-v28"`). Khi kích hoạt (`activate`), worker sẽ xóa các cache cũ và gọi `clients.claim()`.

## 5. Chạy CLI

`aether-cli` chạy mô phỏng trực tiếp trên máy không cần trình duyệt:

```powershell
.\target\release\aether-cli.exe list
.\target\release\aether-cli.exe info nbody
.\target\release\aether-cli.exe run nbody 120 figure_eight
.\target\release\aether-cli.exe metrics nbody --steps 600 --preset figure_eight --format json
.\target\release\aether-cli.exe bench 60
.\target\release\aether-cli.exe validate
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
```

Xem đầy đủ danh sách lệnh và tuyến máy chủ tại [cli-server-guide.md](cli-server-guide.md).

## 6. Kiểm tra bản cài đặt

Chạy script kiểm tra tổng hợp từ thư mục gốc kho mã:

```powershell
pwsh -NoProfile -File tools/check-all.ps1
```

Script chạy lần lượt 4 bước và chỉ trả mã thoát `0` khi tất cả đều đạt:

1. `cargo test --workspace`
2. `pwsh -NoProfile -File tools/build-wasm.ps1`
3. `node tests/wasm_abi.mjs`
4. `node tests/i18n_check.mjs`

Để chạy thêm bài kiểm tra giao diện đầu-cuối (tùy chọn), giữ `aether-server` chạy ở cổng `4173` phục vụ `web/` rồi chạy `node tests/ui_e2e.mjs` (cần CLI `dev-browser`).
