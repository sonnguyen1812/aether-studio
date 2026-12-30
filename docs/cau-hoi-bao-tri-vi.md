# Câu hỏi thường gặp cho người bảo trì Aether (Tiếng Việt)

Tài liệu hỏi–đáp nhanh cho lập trình viên bảo trì Aether (Rust + WebAssembly). Quy trình chi tiết nằm ở `docs/dong-gop-vi.md`, `docs/testing.md`, `docs/localization.md` và `docs/khac-phuc-su-co-vi.md`.

## 1. Làm sao thêm một mô phỏng mới?

1. **Tạo module** `crates/aether-core/src/sims/<id>.rs`:
   - Khai báo `pub struct <Name>Sim`, `pub const META: SimMeta` (gồm `id`, `name`, `category`, `description`, `equation`, `controls`, `presets`, `default_colormap`).
   - Viết `pub fn new(width: u32, height: u32, seed: u64) -> Self`: kẹp kích thước `>= 64`, đổi `seed == 0` thành `1337`, gọi `reset()`.
   - Cài `Simulation`: `set_param` kẹp biên và `param` phản chiếu đúng mọi khóa; `primary_metric` trả chỉ số chính; cài `render_field` (trả `true`, ghi RGBA qua `write_field`/`colormaps`) hoặc `render_drawlist` (trả `true`, segments 8 `f32`/đoạn, circles 7 `f32`/hình).
   - Nếu có control `select`, khai báo đủ `SelectOption` (giá trị/nhãn); nếu có `button`, đặt hành vi trong `set_param` hoặc `apply_preset`.
2. **Đăng ký trong `crates/aether-core/src/sims/mod.rs`**:
   - Thêm `pub mod <id>;`.
   - Thêm nhánh `"<id>" => Some(Box::new(<id>::<Name>Sim::new(width, height, seed)))` trong `create_sim`.
   - Thêm `&<id>::<Name>Sim::META` vào cuối `all_meta()`. Thứ tự trong `all_meta()` quyết định thứ tự metadata, `property_fuzz`, `bench`, `validate` và `/api/sims`.
3. **Thêm bản dịch i18n**: bổ sung mục theo `id` vào `web/i18n_sims_1.js` … `web/i18n_sims_6.js` (hoặc `SLIME_MOLD_I18N` trong `web/i18n.js`) với đủ các trường bắt buộc ở mục 2. Nếu tạo file `web/i18n_sims_N.js` mới, phải import trong `web/i18n.js`, gộp vào `SIM_TRANSLATIONS`, thêm vào `ASSETS` và tăng `CACHE` trong `web/sw.js`.
4. **Thêm kiểm thử xác thực**:
   - `#[cfg(test)] mod tests` trong file `.rs` cho kiểm tra thuần/nhỏ (preset, control, pointer, render không rỗng, metrics hữu hạn).
   - Bất biến vật lý xuyên mô phỏng vào `crates/aether-core/tests/physics_validation.rs` (hoặc file chuyên đề như `slime_mold_behavior.rs`); nếu sửa tích phân/thuật toán số, thêm nghiên cứu bậc hội tụ vào `convergence.rs`.
   - `property_fuzz.rs`, `sim_invariants.rs`, `wasm_abi.mjs`, CLI `validate`, `check-all`, `fuzz`, `bench`/`bench-suite` tự quét `all_meta()`. Nếu cần nghiên cứu hội tụ riêng, thêm vào `run_convergence()` trong `crates/aether-cli/src/bench.rs`.
5. **Cập nhật tài liệu & rebuild WASM**: điền `META.description`/`equation` và phần giải thích `explain_vi`/`explain_en`; cập nhật bảng benchmark và số đếm trong `docs/` liên quan; chạy `pwsh tools/build-wasm.ps1` để tạo `web/aether_core.wasm`.

## 2. Giữ `i18n_check.mjs` và `static_ui_check.mjs` luôn xanh

- **`node tests/i18n_check.mjs`** đọc metadata từ `web/aether_core.wasm` nên **phải rebuild WASM trước** nếu vừa sửa Rust:
  - Yêu cầu `>= 89` mô phỏng và đủ 21 ID bắt buộc (`slime_mold`, `double_pendulum`, `bz_reaction`, …).
  - Mỗi mục trong `SIM_TRANSLATIONS` cần `name_vi`, `category_vi`, `desc_vi`, `explain_vi` (`>= 100` ký tự), `explain_en` (`>= 50` ký tự), `controls_vi` cho mọi control `type !== "button"`, `options_vi` cho mọi giá trị của control `select`, và `presets_vi` cho mọi preset. Ngăn đoạn bằng `\n\n`.
  - Riêng `slime_mold`: `explain_vi` phải chứa `Physarum` và ít nhất 3 từ khóa trong `Tero`, `Jones`, `shuttle`, `con ch`, `quen`, `dự đoán`, `mạch`.
  - `UI_STRINGS.en` và `UI_STRINGS.vi` (`web/i18n_ui.js`) phải khớp khóa (gồm cả `shortcuts` và `metrics`), có 14 khóa UI bắt buộc, `>= 12` phím tắt gồm `Toggle language`, và `t("creditRemaining", { usd, hours })` phải nội suy đủ cả hai giá trị ở cả hai ngôn ngữ.
