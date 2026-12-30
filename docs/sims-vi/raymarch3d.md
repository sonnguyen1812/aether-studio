# Fractal 3D dò tia hình cầu (`raymarch3d`)

- **Mã mô phỏng:** `raymarch3d` — **Tên:** Fractal 3D dò tia hình cầu (3D Raymarched Fractals)
- **Phân loại:** Fractal (Fractals) — **Bảng màu mặc định:** `copper` (có thể đổi sang bảng màu khác của ứng dụng)
- **Phương trình chính:** `p_{k+1} = p_k^n + c`, `d(p) ≈ 0.5·ln(r)·r / dr` (Mandelbulb); sphere tracing `t ← t + 0.78·d(p)`

## 1. Hiện tượng quan sát được trên màn hình

Giữa khung hình là một **khối fractal ba chiều** nổi trên nền tối chuyển sắc nhẹ (từ sáng ở đỉnh xuống tối ở đáy), được tô bóng theo pháp tuyến với **vùng sáng khuếch tán, vệt bóng mềm, đốm phản xạ gương (specular), viền sáng (rim) và các hốc tối đi do che khuất môi trường (ambient occlusion)**. Màu sắc đi qua bảng màu `copper` trên thang cường độ `0.0 – 1.5`.

Tùy `shape`, hình dạng thay đổi rõ rệt: **Mandelbulb** là khối cầu gồ ghề nhiều thùy (với `power = 8`); **Mandelbox** là khối gấp khúc kiểu hộp lập phương lồng nhau; **Menger Sponge** (Bọt biển Menger) là khối lập phương có các lỗ vuông đệ quy; **Gyroid** là tấm mặt tối thiểu uốn lượn tựa bọt biển và **Torus Knot** (Nút xuyến) là ống dây thắt nút ba múi — hai dạng sau **tự quay quanh trục Y theo thời gian** khi `time_scale > 0`. **Sphere** cho một quả cầu trơn.

Khi bật `auto_rotate`, camera tự quay ngang quanh vật thể (`+0.25 rad/s`). Kéo chuột để xoay góc nhìn (yaw/pitch), lăn chuột để thu phóng.

## 2. Cơ chế vật lý và toán học

Mô phỏng dùng **sphere tracing trên trường khoảng cách có dấu (SDF)** thay vì dựng lưới đa giác:

1. **Camera quỹ đạo:** Khoảng cách `dist = 3.4 / clamp(zoom, 0.2, 4.0)`; vị trí camera `ro = (dist·cos(pitch)·sin(yaw), dist·sin(pitch), dist·cos(pitch)·cos(yaw))`; hướng nhìn `fwd = −norm(ro)`; vector phải `right = norm(fwd × (0,1,0))`; vector lên `up = right × fwd`. Với mỗi pixel nội bộ, tia `rd = norm(fwd + 0.72·u·right + 0.72·v·up)` (hệ số phối cảnh `0.72`, `u ∈ [−1,1]·aspect`, `v ∈ [−1,1]`).
2. **Chuẩn hóa tỉ lệ:** `sc = max(scale, 0.2)`, tọa độ cục bộ `q = p / sc`; mọi SDF đánh giá tại `q` rồi nhân trả về `d = d(q)·sc`.
3. **Các dạng SDF (`shape`):**
   - **Mandelbulb (0):** lặp đúng **5 lần** từ `z = q, dr = 1`: nếu `r² > 4` thì dừng; đổi sang tọa độ cầu `θ = acos(z_z/r)`, `φ = atan2(z_y, z_x)`; `dr ← r^(n−1)·n·dr + 1`; `z ← r^n·(sin nθ·cos nφ, sin nθ·sin nφ, cos nθ) + q` với `n = clamp(power, 2, 12)`. Ước lượng khoảng cách `d = 0.5·ln(max(r, 1e−5))·r / max(dr, 1e−5)`.
   - **Mandelbox (1):** lặp **5 lần**: gấp hộp `z_i ← clamp(z_i, −1, 1)·2 − z_i`; gấp cầu: nếu `r² < 0.25` thì `z ← 4z, dr ← 4dr`, ngược lại nếu `r² < 1` thì `z ← z/r², dr ← dr/r²`; `z ← s·z + q` với `s = −(1.5 + 0.5·sc)`; `dr ← |s|·dr + 1`. Trả về `d = 0.9·|z| / max(dr, 1e−5)`.
   - **Menger Sponge (2):** **3 tầng** (`s = 1, 3, 9`): `a_i = rem_euclid(q_i·s, 2) − 1`, `r_i = |1 − 3|a_i||`, `c = (median(r_0,r_1,r_2) − 1) / s`, `d = max(max|q_i| − 1, c)` — khối lập phương bán kích thước `1` trong không gian `q`.
   - **Gyroid (3):** xoay `q` quanh trục Y một góc `time·0.5`; nhân tỉ lệ `1.7`; `g = sin x·cos y + sin y·cos z + sin z·cos x`; `d = (|g| − 0.32)·0.42` (xấp xỉ SDF tấm dày).
   - **Torus Knot (4):** xoay `q` quanh trục Y góc `time·0.5`; `ρ = hypot(q_x, q_y)`, `k = 3·atan2(q_y, q_x)`; `dr = ρ − (0.72 + 0.3·cos k)`, `dz = q_z − 0.3·sin k`; `d = (hypot(dr, dz) − 0.17)·0.65` (ống bán kính `0.17`).
   - **Sphere (5):** `d = |q| − 0.95`.
