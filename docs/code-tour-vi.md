# Hướng dẫn khảo sát mã nguồn Aether

Aether là studio vật lý tính toán viết bằng Rust + WebAssembly: lõi mô phỏng thuần Rust, các lớp bọc mỏng cho WASM/CLI/server, và giao diện web tĩnh.

## 1. Cấu trúc kho mã nguồn

- `Cargo.toml` — workspace gồm 4 crate (`aether-core`, `aether-wasm`, `aether-cli`, `aether-server`). Profile release bật `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
- `crates/aether-core/` — thư viện lõi dùng chung:
  - `src/math/` — các công cụ toán học tái sử dụng (`fft`, `noise`, `ode`, `rng`, `vec2`, `vec3`).
  - `src/engine/` — trait `Simulation`, `AetherEngine`, `ParamSpec`/`ParamValue`, tuần tự hóa metadata JSON (`list_meta_json`), `colormaps.rs` (12 bảng màu + `write_field_rgba`), `drawlist.rs` (`DrawList`).
  - `src/sims/` — 89 mô phỏng vật lý cùng `mod.rs` chứa factory (`create_sim`) và danh sách đăng ký (`all_meta`).
- `crates/aether-wasm/` — crate `cdylib` xuất các hàm C-ABI `aether_*` trên một `OnceLock<Mutex<AetherEngine>>` toàn cục, bộ nhớ đệm metadata `OnceLock<Vec<u8>>` và bộ đệm nháp (scratch) 4096 byte căn lề 16 byte.
- `crates/aether-cli/` — công cụ dòng lệnh để chạy, kiểm định, fuzz, xuất ảnh, báo cáo và benchmark mô phỏng (`main.rs` + `bench.rs`).
- `crates/aether-server/` — HTTP server tối giản chỉ dùng thư viện chuẩn (`TcpListener`), phục vụ thư mục `web/` cùng `/api/sims`, `/health` và `/credit.json`.
- `web/` — giao diện web tĩnh (`index.html`, `app.js`, `i18n.js`, `i18n_ui.js`, `i18n_sims_1..6.js`, CSS, `sw.js`). Tệp `web/aether_core.wasm` được biên dịch từ `aether-wasm`.
- `tools/` — script PowerShell biên dịch và kiểm tra (`build-wasm.ps1`, `check-all.ps1`).
- `tests/` — kiểm tra bằng Node (`wasm_abi.mjs`, `i18n_check.mjs`).
- `docs/` — tài liệu cho lập trình viên.

## 2. Trait `Simulation` và vòng đời mô phỏng

Được định nghĩa tại `crates/aether-core/src/engine/mod.rs`:

```rust
pub trait Simulation: Send {
    fn meta(&self) -> &'static SimMeta;
    fn resize(&mut self, width: u32, height: u32);
    fn reset(&mut self);
    fn step(&mut self, dt: f32);
    fn set_param(&mut self, key: &str, value: ParamValue);
    fn param(&self, key: &str) -> Option<ParamValue>;
    fn apply_preset(&mut self, preset_id: &str);
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32);
    fn metrics(&self) -> Vec<(String, String)>;
    fn primary_metric(&self) -> Option<(String, f64)> { None }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool { false }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool { false }
}
```

`SimMeta` mô tả metadata tĩnh cho UI: `id`, `name`, `category`, `description`, `equation`, `controls: &[ParamSpec]`, `presets: &[PresetSpec]` và `default_colormap`.

Điều khiển được khai báo bằng các hàm `const fn` trên `ParamSpec`: `range`, `range_unit`, `select` (với `SelectOption` giá trị/nhãn), `toggle` và `button`. Giá trị lúc chạy dùng `ParamValue::{Float, Int, Bool, Str}` với các hàm chuyển đổi (`as_f64`, `as_i64`, `as_bool`, `as_str`) và `to_json`.

Vòng đời thông qua `AetherEngine`:
1. `create(id, width, height, seed)` kẹp kích thước tối thiểu `>= 64` (engine mặc định `800x600`, seed `1337`) rồi gọi `sims::create_sim`, khởi tạo `Box::new(<Sim>::new(width, height, seed))`.
2. `resize` chuyển tiếp tới `Simulation::resize`; `reset` khởi tạo lại trạng thái từ hạt giống (seed).
3. Mỗi khung hình, host gọi `step(dt)` (thường `dt = 1/60`).
4. Tương tác người dùng đi qua `set_param`, `apply_preset` và `pointer` (`Down`, `Move`, `Up`, `Wheel`; `buttons & 1` chuột trái, `buttons & 2` chuột phải).
5. Host gọi `render(colormap)` và định kỳ đọc `metrics_json()`.

Xem `crates/aether-core/src/sims/slime_mold.rs` như ví dụ tham chiếu đa chế độ (`SlimeMoldSim`):
- Các bảng tĩnh `CONTROLS`, `PRESETS`, `MODE_OPTS` cung cấp dữ liệu cho `SimMeta::META`.
- LCG tất định (`rand`, hệ số `6364136223846793005`) khởi tạo từ `seed` (mặc định `1337`).
- Bốn chế độ (`foraging`, `maze`, `streaming`, `memory`) phân nhánh trong `step`, `reset`/`init_layout` và `render_field`; các lưới có kích thước `GW=160 x GH=120`, `MW=48 x MH=32`, `SW=16 x SH=12`.
- `set_param` kẹp biên giá trị và gọi `reset()` khi đổi tham số cấu trúc (`behavior_mode`, `agents`, `seed`); `param` phản chiếu mọi khóa.
- `apply_preset` chuyển chế độ và reset; `pointer` đóng dấu thức ăn (`buttons & 1`) hoặc chất xua (`buttons & 2`).

## 3. JSON trạng thái, kết xuất RGBA và DrawList

- **Metadata JSON**: `list_meta_json()` tuần tự hóa `all_meta()` thành mảng JSON mà `web/app.js` và `/api/sims` tiêu thụ. Kiểu điều khiển tuần tự hóa thành `range`, `select`, `toggle`, `button`.
- **Metrics JSON**: `AetherEngine::metrics_json()` ghi `{"metrics":[["Key","Value"],...],"plotKey":"...","plotValue":123.4}` vào `json_buf` nội bộ (truy cập qua `json_ptr`/`json_len`). Nếu `plotValue` không hữu hạn sẽ thành `null`; `primary_metric()` điều khiển đồ thị trực tiếp và lịch sử metric.
- **Chế độ trường RGBA (`render_mode == 0`)**: `render(colormap)` cấp phát `width * height * 4` byte và gọi `sim.render_field(...)`. Nếu trả về `true` thì chọn mode 0. Các sim thường dựng trường `f32` rồi gọi `write_field(&field, w, h, out, colormap, min, max)` -> `colormaps::write_field_rgba`, ánh xạ giá trị chuẩn hóa qua 1 trong 12 bảng màu (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`) sang RGBA đục (`alpha = 255`).
- **Chế độ DrawList (`render_mode == 1`)**: nếu `render_field` trả về `false`, `AetherEngine` xóa `DrawList` về nền `[0.043, 0.055, 0.067]` và gọi `render_drawlist`. `DrawList::line` thêm 8 `f32` mỗi đoạn `(x1, y1, x2, y2, r, g, b, a)`; `DrawList::circle` thêm 7 `f32` `(x, y, radius, r, g, b, a)`.
- **Giao diện WASM ABI (`crates/aether-wasm/src/lib.rs`)**: `aether_ping`, `aether_scratch_ptr/len`, `aether_list_meta_ptr/len`, `aether_create`, `aether_resize`, `aether_reset`, `aether_apply_preset`, `aether_step`, `aether_set_param_f64/bool/str`, `aether_pointer`, `aether_render(colormap_id)`, `aether_pixel_ptr/len/width/height`, `aether_segments_ptr/len`, `aether_circles_ptr/len`, `aether_background`, `aether_metrics_ptr/len`. Chuỗi truyền dưới dạng `(ptr, len)` hoặc qua bộ đệm scratch.
- **Kết xuất trên trình duyệt (`web/app.js`)**: `initWasm()` tải `./aether_core.wasm`, đọc `aether_list_meta_*` rồi lưu `metaList`. `renderFrame()` chép điểm ảnh mode 0 vào `ImageData` của canvas ngoài màn hình và vẽ phóng lên `#sim-canvas`, hoặc vẽ mode 1 từ `aether_background`, `aether_segments_*` (gom vào `Path2D` theo từng kiểu RGBA) và `aether_circles_*` với `globalCompositeOperation = "lighter"`.
- **Vòng lặp và tính năng web**: vòng `requestAnimationFrame` kẹp `dt <= 0.05` và gọi step khi đang chạy; `updateMetrics()` giới hạn tần suất 160 ms, cập nhật pill/bảng, giữ đồ thị trực tiếp 90 điểm và lịch sử 300 điểm (xuất CSV), hỗ trợ yêu thích/gần đây, tìm kiếm, theme tối/giấy, i18n vi/en, trạng thái URL hash/query, sổ ghi chép snapshot, xuất PNG/CSV/state, ghi telemetry, phím tắt và `window.__aether`.

