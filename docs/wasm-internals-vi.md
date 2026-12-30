# Cấu trúc bên trong WASM của Aether

Tài liệu này giải thích chi tiết bên trong module WebAssembly của Aether (`crates/aether-wasm/src/lib.rs`), bố cục bộ nhớ tuyến tính, cách xử lý lỗi và cách `web/app.js` tiêu thụ ABI C được xuất khẩu. Để xem bản tóm tắt hợp đồng ABI, đọc [`wasm-abi.md`](./wasm-abi.md).

## Biên dịch và khởi tạo

- Biên dịch bằng `cargo build --release --target wasm32-unknown-unknown -p aether-wasm`, sau đó sao chép sang `web/aether_core.wasm` (được đóng gói bởi `tools/build-wasm.ps1`).
- Module không có import nào; cả `web/app.js` lẫn `tests/wasm_abi.mjs` đều khởi tạo bằng `WebAssembly.instantiate(bytes, {})`.
- Bộ nhớ tuyến tính chính là `WebAssembly.Memory` được xuất khẩu với tên `memory`.

## Trạng thái toàn module

Ba biến tĩnh (static) nằm trong `crates/aether-wasm/src/lib.rs`:

| Biến tĩnh | Kiểu | Mục đích |
|---|---|---|
| `ENGINE` | `OnceLock<Mutex<AetherEngine>>` | Một mô phỏng đang hoạt động duy nhất, bộ đệm pixel, `DrawList` và bộ đệm JSON metrics. |
| `META_BUF` | `OnceLock<Vec<u8>>` | Bộ nhớ đệm UTF-8 JSON mảng metadata, tạo một lần bởi `list_meta_json()`. |
| `SCRATCH` | `OnceLock<Mutex<AlignedScratch>>` | Bộ đệm trung gian 4096 byte, căn lề 16 byte (`#[repr(align(16))]`). |

Mọi hàm xuất khẩu chạm vào trạng thái engine đều khoá mutex (`engine().lock().unwrap()`). Mỗi instance module chỉ chứa đúng một `AetherEngine`; không có hỗ trợ nhiều mô phỏng đồng thời.

## Các hàm xuất khẩu (26 hàm)

### Vòng đời và điều khiển mô phỏng
| Hàm xuất khẩu | Chữ ký WASM | Hành vi |
|---|---|---|
| `aether_ping` | `() -> i32` | Kiểm tra module còn sống; luôn trả về `1`. |
| `aether_create` | `(id_ptr, id_len, width: u32, height: u32, seed: u32) -> u32` | Gọi `AetherEngine::create(id, width, height, seed as u64)`. Chiều rộng/cao được kẹp tối thiểu `64`. Trả về `1` nếu thành công, `0` nếu `create_sim` từ chối id. |
| `aether_resize` | `(width: u32, height: u32)` | Kẹp tối thiểu `64` rồi chuyển tiếp cho mô phỏng đang hoạt động. |
| `aether_reset` | `()` | Đặt lại mô phỏng đang hoạt động. |
| `aether_apply_preset` | `(id_ptr, id_len)` | Áp dụng preset theo id cho mô phỏng đang hoạt động. |
| `aether_step` | `(dt: f32)` | Tiến mô phỏng thêm `dt` giây. |

### Tham số và sự kiện con trỏ
| Hàm xuất khẩu | Chữ ký WASM | Hành vi |
|---|---|---|
| `aether_set_param_f64` | `(key_ptr, key_len, value: f64)` | Đặt `ParamValue::Float`. |
| `aether_set_param_bool` | `(key_ptr, key_len, value: u32)` | Đặt `ParamValue::Bool(value != 0)`. |
| `aether_set_param_str` | `(key_ptr, key_len, val_ptr, val_len)` | Đặt `ParamValue::Str`; khoá và giá trị có thể nằm ở hai vị trí khác nhau trong scratch. |
| `aether_pointer` | `(kind: u32, x: f32, y: f32, buttons: u32)` | `0` Down, `1` Move, `2` Up, mọi giá trị khác là Wheel. |

