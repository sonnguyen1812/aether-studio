# Hướng dẫn kiểm thử Aether

Tài liệu này mô tả toàn bộ các tầng kiểm thử của Aether (studio vật lý tính toán Rust + WebAssembly), cách chạy cục bộ, ngân sách thời gian chạy và quy ước khi thêm kiểm thử mới.

## Điều kiện tiên quyết

- Rust toolchain có target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`).
- Node.js 22+ cho các script ESM không phụ thuộc gói ngoài trong `tests/*.mjs` (không cần `npm install`).
- PowerShell 7 (`pwsh`) cho các script `tools/*.ps1`. `tools/check-all.ps1` tự thêm `$env:CARGO_HOME\bin` (hoặc `$HOME\.cargo\bin`) vào `PATH`.
- `dev-browser` CLI cho kiểm thử giao diện đầu-cuối: `npm install -g dev-browser && dev-browser install`.
- Sau mọi thay đổi mã Rust, phải build lại `web/aether_core.wasm` bằng `tools/build-wasm.ps1` trước khi chạy các kiểm tra WASM/Node.

## Bản đồ các tầng kiểm thử

### 1. Tầng Rust (`cargo test --workspace`)

`cargo test --workspace` chạy unit test (mô phỏng + 4 test máy chủ) và 111 test tích hợp ở profile debug:

| Nhóm kiểm thử | Vị trí | Phạm vi kiểm tra |
| --- | --- | --- |
| Unit test mô phỏng | `crates/aether-core/src/sims/*.rs` (`#[cfg(test)]`) | Kiểm tra số học và hành vi cục bộ cho từng mô phỏng. |
| Unit test máy chủ | `crates/aether-server/src/main.rs` (`#[cfg(test)]`) | 4 test HTTP/phục vụ tệp tĩnh: ánh xạ MIME, JSON `/health`, `/api/sims` (`>= 76` mục) và `json_route_body` cho tuyến có/không tồn tại. |
| Kiểm định vật lý | `crates/aether-core/tests/physics_validation.rs` | 80 test xuyên mô phỏng qua API công khai `Simulation`: bảo toàn (năng lượng, chuẩn, màu nhuộm/khối lượng, hạt, xung lượng), ổn định và chặn biên, bất biến (`div B`, trải `p_c`, hiệu suất Carnot, quan hệ tán sắc, hệ số Doppler, tuế sai Larmor), phản ứng định tính và tính hữu hạn/biên của drawlist/render. |
| Kiểm định kế thừa | `crates/aether-core/tests/legacy_validation.rs` | 6 test độc lập qua API công khai: truyền/phản xạ xung sóng, bảo toàn năng lượng con lắc biên độ nhỏ, hấp dẫn Lorenz bị chặn/phân kỳ, mẫu và cận khối lượng phản ứng-khuếch tán, trật tự Ising nhiệt độ thấp/cao, bảo toàn hạt sạt lở sandpile. |
| Hội tụ số | `crates/aether-core/tests/convergence.rs` | 6 test bậc hội tụ: RK4 bậc ~4, Velocity Verlet giảm trôi ~4 lần, FFT 1D/2D khứ hồi + Parseval, N-body figure-8 theo tỉ lệ `dt`, bảo toàn chuẩn lượng tử qua 100 bước, độ trôi `theta` của Barnes-Hut. |
| Thuộc tính / fuzz | `crates/aether-core/tests/property_fuzz.rs` | 5 test toàn engine ở `240x180`: tính duy nhất registry (`all_meta`), mọi sim chạy/render hữu hạn, tham số hợp lệ ngẫu nhiên + fuzz con trỏ (3 cấu hình/sim), mọi preset áp dụng được, tính tất định cùng seed và JSON chỉ số hợp lệ. |
| Bất biến mô phỏng | `crates/aether-core/tests/sim_invariants.rs` | 1 lượt quét toàn bộ sim ở `320x240` (seed 42): tạo + 3 bước kiểm chỉ số và chỉ số chính hữu hạn; render field hoặc drawlist khác rỗng/hữu hạn với bước nhảy 8/7; mọi preset áp dụng được với chỉ số hữu hạn; mọi điều khiển không phải nút được thử qua các giá trị; con trỏ xuống/kéo/cuộn/nhả tại tâm giữ chỉ số hữu hạn. |
| Khứ hồi trạng thái | `crates/aether-core/tests/state_roundtrip.rs` | 1 lượt quét toàn bộ sim ở `800x600` (seed 1337): chạy 5 khung, kiểm khóa không rỗng và chỉ số/chỉ số chính hữu hạn, sau đó chạy tiếp 3 bước cho bản gốc và bản khôi phục. Hiện tất cả sim được ghi nhận là bỏ qua vì `Simulation` chưa có API tuần tự hóa `state_json`/`load_state`; test kiểm tra `tested + skipped == total`. |
| Hành vi nấm nhầy | `crates/aether-core/tests/slime_mold_behavior.rs` | 8 test tích hợp Physarum: mê cung đường đi ngắn nhất, mạng kiếm ăn, hóa hướng tránh muối, đồng bộ/đảo dòng streaming, tập quán/phục hồi, con trỏ thức ăn/chất xua, khứ hồi tham số mọi điều khiển, tất định cùng seed. |
| Bổ sung nấm nhầy | `crates/aether-core/tests/slime_mold_extra.rs` | 4 test bổ sung qua API công khai `SlimeMoldSim`: con trỏ thức ăn/chất xua thay đổi trường render với chỉ số hữu hạn, khứ hồi tham số 12 điều khiển, chuyển chế độ hành vi (`foraging`/`maze`/`streaming`/`memory` + fallback không hợp lệ) đặt lại bước gọn gàng, tất định cùng seed và phân kỳ khi khác seed. |

### 2. Tầng Node / WASM và giao diện (`tests/*.mjs`)

- **`node tests/wasm_abi.mjs`** — Nạp `web/aether_core.wasm` qua `WebAssembly.instantiate`. Kiểm tra `memory`, đầy đủ hàm ABI C (`aether_ping`, `aether_list_meta_ptr/len`, `aether_scratch_ptr/len`, `aether_create`, `aether_resize`, `aether_reset`, `aether_apply_preset`, `aether_step`, `aether_set_param_f64/bool/str`, `aether_pointer`, `aether_render`, `aether_pixel_ptr/len/width/height`, `aether_segments_ptr/len`, `aether_circles_ptr/len`, `aether_background`, `aether_metrics_ptr/len`), `aether_ping() === 1`, buffer tạm căn lề 16 byte (`scratchCap >= 64`) và JSON siêu dữ liệu có `>= 89` mô phỏng duy nhất (kèm điều khiển và preset không rỗng). Sau đó chạy mọi sim ở `640x480`, seed `1337`, 20 bước `dt = 1/60`, colormap `9` (`copper`): preset đầu, điều khiển range/toggle/select, sự kiện con trỏ, render pixel (`0`) hoặc drawlist (`1`, bước nhảy 8/7) và phân tích JSON chỉ số.
- **`node tests/i18n_check.mjs`** — Nạp `web/aether_core.wasm` và `web/i18n.js`. Kiểm `>= 89` sim, 21 ID bắt buộc, độ đầy đủ `SIM_TRANSLATIONS` (`name_vi`, `category_vi`, `desc_vi`, `explain_vi >= 100` ký tự, `explain_en >= 50` ký tự, mọi điều khiển không phải nút, preset và tùy chọn select), từ khóa Physarum (`>= 3` từ như `Tero`, `Jones`, `shuttle`, `con ch`, `quen`, `dự đoán`, `mạch`), đồng nhất khóa EN/VI của `UI_STRINGS`, 14 khóa UI bắt buộc, `>= 12` phím tắt (có `Toggle language`), nội suy `t("creditRemaining", ...)` và giải thích tiếng Việt không rỗng cho mọi sim.
- **`node tests/i18n_logic.mjs`** — Kiểm thử logic ESM không phụ thuộc cho `web/i18n.js` (cài stub `localStorage`, `window.location`, `location`, `document` trước khi import): ngôn ngữ mặc định `vi` và `document.documentElement.lang`, `LANGS = ["vi", "en"]`, `t()` tra cứu/nội suy/fallback khóa thiếu, `tShortcut`, `translateMetric` ở cả hai ngôn ngữ, `>= 89` mục `SIM_TRANSLATIONS` cùng mẫu (`slime_mold`, `lorenz`, `fpu_chain`, `quantum_walk`), `getSimText`/`getSimSearchHaystack` trên mọi sim, và `toggleLang` chuyển/lưu bền khóa `aether-lang` cùng fallback ngôn ngữ không hợp lệ về `vi`.
- **`node tests/static_ui_check.mjs`** — Kiểm tra tĩnh `web/index.html`, `web/app.js`, `web/sw.js`, `web/i18n.js` và `web/manifest.webmanifest`: móc DOM (`#lang-toggle-btn`, `#sim-explanation`, `#explanation-panel`), `<html lang="vi">`, liên kết manifest, mọi khóa `data-i18n*` tồn tại ở cả `UI_STRINGS.en` và `UI_STRINGS.vi`, `app.js` nhập `./i18n.js` và dùng các hàm i18n, tiền tố cache `"aether-"` và danh sách `ASSETS` của service worker, các trường manifest hợp lệ và export của `i18n.js`.
- **`node tests/ui_e2e.mjs`** — Kiểm thử khói trình duyệt bằng `dev-browser` CLI tới `http://127.0.0.1:4173/` (cần chạy trước `cargo run --release -p aether-server`): kiểm tra kết nối (hết hạn 3 s), chờ `window.__aether`, tạm dừng vòng rAF, chọn và kiểm từng sim trong `#sim-select`, các nút bắt buộc, trạng thái phát/tạm dừng, overlay trợ giúp (`?`/`Escape`), phím tắt (`T`/`S`/`/`/`P`), biểu đồ, sổ ghi chép, xuất PNG/CSV/trạng thái, yêu thích, chủ đề, telemetry, thanh điều hướng di động, nhãn FPS, ngôn ngữ mặc định `vi` và khứ hồi `setLang("en")`/`setLang("vi")`, cỡ chữ `>= 11px`, không có lỗi trang hay `console.error`.

## Cách chạy kiểm thử

Chạy toàn bộ kiểm thử Rust natively:

```powershell
cargo test --workspace
```

Chạy từng suite khi đang sửa đổi:

```powershell
cargo test -p aether-core --test physics_validation
cargo test -p aether-core --test legacy_validation
cargo test -p aether-core --test convergence
cargo test -p aether-core --test property_fuzz
cargo test -p aether-core --test sim_invariants
cargo test -p aether-core --test state_roundtrip
cargo test -p aether-core --test slime_mold_behavior
cargo test -p aether-core --test slime_mold_extra
cargo test -p aether-core slime_mold
cargo test -p aether-server
```

Chạy quy trình kiểm tra tuần tự giống CI cục bộ (`tools/check-all.ps1` gồm 4 bước: `cargo test --workspace` -> `pwsh -NoProfile -File tools/build-wasm.ps1` -> `node tests/wasm_abi.mjs` -> `node tests/i18n_check.mjs`, in `==> <bước>` và `PASS:`/`FAIL:`, trả mã thoát khác 0 nếu có bước lỗi):

```powershell
pwsh tools/check-all.ps1
```

Chạy các kiểm tra Node/UI không nằm trong `check-all.ps1` (repo hiện chưa có `.github/workflows`):

```powershell
node tests/i18n_logic.mjs
node tests/static_ui_check.mjs
# Với ui_e2e.mjs, chạy nền trước: cargo run --release -p aether-server
node tests/ui_e2e.mjs
```

Kiểm tra khói bổ sung từ CLI bản release (`aether-cli validate`, `check-all`, `fuzz [seeds]`, `convergence`, `bench` / `bench-suite`).

## Ngân sách thời gian chạy và giới hạn WASM

- **Ngân sách khung tương tác**: 60 Hz = 16,67 ms/khung tổng (bước native + render Rust + WASM + Canvas2D + chỉ số/UI). Luôn benchmark bản `--release` (profile workspace: `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) bằng trung vị 3 lần đo `aether-cli bench-suite` ở `640x480`, seed `1337`, `dt = 1/60`.
- **Các sim nặng native**: `seismic`, `mhd`, `gpe`, `cahn_hilliard`, `slime_mold`, `percolation` (và `fluid`, `wave`, `turing`, `ising_3d`, `hopfield`, `izhikevich_network`, `rayleigh_benard`).
- **Giới hạn WASM và trình duyệt**: chuỗi truyền qua buffer tạm 4096 byte; `web/app.js` giới hạn DPR tối đa 2, kích thước vùng vẽ tối thiểu `200x200`, thăm dò chỉ số giới hạn 160 ms; `ui_e2e.mjs` nghỉ 30 ms mỗi sim và chạy `dev-browser --timeout 120 run` với giới hạn tiến trình 180 s.

## Cách thêm kiểm thử mới

1. **Chọn đúng vị trí**: bất biến vật lý xuyên mô phỏng vào `physics_validation.rs` (kiểm tra kế thừa độc lập vào `legacy_validation.rs`); nghiên cứu bậc số/bước thời gian vào `convergence.rs`; bất biến toàn engine vào `property_fuzz.rs` (tự phủ mọi sim từ `all_meta()`); quét siêu dữ liệu/điều khiển/preset/con trỏ/render/chỉ số vào `sim_invariants.rs`; khứ hồi trạng thái vào `state_roundtrip.rs`; quy trình hành vi riêng của sim vào tệp tích hợp chuyên biệt như `slime_mold_behavior.rs` hoặc `slime_mold_extra.rs`; tuyến HTTP vào `crates/aether-server/src/main.rs`; kiểm tra đơn vị nhỏ vào khối `#[cfg(test)] mod tests` cuối tệp `.rs` của sim.
2. **Dùng API công khai**: khởi tạo (`Sim::new(w, h, seed)` hoặc `AetherEngine::new()` + `create(id, w, h, seed)`), gọi `apply_preset(...)`, `set_param(...)`, bước số bước cố định ở `1.0 / 60.0`, rồi kiểm tra `metrics()` / accessor kiểu / đầu ra `render`. Tận dụng helper sẵn có như `metric_f64`, `assert_drawlist_finite` trong `physics_validation.rs` và `assert_finite_buffers`, `assert_metrics_json` trong `property_fuzz.rs`.
3. **Giữ tính tất định và biên**: dùng seed cố định, tránh ngưỡng theo đồng hồ thực, kiểm tra trôi chuẩn/biên tương đối thay vì số thực tuyệt đối, luôn kiểm `is_finite()` trên mọi giá trị và JSON chỉ số (không có `NaN`/`inf`), và nhớ bố cục drawlist: segment 8 `f32`, circle 7 `f32`.
4. **Kiểm soát thời gian chạy**: dùng độ phân giải nhỏ (`240x180`, `160x120`) và số bước ngắn cho smoke/fuzz; chỉ dùng `800x600` cho nghiên cứu vật lý cần độ phân giải không gian. Ưu tiên một test tập trung cho một bất biến với thông báo lỗi mô tả rõ nguyên nhân.
5. **Đăng ký sim/chuỗi UI mới**: khi thêm mô phỏng, điều khiển, preset hoặc tùy chọn select, cần bổ sung `SIM_TRANSLATIONS` trong `web/i18n.js` (được kiểm bởi `i18n_check.mjs` và `i18n_logic.mjs`), siêu dữ liệu/điều khiển/preset hợp lệ (kiểm bởi `wasm_abi.mjs`, `property_fuzz.rs`, `sim_invariants.rs`), móc UI tĩnh/manifest/service worker tương ứng (kiểm bởi `static_ui_check.mjs`), và build lại `web/aether_core.wasm`.
