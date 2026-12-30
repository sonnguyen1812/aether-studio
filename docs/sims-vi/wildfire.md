# Lan truyền cháy rừng tự động ô bào (`wildfire`)

- **Mã mô phỏng:** `wildfire` — **Tên:** Wildfire Spread CA (Lan truyền cháy rừng tự động ô bào)
- **Phân loại:** Complex Systems (Hệ phức hợp) — **Bảng màu mặc định:** `copper` (hàm kết xuất thực tế dùng bảng màu cố định cho từng trạng thái)
- **Phương trình chính:** `P(burn) = p0 * fuel * (1 - moisture) * (1 + w·u) * exp(k * dh)`

## 1. Hiện tượng quan sát được trên màn hình

Trên nền bản đồ địa hình xanh lá sáng-tối theo độ cao, một đám cháy bắt đầu tại giữa lưới (hoặc điểm châm). Mỗi bước, đám cháy lan sang các ô nhiên liệu kề cận: lõi cháy đỏ-vàng (màu vàng tăng theo nhiệt độ), rìa cháy tiến ra ngoài, đằng sau là quầng tàn lửa màu cam đỏ (`ember`) rồi hóa thành tro tối xám nâu (`ash`). Các dải xanh lam (`water`) là nước/đường cắt lửa không thể bắt cháy.

Khi có gió, vệt cháy kéo dài và lan nhanh theo hướng gió; thỉnh thoảng có các **tàn lửa bay cóc** 2–7 ô về phía hạ gió, tạo điểm cháy mới tách rời đám chính. Địa hình dốc làm lửa lan bất đối xứng: ô nằm cao hơn ô đang cháy lân cận bắt lửa nhanh hơn. Tương tác chuột: **giữ chuột trái** châm lửa (hoặc kéo để vẽ lửa), **giữ chuột phải** vẽ dải nước chặn lửa bán kính 3 ô, **cuộn chuột** xoay hướng gió `±10°`.

## 2. Cơ chế vật lý và toán học

Mô phỏng là **tự động ô bào đồng bộ** trên lưới cố định `140 × 100` (`GW × GH`), mỗi ô mang trạng thái: `0` = nhiên liệu chưa cháy, `1` = đang cháy, `2` = tàn lửa (`ember`), `3` = tro, `4` = nước/đường cắt lửa; kèm biến nhiệt `heat ∈ [0, 1]` và bản đồ độ cao thủ tục.

1. **Địa hình và khởi tạo (`reset`):** `rng = (seed ^ 0x9E3779B97F4A7C15).max(1)` (xorshift64*). Bản đồ độ cao là tổng 6 sóng sin nhiều bậc (`amp` × 0.55, `freq` × 1.9 mỗi bậc, chuẩn hóa về `[-1, 1]`, pha ngẫu nhiên từ `rng`). Mỗi ô được gán `0` với xác suất `fuel_density`, ngược lại là `4` (nước/không có nhiên liệu). Một vùng tròn bán kính 2 ô quanh tâm luôn được dọn thành nhiên liệu và châm lửa tại tâm (`heat = 0.9`).
2. **Các hệ số trong `step_once`:**
   - `wstr = clamp(wind_speed / 30, 0, 1) × 1.6` (độ mạnh gió chuẩn hóa); hướng gió `(wdx, wdy) = (cos θ, sin θ)` theo trục y hướng xuống.
   - `dry = max(1 − 0.9·moisture, 0.05)`;
   - `base = 0.18 · dry · (0.35 + 0.9·fuel_density)` (đóng vai trò `p0 · fuel · (1 − moisture)` trong phương trình, với `fuel` gộp qua `fuel_density`);
   - `slope_k = 4 · slope_effect` (khi đó hệ số độ dốc là `exp(k·dh)` xấp xỉ bậc một bằng `1 + slope_k·dh`).
3. **Ô đang cháy (`1`):** mỗi bước `heat -= 0.085`; khi `heat ≤ 0` chuyển sang tro (`3`). Nếu `heat > 0`, `wind_speed > 2` và `rand < 0.012 · wstr` thì sinh một **tàn lửa** bay theo gió với quãng nhảy `2 + rand·5` ô (2–7 ô); nếu ô đích nằm trong lưới và cả `grid` lẫn `next` đều là `0` thì ô đích thành `ember` (`2`, `heat = 0.6`).
4. **Tàn lửa (`2`):** `heat -= 0.3` mỗi bước; `heat ≤ 0` thì hóa tro (`3`) — tức tàn lửa tồn tại 2 bước và vẫn có thể mồi lửa các ô kề bên.
5. **Ô nhiên liệu (`0`):** duyệt 8 ô láng giềng (Moore) có trạng thái `1` hoặc `2`. Với mỗi láng giềng `ni` cách `dist = √(dx²+dy²)`:
   - `align = max(1 + wstr·(dx·wdx + dy·wdy)/dist, 0.05)` — lửa lan chậm hơn ngược gió vẫn có sàn `0.05`;
   - `slope = clamp(1 + slope_k·(h_i − h_ni), 0.2, 4.0)` — ô `i` cao hơn ô đang cháy `ni` thì bắt lửa nhanh hơn (lửa leo dốc nhanh);
   - `src = 0.6` nếu nguồn là tàn lửa `2`, hoặc `0.5 + 0.5·heat[ni]` nếu là ô đang cháy.
   - Cộng dồn `p_burn += base · align · slope · src / dist`. Nếu `rand < min(p_burn, 0.95)` thì ô bắt lửa (`1`) với `heat = 0.75 + 0.25·fuel_density` (cháy khoảng 9–12 bước).
   - Ngoài ra, khi không bị lây, mỗi ô `0` có xác suất châm ngòi tự phát `ignition_rate × 0.0004` mỗi bước (`heat = 0.8`).