### Kết xuất và bộ đệm
| Hàm xuất khẩu | Chữ ký WASM | Hành vi |
|---|---|---|
| `aether_render` | `(colormap_id: i32) -> u32` | Ánh xạ id qua `colormap_name` rồi gọi `AetherEngine::render`. Trả về `0` (trường RGBA) hoặc `1` (drawlist); trả về `0` nếu chưa có mô phỏng. |
| `aether_pixel_ptr` / `aether_pixel_len` | `() -> *const u8` / `() -> usize` | Con trỏ và độ dài theo byte của `pixel_buf` (RGBA8). |
| `aether_pixel_width` / `aether_pixel_height` | `() -> u32` | Kích thước của lần kết xuất trường thành công gần nhất (`0` trước lần đầu). |
| `aether_segments_ptr` / `aether_segments_len` | `() -> *const f32` / `() -> usize` | Mảng đoạn thẳng phẳng và **số phần tử f32** (`len % 8 == 0`). |
| `aether_circles_ptr` / `aether_circles_len` | `() -> *const f32` / `() -> usize` | Mảng hình tròn phẳng và **số phần tử f32** (`len % 7 == 0`). |
| `aether_background` | `(out_ptr: *mut f32)` | Ghi 3 kênh RGB dạng `f32`; không làm gì nếu `out_ptr` là null. |

### Scratch, metadata và metrics
| Hàm xuất khẩu | Chữ ký WASM | Hành vi |
|---|---|---|
| `aether_scratch_ptr` / `aether_scratch_len` | `() -> *mut u8` / `() -> usize` | Con trỏ và dung lượng scratch (luôn là `4096`). |
| `aether_list_meta_ptr` / `aether_list_meta_len` | `() -> *const u8` / `() -> usize` | Con trỏ và độ dài byte của JSON metadata đã lưu đệm. |
| `aether_metrics_ptr` | `() -> *const u8` | Gọi `AetherEngine::metrics_json()`, tuần tự hoá lại vào `json_buf`, trả về con trỏ. |
| `aether_metrics_len` | `() -> usize` | Trả về `json_buf.len()` từ lần gọi `aether_metrics_ptr` gần nhất. |

## Bố cục bộ nhớ

### Bộ đệm scratch (4096 byte, căn lề 16 byte)
`AlignedScratch([u8; 4096])` với `#[repr(align(16))]`. Nơi chứa các chuỗi UTF-8 đầu vào (`id`, `key`, `val`) được truyền dưới dạng cặp `(ptr, len)`, đồng thời nhận 3 số thực màu nền do `aether_background` ghi ra. `web/app.js` kẹp độ dài chuỗi đã mã hoá theo `aether_scratch_len()`; `tests/wasm_abi.mjs` kiểm tra không tràn bộ đệm và `scratchPtr % 16 === 0`.

