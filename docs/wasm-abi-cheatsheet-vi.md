# Cheat sheet ABI WebAssembly của Aether (tiếng Việt)

Tóm tắt hợp đồng C-ABI và bố cục bộ nhớ tuyến tính giữa `crates/aether-wasm/src/lib.rs` và `web/app.js`.
Chi tiết đầy đủ xem tại [`wasm-abi.md`](./wasm-abi.md) và [`wasm-internals-vi.md`](./wasm-internals-vi.md).

## Khởi tạo & quy tắc bộ nhớ

- Module `web/aether_core.wasm` không có import WASI: `WebAssembly.instantiate(bytes, {})`; xuất khẩu bộ nhớ `memory` cùng đúng **26 hàm**.
- Một instance chỉ chứa **một** `AetherEngine` duy nhất (bọc trong `OnceLock<Mutex<AetherEngine>>`).
- Các lệnh có thể cấp phát lại bộ nhớ tuyến tính (`aether_list_meta_ptr`, `aether_render`, `aether_metrics_ptr`) làm tách view `TypedArray` cũ: luôn lấy `_ptr()`/`_len()` **trước**, rồi tạo view mới từ `wasm.memory.buffer`.
- Chuỗi truyền từ JS là UTF-8 ghi vào scratch rồi truyền cặp `(ptr, len)`; UTF-8 lỗi hoặc con trỏ null/độ dài 0 giải mã thành `""`.

## Các hàm xuất khẩu (26 hàm)

### Vòng đời & điều khiển mô phỏng
| Hàm | Chữ ký WASM | Hành vi |
|---|---|---|
| `aether_ping` | `() -> i32` | Luôn trả `1`. |
| `aether_create` | `(id_ptr, id_len, w: u32, h: u32, seed: u32) -> u32` | Tạo mô phỏng theo id; `1` nếu thành công, `0` nếu id sai (giữ sim cũ). Kẹp `w, h >= 64`. |
| `aether_resize` | `(w: u32, h: u32)` | Đổi kích thước mô phỏng đang chạy (kẹp tối thiểu `64`). |
| `aether_reset` | `()` | Đặt lại mô phỏng đang hoạt động. |
| `aether_apply_preset` | `(id_ptr, id_len)` | Áp dụng preset theo id. |
| `aether_step` | `(dt: f32)` | Tiến vật lý thêm `dt` giây. |

### Tham số & sự kiện con trỏ
| Hàm | Chữ ký WASM | Hành vi |
|---|---|---|
| `aether_set_param_f64` | `(key_ptr, key_len, value: f64)` | Gán `ParamValue::Float` (dùng cho `range` và `seed`). |
| `aether_set_param_bool` | `(key_ptr, key_len, value: u32)` | Gán `ParamValue::Bool(value != 0)` (dùng cho `toggle`). |
| `aether_set_param_str` | `(key_ptr, key_len, val_ptr, val_len)` | Gán `ParamValue::Str` (dùng cho `select`). |
| `aether_pointer` | `(kind: u32, x: f32, y: f32, buttons: u32)` | `kind`: `0` Down, `1` Move, `2` Up, khác `0..=2` là Wheel (`buttons`: `1` nếu `deltaY > 0`, ngược lại `0`). |

### Kết xuất & bộ đệm
| Hàm | Chữ ký WASM | Hành vi |
|---|---|---|
| `aether_render` | `(colormap_id: i32) -> u32` | Kết xuất khung hình; trả mode `0` (trường RGBA) hoặc `1` (drawlist); trả `0` nếu chưa có sim. |
| `aether_pixel_ptr` / `aether_pixel_len` | `() -> *const u8` / `() -> usize` | Con trỏ và độ dài **byte** của `pixel_buf`. |
| `aether_pixel_width` / `aether_pixel_height` | `() -> u32` | Kích thước lần kết xuất trường gần nhất (`0` trước lần đầu). |
| `aether_segments_ptr` / `aether_segments_len` | `() -> *const f32` / `() -> usize` | Con trỏ mảng `f32` và **số phần tử `f32`** (`len % 8 === 0`). |
| `aether_circles_ptr` / `aether_circles_len` | `() -> *const f32` / `() -> usize` | Con trỏ mảng `f32` và **số phần tử `f32`** (`len % 7 === 0`). |
| `aether_background` | `(out_ptr: *mut f32)` | Ghi 3 `f32` RGB vào `out_ptr`; no-op nếu null. |

### Scratch, metadata & metrics
| Hàm | Chữ ký WASM | Hành vi |
|---|---|---|
| `aether_scratch_ptr` / `aether_scratch_len` | `() -> *mut u8` / `() -> usize` | Con trỏ bộ đệm scratch 16-byte-aligned và dung lượng `4096` byte. |
| `aether_list_meta_ptr` / `aether_list_meta_len` | `() -> *const u8` / `() -> usize` | Con trỏ và độ dài byte JSON metadata (đệm một lần trong `OnceLock`). |
| `aether_metrics_ptr` | `() -> *const u8` | Tuần tự hoá lại metrics vào `json_buf` rồi trả con trỏ. |
| `aether_metrics_len` | `() -> usize` | Độ dài byte của `json_buf` sau lần gọi `aether_metrics_ptr()` gần nhất. |