6. **Cập nhật đồng bộ và tốc độ:** toàn bộ ô tính từ `grid` cũ vào `next` rồi hoán đổi. `step(dt)` cộng dồn `acc += time_scale · dt` (`dt` kẹp `[0, 0.1]`), chạy `floor(acc)` bước (tối đa 8 bước mỗi khung hình) và giữ phần dư.
7. **Kết xuất:** phóng lân cận gần nhất `140 × 100` → canvas; nước xanh `[22,62,118]`, tro xám nâu đổi theo độ cao, cháy `[255, 90+150·heat, 25+30·heat]`, tàn lửa cam `[210,70,18]`, nhiên liệu xanh lá sáng dần theo độ cao.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Tên hiển thị (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `wind_dir` | Hướng gió | Góc gió (độ, `rem_euclid(360)`); cuộn chuột đổi `±10°` | `0` – `360` (bước `1°`) | `45` |
| `wind_speed` | Tốc độ gió | Tăng `wstr` (thiên lệch thuận gió) và ngưỡng sinh tàn lửa khi `> 2 m/s` | `0` – `30` (bước `0.5 m/s`) | `8` |
| `moisture` | Độ ẩm | Làm giảm `dry = 1 − 0.9·moisture`, giảm xác suất cháy lan | `0` – `1` (bước `0.01`) | `0.25` |
| `fuel_density` | Mật độ nhiên liệu | Vừa quyết định % ô có nhiên liệu khi `reset`, vừa tăng `base` và nhiệt ban đầu khi bén lửa | `0.05` – `0.95` (bước `0.01`) | `0.65` |
| `slope_effect` | Ảnh hưởng độ dốc | Hệ số `slope_k = 4·slope_effect` cho ưu thế leo dốc | `0` – `2` (bước `0.05`) | `1.0` |
| `ignition_rate` | Tỷ lệ châm ngòi tự phát | Xác suất mỗi ô nhiên liệu tự bắt lửa mỗi bước (`× 0.0004`) | `0` – `1` (bước `0.01`) | `0.05` |
| `time_scale` | Tốc độ thời gian | Số bước ô bào mỗi giây (gộp `acc`, tối đa 8 bước/khung) | `0.25` – `8` (bước `0.25`) | `1.5` |
| `seed` | Hạt giống | Sinh lại địa hình và mật độ nhiên liệu ngẫu nhiên khi `reset` | `1` – `9999` (bước `1`) | `1337` |
| `reset` | Đặt lại | Nút khởi tạo lại lưới, địa hình và châm lửa giữa tâm | nút bấm | — |

**Tương tác chuột:** chuột trái/kéo = châm lửa bán kính 3 ô (chỉ trên ô `0` hoặc `3`); chuột phải/kéo = vẽ nước `4`; cuộn chuột = xoay `wind_dir`.

### Cấu hình mẫu (Presets)

| ID | Tên (VI) | Đặc điểm tham số chính |
|---|---|---|
| `forest_fire` | Cháy rừng | `wind_dir=45`, `wind_speed=8`, `moisture=0.25`, `fuel_density=0.65`, `slope_effect=1.0`, `ignition_rate=0.05`; `reset()` châm lửa giữa tâm |
| `wind_driven` | Cháy theo chiều gió | `wind_dir=20`, `wind_speed=24`, `moisture=0.15`, `fuel_density=0.75`, `slope_effect=1.0`; châm lửa lệch trái `(12, 50)` để quan sát vệt cháy trôi sang phải |
| `firebreak` | Chặn lửa bằng đường cắt | `wind_dir=0`, `wind_speed=12`, `moisture=0.2`, `fuel_density=0.8`; vẽ sẵn dải nước dọc `x = 68..72`, châm lửa tại `(35, 50)` bên trái dải nước |
| `crown_fire` | Cháy tán (Crown Fire) | `wind_dir=60`, `wind_speed=26`, `moisture=0.08`, `fuel_density=0.92`, `slope_effect=1.6`, `ignition_rate=0.15`; điều kiện khô, gió rất mạnh |
| `island_volcano` | Núi lửa trên đảo | `wind_dir=180`, `wind_speed=10`, `moisture=0.2`, `fuel_density=0.9`; phủ nước ngoài elip tâm `(70,50)` bán trục `49 × 38`, châm lửa giữa đảo |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Tên (VI) | Công thức trong code | Cách đọc |
|---|---|---|---|
| `Burning Cells` (chỉ số chính) | Số ô đang cháy | Đếm ô trạng thái `1` | Quy mô ngọn lửa hiện tại; tăng khi tiền tuyến lan nhanh hơn tốc độ thiêu rụi |
| `Burned Fraction` | Tỉ lệ diện tích đã cháy | `(ô 1 + 2 + 3) / 14000 × 100%` | Mức độ thiệt hại tích lũy; bão hòa gần `100%·fuel_density` khi đám cháy tắt |
| `Perimeter` | Chu vi đám cháy | Số ô cháy (`1`) có ít hơn 4 láng giềng 4-hướng cũng đang cháy | Độ dài biên lửa; `0` khi không còn ô cháy; tăng vọt khi tàn lửa tạo điểm cháy rời |
| `Peak Intensity` | Cường độ đỉnh | `max(heat)` trên các ô đang cháy (`0` nếu không có lửa) | Nhiệt cao nhất của tiền tuyến; caо hơn khi `fuel_density` lớn (tối đa ~`1.0`), giảm dần khi tiền tuyến kiệt nhiên liệu |
| `Steps` | Số bước | Tổng số lần `step_once` kể từ `reset` | Đồng hồ tiến trình ô bào, tăng theo `time_scale` |

## 5. Thí nghiệm gợi ý

1. **Kiểm chứng ảnh hưởng độ ẩm và mật độ nhiên liệu:** Chọn `forest_fire`, đặt `wind_speed = 0`, `ignition_rate = 0`, `slope_effect = 0`, `seed = 1337`; lần lượt đặt `moisture = 0.0`, `0.5`, `0.95` rồi `reset` mỗi lần, quan sát `Burning Cells` sau cùng khoảng `Steps`. *Câu hỏi:* Vì sao `dry = max(1 − 0.9·moisture, 0.05)` vẫn giữ xác suất nhỏ khác 0 ở `moisture = 1.0`, và tăng `fuel_density` ảnh hưởng đồng thời lên cả lớp phủ lẫn tốc độ cháy ra sao?
2. **Thử nghiệm đường cắt lửa và gió:** Chọn `firebreak`, quan sát đám cháy từ `(35, 50)` tiến về dải nước `x = 68..72`; sau đó tăng `wind_speed` lên `26` hoặc đặt `wind_dir = 45` và `reset`, hoặc xóa một lỗ thủng bằng chuột trái lên dải nước. *Câu hỏi:* Đường cắt lửa có còn giữ được lửa khi tàn lửa nhảy qua 2–7 ô, và kích thước dải nước bao rộng thì đủ để đám cháy tự tắt?
3. **So sánh cháy thường và cháy tán:** Nạp `crown_fire` rồi so với `forest_fire` (đặt `seed` giống nhau, ví dụ `1337`). Quan sát `Burning Cells`, `Perimeter`, `Peak Intensity` và các điểm cháy tàn lửa phía trước. *Câu hỏi:* Tốc độ tiêu thụ vùng (`Burned Fraction` theo `Steps`) tăng bao nhiêu lần khi `wind_speed = 26`, `moisture = 0.08`, `slope_effect = 1.6` và `ignition_rate = 0.15`, và vì sao đám cháy bị phân mảnh thành nhiều cụm?

## 6. Hạn chế mô hình

- **Phương trình trong META là dạng khái quát:** Code dùng `align = 1 + wstr·(u·d)` kẹp sàn `0.05` và `slope = 1 + slope_k·dh` kẹp `[0.2, 4.0]` (xấp xỉ bậc một của `exp(k·dh)`), không phải hàm mũ trực tiếp; `fuel` được gộp vào `base` thay vì mỗi ô có khối lượng nhiên liệu riêng.
- **Lưới và đơn vị cố định:** Luôn chạy trên `140 × 100` ô, không phản ánh chiều dài thực (mét/km); hướng gió dùng `sin` theo trục y xuống nên `wind_dir = 0°` là gió sang phải, `90°` là gió xuống dưới.
- **Trạng thái rời rạc, không có đối lưu/khói/tỏa nhiệt:** Nhiệt chỉ là bộ đếm giảm tuyến tính (`0.085`/bước cho lửa, `0.3` cho tàn lửa), không lan nhiệt qua không khí, không có phản ứng cháy phụ thuộc oxy hay chiều cao cây (dù preset tên `crown_fire`).
- **Tàn lửa bỏ qua điều kiện độ ẩm/địa hình:** Tàn lửa bay theo vectơ gió cố định 2–7 ô, bỏ qua độ dốc, độ ẩm và có thể vượt qua đường cắt lửa hẹp hơn tầm nhảy.
- **Không có biên tuần hoàn:** Lửa tắt dần ở mép lưới; tác giả `render_field` dùng màu cố định nên tham số `default_colormap: "copper"` không thay đổi màu hiển thị.
