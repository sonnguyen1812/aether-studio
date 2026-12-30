# Danh sách kiểm tra phát hành Aether (bản tiếng Việt)

Danh sách này dùng trước mỗi bản phát hành hoặc trước khi gộp thay đổi lớn vào Aether (Rust + WebAssembly). Mọi mục đều phản ánh đúng script và bộ kiểm thử hiện có trong kho.

## 1. Build WASM

- [ ] Đảm bảo đã cài target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`).
- [ ] Sau mọi thay đổi mã Rust trong `crates/`, build lại artifact WASM:
  ```powershell
  pwsh -NoProfile -File tools/build-wasm.ps1
  ```
- [ ] Xác nhận `tools/build-wasm.ps1` build `aether-wasm` ở profile `--release` và ghi đè `web/aether_core.wasm` trước khi chạy các kiểm tra Node.
- [ ] Đảm bảo `web/aether_core.wasm` mới được build từ mã nguồn hiện tại (không dùng lại bản cũ trước khi chạy `wasm_abi.mjs` và `i18n_check.mjs`).

## 2. Kiểm thử Rust (`cargo test --workspace`)

- [ ] Chạy toàn bộ workspace ở profile debug:
  ```powershell
  cargo test --workspace
  ```
- [ ] Xác nhận đủ unit test mô phỏng, 4 unit test máy chủ trong `crates/aether-server/src/main.rs` và 111 test tích hợp trong `crates/aether-core/tests/`:
  - `physics_validation` (80), `legacy_validation` (6), `convergence` (6), `property_fuzz` (5)
  - `sim_invariants` (1), `state_roundtrip` (1), `slime_mold_behavior` (8), `slime_mold_extra` (4)
- [ ] Lưu ý `state_roundtrip.rs` hiện ghi nhận tất cả sim là bỏ qua vì `Simulation` chưa có API `state_json`/`load_state`; kiểm tra `tested + skipped == total` vẫn đạt.
- [ ] Khi sửa riêng một mô phỏng hoặc máy chủ, chạy suite tương ứng (ví dụ `cargo test -p aether-core --test sim_invariants`, `cargo test -p aether-server`).

## 3. Kiểm tra Node / WASM / i18n

- [ ] Chạy quy trình CI cục bộ gồm đúng 4 bước tuần tự (`cargo test --workspace` -> `build-wasm.ps1` -> `wasm_abi.mjs` -> `i18n_check.mjs`):
  ```powershell
  pwsh tools/check-all.ps1
  ```
- [ ] Kiểm tra đầu ra `wasm_abi.mjs`: đủ `memory` và 26 hàm ABI bắt buộc, `aether_ping() === 1`, vùng nhớ tạm căn lề 16 byte (`>= 64` B; thực tế 4096 B), `>= 89` mô phỏng duy nhất, mỗi sim chạy 20 bước ở `640x480`, seed `1337`, colormap `9` (`copper`) với pixel/drawlist hữu hạn và JSON chỉ số hợp lệ; 4 deep check (`fpu_chain`, `quantum_walk`, `rayleigh_taylor`, `izhikevich_network`) và kiểm tính tất định (`fpu_chain`, `quantum_walk`) đều PASS.
- [ ] Kiểm tra đầu ra `i18n_check.mjs`: `>= 89` sim, 21 ID bắt buộc, `SIM_TRANSLATIONS` đầy đủ (`name_vi`, `category_vi`, `desc_vi`, `explain_vi >= 100`, `explain_en >= 50`, `controls_vi`, `presets_vi`, `options_vi`), từ khóa `Physarum` của `slime_mold`, đồng nhất khóa `UI_STRINGS` EN/VI, 14 khóa UI bắt buộc, `>= 12` phím tắt (có `Toggle language`) và nội suy `t("creditRemaining", ...)`.
- [ ] Chạy thủ công các kiểm tra **không nằm trong** `tools/check-all.ps1` (lưu ý kho chưa có `.github/workflows`):
  ```powershell
  node tests/i18n_logic.mjs
  node tests/static_ui_check.mjs
  ```
- [ ] `i18n_logic.mjs` xác nhận mặc định `vi`, `LANGS = ["vi", "en"]`, `t()`/`tShortcut`/`translateMetric`, `>= 89` bản dịch, `getSimText`/`getSimSearchHaystack`, lưu `aether-lang` và fallback ngôn ngữ không hợp lệ về `vi`.
- [ ] `static_ui_check.mjs` xác nhận móc DOM, `data-i18n*`, import `./i18n.js` và các tham chiếu tính năng mới trong `web/app.js`, `CACHE`/`ASSETS` của `web/sw.js`, trường `manifest.webmanifest` và export của `web/i18n.js`.
- [ ] (Tùy chọn) Chạy khói CLI bản `--release`: `aether-cli validate`, `aether-cli check-all`, `aether-cli fuzz`, `aether-cli convergence`, `aether-cli bench-suite`.

## 4. Máy chủ (`/health` và `/api/sims`)

- [ ] Khởi động máy chủ bản release tại `http://127.0.0.1:4173/`:
  ```powershell
  cargo run --release -p aether-server
  ```