## 4. Các tầng kiểm thử

1. **Unit test Rust** (`cargo test --workspace`): mỗi sim có `#[cfg(test)] mod tests` riêng (xem `slime_mold.rs`) kiểm tra preset, điều khiển, sự kiện chuột, đầu ra kết xuất không rỗng, metrics hữu hạn và bất biến vật lý (củng cố đường mòn, hội tụ độ dẫn mê cung, đảo chiều dòng chảy con thoi/đồng bộ pha). Crate `aether-server` kiểm tra ánh xạ MIME, `/health`, `/api/sims` (>= 76 mục) và định tuyến.
2. **Kiểm định qua CLI** (`aether-cli`):
   - `validate` (320x240, 20 bước) và `check-all` (480x360, 15 bước): tạo/reset/step/render mọi sim, kiểm tra kích thước/căn lề bộ đệm (`w*h*4` hoặc segments `% 8 == 0`, circles `% 7 == 0`), tính hữu hạn của bộ đệm/nền và metrics không rỗng.
   - `fuzz [seeds]`: đột biến ngẫu nhiên tham số, con trỏ và bước mô phỏng qua nhiều seed rồi kiểm tra bộ đệm và metrics.
   - `info`, `run`, `render`, `gallery`, `report`, `metrics`, `list`, `meta`: xem chi tiết, xuất ảnh PPM, và tạo báo cáo telemetry JSON.
