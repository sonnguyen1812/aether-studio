# Phân dạng Mandelbulb 3D (`mandelbulb`)

- **Danh mục:** Phân dạng (`Fractals`) · **Bảng màu mặc định:** `copper` · **ID:** `mandelbulb`
- **Mô tả:** Mandelbulb 3D dò tia bằng ước lượng khoảng cách (raymarching): lặp tọa độ cầu `z ← z^p + c`, tô bóng bằng gradient hàm khoảng cách và tô màu theo bẫy quỹ đạo.

## 1. Hiện tượng quan sát trên màn hình

Trên nền tối xuất hiện một khối fractal ba chiều dạng củ hành/cầu gai, bề mặt gồ ghề, tự đồng dạng với các múi, hốc và gai nhỏ lặp lại ở nhiều thang kích thước. Khối tự quay chậm quanh trục đứng (hoặc người dùng kéo chuột để xoay tự do), ánh sáng chiếu từ một hướng cố định tạo vùng sáng–tối mềm và viền sáng (rim light) ở rìa các gai. Có ba cách hiển thị: bề mặt tô bóng đơn sắc theo bảng màu `copper`, màu theo bán kính quỹ đạo nhỏ nhất (bẫy quỹ đạo), hoặc màu theo độ sâu số vòng lặp cần để thoát (tia).

## 2. Cơ chế toán học và thuật toán (đúng theo code)

**Phương trình (META):** `z_{n+1} = z_n^p + c` (mặc định `p = 8`, tọa độ cầu), `DE = ½ |z| ln|z| / |dz|`.

- **Lặp trong tọa độ cầu** (`de(p, power, max_iter)`): với điểm `z = (x, y, z)`, tính `r = |z|`; nếu `r > 2.0` coi là **thoát** và dừng. Ngược lại:
  - `θ = arccos(clamp(z₂/r, -1, 1))`, `φ = atan2(z₁, z₀)`
  - `r' = r^p`, `θ' = p·θ`, `φ' = p·φ`
  - `z ← (r' sinθ' cosφ' + cₓ, r' sinθ' sinφ' + c_y, r' cosθ' + c_z)` với `c` chính là điểm đang xét
  - Đạo hàm bán kính: `dr ← (r^p / r)·p·dr + 1` (khởi tạo `dr = 1`), đồng thời ghi `trap = min(trap, r)`.
- **Ước lượng khoảng cách:** nếu không thoát sau `max_iter` vòng thì `d = 0` (điểm nằm trong tập); nếu thoát thì `d = 0.5·ln(max(r, 1e-5))·r / max(dr, 1e-5)`, kẹp `≥ 0`. Hàm trả về `(d, số vòng đã dùng, trap)`.
- **Pháp tuyến bề mặt:** gradient tiến của DE với bước `e = 0.0025` theo 3 trục, chuẩn hóa vector.
- **Camera quỹ đạo:** `dist = 3.2 / zoom`; vị trí `ro = (dist·cos(pitch)·sin(yaw), dist·sin(pitch), dist·cos(pitch)·cos(yaw))`, mặc định `yaw = 0`, `pitch = 0.3`. Tia nhìn `fwd = -ro/|ro|`, tia mỗi điểm ảnh `rd = normalize(fwd + right·u·0.72 + up·v·0.72)` (hệ số 0.72 cho trường nhìn rộng).
- **Dò tia (raymarching):** tối đa `MAX_STEPS = 40` bước; mỗi bước lấy `p = ro + rd·t`, tính `(d, it, trap)`; nếu `d < 0.0025` → trúng bề mặt; nếu không thì `t += d` và dừng khi `t > 5.5`.
- **Tô bóng:** `diff = max(n·L, 0)`, `rim = (1 - |n·(-rd)|)³`, `shade = clamp(0.14 + 0.78·diff + 0.22·rim, 0, 1)`. Vector sáng `L = normalize((0.8 cos(α), 0.75, 0.8 sin(α)))`, `α = light_angle` (độ).
- **Ba chế độ hiển thị:**
  - `shaded`: `val = shade`.
  - `orbit`: `ot = clamp(trap/1.4, 0, 1)` (nếu `trap > 1e8` thì `0.5`), `val = (0.2 + 0.8·ot)·(0.55 + 0.45·shade)`.
  - `depth`: `val = (0.15 + 0.85·hit_iter/max_iter)·(0.6 + 0.4·shade)`; nền trời đen hoàn toàn (`0.0`), còn hai chế độ kia có nền gradient nhẹ `0.04 + 0.12·(1 - y/H)`.
