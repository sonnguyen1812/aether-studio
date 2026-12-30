# Bi-a hỗn loạn (Chaotic Billiards)

## 1. Hiện tượng quan sát được trên màn hình

Một quả bóng chuyển động thẳng đều với tốc độ không đổi bên trong các bàn bi-a 2D có biên dạng khác nhau và phản xạ đàn hồi mỗi khi chạm tường hoặc chướng ngại hình tròn. Trên màn hình có:

- **Vệt quỹ đạo chính** (màu kem/cam, nhạt dần về đuôi) cho biết đường đi gần đây của bóng, với độ dài tối đa theo tham số `trail_length`.
- **Cặp quỹ đạo Lyapunov** (bóng thứ hai màu xanh lam cyan, bắt đầu lệch vị trí chỉ `10⁻⁵` so với bóng chính): trên bàn hỗn loạn như Vuông Sinai hay Sân vận động Bunimovich, hai vệt tách nhau nhanh chóng rồi tô kín toàn bàn; trên bàn Hình tròn (hệ khả tích), hai bóng bám gần nhau hơn.
- **Lát cắt Poincaré** (khung vuông nhỏ góc dưới bên phải, chấm màu xanh lá sage) ghi lại các điểm va chạm biên của bóng chính (tối đa 360 điểm gần nhất).
- **Tương tác chuột**: nhấn giữ trong lòng bàn để đặt lại vị trí bóng chính (và bóng phụ cách `10⁻⁵` theo trục x), kéo chuột để đổi hướng bay theo tốc độ `ball_speed`, cuộn chuột để tăng/giảm `ball_speed` theo hệ số `1.1` / `0.9`.

## 2. Cơ chế vật lý và toán học

Phương trình chuyển động và phản xạ trong `META`:

```text
p(t + dt) = p + v dt,    v' = v − 2(v·n)n    (|v| conserved)
```

- **Tích phân từng bước**: mỗi khung hình chia bước thời gian `total = clamp(dt, 10⁻⁴, 0.05) × time_scale` thành `16` bước con (`SUBSTEPS = 16`), cập nhật vị trí `p += v·h` rồi xử lý va chạm. Bán kính bóng hiệu dụng là `BALL_R = 0.014`.
- **Va chạm chướng ngại tròn** (chỉ có trên Vuông Sinai tại tâm `(0, 0)` và Tam giác Sinai tại `(0, −0.12)` với bán kính `obstacle_radius`): nếu khoảng cách tới tâm `< obstacle_radius + r`, bóng được đẩy ra mép ngoài và phản xạ theo pháp tuyến hướng tâm nếu đang đi vào.
- **Va chạm tường**: từng biên dạng được xử lý giải tích theo pháp tuyến tương ứng — hình vuông `|x|, |y| ≤ 0.85 − r`; tam giác đáy `y = −0.62`, đỉnh `(0, 0.88)`, hai cạnh dốc `|x| = (0.88 − y)·0.52`; sân vận động hai đoạn thẳng `|x| ≤ 0.55` nối hai nửa đường tròn bán kính `0.45 − r` tại `(±0.55, 0)`; hình tròn bán kính `0.9 − r`; hình nấm gồm mũ tròn tâm `(0, 0.2)` bán kính `0.55 − r` và thân chữ nhật nửa rộng `0.3 − r`, đáy `y = −0.78`.
- **Bảo toàn tốc độ**: phép phản xạ chỉ đổi thành phần pháp tuyến, giữ nguyên `|v| = ball_speed`.
- **Số mũ Lyapunov**: khoảng cách hai quỹ đạo `d = |p₂ − p|` được cộng dồn `ln(d / d_prev)` theo thời gian; khi `d > 0.05`, bóng phụ được kéo co về khoảng cách `PAIR_EPS = 10⁻⁵` dọc theo hướng lệch (renormalization) để đo liên tục `λ = mean(ln(d/d_prev)) / Δt` (giới hạn `[−50, 50]`). Ban đầu hai vận tốc lệch nhau góc `10⁻⁵` radian và vị trí lệch `(10⁻⁵, 5×10⁻⁶)`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Ý nghĩa | Miền giá trị / tùy chọn | Mặc định |
|---|---|---|---|
| `table` | Kiểu bàn bi-a | `sinai` (Vuông Sinai), `stadium` (Sân vận động Bunimovich), `circular` (Hình tròn), `mushroom` (Hình nấm), `triangle` (Tam giác Sinai) | `sinai` |
| `ball_speed` | Tốc độ bóng `|v|` | `0.2 – 4.0`, bước `0.05` | `1.2` |
| `obstacle_radius` | Bán kính chướng ngại tròn (chỉ tác dụng ở Sinai/Triangle) | `0.05 – 0.35`, bước `0.01` | `0.18` |
| `trail_length` | Số điểm lưu vệt quỹ đạo | `50 – 1500`, bước `50` | `500` |
| `show_pair` | Hiện/ẩn cặp quỹ đạo Lyapunov | bật / tắt | bật |
| `show_section` | Hiện/ẩn lát cắt Poincaré | bật / tắt | bật |
| `time_scale` | Hệ số nhân tốc độ thời gian | `0.1 – 4.0`, bước `0.1` | `1.0` |
| `seed` | Hạt giống khởi tạo vị trí và góc vận tốc | `1 – 9999`, bước `1` | `1337` |