4. **Dò tia (sphere tracing):** Từ `t = 0`, lặp tối đa `detail_steps` (kẹp `16–96`): tính `d = eval(ro + rd·t)`; nếu `d < 0.0015` → trúng bề mặt và dừng; nếu không, nhảy an toàn `t ← t + 0.78·d`; dừng khi `t > 6.5` (trượt).
5. **Pháp tuyến và chiếu sáng:** Pháp tuyến xấp xỉ bằng sai phân hữu hạn **4 điểm tứ diện** với `ε = 0.002`: `n = norm(Σ c_j·eval(p + c_j·ε))`, `c_j ∈ {(1,−1,−1), (−1,−1,1), (−1,1,−1), (1,1,1)}`. Nguồn sáng cố định `l = norm(0.55, 0.78, 0.35)`. Khi trúng:
   - **Bóng mềm:** 10 bước từ `p + 0.01·n` dọc theo `l`, `t` bắt đầu `0.02`, `res = min(res, 8·h/t)`, bước nhảy `clamp(h, 0.02, 0.25)`, dừng khi `h < 0.002` (bóng đen hoàn toàn) hoặc `t > 3`.
   - **AO:** 3 mẫu `h = 0.02·i²` (`0.02, 0.08, 0.18`) dọc pháp tuyến, trọng số `1, 0.55, 0.55²`; `occ = Σ max(h − d, 0)·w`; `ao = clamp(1 − 2.2·occ, 0, 1)`.
   - **Tô bóng:** `diff = max(n·l, 0)`, `spec = max(refl·(−rd), 0)^20` với `refl = 2·diff·n − l`, `rim = (1 − |n·(−rd)|)^3`; `shade = (0.10 + 0.85·diff·sh + 0.30·ao + 0.22·rim)·light_intensity + 0.25·spec·sh`; nhân thêm `depth_tint = 0.85 + 0.15·sin(0.35·t)` rồi kẹp `[0, 1.5]`.
   - **Tia trượt:** nền `bg = 0.05 + 0.10·(1 − py/rh)`.