3. **Kiểm tra WASM ABI và i18n** (`tests/wasm_abi.mjs`, `tests/i18n_check.mjs`): xác minh tệp `.wasm` sau biên dịch và đảm bảo mọi sim đã đăng ký có đủ bản dịch (`name_vi`, `explain_vi`, `controls_vi`, `presets_vi` do `getTranslationCoverage` kiểm tra).
4. **Hiệu năng và hội tụ**: `aether-cli bench`, `bench-suite [steps]` (min/trung vị/trung bình qua 3 lần lặp ở 640x480) và `convergence` (`bench.rs`) đo thời gian step/render và các bất biến vật lý (bậc hội tụ RK4/Verlet, FFT round-trip, độ trôi năng lượng N-body figure-8, JSON hội tụ theo từng sim gồm cả `slimeMold`).

## 5. Quy trình biên dịch và kiểm tra

- `tools/build-wasm.ps1` thêm `C:\Users\AvadaGroup\.cargo\bin` vào `PATH`, chạy:
  `cargo build --release --target wasm32-unknown-unknown -p aether-wasm`
  sau đó sao chép `target\wasm32-unknown-unknown\release\aether_wasm.wasm` thành `web\aether_core.wasm`.
- `tools/check-all.ps1` chạy lần lượt 4 bước và thoát mã lỗi nếu bất kỳ bước nào thất bại:
  1. `cargo test --workspace`
  2. `pwsh -NoProfile -File tools/build-wasm.ps1`
  3. `node tests/wasm_abi.mjs`
  4. `node tests/i18n_check.mjs`
