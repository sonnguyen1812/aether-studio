# Plasma hạt tích điện (`plasma`)

- **Danh mục:** Điện từ (`Electromagnetism`)
- **Mô tả:** Các hạt mang điện được đẩy bằng bộ tích phân Boris trong điện trường và từ trường, minh họa trôi `E×B`, gương từ, bẫy Penning, lưỡng cực dòng điện và quỹ đạo Coulomb hai vật.
- **Phương trình nền:** `m dv/dt = q (E + v × B)`, `dx/dt = v` (Lực Lorentz).

## 1. Hiện tượng quan sát được trên màn hình

Màn hình hiển thị lưới thế giới 2D (ô lưới mỗi 5 đơn vị) với tối đa 48 hạt mang điện chuyển động và để lại vệt quỹ đạo mờ dần. Màu hạt lặp theo 5 sắc thái (đồng, lam, xanh lá, đất nung, giấy da), kích thước hạt và quầng sáng tăng nhẹ theo tốc độ tức thời.

Mỗi chế độ trường có hình vẽ phác họa tương ứng ở nền:
- **`exb`:** 6 mũi tên xanh lam bên trái chỉ theo chiều điện trường `+x`. Hạt quay theo quỹ đạo cycloid/xoắn ốc và trôi ngang vuông góc với cả `E` và `B`; khi ra khỏi khung, hạt tuần hoàn vòng sang biên đối diện.
- **`mirror`:** Hai vòng cuộn đồng màu tại `x = ±7` biểu diễn hai nút thắt của chai từ; nhiều hạt bị phản xạ qua lại giữa chúng, một số có thể thoát ra xa rồi được tái sinh.
- **`penning`:** Vòng tròn biên xanh lá (bán kính 7) và hai trục đối xứng; hạt bị giam gần tâm, kết hợp chuyển động quay nhanh quanh trục `z` và dao động chậm hơn theo phương ngang.
- **`dipole`:** Vòng tròn đồng bán kính 4.0, vòng lam bán kính `√32 ≈ 5.66` (nơi `B_z` đổi dấu) và lõi đất nung ở tâm; hạt chạy vòng quanh vùng từ trường mạnh, bị uốn cong khi tiến gần đường đổi chiều.
- **`coulomb`:** Hai vòng lưới bán kính 8 và 14 cùng tâm đất nung; tùy dấu `q/m`, hạt bị hút vào tâm theo quỹ đạo elip gần giống chuyển động thiên thể hoặc bị đẩy bật ra xa.

Tương tác con trỏ: nhấp chuột trái tạo một xung vận tốc hướng tâm (cường độ `2.8` trong bán kính `3.2` đơn vị thế giới), kéo giữ chuột phát xung liên tục (cường độ `0.35`), cuộn chuột thu phóng trong khoảng `0.4×`–`3.0×`.

## 2. Cơ chế vật lý và thuật toán

Tích phân chuyển động dùng **bộ đẩy Boris** bậc 2 (`boris_push`) với khối lượng chuẩn hóa `m = 1` và tỉ số `q/m = charge`:
1. Đá nửa bước điện trường: `v ← v + 0.5·h·(q/m)·E`.
2. Quay vận tốc trong từ trường bằng phép quay chính xác không làm thay đổi độ lớn `|v|`: với `t = 0.5·h·(q/m)·B`, `s = 2t / (1 + |t|²)`, `v' = v + v×t`, `v'' = v' + v'×s`, `v_new = v + v''`.
3. Đá nửa bước điện trường còn lại rồi cập nhật vị trí: `v_new ← v_new + 0.5·h·(q/m)·E`, `x ← x + v_new·h`.

Mỗi khung hình, thời gian tổng `total = dt_frame · time_scale` được chia thành `n = clamp(ceil(total / dt), 1, 32)` bước con với bước thực `h = total / n`, giúp giữ `h ≤ dt` khi tăng `time_scale` hoặc giảm `dt`.

