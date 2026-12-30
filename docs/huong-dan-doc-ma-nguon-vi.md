# Hướng dẫn đọc mã nguồn Aether (Rust + WebAssembly)

Tài liệu này là lộ trình đọc mã nguồn theo thứ tự từ ngoài vào trong, giúp nắm nhanh
kiến trúc của Aether — studio mô phỏng vật lý viết bằng Rust, biên dịch sang WebAssembly,
với giao diện web tĩnh trong thư mục `web/`.

## 1. Điểm khởi đầu: `crates/aether-core/src/lib.rs`

Tệp gốc của crate lõi rất ngắn, chỉ khai báo ba mô-đun và tái xuất các kiểu chính:

- `pub mod math;` — vector, RNG, tiện ích toán học dùng chung.
- `pub mod engine;` — giao diện `Simulation`, `AetherEngine`, `DrawList`, bảng màu.
- `pub mod sims;` — nơi chứa toàn bộ các bài mô phỏng và bộ đăng ký.

Các kiểu được tái xuất: `AetherEngine`, `Simulation`, `SimMeta`, `ParamSpec`,
`ParamValue`, `PresetSpec`, `PointerKind`, `list_meta_json`. Đọc tệp này trước để
biết crate phơi ra những gì.

## 2. Giao diện trung tâm: `crates/aether-core/src/engine/mod.rs`

Đây là "hợp đồng" mà mọi mô phỏng phải tuân theo:

- `ParamKind` / `ParamValue`: kiểu tham số (Range, Select, Toggle, Button) và giá trị
  (Float, Int, Bool, Str), có `to_json` để xuất metadata.
- `ParamSpec`: mô tả một điều khiển, tạo bằng các hàm `const fn` như `ParamSpec::range`,
  `range_unit`, `select`, `toggle`, `button`.
- `PresetSpec` và `SimMeta`: metadata tĩnh của mô phỏng (id, name, category, description,
  equation, controls, presets, default_colormap).
- `trait Simulation: Send`: các phương thức bắt buộc `meta()`, `resize()`, `reset()`,
  `step(dt)`, `set_param()`, `param()`, `apply_preset()`, `pointer()`, `metrics()`.
  Hai phương thức có mặc định: `primary_metric()` trả `None`, `render_field()` và
  `render_drawlist()` trả `false` — nghĩa là mô phỏng chỉ cần cài nhánh vẽ phù hợp.
- `AetherEngine`: bọc `Option<Box<dyn Simulation>>`, giữ bộ đệm pixel RGBA, `DrawList`
  và bộ đệm JSON. `create()` gọi `sims::create_sim()`; `render(colormap)` ưu tiên
  `render_field()` (trả chế độ 0, ghi ảnh RGBA), nếu không có thì dùng `render_drawlist()`
  (chế độ 1, vẽ vector lên `DrawList`). `metrics_json()` ghép metrics + `primary_metric`.
- `list_meta_json()` duyệt `sims::all_meta()` để sinh JSON cho toàn bộ giao diện.
- `write_field()` chuyển mảng `f32` sang RGBA qua colormap (gọi `write_field_rgba`).

## 3. Sổ đăng ký mô phỏng: `crates/aether-core/src/sims/mod.rs`

Mỗi mô phỏng là một tệp trong `sims/`. Tệp `mod.rs` làm hai việc:

1. Khai báo `pub mod <tên>;` cho từng mô phỏng.
2. Cung cấp `create_sim(id, width, height, seed)` — ánh xạ chuỗi `id` sang
   `Box<dyn Simulation>` — và `all_meta()` trả `Vec<&'static SimMeta>` lấy từ
   `<TênSim>::META` của từng mô phỏng.

Muốn thêm mô phỏng mới: tạo tệp, khai báo `mod`, thêm nhánh trong `create_sim` và
thêm `&...::META` vào `all_meta`.

## 4. Mô phỏng đơn giản: `crates/aether-core/src/sims/lorenz.rs`

Lý tưởng để đọc trước vì cấu trúc gọn và theo mẫu vẽ vector (`DrawList`):

- `CONTROLS` và `PRESETS` là hằng `&[ParamSpec]` / `&[PresetSpec]`.
- `impl LorenzSim { pub const META: SimMeta = ... }` trỏ tới `CONTROLS`, `PRESETS`.
- `new()` khởi tạo trạng thái; `step()` tích phân RK4 cho 4 attractor;
  `set_param()` khớp chuỗi khóa để cập nhật tham số; `apply_preset()` đặt lại
  tham số theo `preset_id`; `pointer()` xoay/zoom khung nhìn.