## Bố cục bộ nhớ & stride

- **Scratch (`4096` byte, `#[repr(align(16))]`)**: chứa chuỗi đầu vào (`id`, `key`, `val`) và nhận 3 `f32` màu nền từ `aether_background`. Với `setParamStr`, JS đặt key tại `scratchPtr` và value tại `scratchPtr + klen` (tổng `<= 4096`).
- **Trường RGBA (mode `0`)**: `pixel_buf` gồm `width * height * 4` byte RGBA8 xếp theo hàng (row-major), 4 byte/pixel, kênh alpha luôn `255`.
- **DrawList (mode `1`)**:
  - **Đoạn thẳng — stride 8 `f32`**: `x1, y1, x2, y2, r, g, b, a` (màu trong `0.0..=1.0`).
  - **Hình tròn — stride 7 `f32`**: `x, y, radius, r, g, b, a`.
  - **Nền**: 3 `f32` (`r, g, b`), mặc định `[0.043, 0.055, 0.067]`.
  - Con trỏ `segments`/`circles` chỉ hợp lệ đến lần gọi `aether_render` kế tiếp.
- **JSON metadata**: mảng đối tượng `{id, name, category, description, equation, defaultColormap, controls[], presets[]}`; mỗi control có `key, label, type (range|toggle|select|button), min, max, step, default, unit, options[]`.
- **JSON metrics**:
  ```json
  {"metrics": [["Nhãn", "giá trị"]], "plotKey": "series" | null, "plotValue": 0.0 | null}
  ```
  Chưa có sim trả `{"metrics":[],"plotKey":null,"plotValue":null}`; `plotValue` không hữu hạn được ghi thành `null`.

## Enumerations

- **Render mode**: `0` trường RGBA (`render_field`), `1` drawlist (`render_drawlist`).
- **Pointer kind**: `0` Down, `1` Move, `2` Up, `3` (và giá trị khác) Wheel.
- **Colormap (`colormap_id`)**: `0` viridis, `1` inferno, `2` plasma, `3` magma, `4` turbo, `5` coolwarm, `6` ocean, `7` fire, `8` neon, `9` copper, `10` cyanotype, `11` grayscale; ngoài phạm vi rơi về viridis.
- **Lỗi**: không ném ngoại lệ JS; `aether_create` trả `0`, các lệnh khác là no-op im lặng khi chưa có sim hoặc key/preset sai.

## Trình tự gọi từ `web/app.js`

1. **Khởi động**: fetch `./aether_core.wasm` → `instantiate(bytes, {})` → lưu `scratchPtr = aether_scratch_ptr()` → đọc JSON từ `memoryU8(aether_list_meta_ptr(), aether_list_meta_len())`.
2. **Chọn mô phỏng**: ghi `meta.id` vào scratch → `aether_create(scratchPtr, len, stageW, stageH, 1337)` → thiết lập tham số/preset qua `aether_set_param_*` / `aether_apply_preset` → `aether_reset()` khi reset.
3. **Đổi kích thước**: backing store nhân `dpr = min(devicePixelRatio, 2)`; gọi `aether_resize(stageW, stageH)` với kích thước CSS logic (`stageW, stageH >= 200`).
4. **Con trỏ**: `pointerdown`→`0`, `pointermove`→`1`, `pointerup`→`2`, `wheel`→`3` dùng `e.offsetX, e.offsetY` và `e.buttons` (wheel truyền `e.deltaY > 0 ? 1 : 0`).
5. **Vòng lặp khung hình (`requestAnimationFrame`)**:
   - `dt = min(0.05, (ts - lastTs) / 1000)` (khung đầu `1/60`); nếu đang chạy gọi `aether_step(dt)`.
   - `mode = aether_render(colormapId)`:
     - Mode `0`: đọc `aether_pixel_width/height/ptr/len` → `imageData.data.set(memoryU8(ptr, len))` → `putImageData` lên canvas tạm → `drawImage` co giãn lên `stageW × stageH`.
     - Mode `1`: `aether_background(scratchPtr)` → đọc `memoryF32(scratchPtr, 3)` tô nền → đọc segments (gom theo `rgba(...)`, stroke 1px, đầu tròn) → đọc circles (bán kính `max(0.5, r)`, fill với `globalCompositeOperation = "lighter"`).
   - `updateMetrics(false)`: giới hạn 160 ms (bước thủ công `1/60` hoặc reset gọi `force = true`); đọc `memoryU8(aether_metrics_ptr(), aether_metrics_len())` theo thứ tự đánh giá trái→phải; giữ tối đa 90 điểm sparkline và 300 điểm lịch sử metrics.