Các trường `(B, E)` trong `field_at` ứng với 5 chế độ:
- **`exb`:** `B = (0, 0, B)`, `E = (E, 0, 0)`. Hạt trôi với vận tốc lý thuyết `v_d = (E × B)/B²` theo phương `−y`, độ lớn `E/B`.
- **`mirror`:** `B_x = B(1 + 0.12 x²)`, `B_y = −0.12 B x y`, `B_z = −0.12 B x z`, `E = 0` (thỏa `∇·B = 0`). Từ trường mạnh dần về hai phía `±x`, tạo lực gương phản xạ thành phần vận tốc dọc trục.
- **`penning`:** `B = (0, 0, B)`, `E = (−0.35 E x, −0.35 E y, 0)` — từ trường dọc trục kết hợp điện trường tứ cực hướng tâm.
- **`dipole`:** `B = (0, 0, B · 64(32 − r²) / [2(16 + r²)^2.5])` với `r² = x² + y²`, `E = 0`; `B_z` dương ở gần tâm và đổi dấu tại `r = √32 ≈ 5.66`.
- **`coulomb`:** `E = 10·E · r_vec / (r² + 0.25)^(3/2)` với `r² = x² + y² + z²`, `B = 0` (lực Coulomb hút/đẩy có lõi làm mềm tránh kỳ dị tại gốc).

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Ý nghĩa | Miền giá trị | Bước | Mặc định |
|---|---|---|---|---|
| `field_mode` | Chế độ trường (`exb`, `mirror`, `penning`, `dipole`, `coulomb`) | 5 lựa chọn | — | `exb` |
| `b_strength` | Cường độ từ trường `B` | 0.0 – 3.0 T | 0.05 | 1.0 T |
| `e_strength` | Cường độ điện trường `E` | 0.0 – 2.0 V/m | 0.05 | 0.6 V/m |
| `charge` | Điện tích trên khối lượng `q/m` | −2.0 – 2.0 | 0.25 | 1.0 |
| `dt` | Bước thời gian `dt` (kẹp thực khi chia bước con) | 0.002 – 0.04 s | 0.001 | 0.01 s |
| `trail_length` | Độ dài vệt quỹ đạo (số điểm, tối đa 300) | 0 – 300 | 10 | 110 |
| `particle_count` | Số hạt mô phỏng | 1 – 48 | 1 | 18 |
| `time_scale` | Hệ số nhân thời gian mô phỏng | 0.1 – 4.0 | 0.1 | 1.0 |

Đổi `field_mode` hoặc `particle_count` sẽ gọi `reset()` để sinh lại các hạt; các tham số còn lại thay đổi trực tiếp (riêng `trail_length` cắt bớt vệt hiện có ngay).

| ID preset | Tên tiếng Việt | `field_mode` | B | E | q/m | Số hạt | Vệt |
|---|---|---|---|---|---|---|---|
| `exb` | Trôi ExB | `exb` | 1.0 | 0.6 | 1.0 | 20 | 120 |
| `mirror` | Gương từ | `mirror` | 1.2 | 0.0 | 1.0 | 18 | 120 |
| `penning` | Bẫy Penning | `penning` | 1.6 | 0.8 | 1.0 | 20 | 140 |
| `dipole` | Vòng lưỡng cực | `dipole` | 1.2 | 0.0 | 1.0 | 20 | 120 |
| `coulomb` | Quỹ đạo Coulomb | `coulomb` | 0.0 | 1.0 | −1.0 | 20 | 120 |

Áp dụng preset nào cũng đưa `zoom` về `1.0`, gọi `reset()` và giữ nguyên `dt` cùng `time_scale` hiện tại.

## 4. Chỉ số đo lường và cách đọc

- **`Mode`:** Chế độ trường đang chọn (`exb`, `mirror`, `penning`, `dipole`, `coulomb`).
- **`Particles`:** Số hạt hiện có trong mô phỏng.
- **`Avg Speed`:** Tốc độ trung bình `⟨|v|⟩` trên tất cả hạt.
- **`Cyclotron r_c`:** Bán kính cyclotron ước lượng `⟨|v|⟩ / (|q|·|B|)`, trong đó `|B|` và `|q|` được kẹp tối thiểu `10⁻⁶` để tránh chia cho 0.
- **`Cyclotron ω_c`:** Tần số cyclotron `|q|·|B|` (rad/s), dùng cùng giá trị kẹp tối thiểu.
- **`Mean Kinetic E`:** Động năng trung bình `0.5·⟨|v|²⟩` (cũng là chỉ số chính `primary_metric`). Trong trường tĩnh chỉ có `B` (`E = 0`), chỉ số này gần như không đổi — dấu hiệu bộ tích phân Boris bảo toàn năng lượng tốt.