6. **Hiển thị:** Lưới nội bộ có chiều rộng tối đa `180` pixel (giữ tỉ lệ theo chiều rộng, mỗi chiều kẹp `≤ 180`), ánh xạ qua `write_field_rgba` với miền `[0.0, 1.5]` rồi phóng to lân cận gần nhất lên canvas. Thời gian mô phỏng `time += dt·time_scale`; góc xoay của Gyroid/Torus Knot là `time·0.5`.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Tên hiển thị (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `shape` | Hình khối | Chọn dạng SDF: `mandelbulb`, `mandelbox`, `menger`, `gyroid`, `torusknot`, `sphere` | danh sách chọn | `mandelbulb` |
| `power` | Số mũ lũy thừa | Số mũ `n` của Mandelbulb (kẹp `2–12`); không ảnh hưởng các hình khác | `2.0` – `12.0` (bước `0.25`) | `8.0` |
| `scale` | Tỉ lệ / Gấp | Hệ số `sc = max(scale, 0.2)`: co giãn không gian `q = p/sc` và nhân trả `d·sc`; với Mandelbox còn đặt hệ số gấp `s = −(1.5 + 0.5·sc)` | `0.5` – `3.0` (bước `0.05`) | `1.0` |
| `detail_steps` | Số bước chi tiết | Số bước dò tia tối đa mỗi pixel (kẹp `16–96`); càng cao càng bắt được chi tiết nhỏ | `16` – `96` (bước `4`) | `36` |
| `camera_yaw` | Góc xoay ngang camera | Góc phương vị camera quanh trục Y (radian) | `−3.1416` – `3.1416` (bước `0.02`) | `0.7` |
| `camera_pitch` | Góc nghiêng dọc camera | Góc cao/thấp của camera (radian), kẹp `±1.4` | `−1.4` – `1.4` (bước `0.02`) | `0.35` |
| `zoom` | Thu phóng | Thu phóng quỹ đạo: `dist = 3.4/zoom` (kẹp `0.4–3.0`) | `0.4` – `3.0` (bước `0.05`) | `1.0` |
| `light_intensity` | Cường độ ánh sáng | Hệ số nhân thành phần khuếch tán/AO/viền/nền; đốm specular không nhân | `0.2` – `2.5` (bước `0.05`) | `1.2` |
| `time_scale` | Tốc độ thời gian | Tốc độ tích lũy `time += dt·time_scale`; điều khiển góc quay Gyroid/Torus Knot | `0.0` – `3.0` (bước `0.05`) | `0.6` |
| `auto_rotate` | Tự động xoay | Tự quay camera ngang `camera_yaw += 0.25·dt` | bật/tắt (`bool`) | `true` |
| `seed` | Hạt giống | Giá trị lưu trong khoảng `1–999` (hiện chưa được dùng khi dựng cảnh) | `1` – `999` (bước `1`) | `42` |

- **Tương tác chuột:** kéo chuột (`buttons ≠ 0`) làm `camera_yaw += dx·0.01`, `camera_pitch += dy·0.01` (kẹp `±1.4`); lăn chuột nhân `zoom` với `1.1` (cuộn vào) hoặc `0.9` (cuộn ra), kẹp `0.4 – 3.0`.

### Cấu hình mẫu (Presets)

Mỗi preset gọi `reset()` trước (đưa `zoom=1.0`, `time_scale=0.6`, `auto_rotate=true`, `time=0` về mặc định), sau đó đặt `shape` và các tham số riêng:

| ID | Tên (VI) | Đặc điểm tham số chính |
|---|---|---|
| `mandelbulb` | Mandelbulb | `shape=mandelbulb`, `power=8.0`, `scale=1.0`, `detail_steps=36`, `camera_yaw=0.7`, `camera_pitch=0.35`, `light_intensity=1.2` |
| `mandelbox` | Mandelbox | `shape=mandelbox`, `scale=1.0`, `detail_steps=40`, `camera_yaw=0.9`, `camera_pitch=0.3` |
| `menger` | Bọt biển Menger | `shape=menger`, `detail_steps=38`, `camera_yaw=0.6`, `camera_pitch=0.45`, `light_intensity=1.25` |
| `gyroid` | Gyroid | `shape=gyroid`, `detail_steps=34`, `camera_yaw=0.5`, `camera_pitch=0.25`, `light_intensity=1.3` |
| `torusknot` | Nút xuyến (Torus Knot) | `shape=torusknot`, `detail_steps=38`, `camera_yaw=0.8`, `camera_pitch=0.5`, `light_intensity=1.25` |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Tên (VI) | Công thức trong code | Cách đọc |
|---|---|---|---|
| `Raymarch Steps Avg` (chỉ số chính) | Số bước dò tia trung bình | `Σ used / (rw·rh)`, `used` là số bước đã dùng của mỗi pixel (tia trượt thường chạm `detail_steps`) | Đo chi phí dò tia: tăng theo `detail_steps`, khi camera xa hơn (`zoom` nhỏ) hoặc khi tia xuyên qua nhiều khoảng trống; giảm khi phóng to sát bề mặt |
| `Distance` | Khoảng cách va chạm trung bình | `Σ t_hit / hits` trên các pixel trúng; nếu không trúng nào thì trả về `dist = 3.4/zoom` | Khoảng cách từ camera tới bề mặt (đơn vị thế giới) tính trung bình theo tia trúng; tăng khi `zoom` nhỏ, giảm khi `zoom` lớn |
| `Camera Yaw` | Góc xoay ngang camera | `camera_yaw` (rad, 2 chữ số) | Thay đổi khi kéo chuột hoặc `auto_rotate` bật |
| `Camera Pitch` | Góc nghiêng dọc camera | `camera_pitch` (rad, 2 chữ số) | Luôn nằm trong `[−1.4, 1.4]` |
| `Shape` | Hình khối | `shape_label(shape)` | Tên dạng SDF đang chọn |
| `Steps` | Số bước mô phỏng | `step_count`, tăng `1` mỗi lần gọi `step(dt)` | Bộ đếm số khung mô phỏng đã chạy, **không phải** số bước dò tia |

## 5. Thí nghiệm gợi ý

1. **Quét số mũ Mandelbulb:** Chọn preset `mandelbulb`, đặt `detail_steps = 56`, `zoom = 1.0`, tắt `auto_rotate`; tăng `power` lần lượt `2 → 4 → 6 → 8 → 10`. Quan sát số thùy và độ chi tiết bề mặt cùng `Raymarch Steps Avg`. *Câu hỏi:* Vì sao `power` càng lớn thì khối càng nhiều thùy nhỏ, và vì sao chi tiết dày đặc làm số bước dò tia trung bình tăng?
2. **So sánh `scale` giữa Menger và Mandelbox:** Chọn preset `menger`, quét `scale` từ `0.5` đến `2.0` và `detail_steps` từ `16` lên `96`; sau đó chuyển sang preset `mandelbox` và làm lại. Quan sát độ sắc cạnh của lỗ/khối, bóng mềm và `Raymarch Steps Avg`. *Câu hỏi:* Vì sao tăng `scale` ở Mandelbox làm thay đổi cấu trúc gấp khúc (`s = −(1.5 + 0.5·sc)`) chứ không chỉ phóng to như Menger? Đánh đổi giữa `detail_steps` và tốc độ kết xuất là gì?
3. **Chuyển động theo thời gian:** Chọn preset `gyroid` (hoặc `torusknot`), tắt `auto_rotate`, đặt `camera_yaw = 0.5`, `camera_pitch = 0.25`; tăng `time_scale` từ `0.0` lên `1.5`. Quan sát tấm Gyroid hoặc ống nút xuyến quay quanh trục Y (góc `time·0.5`), rồi chuyển thử sang `mandelbulb` với cùng `time_scale`. *Câu hỏi:* Vì sao chỉ Gyroid và Torus Knot chuyển động theo `time_scale`, và chuyển động quay đó tương tác thế nào với bóng mềm và AO?

## 6. Hạn chế mô hình

- **Số lần lặp fractal cố định thấp:** Mandelbulb và Mandelbox chỉ lặp 5 lần, Menger 3 tầng; đây là xấp xỉ thời gian thực nên không thể hiện chi tiết vô hạn ở mức phóng đại lớn.
- **Sphere tracing xấp xỉ:** Bước nhảy hệ số `0.78`, ngưỡng trúng `0.0015`, giới hạn `t ≤ 6.5` và `detail_steps ≤ 96` có thể làm mất cấu trúc mỏng hoặc để lại nhiễu khi thiếu bước; Gyroid và Torus Knot dùng SDF xấp xỉ (nhân `0.42` / `0.65`) nên bóng và pháp tuyến chỉ gần đúng.
- **Một số tham số không tác động toàn cục:** `seed` được lưu nhưng không dùng khi kết xuất (đổi `seed` không đổi hình); `power` chỉ ảnh hưởng Mandelbulb; `time_scale` chỉ làm quay Gyroid/Torus Knot, còn Mandelbulb, Mandelbox, Menger, Sphere là tĩnh.
- **Độ phân giải nội bộ thấp:** Lưới dò tia tối đa `180` pixel theo chiều rộng (mỗi chiều kẹp `≤ 180`) rồi phóng to lân cận gần nhất, dễ thấy răng cưa ở viền khi thu phóng mạnh.
- **Chiếu sáng theo kinh nghiệm:** Một nguồn sáng định hướng cố định, bóng mềm 10 bước và AO 3 mẫu là xấp xỉ heuristic, không phải chiếu sáng vật lý hay truy vết tia phản xạ đầy đủ.