- [ ] `GET /health` trả HTTP 200 và JSON hợp lệ đúng cấu trúc mà unit test `aether-server` kiểm tra.
- [ ] `GET /api/sims` trả HTTP 200, mảng JSON hợp lệ (`>= 76` mục theo unit test máy chủ và khớp danh sách `>= 89` sim trong WASM hiện tại), mỗi mục có `id`, `controls`, `presets`.
- [ ] Kiểm tra phục vụ tệp tĩnh từ `web/` với MIME đúng (`.wasm`, `.js`, `.html`, `.webmanifest`) và không lỗi 404 trên tài nguyên cần thiết.

## 5. Kiểm tra khói giao diện (UI smoke)

- [ ] Chạy `node tests/ui_e2e.mjs` khi máy chủ đang chạy (cần `dev-browser` CLI: `npm install -g dev-browser && dev-browser install`).
- [ ] **Chuyển ngôn ngữ VI/EN**: mặc định `lang="vi"` và `<html lang="vi">`; `#sim-explanation` và `#explanation-panel` hiển thị giải thích tiếng Việt đầy đủ (có `Physarum` cho `slime_mold`); bấm `#lang-toggle-btn` chuyển sang EN (nhãn nút `VI`) và ngược lại; khứ hồi `setLang("en")`/`setLang("vi")` không sót khóa thô; `localStorage["aether-lang"]` được lưu đúng.
- [ ] **Biểu đồ chỉ số (metrics chart)**: `#metric-history-panel` có canvas `#metric-history-canvas`, hiển thị đường lịch sử theo `plotKey`/`plotValue`; khi chưa có dữ liệu hiện `#metric-history-empty`; chỉ số luôn hữu hạn (không `NaN`/`inf`); nút `#metric-history-csv-btn` xuất CSV đúng cột và có thông báo toast.
- [ ] **Liên kết chia sẻ (share links)**: `#share-link-btn` / `#copy-url-btn` sao chép URL chứa trạng thái sim/preset/seed/tham số; mở lại URL trong tab mới khôi phục đúng mô phỏng và hiện toast `shareCopied`.
- [ ] **Bảng lệnh (command palette)**: `#command-palette-btn` hoặc phím tắt mở `#command-palette` / `#command-palette-dialog`; tìm kiếm được cả tên tiếng Việt lẫn tiếng Anh (`getSimSearchHaystack`), hiện nhóm mô phỏng và thao tác, trạng thái rỗng `#command-palette-empty` đúng, chọn lệnh thực thi ngay và `Escape` / `#command-palette-close` đóng sạch.
- [ ] **Xuất PNG (PNG export)**: `#export-png-btn` và `#toolbar-export-png-btn` tải xuống tệp PNG hợp lệ ở cả chế độ render pixel (`0`) và drawlist (`1`); cập nhật `#export-png-status` và toast `exportPngStarted`, không lỗi canvas.
- [ ] **Khói UI bổ sung** (theo `ui_e2e.mjs`): nút `btn-play`, `btn-step`, `btn-reset`, `btn-fullscreen`, `export-csv-btn`, `random-seed-btn`, `random-params-btn`, `next-preset-btn`; overlay trợ giúp (`?`/`Escape`); phím tắt `T`/`S`/`/`/`P`; sổ ghi chép, yêu thích, chủ đề, telemetry, thanh điều hướng di động, nhãn FPS; cỡ chữ tính toán `>= 11px`; không có lỗi trang hay `console.error`.

## 6. Kiểm tra liên kết tài liệu

- [ ] Mọi liên kết tương đối giữa `docs/testing.md`, `docs/kiem-thu-vi.md`, `docs/danh-sach-kiem-tra-phat-hanh-vi.md` và `docs/benchmarks.md` (nếu được dẫn chiếu) đều trỏ đúng tệp tồn tại, không link chết.
- [ ] Tên script, đường dẫn và số liệu kỳ vọng (`>= 89` sim, 111 test tích hợp, 4 bước `check-all.ps1`) đồng nhất giữa bản tiếng Anh và tiếng Việt.

## 7. Tăng phiên bản cache (Service Worker)

- [ ] Khi thay đổi bất kỳ tệp trong `web/` hoặc rebuild `web/aether_core.wasm`, tăng `CACHE` trong `web/sw.js` theo dạng `aether-vN` -> `aether-v(N+1)` (hiện phải `>= aether-v24`).
- [ ] Kiểm tra `ASSETS` trong `web/sw.js` precache đủ `./i18n.js`, `./i18n_ui.js`, `./i18n_sims_1.js`..`./i18n_sims_6.js`, `./manifest.webmanifest`, `./aether_core.wasm` và mọi tệp `web/i18n*.js` hiện có.
- [ ] Kiểm tra cứng tải lại (Ctrl+Shift+R hoặc xóa cache) để chắc chắn phiên bản WASM/JS mới được phục vụ.

## 8. Vệ sinh commit

- [ ] Chạy lại sạch `pwsh tools/check-all.ps1`, `node tests/i18n_logic.mjs` và `node tests/static_ui_check.mjs` sau thay đổi cuối cùng; đính kèm hoặc ghi nhận log PASS.
- [ ] Không commit tệp tạm, log chạy thử, ảnh chụp nháp hay artifact ngoài phạm vi (`web/aether_core.wasm` chỉ được cập nhật khi có thay đổi Rust tương ứng).
- [ ] Rà soát `git status` và `git diff`: không sót thay đổi ngoài ý muốn, giữ phạm vi commit gọn theo một mục đích rõ ràng, thông điệp commit nêu rõ thành phần thay đổi.
