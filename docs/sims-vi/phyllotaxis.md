# Sắp Xếp Lá Góc Vàng (Phyllotaxis Golden Angle)

- **Mã mô phỏng:** `phyllotaxis`
- **Danh mục:** Hoa văn (Patterns)
- **Phương trình hiển thị trong META:** `r_n = sqrt(n / N), θ_n = n · α`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Trên nền tối, một chấm tròn vàng ấm ở chính giữa đánh dấu đỉnh mô phân sinh. Từ tâm, các mầm (primordia) nhỏ hình tròn liên tục được phát ra và xoắn ra ngoài theo một góc quay cố định giữa hai mầm liên tiếp. Khi góc phân kỳ gần góc vàng `α ≈ 137,5078°`, các mầm xếp kín mặt đĩa như hoa hướng dương: không có khe trống lớn, để lộ hai họ đường xoắn đan chéo (parastichy) với số nhánh theo dãy Fibonacci. Hai mầm kề nhau được nối bằng nét mảnh, còn các cặp mầm cách nhau 13 bước (`i` và `i − 13`) được nối bằng nét mờ hơn để làm nổi bật một họ xoắn 13 nhánh.

Màu và kích thước chấm thay đổi theo tuổi `age` của mầm: mầm non có chấm lớn hơn, mầm già co lại. Ở chế độ màu mặc định `age`, mầm mới có màu lam ngọc chuyển dần sang đồng khi già đi; chế độ `spiral` phủ sắc màu xoay vòng theo tuổi, còn `mono` dùng tông đồng mặt trời. Người dùng có thể nhấn giữ và kéo chuột ngang trên màn hình để quét góc phân kỳ theo tọa độ `x` (nhấn chuột còn phát thêm 10 mầm), hoặc đổi preset để thấy mẫu chuyển từ đĩa kín sang các tia xoắn thưa, dải xoáy hoặc mẫu đối xứng gương.

## 2. Cơ chế vật lý / toán học theo code

Mô hình mô phỏng sự phát triển của đỉnh mô phân sinh bằng cách sinh tuần tự các mầm theo chỉ số `seq` (bắt đầu từ `0`), mỗi mầm được lưu bộ ba `(seq, angle, radius)` cùng `age`.

- **Góc phân kỳ và pha ban đầu:** với `α` là `divergence_angle` (đổi sang radian) và `φ = seed · 0,0137` rad, mầm thứ `seq` có góc `θ_n = φ + n · α`. Giá trị `GOLDEN = 137,50776405003785°` là góc vàng cố định trong code.
- **Bán kính có lực kéo xoắn ốc:** thay cho dạng rút gọn `r_n = sqrt(n / N)` trong META, hàm `radius_for(seq, N, p)` tính:
  `r_n = sqrt(n / N) · (1 − 0,3·p) + p · 0,35 · (n / N)^0,75`
  với `n = seq`, `N = particle_count` và `p = spiral_pull ∈ [0, 1]`. Khi `p = 0`, bán kính thu về đúng `sqrt(n/N)` (mầm non sát tâm, mầm già đẩy ra ngoài). Khi `p` tăng, hệ số `(1 − 0,3·p)` làm co phần căn bậc hai, còn số hạng `(n/N)^0,75` kéo mầm phình ra ngoài và làm cong dạng xoắn ốc.
