# Đàn chim Boids (Flocking)

- **Mã mô phỏng:** `boids`
- **Danh mục:** Nổi lên (Emergence)
- **Phương trình hiển thị trong META:** `v' = w_s S + w_a A + w_c C,  φ = |Σ v̂_i| / N`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Hàng trăm cá thể (boid) nhỏ dạng mũi tên tam giác bay khắp không gian 2D, để lại vệt mờ phía sau. Không có cá thể chỉ huy hay lộ trình định sẵn, nhưng từ tương tác cục bộ giữa các láng giềng gần, cả đàn tự tổ chức thành những luồng bay uốn lượn, xoáy lốc hoặc tách thành các nhóm rời rạc.

Màu sắc mỗi boid chuyển liên tục theo tốc độ hiện tại từ xanh lam cyanotype (chậm, gần 35% tốc độ tối đa) qua xanh lá xám sage (trung bình) tới đồng copper (nhanh, gần tốc độ tối đa). Khi kéo chuột trái, một điểm hút màu terracotta xuất hiện và kéo bầy vòng quanh; kéo chuột phải tạo điểm đẩy màu cyanotype xua bầy tản ra. Cuộn chuột thay đổi bán kính vòng tương tác và cường độ lực con trỏ (0,2–3,0). Khi bật `wrap`, boid đi qua mép màn hình sẽ xuất hiện ở mép đối diện và các đoạn vệt vượt biên được ẩn để tránh nét kẻ ngang khung hình.

## 2. Cơ chế vật lý / toán học theo code

Mô hình hiện thực luật bầy đàn của Reynolds gồm ba lực điều hướng kết hợp thành gia tốc `v' = w_s S + w_a A + w_c C`, cộng thêm lực con trỏ (nếu có) và lực điều hướng biên (khi tắt `wrap`).

- **Bước thời gian:** `dt` được kẹp trong `[0,001; 0,05]` giây; tích phân theo phương pháp Euler bán hiện (`v += a·dt`, sau đó `x += v·dt`).
- **Tầm nhìn và bán kính tách đàn:** mỗi boid quét tất cả boid khác (`O(N²)`) trong bán kính `vision_radius` (nếu `wrap`, dùng khoảng cách vòng ngắn nhất theo modulo khung). Bán kính tách đàn là `sep_r = max(0,45 · vision_radius, 12 px)`.
- **Tách đàn (`separation`):** với mỗi láng giềng có khoảng cách `d < sep_r`, cộng vector đẩy ngược hướng tỷ lệ `weight = (sep_r − d) / sep_r`. Sau khi chuẩn hóa hướng `ŝep`, gia tốc là `(max_speed · ŝep − v_i) · 2,4 · separation`.
- **Đồng hướng (`alignment`):** nếu có ít nhất một láng giềng trong tầm nhìn, lấy hướng tổng vận tốc hàng xóm `v̂_ali`, gia tốc là `(max_speed · v̂_ali − v_i) · 2,0 · alignment`.
- **Kết tụ (`cohesion`):** lấy hướng từ boid tới tổng vector vị trí các láng giềng `ĉoh` (tương đương hướng về tâm cụm), gia tốc là `(max_speed · ĉoh − v_i) · 1,2 · cohesion`.
- **Con trỏ tương tác:** bán kính cố định `POINTER_RADIUS = 180 px`; hệ số `strength = (1 − d/180) · pointer_strength`; hướng đích hút (`+1`) hoặc đẩy (`−1`) nhân `max_speed`, gia tốc `(sign · d̂ · max_speed − v_i) · strength · 10,0`.
- **Biên và giới hạn tốc độ/lực:** tổng gia tốc bị kẹp không vượt `max_force = 4 · max_speed`. Tốc độ mọi boid bị kẹp trong `[0,35 · max_speed, max_speed]` (`MIN_SPEED_RATIO = 0,35`). Khi `wrap = false`, vùng đệm biên `margin = max(0,12 · min(w, h), 30 px)` đẩy boid hướng vào trong bằng lực `(margin − x)/margin · max_speed · 8,0` và phản xạ vận tốc nếu chạm biên.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `count` | Số lượng boids | Số cá thể trong đàn (thay đổi sẽ khởi tạo lại) | 40–600 (bước 10) | 300 |
| `separation` | Tách đàn | Trọng số lực đẩy tránh va chạm (`w_s`) | 0,0–3,0 (bước 0,05) | 1,4 |
| `alignment` | Đồng hướng | Trọng số lực bắt nhịp hướng bay hàng xóm (`w_a`) | 0,0–3,0 (bước 0,05) | 1,5 |
| `cohesion` | Kết tụ | Trọng số lực hút về tâm cụm lân cận (`w_c`) | 0,0–3,0 (bước 0,05) | 1,0 |
| `vision_radius` | Bán kính tầm nhìn | Bán kính phát hiện láng giềng | 20–160 px (bước 5) | 75 px |
| `max_speed` | Tốc độ tối đa | Trần tốc độ bay (sàn là 35% giá trị này) | 20–300 px/s (bước 5) | 150 px/s |
| `trail_length` | Độ dài vệt bay | Số điểm lưu vệt phía sau mỗi boid (0 = tắt vệt) | 0–24 (bước 1) | 10 |
| `wrap` | Gói biên (vòng tuần hoàn) | Bật đi xuyên biên; tắt để dùng vùng đệm điều hướng và phản xạ | bật / tắt | bật |

### Cấu hình mẫu (presets)