- Chạy server giao diện cục bộ: `cargo run -p aether-server -- [port] [web_root]` (mặc định `127.0.0.1:4173`, thư mục `web`). Server phục vụ `/api/sims` (`no-cache`), `/health` (`{"status":"ok","sims":N}`, `no-store`), `/credit.json` lấy từ `.audit/credit_latest.json`, và tệp tĩnh có kiểm tra đường dẫn chuẩn hóa (`canonicalize`), ánh xạ MIME (`.wasm` -> `application/wasm`) và `no-cache` cho HTML/CSS/JS/WASM.

## 6. Thêm một mô phỏng mới (từng bước)

1. **Tạo module**: tạo `crates/aether-core/src/sims/<id>.rs`. Khai báo `pub struct <Name>Sim`, `pub const META: SimMeta` (gồm `id`, `name`, `category`, `description`, `equation`, `controls`, `presets`, `default_colormap`) và `pub fn new(width: u32, height: u32, seed: u64) -> Self` (kẹp kích thước `>= 64`, seed `0 -> 1337`, gọi `reset()`). Cài đặt `Simulation`, ghi đè `primary_metric` và một trong hai hàm `render_field` (trả về `true`) hoặc `render_drawlist` (trả về `true`). Kẹp biên tham số trong `set_param` và phản chiếu lại trong `param`.
2. **Đăng ký trong `crates/aether-core/src/sims/mod.rs`**:
   - Thêm `pub mod <id>;`.
   - Thêm nhánh `"<id>" => Some(Box::new(<id>::<Name>Sim::new(width, height, seed)))` vào `create_sim`.
   - Thêm `&<id>::<Name>Sim::META` vào cuối `all_meta()`.
3. **Thêm bản dịch i18n**: bổ sung vào `web/i18n.js` hoặc gói `web/i18n_sims_*.js` phù hợp các trường `name_vi`, `category_vi`, `desc_vi`, `explain_vi`, `explain_en`, `controls_vi`, `options_vi` và `presets_vi` để `getTranslationCoverage` và `tests/i18n_check.mjs` vượt qua.
4. **Thêm kiểm thử xác thực**: viết `#[cfg(test)] mod tests` ngay trong tệp sim mới để kiểm tra preset, điều khiển, sự kiện chuột, đầu ra render, metrics hữu hạn và ít nhất một bất biến vật lý. Chạy `cargo test --workspace` và `cargo run -p aether-cli -- validate` (kèm `fuzz`).
5. **Cập nhật tài liệu**: mô tả mô hình/phương trình trong `META.description`/`equation`, phần giải thích trong `web/i18n.js` và các tài liệu `docs/` liên quan.
6. **Bổ sung benchmark / hội tụ**: `bench`, `bench-suite`, `validate`, `check-all`, `fuzz`, `report` và `gallery` tự động quét `all_meta()`. Nếu sim có nghiên cứu hội tụ hoặc bất biến riêng, thêm vào `run_convergence()` trong `crates/aether-cli/src/bench.rs`.
7. **Biên dịch lại WASM và kiểm tra**: chạy `pwsh -NoProfile -File tools/check-all.ps1` (hoặc `tools/build-wasm.ps1` rồi các script Node) để làm mới `web/aether_core.wasm` và xác minh toàn bộ luồng.