- **Khởi tạo và vòng đời mầm:** `reset()` xóa danh sách rồi tạo sẵn `min(particle_count, 24)` mầm đầu tiên (`seq = 0..23`) với `age = seq · 0,1`, `spawn_acc = 0`, `steps = 0`. Khi chạy, mỗi bước `step(dt)` tăng `steps`, tính `dt_eff = max(dt, 0) · time_scale`, cộng dồn `spawn_acc += growth_rate · dt_eff`; cứ mỗi khi `spawn_acc ≥ 1` thì gọi `spawn_one()` (trừ `1`). Mầm mới lấy `seq = seq_cuối + 1`, `age = 0`, và nếu số mầm vượt `particle_count` thì mầm cũ nhất ở đầu hàng đợi bị xóa (`remove(0)`). Sau đó mọi mầm tăng `age += dt_eff`.
- **Cập nhật tham số và vẽ:** đổi `divergence_angle`, `spiral_pull`, `seed` hoặc `particle_count` gọi `rebuild()` để tính lại `angle` và `radius` từ `seq` của các mầm hiện có (riêng `particle_count` còn cắt bớt mầm cũ nếu vượt hạn mức). Khi vẽ, `render_drawlist` đặt tâm tại `(w/2, h/2)`, bán kính hiển thị `scale = 0,42 · min(w, h)`, nối các mầm liên tiếp và nối thêm cặp cách 13 bước (`i ≥ 13`), kích thước chấm tỷ lệ nghịch với tuổi chuẩn hóa `t = age / max_age`.
- **Tương tác chuột:** `pointer` chỉ dùng tọa độ `x` chuẩn hóa `nx = clamp(x / width, 0, 1)`. Khi nhấn chuột (`Down`) hoặc di chuyển trong lúc giữ chuột (`Move` với `buttons ≠ 0`), góc phân kỳ được đặt thành `nx · 360°` và gọi `rebuild()`; riêng `Down` còn gọi `spawn_one()` 10 lần.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `divergence_angle` | Góc phân kỳ | Góc quay giữa hai mầm liên tiếp (`α`, lấy modulo 360°) | 0,00–360,00° (bước 0,01°) | 137,507764° |
| `growth_rate` | Tốc độ sinh trưởng | Số mầm phát ra mỗi giây (theo `time_scale`) | 1–120 (bước 1) | 24 |
| `particle_count` | Số mầm | Số mầm tối đa đồng thời (code kẹp trong 8–800) | 32–800 (bước 1) | 320 |
| `spiral_pull` | Lực kéo xoắn ốc | Hệ số `p` uốn bán kính theo nhánh `(n/N)^0,75` | 0,00–1,00 (bước 0,01) | 0,25 |
| `color_mode` | Chế độ màu | Cách tô màu theo tuổi `t`: `age` (Đồng / Lam ngọc), `spiral` (Phổ xoắn ốc), `mono` (Đồng mặt trời) | 3 lựa chọn | `age` |
| `time_scale` | Tốc độ thời gian | Hệ số nhân `dt` khi tích phân (code kẹp trong 0,05–8,0) | 0,10–4,00 (bước 0,05) | 1,00 |
| `seed` | Hạt giống | Pha quay ban đầu `φ = seed · 0,0137` rad (lấy modulo 1000) | 0–1000 (bước 1) | 42 |

### Cấu hình mẫu (presets)

Khi áp dụng preset, code đặt `divergence_angle`, `growth_rate`, `particle_count`, `spiral_pull`, `color_mode`, `time_scale` rồi gọi `reset()`; riêng `seed` được giữ nguyên như hiện tại.

| ID | Tên (VI) | Tham số chính | Mô tả |
|---|---|---|---|
| `sunflower` | Hoa hướng dương | α = góc vàng; rate 20; count 400; pull 0,15; màu `age`; time_scale 1,0 | Đĩa hướng dương cân bằng, màu chuyển lam ngọc sang đồng |
| `fibonacci` | Fibonacci 610 | α = góc vàng; rate 16; count 610; pull 0,05; màu `spiral`; time_scale 1,0 | Mật độ dày nhất, gần thuần `sqrt(n/N)` để thấy rõ xoắn Fibonacci |
| `vortex_flower` | Hoa xoáy | α = 99,5°; rate 30; count 480; pull 0,65; màu `spiral`; time_scale 1,2 | Lệch mạnh khỏi góc vàng kết hợp lực kéo lớn tạo các dải xoáy cong |
| `cactus` | Xương rồng | α = 136,5°; rate 14; count 260; pull 0,45; màu `mono`; time_scale 0,8 | Lệch nhẹ −1,0° so với góc vàng, tông đồng, dáng xếp lớp chậm hơn |
| `alternate_spiral` | Xoắn ốc thay thế | α = 222,4922°; rate 28; count 360; pull 0,3; màu `age`; time_scale 1,0 | Góc bù `360° − α_vàng` tạo mẫu xếp kín đối xứng gương |

## 4. Chỉ số đo lường và cách đọc

