# Cộng hưởng quỹ đạo (Bài toán 3 vật thể hạn chế)

## 1. Hiện tượng quan sát được trên màn hình

Trên nền tối, Mặt Trời nằm ở tâm (chấm vàng `[0.98, 0.8, 0.35]`, bán kính `5` px), một hành tinh kiểu Sao Mộc (chấm cam `[0.95, 0.5, 0.3]`, bán kính `3.5` px) chạy theo quỹ đạo tròn bán kính `planet_radius`, và tối đa `600` tiểu hành tinh (chấm xanh nhạt bán kính `1.6` px) để lại vệt đuôi màu xanh lam xám (`trail_length` điểm, độ mờ `0.3`):

- Tỉ lệ khung hình dùng `sc = min(width, height) · 0.16`, tâm tại `(width/2, height/2)`, trục y hướng lên.
- **Vệt quỹ đạo** cho thấy các vành đai đồng tâm, khoảng trống cộng hưởng (khe Kirkwood), cụm bám đuôi L4/L5 quanh góc `60°` trước hành tinh, và các quỹ đạo bị tán xạ văng xa.
- **Tương tác chuột**: nhấn chuột trái bất kỳ đâu đổi `planet_radius` bằng khoảng cách từ tâm tới con trỏ (quy đổi hệ tọa độ thế giới `±5` đơn vị, kẹp `1.5 – 4.0`) rồi đặt lại toàn bộ hệ.

## 2. Cơ chế vật lý và toán học

Phương trình chuyển động trong `META` (hệ đơn vị `GM_sun = 1`):

```text
r'' = −GM_sun r/r³ + GM_p[(r_p − r)/|r_p − r|³ − r_p/|r_p|³]
```

- **Hành tinh chuyển động tròn chính xác**: mỗi bước con quay `(px, py)` góc `ω · h` với `ω = 1 / sqrt(planet_radius³)`; `GM_p = planet_mass`.
- **Tích phân bán ẩn Euler (kick-drift)**: mỗi khung hình đặt `total = dt · time_scale · 0.6`, `h = min(total / 4, 0.02)`, lặp `4` bước con: cộng vận tốc `av += h · f` rồi cập nhật vị trí `a += h · av`.
- **Gia tốc mỗi tiểu hành tinh**: hấp dẫn Mặt Trời `−r/r³` cộng hấp dẫn hành tinh trực tiếp `GM_p (r_p − r)/|r_p − r|³` trừ số hạng gián tiếp `GM_p r_p / R_p³`; khoảng cách bình phương được kẹp `max(1e-4)` để tránh kỳ dị.
- **Khởi tạo**: tiểu hành tinh đặt tại bán kính `r`, góc `θ`, vận tốc tròn thuận chiều `v = 1/sqrt(r)`; hành tinh đặt tại `(R_p, 0)` với `v = (0, 1/sqrt(R_p))`.
- **Phân bố theo preset**: `kirkwood` `r ∈ [1.6, 3.6]`, `trojan` `r = R_p(1 + 0.02(u − 0.5))` và `θ ≈ 1.0472 rad` (`60°`, L4) ± `0.35`, `plutinos` `r ≈ 3.9 ± 0.05`, `inner_belt` `r ∈ [1.5, 2.0]`, `scattered` `r ∈ [2.0, 5.5]` (`u` đều trong `[0, 1]`).

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|
| `asteroids` | Số tiểu hành tinh (đặt lại khi đổi) | `50 – 600`, bước `50` | `300` |
| `planet_mass` | Khối lượng hành tinh `GM_p` | `0.0005 – 0.01`, bước `0.0005` | `0.001` |
| `planet_radius` | Bán kính quỹ đạo hành tinh `R_p` (đặt lại) | `1.5 – 4.0`, bước `0.1` | `2.5` |
| `eccentricity` | "Asteroid Spread" (lưu tham số, không dùng trong tích phân) | `0.0 – 0.25`, bước `0.01` | `0.05` |
| `time_scale` | Hệ số nhân tốc độ thời gian | `0.1 – 3.0`, bước `0.1` | `1.0` |
| `trail_length` | Độ dài vệt quỹ đạo mỗi tiểu hành tinh | `0.0 – 120.0`, bước `10.0` | `40.0` |
| `seed` | Hạt giống RNG khởi tạo (đặt lại) | `1 – 9999`, bước `1` | `1337` |

Các cấu hình mẫu: `kirkwood` (Khe Kirkwood), `trojan` (Đám mây Trojan), `plutinos` (Plutino 3:2), `inner_belt` (Vành đai trong), `scattered` (Đĩa tán xạ). Lưu ý preset chỉ đổi phân bố ban đầu; các tham số khác giữ nguyên.

## 4. Chỉ số đo lường và cách đọc

- **Mean Radius**: bán kính heliocentric trung bình `mean(sqrt(x² + y²))` của các tiểu hành tinh (3 chữ số thập phân); phản ánh vành đai bị mở rộng hay co lại.
- **Resonant Fraction**: tỉ lệ tiểu hành tinh có tỉ số chu kỳ `planet_radius / r` nằm trong `0.05` của `2.0` hoặc `3.0`, hoặc trong `0.04` của `1.5` (tương ứng cộng hưởng 2:1, 3:1 và 3:2).
- **Steps**: số bước mô phỏng đã thực hiện.

## 5. Thí nghiệm gợi ý

1. **Khe Kirkwood**: chạy `kirkwood` với `asteroids = 600`, `trail_length = 80`, `time_scale = 3.0`. Quan sát các dải trống tại `r = R_p/2` (2:1) và `R_p/3` (3:1) quanh hành tinh. *Câu hỏi*: vì sao `Resonant Fraction` thấp ở những vành đai bị dọn trống?
2. **Điểm Trojan L4**: chạy preset `trojan`, giảm `planet_mass` xuống `0.0005` rồi tăng lên `0.01`. *Câu hỏi*: đám mây ở `60°` bám hành tinh chặt hơn hay tán loạn hơn khi khối lượng hành tinh tăng?
3. **Đổi quỹ đạo hành tinh bằng chuột**: nhấn chuột tại bán kính gần `1.8` rồi gần `3.8` trên preset `plutinos` hoặc `scattered`. *Câu hỏi*: thay đổi `planet_radius` làm dịch chuyển các cộng hưởng 3:2, 2:1 và 3:1 tới bán kính nào?

## 6. Hạn chế mô hình

- Hành tinh chỉ chuyển động trên quỹ đạo tròn, không có độ lệch tâm hành tinh; tham số `eccentricity` ("Asteroid Spread") được lưu nhưng không được dùng trong `reset()` hay `step()`.
- Tiểu hành tinh không tương tác lẫn nhau và không va chạm hành tinh (chỉ chịu lực điểm với làm mềm `1e-4`), nên không mô phỏng bẫy cộng hưởng chính xác hay phân tán va chạm.
- Tích phân kick-drift cố định `h ≤ 0.02` với `4` bước con: đủ nhanh nhưng sai số tích lũy rõ trên thời gian dài và có thể làm mất chính xác vùng sát hành tinh hoặc sát Mặt Trời.
- Trong `metrics()`, biến cục bộ `mean_semi` ghi đè tên trường `self.mean_semi` nhưng trường không được gán lại, nên `primary_metric()` hiện luôn trả về `0.0`; chỉ số hiển thị chính xác nằm ở danh sách `metrics()`.
- Các preset chỉ thay đổi bán kính/góc khởi tạo; `trail_length` chỉ cắt bớt vệt chứ không xóa vị trí hạt, và `trail.remove(0)` gây chi phí `O(trail_length)` mỗi bước.