### JSON metadata (`aether_list_meta_ptr` / `aether_list_meta_len`)
Được tạo một lần bởi `aether_core::engine::list_meta_json()` và lưu trong `META_BUF`. Là mảng các đối tượng gồm: `id`, `name`, `category`, `description`, `equation`, `defaultColormap`, `controls[]` (`key`, `label`, `type` = `range|select|toggle|button`, `min`, `max`, `step`, `default`, `unit`, `options[]` dạng `{value, label}`) và `presets[]` dạng `{id, name}`. Mọi chuỗi đều được `json_escape` xử lý (`"`, `\`, `\n`, `\r`, `\t` và ký tự `< 0x20` thành `\uXXXX`).

### Bộ đệm trường — chế độ kết xuất 0
`AetherEngine::render` cấp phát `pixel_buf` đúng `width * height * 4` byte (điền 0 khi thay đổi kích thước) rồi gọi `sim.render_field(&mut pixel_buf, w, h, colormap)`. Nếu trả về `true`, engine ghi nhận `pixel_w = w`, `pixel_h = h`, `render_mode = 0`. Bộ đệm là ảnh RGBA8 đóng gói, xếp theo hàng, 4 byte mỗi pixel; kênh alpha luôn là `255`.

### Bộ đệm DrawList — chế độ kết xuất 1
Khi `render_field` trả về `false`, `render` gọi `drawlist.clear([0.043, 0.055, 0.067])`, sau đó `sim.render_drawlist(&mut drawlist, w, h)` và đặt `render_mode = 1`.
- `segments`: `Vec<f32>`, **8 số thực mỗi đoạn**: `x1, y1, x2, y2, r, g, b, a` (kênh màu trong khoảng `0.0..=1.0`).
- `circles`: `Vec<f32>`, **7 số thực mỗi hình tròn**: `x, y, radius, r, g, b, a`.
- `background`: `[f32; 3]`, đọc qua `aether_background(out_ptr)`; mặc định `[0.043, 0.055, 0.067]`.

`aether_segments_len` / `aether_circles_len` trả về số phần tử `f32`, không phải số byte. Con trỏ từ `_ptr()` trỏ vào vùng nhớ của `Vec<f32>` và còn hiệu lực cho đến lần gọi `aether_render` tiếp theo.

### JSON metrics (`aether_metrics_ptr` / `aether_metrics_len`)
Được tuần tự hoá lại mỗi khi gọi `aether_metrics_ptr()` vào `AetherEngine::json_buf`:
`{"metrics":[["Nhãn","giá trị"],...],"plotKey":"tên"|null,"plotValue":số|null}`.
Khi chưa có mô phỏng, hàm trả về `{"metrics":[],"plotKey":null,"plotValue":null}`. `plotValue` không hữu hạn được ghi thành `null`.

## Xử lý lỗi

- Không hàm xuất khẩu nào ném ngoại lệ JS hay trả về cấu trúc lỗi. `aether_create` báo thất bại bằng `0`; `aether_render` trả về `0` khi chưa có mô phỏng; mọi hàm thay đổi trạng thái khác đều là no-op im lặng khi `sim` là `None` hoặc khoá/preset không tồn tại.
- `slice_from_ptr` trả về `&[]` với con trỏ null hoặc độ dài 0; `str_from_ptr` giải mã UTF-8 bằng `unwrap_or("")`, nên UTF-8 không hợp lệ biến thành chuỗi rỗng.
- `aether_background` thoát ngay nếu `out_ptr` là null.
- `aether_create` cập nhật `width`, `height`, `seed` (đã kẹp) trước khi thử `create_sim`; nếu thất bại, hàm trả về `0` và giữ nguyên mô phỏng `sim` cũ.
- Panic của Rust (bao gồm mutex bị poison qua `.lock().unwrap()`) không được bắt và sẽ trap instance module.
- **Tăng bộ nhớ**: `aether_list_meta_ptr` (khởi tạo lần đầu), `aether_render` (cấp phát lại bộ đệm pixel, đẩy dữ liệu vào drawlist) và `aether_metrics_ptr` (chuỗi JSON dài ra) có thể làm bộ nhớ tuyến tính tăng kích thước và tách các view typed-array hiện có của JS. Luôn lấy `_ptr()` / `_len()` trước rồi mới tạo view mới; lưu ý `aether_metrics_len` chỉ phản ánh đúng bộ đệm sau khi `aether_metrics_ptr` đã tuần tự hoá.

## Cách `web/app.js` tiêu thụ ABI

1. **Khởi động (`initWasm`)**: tải `./aether_core.wasm`, khởi tạo với `{}`, kiểm tra có `aether_create`, lưu `scratchPtr = aether_scratch_ptr()`, rồi phân tích JSON metadata qua view mới từ `memoryU8(aether_list_meta_ptr(), aether_list_meta_len())`.
2. **Chuỗi đầu vào**: `writeScratch` mã hoá UTF-8 bằng `TextEncoder`, kẹp theo `aether_scratch_len()`, ghi tại `scratchPtr`. `setParamF64` / `setParamBool` ghi khoá rồi gọi hàm xuất khẩu tương ứng; `setParamStr` xếp khoá tại `scratchPtr` và giá trị tại `scratchPtr + klen`, chia sẻ dung lượng 4096 byte.
3. **Chọn mô phỏng (`selectSim`)**: gọi `aether_create(scratchPtr, writeScratch(meta.id), stageW, stageH, 1337)`; nếu nhận `0` thì hiển thị lỗi tải kèm nút thử lại. Chỉ số colormap mặc định lấy từ `meta.defaultColormap`; preset và control được điều khiển qua `applyPreset` và các hàm `setParam*`.
4. **Thay đổi kích thước (`resizeCanvas`)**: backing store của canvas nhân theo `devicePixelRatio` (giới hạn tối đa 2); `aether_resize(stageW, stageH)` nhận kích thước logic theo CSS pixel (JS tối thiểu 200, engine tối thiểu 64).
5. **Sự kiện con trỏ**: `pointerdown` → `0`, `pointermove` → `1`, `pointerup` → `2`, `wheel` → `3` với `e.offsetX`, `e.offsetY` và `e.buttons` (sự kiện wheel truyền `e.deltaY > 0 ? 1 : 0`).
6. **Vòng lặp khung hình**: `dt = min(0.05, (ts - lastTs) / 1000)`, gọi `aether_step(dt)` khi đang chạy, sau đó `renderFrame()`:
   - Chế độ `0`: đọc pixel width/height/ptr/len, cấp lại canvas offscreen và `ImageData`, sao chép byte bằng `imageData.data.set(memoryU8(ptr, len))`, rồi `drawImage` co giãn lên `stageW × stageH`.
   - Chế độ `1`: `aether_background(scratchPtr)` → tô nền bằng `memoryF32(scratchPtr, 3)`; các đoạn thẳng được gom nhóm theo `rgba(r,g,b,a)` vào `Path2D` để stroke (1 px, đầu tròn); các hình tròn gom nhóm vào cung `Path2D` (bán kính `max(0.5, r)`) và tô với `globalCompositeOperation = "lighter"`.
7. **Metrics (`updateMetrics`)**: giới hạn tần suất 160 ms; giải mã JSON từ view mới `memoryU8(aether_metrics_ptr(), aether_metrics_len())` (JS đánh giá `aether_metrics_ptr()` trước `aether_metrics_len()`, nên độ dài khớp với bộ đệm vừa tuần tự hoá), cập nhật pill/bảng metrics và thêm `plotValue` vào sparkline cùng lịch sử 300 điểm khi `plotKey` là chuỗi.
8. **Colormap**: `web/app.js` gửi chỉ số trong mảng `COLORMAPS` (`0` viridis … `9` copper … `11` grayscale); id ngoài phạm vi sẽ rơi về viridis bên trong `colormap_name`.

## Kiểm thử ABI (`tests/wasm_abi.mjs`)

Node 22+ ESM (`node tests/wasm_abi.mjs`) nạp `web/aether_core.wasm`, kiểm tra `memory` cùng đủ 26 hàm xuất khẩu, `aether_ping() === 1`, căn lề scratch 16 byte, cấu trúc JSON metadata (`>= 89` mô phỏng có id duy nhất, controls và presets khác rỗng), rồi chạy từng mô phỏng qua create/resize/reset/preset/params/pointer/step/render/metrics, xác minh độ dài pixel `width * height * 4`, tính hữu hạn và bước nhảy của segment/circle, tính hữu hạn của màu nền và cấu trúc JSON metrics.