- **Divergence Angle:** góc phân kỳ hiện tại (`°`, 2 chữ số thập phân).
- **Golden Error (chỉ số chính):** khoảng cách vòng tròn từ `divergence_angle` tới góc vàng, tính bằng `min(d, 360 − d)` với `d = |α − 137,507764°| mod 360`, hiển thị 4 chữ số thập phân (`°`). `0,0000°` là trùng khít góc vàng; càng lớn mẫu càng lệch khỏi xếp gói tối ưu, chạm tối đa `180°` khi ngược hướng hoàn toàn.
- **Particle Count:** số mầm đang tồn tại trong `primordia`. Sau `reset()` giá trị bằng `min(particle_count, 24)`, rồi tăng dần theo tốc độ `growth_rate · time_scale` mầm/giây cho tới trần `particle_count`.
- **Radius:** bán kính chuẩn hóa lớn nhất trong các mầm hiện có (`max(p.radius)`, không phải pixel). Với `seq` gần `N` và `spiral_pull = 0` chỉ số xấp xỉ `1,0`; khi mới khởi tạo hoặc `spiral_pull` lớn, giá trị thay đổi theo công thức `radius_for`.
- **Steps:** tổng số lần gọi `step(dt)` kể từ lần `reset()` gần nhất.

## 5. Thí nghiệm gợi ý

1. **Quét lân cận góc vàng:** chọn preset `fibonacci`, giảm `spiral_pull` về `0,00`, rồi lần lượt đặt `divergence_angle` ở `137,51°`, `136,50°` (hoặc chọn `cactus`), `139,00°` và `135,00°`; sau đó nhấn giữ chuột và kéo ngang chậm qua lại quanh giữa màn hình. Quan sát lúc đầu còn thấy mạng xoắn kín, sau đó xuất hiện các tia thưa và khoảng trống dạng cánh quạt khi `Golden Error` vượt vài độ. *Câu hỏi:* Ngưỡng lệch nào làm cấu trúc parastichy 13 nhánh vỡ rõ nhất, và `Golden Error` biến đổi thế nào khi kéo chuột qua đúng `137,51°`?
2. **Ảnh hưởng của `spiral_pull`:** trên preset `sunflower` (`spiral_pull = 0,15`, `particle_count = 400`), lần lượt thay đổi `spiral_pull` qua `0,00`, `0,25`, `0,65` (so sánh với `vortex_flower`) và `1,00`, giữ nguyên góc vàng. Quan sát cách các mầm gần tâm bị nén lại trong khi vòng ngoài phình theo số hạng `(n/N)^0,75`, và theo dõi chỉ số `Radius`. *Câu hỏi:* Khi `spiral_pull` tăng, mật độ tương đối giữa vùng tâm và vùng vành thay đổi theo hướng nào, và vì sao `Radius` vượt `1,0` khi `p` lớn?
3. **Đối xứng gương và tốc độ sinh mầm:** chọn `alternate_spiral` (`α = 222,4922°`), so sánh hình dạng với `sunflower` dù `Golden Error` báo khoảng `84,9844°`. Sau đó giảm `growth_rate` xuống `4`, tăng `time_scale` lên `4,0`, nhấn chuột một lần rồi theo dõi `Particle Count` và `Steps`. *Câu hỏi:* Vì sao góc `360° − α_vàng` vẫn cho mẫu xếp kín nhưng bị chỉ số `Golden Error` đánh giá là lệch lớn, và nhấn chuột tác động tức thời ra sao lên `Particle Count`?

## 6. Hạn chế mô hình

- Đây là mô hình hình học dựa trên quy tắc phát mầm chứ không mô phỏng tương tác vật lý/auxin hay lực đẩy giữa các mầm; khoảng cách giữa các mầm chỉ là hệ quả gián tiếp của `α` và `radius_for`.
- Trong `spawn_one()`, `seq` tăng đơn điệu và không được cuộn modulo `particle_count`. Khi chạy đủ lâu để `seq > particle_count`, `radius_for` trả về bán kính lớn hơn `1` và các mầm mới có thể tràn ra ngoài vòng bán kính `0,42 · min(w, h)` cho tới khi `reset()` (hoặc đổi preset) đưa `seq` trở lại.
- `Golden Error` chỉ đo khoảng cách vòng tròn tới `137,507764°` mà không xét góc đối xứng gương `360° − α`, nên `alternate_spiral` bị báo lệch lớn dù về mặt hình học cho cùng chất lượng xếp gói (chỉ đảo chiều xoắn).
- `seed` chỉ tịnh tiến pha ban đầu `φ = seed · 0,0137` (tương đương xoay cả mẫu quanh tâm) chứ không thêm nhiễu ngẫu nhiên vào bán kính hay kích thước mầm; ngoài ra `apply_preset` không đặt lại `seed`.