- `metrics()` trả `Vec<(String, String)>`; `primary_metric()` chọn một chỉ số để vẽ đồ thị.
- `render_drawlist()` đẩy các đoạn thẳng màu vào `dl` thay vì tô pixel.

## 5. Mô phỏng phức tạp: `crates/aether-core/src/sims/slime_mold.rs`

Đọc sau để thấy mô phỏng nhiều chế độ và vẽ trường (`render_field`) được tổ chức ra sao:

- Bốn chế độ hành vi (`foraging`, `maze`, `streaming`, `memory`) chọn qua `SelectOption`.
- `CONTROLS` dài hơn, `PRESETS` năm preset; `META` mô tả phương trình và colormap mặc định.
- Dữ liệu tách thành các struct phụ `Agent`, `Maze`, `Stream` cùng nhiều mảng `f32`.
- `step()` điều phối `step_pts()`, `step_maze()`, `step_stream()` theo `behavior_mode`.
- `render_field()` ghi trực tiếp RGBA vào `out` qua colormap; `metrics()` báo mật độ,
  độ dài đường đi, độ đồng bộ...
- Phần `#[cfg(test)]` ở cuối tệp kiểm tra các bất biến quan trọng.

Có thể xem thêm `fpu_chain.rs` — mô phỏng chuỗi 1D gọn, vẽ bằng `render_drawlist()` —
để so sánh cách một mô phỏng "trung bình" viết `step()`, `set_param()`, `metrics()`.

## 6. Cầu nối WebAssembly: `crates/aether-wasm/src/lib.rs`

Tầng này chỉ là vỏ mỏng, không chứa logic vật lý:

- Một `static ENGINE: OnceLock<Mutex<AetherEngine>>` giữ trạng thái toàn cục.
- Các hàm `#[no_mangle] pub extern "C"` xuất sang WASM: `aether_ping`,
  `aether_create`, `aether_resize`, `aether_reset`, `aether_step`, `aether_set_param_*`
  (f64/bool/str), `aether_apply_preset`, `aether_pointer`, `aether_render`.
- Chuỗi truyền qua con trỏ + độ dài byte (`str_from_ptr`); một vùng đệm tĩnh
  `AlignedScratch` 4096 byte (`aether_scratch_ptr/len`) được JS dùng để ghi khóa/tham số.
- Metadata, pixel, segments, circles, background, metrics được đọc qua cặp
  `*_ptr` / `*_len` (hoặc `aether_background(out_ptr)`).

## 7. Keo dính phía JavaScript: `web/app.js`

- Tải `aether_core.wasm`, gọi `WebAssembly.instantiate`, đọc `aether_list_meta_ptr/len`
  để lấy danh sách mô phỏng, lấy `scratchPtr = aether_scratch_ptr()`.
- Tạo mô phỏng bằng `aether_create`; mỗi khung hình gọi `aether_step(dt)` rồi
  `aether_render(colormapId)` và vẽ theo chế độ trả về: pixel RGBA hoặc segments/circles
  từ `DrawList`. Sự kiện chuột chuyển thành `aether_pointer`.
- Chuỗi i18n nằm ở `web/i18n*.js`; giao diện trong `web/index.html`.

## 8. Mẫu lặp lại cần nhớ

1. `const CONTROLS: &[ParamSpec]` và `const PRESETS: &[PresetSpec]` ở đầu tệp.
2. `pub const META: SimMeta` khai báo id, tên, mô tả, phương trình, controls, presets.
3. `new()` / `reset()` dựng lại trạng thái; `resize()` cập nhật kích thước.
4. `step(dt)` tiến mô phỏng; `set_param()` / `apply_preset()` đổi cấu hình.
5. `metrics()` (và tùy chọn `primary_metric()`) cung cấp số liệu hiển thị.
6. Chọn đúng một trong hai: `render_field()` cho lưới ảnh, `render_drawlist()` cho hình học vector.
7. `pointer()` xử lý tương tác kéo/thả/cuộn nếu cần.
8. `#[cfg(test)]` ở cuối tệp kiểm tra các hành vi cơ bản.

Đọc theo đúng thứ tự trên: `lib.rs` → `engine/mod.rs` → `sims/mod.rs` → `lorenz.rs` →
`slime_mold.rs` → `aether-wasm/src/lib.rs` → `web/app.js` là nắm được toàn bộ luồng dữ liệu.