## 5. Thí nghiệm gợi ý

1. **Đo trôi `E×B` và kiểm tra tính bất biến theo dấu điện tích:** Chọn preset `exb` (`B = 1.0`, `E = 0.6`, `q/m = 1.0`), giảm `particle_count` xuống 1–2, tăng `trail_length` lên 300 và `time_scale` lên 2.0. Quan sát vệt hạt vừa quay vòng vừa trôi theo phương `−y` với tốc độ lý thuyết `E/B = 0.6`. Sau đó đổi `charge` sang `−1.0`: chiều quay cyclotron đảo ngược nhưng chiều trôi `E×B` giữ nguyên. *Câu hỏi:* Khi đặt `b_strength = 0` (tắt `B`), chuyển động thay đổi thế nào và vì sao trôi `E×B` không còn xác định?
2. **Khảo sát bẫy từ trong gương từ:** Chọn preset `mirror` (`B = 1.2`, `E = 0`, `q/m = 1.0`), tăng `particle_count` lên 36–48, giảm `dt` xuống 0.005 s. Quan sát số hạt bị phản xạ giữa hai vùng `x = ±7` so với số hạt thoát ra ngoài (`r > 50` sẽ tái sinh). Thử tăng `b_strength` lên 2.0–3.0 và theo dõi `Mean Kinetic E`. *Câu hỏi:* Hạt có thành phần vận tốc ngang lớn hơn vận tốc dọc trục dễ bị giam hơn hay thoát ra dễ hơn? Vì sao `Mean Kinetic E` gần như đứng yên?
3. **Giới hạn bẫy Penning và chuyển sang Coulomb:** Chọn preset `penning` (`B = 1.6`, `E = 0.8`), quan sát các hạt dao động quanh tâm; tăng dần `e_strength` lên 1.6–2.0 để thấy vùng giam vượt quá vòng biên bán kính 7. Sau đó chuyển sang preset `coulomb` (`B = 0`, `E = 1.0`, `q/m = −1.0`) với `particle_count = 3`, nhấp chuột tạo xung để bẻ hướng quỹ đạo, rồi đổi `charge = +1.0` để thấy lực đẩy. *Câu hỏi:* Vì sao ở chế độ Coulomb chỉ số `Cyclotron r_c` vọt lên rất lớn dù hạt chuyển động rất nhanh?

## 6. Hạn chế của mô hình

- **Hạt thử đơn lẻ (test-particle):** Các hạt không tạo trường riêng và không tương tác Coulomb lẫn nhau; chúng chỉ chịu trường ngoài và xung từ con trỏ.
- **Trường xấp xỉ 3D tự dựng:** Các công thức trong `field_at` không phải nghiệm Maxwell tổng quát; màn hình chỉ chiếu 2D `(x, y)` dù vị trí và vận tốc có thành phần `z`. Chế độ `dipole` chỉ mô tả `B_z(r)` phụ thuộc bán kính, còn `coulomb` dùng lõi làm mềm `r² + 0.25`.
- **Điều kiện biên nhân tạo:** Chế độ `exb` dùng biên tuần hoàn và xóa vệt khi vòng biên; các chế độ khác tái sinh hạt ngẫu nhiên khi `r² > 2500` (bán kính > 50) hoặc giá trị không hữu hạn.
- **Chỉ số cyclotron là xấp xỉ từ tham số:** `Cyclotron r_c` và `Cyclotron ω_c` tính từ `b_strength` và `charge` hiện tại thay vì đo trực tiếp quỹ đạo, nên không phản ánh đúng khi `B = 0` (như preset `coulomb`) hoặc khi trường biến thiên theo vị trí (`mirror`, `dipole`).
- **Độ chính xác theo bước `dt`:** Dù bộ đẩy Boris bảo toàn năng lượng tốt trong `B` tĩnh, bước `dt` quá lớn so với chu kỳ cyclotron `T_c = 2π/(|q|B)` (khi tăng đồng thời `b_strength` và `charge`) vẫn làm sai lệch bán kính và pha quỹ đạo.
