# Mọc tinh thể nhánh cây (Dendritic Crystal Growth)

- **ID mô phỏng:** `crystal_growth` — **Nhóm:** Hoa văn (`Patterns`)
- **Phương trình trong META:** `dT/dt = D * nabla^2 T`, `P_attach ~ p * (1 + A cos(n theta)) * (T_supercool / T_ambient)`
- **Colormap mặc định:** `copper` — **Lưới:** `140 × 140` ô, tâm mầm ban đầu tại `(70, 70)`

## 1. Hiện tượng quan sát được

Từ một ô mầm duy nhất ở giữa lưới, tinh thể lan dần ra ngoài thành các cụm nhánh cây đối xứng. Tùy chế độ đối xứng, hình dạng có 6 trục (lục giác), 4 trục (vuông) hoặc đẳng hướng không ưu tiên hướng. Vùng nền mờ hiển thị trường nhiệt/độ siêu lạnh: sát bề mặt tinh thể nhiệt độ bị hút về thấp, còn xa tinh thể vẫn gần môi trường. Người dùng có thể nhấp chuột trái vào bất kỳ vị trí trống nào để gieo thêm mầm tinh thể mới (kèm các bản sao xoay đối xứng quanh tâm lưới).

## 2. Cơ chế vật lý và thuật toán

Mô phỏng kết hợp khuếch tán nhiệt tường minh trên lưới vuông 4 láng giềng với quá trình gắn kết ngẫu nhiên có trọng số góc tại biên tinh thể:

1. **Khởi tạo (`reset`):** Xóa `crystal`, `birth`; đặt `temp = temp_next = ambient = 1.0`; khởi tạo RNG từ `seed`; đặt tâm `(cx, cy) = (70, 70)` và gọi `add_cell(70, 70, 0)` tạo đúng 1 ô mầm trung tâm (`crystal_count = 1`).
2. **Bước thời gian (`step(dt)`):** Số bước con mỗi khung hình là `n_sub = clamp(round(dt * 60 * time_scale), 1, 8)` (nếu `dt = 0` thì `1`). Mỗi bước con tăng `steps`, chạy `diffuse()` rồi `grow_step(steps)`.
3. **Khuếch tán nhiệt (`diffuse`):** Nếu `diffusion <= 1e-6` thì bỏ qua. Mỗi ô đã kết tinh (`crystal > 0.5`) bị đặt `temp_next = sink = 0.05`. Ô trống lấy trung bình 4 láng giềng (biên lưới lấy `ambient = 1.0`) và cập nhật Jacobi tường minh:
   `T_next = clamp(T + D * (avg4 - T), 0, 1)`
   với `D = diffusion` (`0.0–0.24`, luôn dưới ngưỡng ổn định `0.25` của lược đồ 4 điểm).
4. **Gắn kết có dị hướng (`grow_step`):** Mỗi bước con thực hiện `growth_rate` lần thử: chọn ngẫu nhiên một ô từ danh sách biên `frontier` (lân cận 8 hướng của tinh thể), tính góc `theta = atan2(y - cy, x - cx)`. Khi `symmetry > 0`:
   - `lobe = 0.5 * cos(n * theta) + 0.5` thuộc `[0, 1]`
   - `weight = (1 - A) + A * lobe^3`
   Khi `symmetry = none` thì `weight = 1.0`. Xác suất gắn kết:
   `p = clamp(attachment_prob * weight * supercooling * temp[idx], 0, 0.98)`
   Nếu `Rng < p` thì gọi `grow_at(x, y, steps)`; ngược lại ô được đẩy trả lại `frontier`.
5. **Nhân bản đối xứng (`grow_at`):** Sau khi thêm ô `(x, y)` (và đẩy 8 ô lân cận chưa kết tinh vào `frontier`), nếu `symmetry = n > 0` thì xoay vectơ `(x - cx, y - cy)` các góc `k * 2π / n` (`k = 1..n-1`) quanh tâm và thêm các ô tương ứng. Ô mới có `birth = step`, `temp = sink = 0.05`, đồng thời cập nhật `radius` cực đại từ tâm.
6. **Tương tác chuột (`pointer`):** Sự kiện nhấn chuột trái (`PointerKind::Down`, bit 0) ánh xạ `(x, y)` màn hình sang lưới `(gx, gy)` và gọi `grow_at(gx, gy, steps)`, gieo mầm mới (kèm bản sao đối xứng) tại đó.

**Ba chế độ hiển thị (`view`):**
- `mass` (Khối lượng tinh thể): ô kết tinh = `1.0`; ô trống = `0.25 * temp`.
- `age` (Tuổi tinh thể): ô kết tinh = `birth / max_birth` (ô mới hơn sáng hơn); ô trống = `0.0`.
- `temperature` (Độ siêu lạnh): hiển thị trực tiếp `temp` (`0..1`).

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa (`key`) | Nhãn giao diện | Miền giá trị / Lựa chọn | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `anisotropy` | Anisotropy (Độ dị hướng) | `0.0 – 1.0`, bước `0.01` | `0.65` | `A` trong `weight`; càng cao càng ưu tiên mọc theo thùy `cos(nθ)` |
| `supercooling` | Supercooling (Độ siêu lạnh) | `0.1 – 2.0`, bước `0.05` | `1.0` | Nhân hệ số vào xác suất gắn kết `p` |
| `attachment_prob` | Attachment Prob (Xác suất gắn kết) | `0.05 – 1.0`, bước `0.01` | `0.55` | `p` cơ sở trong công thức xác suất gắn kết |
| `diffusion` | Diffusion (Khuếch tán) | `0.0 – 0.24`, bước `0.01` | `0.12` | `D` của bước khuếch tán nhiệt; `0` để tắt khuếch tán |
| `symmetry` | Symmetry (Đối xứng) | `"6"` Lục giác, `"4"` Vuông, `"none"` Đẳng hướng | `"6"` | Bậc đối xứng xoay `n` và dạng thùy dị hướng |
| `growth_rate` | Growth Rate (Tốc độ mọc) | `1 – 200`, bước `1` | `48` | Số lần thử gắn kết mỗi bước con |
| `time_scale` | Time Scale (Tốc độ thời gian) | `0.25 – 4.0`, bước `0.05` | `1.0` | Nhân số bước con mỗi khung hình (chặn `1–8`) |
| `view` | View (Chế độ xem) | `"mass"`, `"age"`, `"temperature"` | `"mass"` | Trường dữ liệu đưa vào colormap |
| `seed` | Seed (Hạt giống) | `1 – 9999`, bước `1` | `1337` | Hạt giống RNG; đổi giá trị sẽ tự động `reset()` |
| `reset` | Reset Crystal | Nút bấm | — | Đặt lại tinh thể về 1 mầm giữa, `steps = 0` |