- **`node tests/static_ui_check.mjs`** kiểm tra tĩnh HTML/JS/SW/manifest:
  - `web/index.html` có `<html lang="vi">`, `<link rel="manifest" href="./manifest.webmanifest">`, các hook `#lang-toggle-btn`, `#sim-explanation`, `#explanation-panel`, `#metric-history-*`, `#share-link-btn`, `#toolbar-export-png-btn`, `#export-png-status`, `#command-palette*`; mọi khóa `data-i18n`, `data-i18n-title`, `data-i18n-aria`, `data-i18n-placeholder` phải có trong cả `UI_STRINGS.en` và `UI_STRINGS.vi`.
  - `web/app.js` import `./i18n.js`, tham chiếu `t(`, `simText`, `renderExplanation`, `applyLanguage`, `lang-toggle-btn` và các handler xuất/CSV/command palette, đồng thời parse sạch qua `vm.Script`.
  - `web/sw.js` có `CACHE` khớp `aether-v<N>` (`N >= 24`) và `ASSETS` chứa đủ `aether_core.wasm`, `manifest.webmanifest`, cùng toàn bộ file `i18n*.js` hiện có trong `web/`.
  - `manifest.webmanifest` là JSON hợp lệ (`name`, `short_name`, `start_url`, `display`, `icons`); `web/i18n.js` export `t`, `getLang`, `setLang`, `getSimText`, `SIM_TRANSLATIONS`.
- **`node tests/i18n_logic.mjs`** chạy không cần trình duyệt: kiểm tra ngôn ngữ mặc định `vi`, chuyển `vi`/`en` và lưu `localStorage["aether-lang"]`, `t()`, `tShortcut`, `translateMetric`, `getSimText`, `getSimSearchHaystack` trên mọi mô phỏng.
- Lưu ý: `tools/check-all.ps1` chỉ chạy 4 bước (`cargo test --workspace` → `build-wasm.ps1` → `wasm_abi.mjs` → `i18n_check.mjs`). Hãy chạy tay `i18n_logic.mjs`, `static_ui_check.mjs` và (khi đổi UI) `ui_e2e.mjs`; repo hiện chưa có `.github/workflows`.

## 3. Cache busting trong `web/sw.js`

- `web/sw.js` khai báo `CACHE = "aether-v<N>"` (hiện `aether-v27`) và mảng `ASSETS` (HTML/CSS/JS/i18n/WASM/manifest/font).
- Chiến lược: `network-first` cho `.html`, `.js`, `.css`, `.wasm` (và navigation/script/style), `cache-first` cho asset tĩnh khác, bỏ qua `/credit.json`. `install` precache `ASSETS` rồi gọi `skipWaiting()`; `activate` xóa mọi cache khác `CACHE` hiện tại.
- Khi thêm/xóa file trong `web/` hoặc phát hành thay đổi vỏ UI: thêm mọi file mới vào `ASSETS`, tăng số hiệu `CACHE` (ví dụ `aether-v27` → `aether-v28`). Luôn giữ tiền tố `aether-v` và số `>= 24` để `static_ui_check.mjs` không báo lỗi.
- Khi trình duyệt vẫn giữ bundle cũ lúc kiểm thử: `Ctrl+Shift+R`, hoặc DevTools → Application → Service Workers → **Unregister** rồi xóa Cache Storage cũ. `aether-server` đã gửi `Cache-Control: no-cache` cho `html/css/js/mjs/wasm` và `no-store` cho file khác.

## 4. Cập nhật số đếm mô phỏng đồng bộ

Mỗi khi thêm bớt mô phỏng, cần rà soát các nơi đang ghi số đếm hoặc ngưỡng tối thiểu:
- `tests/i18n_check.mjs`: `MIN_SIM_COUNT` (`89`), `REQUIRED_SIM_IDS`, `SLIME_MOLD_KEYWORDS`.
- `tests/wasm_abi.mjs` và `tests/i18n_logic.mjs`: ngưỡng `>= 89` mô phỏng.
- `crates/aether-server/src/main.rs`: test `/api/sims` hiện yêu cầu `>= 76` mục.
- Tài liệu: `docs/testing.md`, `docs/dong-gop-vi.md`, `docs/contributing.md`, `docs/code-tour-vi.md`, `docs/khac-phuc-su-co-vi.md` (`sims=89`) và bảng benchmark trong `docs/benchmarks.md`.
- Nguồn sự thật cuối cùng là `all_meta()` trong `crates/aether-core/src/sims/mod.rs`; kiểm tra nhanh bằng `aether-cli list` hoặc `Invoke-RestMethod http://127.0.0.1:4173/health`.

## 5. Xử lý test chậm hoặc chập chờn (flaky)