Các cấu hình mẫu (`presets`):

- **`sinai` — Bi-a Sinai**: bàn Vuông Sinai, `ball_speed = 1.2`, `obstacle_radius = 0.18`, bật cặp Lyapunov.
- **`stadium` — Sân vận động Bunimovich**: bàn sân vận động, `ball_speed = 1.3`, bật cặp Lyapunov.
- **`circular` — Hình tròn (khả tích)**: bàn tròn, `ball_speed = 1.1`, bật cặp Lyapunov.
- **`mushroom` — Hình nấm**: bàn hình nấm, `ball_speed = 1.2`, bật cặp Lyapunov.
- **`lyapunov_pair` — Cặp quỹ đạo Lyapunov**: bàn Vuông Sinai, `ball_speed = 1.4`, bật cả cặp Lyapunov và lát cắt Poincaré.

## 4. Chỉ số đo lường và cách đọc

- **Table**: tên bàn hiện tại.
- **Speed |v|**: độ lớn vận tốc bóng chính (3 chữ số thập phân), luôn xấp xỉ `ball_speed`.
- **Bounces**: tổng số lần phản xạ của bóng chính kể từ lần đặt lại gần nhất.
- **Wall Hits** (`wall_hits / obs_hits`): số va chạm tường / số va chạm chướng ngại tròn.
- **Divergence**: khoảng cách Euclid hiện tại giữa hai bóng (`d`), định dạng khoa học `e`. Giá trị tăng nhanh theo hàm mũ trên bàn hỗn loạn rồi bị giới hạn đàn hồi khi vượt `0.05`.
- **Lyapunov λ** (chỉ số chính): ước lượng số mũ Lyapunov theo thời gian thực (`+` là tách xa theo hàm mũ — hỗn loạn; gần `0` là trung tính/khả tích như bàn tròn).

## 5. Thí nghiệm gợi ý

1. **So sánh hỗn loạn và khả tích**: chọn preset `circular` rồi ghi lại `Lyapunov λ` và `Divergence` sau vài giây, sau đó chuyển sang preset `sinai` (hoặc `lyapunov_pair`). Quan sát λ chuyển từ gần `0` sang dương rõ rệt và vệt xanh tách khỏi vệt kem. *Câu hỏi*: vì sao bàn tròn không khuếch đại sai lệch ban đầu dù vẫn phản xạ đàn hồi?
2. **Ảnh hưởng bán kính chướng ngại**: ở bàn Vuông Sinai, thử `obstacle_radius = 0.05` rồi tăng lên `0.35`, giữ nguyên `seed = 1337` và `ball_speed = 1.2`. Quan sát tần suất va chạm chướng ngại (`obs_hits`), quỹ đạo và `Lyapunov λ`. *Câu hỏi*: kích thước chướng ngại ảnh hưởng thế nào đến tốc độ trộn và giá trị λ?
3. **Bàn hình nấm (mushroom)**: chọn preset `mushroom` và quan sát vệt quỹ đạo của bóng phụ trong thân nấm so với mũ nấm. *Câu hỏi*: khi bóng đi vào thân hẹp rồi bật trở lại mũ, độ phân kỳ và `Lyapunov λ` biến đổi ra sao?

## 6. Hạn chế mô hình

- Mô hình chỉ mô phỏng một hạt điểm 2D va chạm đàn hồi hoàn toàn, không có ma sát, trọng lực hay xoáy (spin).
- Bước con rời rạc `SUBSTEPS = 16` nên ở tốc độ rất cao vẫn có thể xuyên qua góc nhọn hoặc chướng ngại mỏng; va chạm được phát hiện sau khi đã vượt biên rồi kéo về.
- Trong code hiện tại, thành phần vận tốc tiếp tuyến `sec_v` truyền vào `resolve` khởi tạo bằng `0` và không được gán lại, nên các điểm trong lát cắt Poincaré nằm dọc đường giữa đứng `y = 0.5` theo hoành độ `sec_s` (tham số biên 0..1).
- `Wall Hits` hiển thị cặp `wall_hits / obs_hits`, nhưng chỉ `obs_hits` được tăng trong `resolve` (biến `hit_wall` không được đặt thành `true`), nên phần va chạm tường thường đứng ở `0`.
- Đổi `obstacle_radius` không tự động đặt lại quỹ đạo; nên nhấn chuột đặt lại bóng hoặc đổi `seed` để quan sát rõ thay đổi.