**Các cấu hình mẫu (`presets`):** (Lưu ý: `apply_preset` giữ nguyên `time_scale` và `seed` hiện tại rồi gọi `reset()`.)

| ID | Tên | Tham số đặc trưng (`A`, `supercooling`, `attach`, `D`, `sym`, `rate`, `view`) |
|---|---|---|
| `snowflake` | Bông tuyết | `0.7`, `1.0`, `0.55`, `0.12`, `6`, `48`, `mass` (cũng là mặc định) |
| `dendrite` | Nhánh cây tinh thể | `0.9`, `1.2`, `0.45`, `0.15`, `4`, `60`, `age` |
| `hoarfrost` | Sương muối | `0.3`, `0.8`, `0.7`, `0.05`, `6`, `80`, `temperature` |
| `sea_ice` | Băng biển | `0.15`, `1.4`, `0.8`, `0.2`, `none`, `100`, `mass` |
| `coral` | San hô tinh thể | `0.5`, `0.7`, `0.35`, `0.08`, `4`, `30`, `age` |

## 4. Chỉ số đo lường (metrics)

- **Crystal Fraction (`{:.2}%`, chỉ số chính):** `crystal_count / 19600 * 100` — phần trăm diện tích lưới `140×140` đã kết tinh.
- **Radius (`{:.1} px`):** bán kính cực đại (theo đơn vị ô lưới) từ tâm `(cx, cy)` tới ô tinh thể xa nhất.
- **Branches / Tips:** số ô tinh thể có từ `1` đến `2` láng giềng 8 hướng đã kết tinh — đo độ phân nhánh và số mũi nhọn.
- **Mean Symmetry (`{:.2}`):** trung bình tỉ lệ các ô tinh thể khớp với ảnh xoay `k·2π/n` quanh tâm `(cx, cy)` (trong `[0, 1]`); bằng `0` nếu `symmetry = none` hoặc chưa có tinh thể.
- **Steps:** tổng số bước con đã thực hiện (`diffuse` + `grow_step`), dùng để theo dõi tiến độ mô phỏng.

## 5. Thí nghiệm gợi ý

1. **Vai trò của dị hướng:** Chọn preset `snowflake` (hoặc đặt `symmetry = 6`, `diffusion = 0`, `growth_rate = 60`, `attachment_prob = 0.7`, `supercooling = 1.0`), sau đó tăng dần `anisotropy` từ `0.0` lên `0.95`. Quan sát `Branches / Tips` và hình dạng chuyển từ cụm gần tròn đối xứng sang các nhánh sắc nét. Câu hỏi: vì sao `anisotropy` cao tạo nhiều mũi nhọn hơn?
2. **Suy giảm siêu lạnh và khuếch tán:** Chọn `sea_ice` (`D = 0.2`, `supercooling = 1.4`, `symmetry = none`), đổi `view` sang `temperature` rồi giảm `diffusion` về `0.0` và tăng lên `0.24`. Quan sát vùng nhiệt độ thấp bao quanh tinh thể và tốc độ mọc. Câu hỏi: khi `diffusion = 0`, vì sao nhiệt độ không còn bị hút về `sink = 0.05` ở các ô trống lân cận?
3. **Tuổi mọc và gieo nhiều mầm:** Chọn `dendrite` (`view = age`, `symmetry = 4`) để xem lịch sử sinh ô qua thang màu; sau đó nhấp chuột vào một vùng trống để gieo mầm thứ hai và theo dõi `Mean Symmetry`. Câu hỏi: vì sao `Mean Symmetry` có thể giảm dù cả hai cụm vẫn giữ đối xứng 4 quanh mỗi mầm?

## 6. Hạn chế của mô hình

- Mô hình 2D trên lưới cố định `140×140` với xác suất gắn kết rời rạc trên 8 láng giềng; chưa gồm nhiều pha, sai hỏa tinh thể hay gradient nhiệt ngoài.
- Công thức trong META là dạng mô tả ngắn gọn; bản cài đặt dùng `weight = (1 - A) + A * ((cos(nθ) + 1) / 2)^3`, nhân trực tiếp `supercooling * temp[idx]` và chặn `p` ở `0.98` (không chia cho `T_ambient` vì `ambient` cố định bằng `1.0`).
- `Radius` và `Mean Symmetry` luôn đo quanh tâm `(70, 70)`; khi gieo thêm mầm bằng chuột, các chỉ số này không đo riêng từng cụm.
- Biên lưới giữ nhiệt độ môi trường `ambient = 1.0`, nên tinh thể chạm biên vẫn nhận nguồn nhiệt bù từ biên.