- **Chống flaky**: cố định seed (`1337` hoặc `1000 + s`), không đặt ngưỡng thời gian wall-clock, so sánh độ trôi tương đối thay vì khớp số thực tuyệt đối, luôn kiểm tra hữu hạn (`is_finite()`, không `NaN`/`inf`) và kích thước drawlist (`segments % 8 == 0`, `circles % 7 == 0`).
- **Đo hiệu năng đúng cách**: `cargo test --workspace` chạy debug; khi đo hiệu năng luôn dùng bản `--release` qua `aether-cli bench-suite 60` (trung vị 3 lần, `640x480`, seed `1337`, `dt = 1/60`).
- **Test chậm**: giữ độ phân giải nhỏ (`160x120`/`240x180`, `320x240` cho `sim_invariants`, `800x600` chỉ cho nghiên cứu cần độ phân giải như `state_roundtrip`/figure-8); khi lặp nhanh chạy riêng từng suite:
  ```powershell
  cargo test -p aether-core --test physics_validation
  cargo test -p aether-core --test convergence
  cargo test -p aether-core --test property_fuzz
  ```
- **Smoke CLI bổ sung** (bản release): `aether-cli validate` (`320x240`, 20 bước), `aether-cli check-all` (`480x360`, 15 bước), `aether-cli fuzz 8`, `aether-cli convergence`.
- **`tests/ui_e2e.mjs`**: cần server đang chạy (`cargo run --release -p aether-server`), `dev-browser` đã cài (`npm install -g dev-browser && dev-browser install`), kiểm tra `http://127.0.0.1:4173/` trong 3 s và giới hạn tiến trình 180 s; mỗi mô phỏng nghỉ 30 ms nên suite này nhạy với máy chậm hoặc server chưa sẵn sàng.
- Nếu `wasm_abi.mjs` hoặc `i18n_check.mjs` lỗi sau khi sửa Rust, nhiều khả năng quên rebuild `web/aether_core.wasm`.

## 6. RNG và tính tất định

- Mọi mô phỏng phải tất định theo `seed`: cùng seed + cùng chuỗi tham số/preset/pointer trên cùng target và profile phải cho kết quả và metrics giống nhau.
- Không dùng đồng hồ thời gian thực, `rand` không seed hoặc trạng thái toàn cục phụ thuộc môi trường trong `step()`. Dùng PRNG nội bộ có seed như LCG hệ số `6364136223846793005` (xem `slime_mold.rs`) hoặc `crates/aether-core/src/math/rng.rs`.
- Quy ước thường dùng: `seed == 0` quy về `1337`; `reset()` khởi tạo lại từ seed; đổi tham số cấu trúc (`behavior_mode`, `agents`, `seed`, …) phải gọi `reset()`.
- `property_fuzz.rs` kiểm tra cùng seed cho cùng kết quả; `slime_mold_extra.rs` còn kiểm tra cùng seed trùng và khác seed phân kỳ.
- Lưu ý: bản native `x86_64` và `wasm32-unknown-unknown` có thể lệch bit cuối do FMA và hàm siêu việt. Khi gỡ lỗi, so sánh trong cùng target/build profile.

## 7. Lỗi build và môi trường thường gặp

- **PowerShell không nhận `cargo`**: thêm `$env:USERPROFILE\.cargo\bin` (trên máy hiện tại là `C:\Users\AvadaGroup\.cargo\bin`) vào `$env:PATH`; `tools/build-wasm.ps1` và `tools/check-all.ps1` đã tự nạp `PATH`.
- **Thiếu target WASM**: chạy `rustup target add wasm32-unknown-unknown` rồi mở PowerShell mới nếu cần.
- **`Access is denied` / `os error 5` khi build lại `aether-server.exe`**: trên Windows không ghi đè được `.exe` đang chạy; dừng server (`Ctrl+C`), build lại rồi khởi động lại.
- **Cổng `4173` bị chiếm**: chạy cổng khác (`aether-server.exe 4174 web`) hoặc tìm tiến trình giữ cổng bằng `Get-NetTCPConnection -LocalPort 4173 -State Listen` rồi dừng.
- **WASM không tải được / MIME sai / file 0 byte**: chạy `pwsh tools/build-wasm.ps1`, phục vụ qua `aether-server` (trả `Content-Type: application/wasm` và kiểm tra đường dẫn `web_root`), tránh server tĩnh thiếu MIME `.wasm`.
- **Canvas trống hoặc drawlist lỗi**: kiểm tra Console/Network, chọn sim field đơn giản (`wave`/`fluid`) để tách lỗi WASM với lỗi Canvas2D; kích thước tối thiểu `200x200`, DPR tối đa `2`.
- **Mô phỏng nặng làm tụt FPS** (`seismic`, `mhd`, `gpe`, `cahn_hilliard`, `slime_mold`, `percolation`, raymarch): giảm `time_scale`/`dt`/số hạt hoặc thu nhỏ canvas; đo lại bằng `aether-cli bench-suite 60` để phân biệt chi phí Rust với Canvas2D/JS.
- **Lỗi ABI khi gọi WASM từ JS**: luôn gọi `*_ptr()`/`*_len()` trước khi tạo `Uint8Array`/`Float32Array` vì bộ nhớ WASM có thể tăng và làm view cũ bị tách; giữ hợp đồng 26 export và scratch 4096 byte căn 16 byte theo `docs/wasm-abi.md`.