| ID | Tên (VI) | Tham số chính | Cách khởi tạo |
|---|---|---|---|
| `murmuration` | Đàn chim vỗ cánh | 300 boid; sep 1,4; ali 1,5; coh 1,0; tầm nhìn 75; max 150; vệt 10; wrap bật | Phân bố ngẫu nhiên đều toàn khung, hướng và tốc độ ngẫu nhiên |
| `vortex` | Xoáy lốc | 240 boid; sep 1,0; ali 1,8; coh 1,4; tầm nhìn 90; max 170; vệt 14; wrap bật | Xếp vòng tròn quanh tâm (bán kính 12%–40% cạnh ngắn), vận tốc tiếp tuyến kèm nhiễu ±12 px/s |
| `predator` | Kẻ săn mồi / Điểm hút | 260 boid; sep 1,6; ali 1,6; coh 0,7; tầm nhìn 85; max 165; vệt 12; wrap bật | Ngẫu nhiên như `murmuration`, bật sẵn điểm đẩy tại tâm màn hình (cường độ 1,0) |
| `split` | Đàn tách đôi | 300 boid; sep 1,8; ali 1,4; coh 0,25; tầm nhìn 65; max 150; vệt 9; wrap bật | Hai nửa ở `x ≈ 0,25w` và `0,75w`, bay ngược chiều nhau (`±0,75·max_speed`) |
| `swarm` | Bầy dày đặc | 200 boid; sep 1,8; ali 0,7; coh 1,6; tầm nhìn 55; max 110; vệt 6; wrap bật | Phân bố ngẫu nhiên đều toàn khung |

## 4. Chỉ số đo lường và cách đọc

- **Boids:** số cá thể hiện có trong mô phỏng.
- **Order φ (chỉ số chính):** tham số trật tự toàn đàn `φ = |Σ v̂_i| / N ∈ [0, 1]`. `φ ≈ 1` nghĩa là gần như mọi boid bay cùng một hướng (đàn rất đồng bộ); `φ ≈ 0` nghĩa là các hướng phân tán đều hoặc triệt tiêu lẫn nhau (đàn hỗn loạn hoặc quay vòng tròn).
- **Mean Speed:** tốc độ trung bình thực tế của toàn đàn (`px/s`), luôn nằm giữa `0,35·max_speed` và `max_speed`.
- **Avg Neighbors:** số láng giềng trung bình mỗi boid nhìn thấy trong bán kính tầm nhìn ở bước vừa rồi; phản ánh mật độ cục bộ và độ lớn bán kính nhìn.
- **Boundary:** trạng thái biên hiện tại — `Wrap` (gói biên) hoặc `Steer` (điều hướng bật lại biên).

## 5. Thí nghiệm gợi ý

1. **Chuyển pha đồng hướng bằng Alignment:** chọn preset `murmuration`, đặt `separation = 0`, `cohesion = 0`, `vision_radius = 140`, `count = 200`. Quan sát `Order φ` ban đầu thấp (`< 0,35`) rồi tăng vọt khi tăng `alignment` từ `0,0` lên `2,0`. *Câu hỏi:* Ngưỡng `alignment` nào giúp đàn khóa hướng rõ rệt, và tại sao tăng `vision_radius` lại hạ ngưỡng đó?
2. **Cân bằng tách đàn và kết tụ:** so sánh `split` (sep 1,8; coh 0,25) với `swarm` (sep 1,8; coh 1,6). Sau đó trên `swarm`, lần lượt tăng `separation` lên `2,5` rồi `3,0` và giảm `cohesion` về `0,5`. *Câu hỏi:* Khi nào bầy dày chuyển từ một cụm gọn sang nhiều nhóm nhỏ tách rời, và `Avg Neighbors` biến đổi ra sao?
3. **Đàn chim tránh kẻ săn mồi:** chọn preset `predator` (điểm đẩy sẵn ở tâm), sau đó đổi `cohesion` lên `1,4` và `vision_radius` lên `120`. Kéo điểm đẩy quét qua đàn, thử cuộn chuột tăng cường độ lên gần `3,0`, rồi thử kéo chuột trái để hút đàn tạo xoáy. *Câu hỏi:* Đàn tách lối đi quanh vùng đẩy rộng cỡ nào so với `POINTER_RADIUS = 180 px`, và `Order φ` giảm bao nhiêu khi điểm đẩy cắt ngang đàn?

## 6. Hạn chế mô hình

- Tương tác là `O(N²)` trên toàn bộ cặp boid mỗi bước, nên chi phí tăng nhanh khi `count` lớn; không có lưới không gian hay tìm kiếm láng giềng thưa.
- Mô hình bỏ qua quán tính vật lý của không khí, góc quay hữu hạn (boid xoay hướng tức thời theo vận tốc), va chạm cứng giữa các cá thể và trường nhìn dị hướng (chỉ có bán kính tròn).
- Trong code, lực đồng hướng dùng hướng chuẩn hóa của tổng vận tốc láng giềng và lực kết tụ dùng hướng chuẩn hóa của tổng vector vị trí (chưa chia trung bình trước khi chuẩn hóa), nên đây là xấp xỉ trực quan của luật Reynolds chứ không phải bản đầy đủ.
- `dt` bị kẹp cứng ở `[0,001; 0,05]` và tích phân Euler bậc một; khi tăng tốc độ mô phỏng hoặc `max_speed` lớn có thể xuất hiện sai lệch quỹ đạo nhẹ so với nghiệm liên tục.