- **Quay tự động:** mỗi `step(dt)` cộng `yaw += dt·60·time_scale·0.01·rotation_speed` (ở 60 fps, `rotation_speed = 0.15`, `time_scale = 1` cho khoảng 0.09 rad/s ≈ 5°/s).
- **Tương tác chuột:** kéo ngang đổi `yaw += dx·0.01`, kéo dọc đổi `pitch` kẹp trong `[-1.3, 1.3]`; cuộn chuột nhân `zoom` với `1.1` (hoặc `0.9` khi giữ nút), kẹp `[0.5, 4.0]`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn | Ý nghĩa | Miền (bước) | Mặc định |
|---|---|---|---|---|
| `power` | Mandelbulb Power | Bậc lũy thừa `p`; quyết định số múi đối xứng và hình dạng khối | 2.0 – 12.0 (0.1) | 8.0 |
| `iterations` | Iterations | Số vòng lặp tối đa của DE (`max_iter`, kẹp 3–14); càng lớn càng hiện chi tiết nhỏ | 3 – 14 (1) | 8 |
| `zoom` | Zoom | Mức thu phóng; khoảng cách camera `3.2/zoom` (càng lớn càng gần) | 0.5 – 4.0 (0.05) | 1.6 |
| `rotation_speed` | Rotation Speed | Hệ số tốc độ quay tự động quanh trục đứng | 0.0 – 1.0 (0.02) | 0.15 |
| `light_angle` | Light Angle | Góc xoay nguồn sáng quanh trục Y (độ) | 0 – 360 (5) | 45 |
| `time_scale` | Time Scale | Hệ số nhân thời gian cho chuyển động quay | 0.1 – 3.0 (0.1) | 1.0 |
| `view_mode` | View Mode | Chế độ hiển thị: `shaded` (Shaded), `orbit` (Orbit Trap), `depth` (Iteration Depth) | chọn 1 trong 3 | `shaded` |
| `seed` | Seed | Hạt giống (lưu lại trong trạng thái; không tham gia công thức dò tia nên không đổi ảnh) | 1 – 9999 (1) | 1337 |

**Cấu hình mẫu (presets):** khi áp dụng, chỉ đổi `power`, `iterations`, `zoom` và đặt lại `yaw = 0`, `pitch = 0.3`, `steps = 0`; các tham số khác giữ nguyên. ID lạ rơi về `classic`.

| ID | Tên | `power` | `iterations` | `zoom` |
|---|---|---|---|---|
| `classic` | Mandelbulb cổ điển | 8.0 | 8 | 1.6 |
| `power3` | Khối cầu bậc ba (Cubic Bulb) | 3.0 | 9 | 1.8 |
| `detail` | Chi tiết cao | 8.0 | 12 | 1.7 |
| `zoom` | Thu phóng cận cảnh | 8.0 | 10 | 3.0 |
| `satellite` | Quả cầu vệ tinh | 9.0 | 10 | 2.2 |

## 4. Chỉ số đo lường (metrics)

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| **Power** | `self.power` in 1 chữ số thập phân | Bậc `p` hiện tại |
| **Mean Iterations** (chỉ số chính) | Tổng `hit_iter` của các pixel trúng / tổng số pixel nội bộ (160×120 = 19.200) | Trung bình số vòng lặp DE trên toàn khung hình; tăng khi bề mặt phức tạp hơn hoặc `iterations`/`power` cao, giảm khi khối chiếm ít diện tích |
| **Surface Fraction** | Số pixel trúng / 19.200 | Tỉ lệ khung hình bị bề mặt fractal chiếm; phản ánh trực tiếp `zoom` và góc nhìn |
| **Steps** | Số lần gọi `step(dt)` kể từ lần reset | Bộ đếm khung hình mô phỏng, không phải bước dò tia |

Lưu ý: `Mean Iterations` chia cho tổng pixel chứ không chia cho số pixel trúng, nên nó phụ thuộc cả mức độ phức tạp lẫn `Surface Fraction`.

## 5. Thí nghiệm gợi ý

1. **So sánh bậc lũy thừa:** chọn `power3` rồi tăng dần `power` lên 5, 8, 9 (hoặc dùng `satellite`). Quan sát số múi đối xứng và độ gai thay đổi thế nào; theo dõi `Mean Iterations` và `Surface Fraction`. Câu hỏi: vì sao `p` nguyên (3, 8, 9) cho hình cân đối hơn `p` lẻ như 7.5?
2. **Ảnh hưởng của số vòng lặp:** chọn `classic` (8 vòng), sau đó `detail` (12 vòng) và kéo `iterations` lên 14, chuyển `view_mode = depth`. Quan sát vùng bề mặt sáng dần khi `hit_iter` tiến gần `max_iter`; so sánh `Mean Iterations`. Câu hỏi: tăng vòng lặp phát hiện thêm chi tiết ở đâu và đánh đổi gì về tốc độ?
3. **Bẫy quỹ đạo và ánh sáng:** chọn `zoom` (zoom 3.0), đặt `view_mode = orbit`, xoay `light_angle` từ 45° lên 225° và kéo chuột đổi góc nhìn. Quan sát dải màu `trap` và viền rim thay đổi; giải thích vì sao `orbit` vẫn giữ sắc độ tô bóng nhờ nhân tử `0.55 + 0.45·shade`.

## 6. Hạn chế mô hình

- Render cố định ở độ phân giải nội bộ **160×120** (19.200 mẫu) rồi phóng to lân cận nên ảnh có răng cưa và thiếu chi tiết siêu nhỏ.
- Dò tia tối đa 40 bước với ngưỡng trúng 0.0025 và tầm xa 5.5; các hốc sâu có thể bị bỏ sót hoặc chạm sớm.
- Công thức tọa độ cầu theo quy ước `z ← z^p + c` của Mandelbulb xấp xỉ, không phải đại số phức 3D chuẩn; bậc không nguyên cho hình méo đối xứng.
- `seed` chưa ảnh hưởng tới hình ảnh; presets không lưu `rotation_speed`, `light_angle`, `time_scale`, `view_mode`.
