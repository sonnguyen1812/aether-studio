# Truyền nhiệt 2D không đồng nhất (Heat Flow)

- **Mã mô phỏng:** `heat_flow`
- **Danh mục:** Nhiệt động lực học (Thermodynamics)
- **Phương trình hiển thị trong META:** `dT/dt = div(k(x,y) grad T) + S(x,y)`
- **Bảng màu mặc định:** `inferno`

## 1. Hiện tượng quan sát được trên màn hình

Một trường nhiệt độ 2D hiển thị trên lưới điểm ảnh với dải màu nhiệt `inferno` (tự chuẩn hóa theo giá trị nhỏ nhất–lớn nhất của trường đang xem). Vùng nóng sáng rực màu vàng–trắng, vùng lạnh chìm về tím–đen. Nhiệt lan tỏa dần từ nơi nóng sang nơi lạnh: các đốm nóng nguội đi và loang rộng, các ranh giới nhiệt mờ dần cho đến khi đạt trạng thái dừng hoặc cân bằng.

Tùy chế độ xem, màn hình có thể hiển thị bản đồ nhiệt độ `T`, bản đồ độ dẫn nhiệt `k(x,y)` (thấy rõ các lớp vật liệu hoặc đĩa dẫn nhiệt cao), hoặc độ lớn thông lượng nhiệt `k|∇T|` nổi bật dọc theo các mặt tiếp giáp nhiệt độ và kênh dẫn nhiệt. Khi kéo chuột trái lên vùng mô phỏng, một vệt nóng được vẽ thêm (+8,0 mỗi lần cập nhật); kéo chuột phải tạo vệt lạnh (−8,0). Trên preset `moving_source`, một nguồn nhiệt cục bộ tự di chuyển theo quỹ đạo uốn lượn để lại đuôi nhiệt phía sau.

## 2. Cơ chế vật lý / toán học theo code

Mô hình giải phương trình khuếch tán nhiệt 2D không đồng nhất có nguồn nhiệt:

`dT/dt = div(k(x,y) grad T) + S(x,y)`

trên lưới vuông `n × n` (`n = 64` hoặc `96`) bằng phương pháp sai phân hữu hạn dạng bảo toàn, tích phân tường minh theo thời gian:

- **Bước thời gian và chia bước con:** `dt_eff = clamp(dt · time_scale, 1e-4, 0.1)`. Độ dẫn hiệu dụng tối đa được ước lượng `max_k = max(k_map) · max(conductivity, 0.05)`, hệ số khuếch tán `diff_f = max(diffusivity, 0.05)`. Số bước con là `sub = clamp(ceil(dt_eff / (0,2 / max(max_k · diff_f, 0,05))), 1, 12)`, bước con `h = dt_eff / sub` nhằm giữ ổn định số học khi độ dẫn hoặc `time_scale` lớn.
- **Thông lượng mặt và cập nhật ô:** với mỗi ô `i`, đặt `kc = k_map[i] · diff_f`. Thông lượng sang 4 ô láng giềng dùng độ dẫn trung bình cộng tại mặt: `f_x+ = 0,5·(kc + k_xr)·(T_xr − T_i)`, `f_x− = 0,5·(kc + k_xl)·(T_i − T_xl)`, tương tự theo trục `y`. Nhiệt độ mới:
  `v = T_i + h · (f_x+ − f_x− + f_y+ − f_y− + S_i · source_strength)`.
- **Biên ngoài:** tại các cạnh lưới (`x = 0`, `x = n−1`, `y = 0`, `y = n−1`), chỉ số ô láng giềng trùng với chính ô đó nên thông lượng xuyên biên bằng 0 (biên Neumann đoản nhiệt).
- **Điều kiện biên Dirichlet và nguồn theo preset:** nếu `sink_r > 0`, mọi ô có tâm nằm trong hình tròn bán kính `sink_r` quanh `(sink_x, sink_y)` bị ghim nhiệt độ bằng `sink_temp` mỗi bước con. Trong `composite_wall`, dải `x/n < 0,12` ghim ở `22,0` và dải `x/n > 0,88` ghim ở `sink_temp`. Trong `moving_source`, nguồn tâm `(src_x, src_y)` chạy theo `t = time · 1,4`, `src_x = 0,5 + 0,32·cos(t)`, `src_y = 0,5 + 0,28·sin(1,7·t)` và cộng `h · source_strength · 4,0` vào các ô trong bán kính `0,045`.
- **Giới hạn nhiệt độ và cọ vẽ:** sau mỗi bước con, nhiệt độ bị kẹp trong `[−40, 150]`. Khi kéo chuột (`Down`/`Move` với `buttons ≠ 0`), bán kính cọ là `max(n/12, 2)` ô; chuột trái cộng `+8,0`, chuột phải trừ `−8,0` (kẹp trong `[−40, 120]`).
- **Chế độ xem:** `temperature` xuất trực tiếp `T`; `conductivity` xuất `k_map`; `flux` xuất `k_map[i] · sqrt(gx² + gy²)` với sai phân trung tâm `gx = (T[x+1] − T[x−1])/2`, `gy = (T[y+1] − T[y−1])/2`.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `conductivity` | Độ dẫn nhiệt | Thang độ dẫn nền dùng khi dựng bản đồ `k_map` | 0,05–4,0 (bước 0,05) | 1,0 |
| `diffusivity` | Hệ số khuếch tán | Hệ số nhân trực tiếp vào thông lượng khuếch tán | 0,05–4,0 (bước 0,05) | 1,0 |
| `source_strength` | Cường độ nguồn nhiệt | Biên độ gia nhiệt của nguồn `S(x,y)` | 0,0–20,0 (bước 0,5) | 6,0 |
| `sink_temp` | Nhiệt độ điểm hút | Nhiệt độ cố định tại vùng điểm hút/biên lạnh | −20–40 (bước 1,0) | 0,0 |
| `view_mode` | Chế độ xem | Trường hiển thị: `temperature` / `conductivity` / `flux` | 3 lựa chọn | `temperature` |
| `time_scale` | Tốc độ thời gian | Hệ số nhân `dt` trước khi chia bước con | 0,1–4,0 (bước 0,1) | 1,0 |
| `resolution` | Độ phân giải | Kích thước lưới mô phỏng (đổi sẽ khởi tạo lại preset) | `64 x 64` / `96 x 96` | `64` |
| `seed` | Hạt giống ngẫu nhiên | Hạt giống lưu trong trạng thái (không ảnh hưởng preset) | 1–9999 (bước 1) | 42 |

### Cấu hình mẫu (presets)

| ID | Tên (VI) | Tham số chính | Cách khởi tạo và hành vi |
|---|---|---|---|
| `uniform_rod` | Thanh đồng nhất | `k = conductivity`; `sink_r = 0` | Nền đồng nhất ở `sink_temp`, một dải nóng ngang ở giữa (`y = n/2`, rộng `n/4`) gán `25,0`; nhiệt lan tỏa đối xứng ra hai phía |
| `composite_wall` | Tường nhiều lớp | 3 lớp `k`: `0,25·k` / `2,5·k` / `0,7·k`; biên trái `22,0`; biên phải `sink_temp` | Chia theo `x/n`: `< 0,33` dẫn kém, `0,33–0,66` dẫn tốt, `≥ 0,66` trung bình; `x < 0,12` ghim `22,0`, `x > 0,88` ghim `sink_temp` (điểm hút mặc định `r = 0,09` tại `(0,2; 0,5)` vẫn hoạt động) |
| `heat_sink` | Tản nhiệt | Đĩa dẫn nhiệt `k = 4·conductivity` bán kính `0,14` tại `(0,75; 0,5)`; điểm hút `r = 0,12` cùng tâm | Khởi tạo một ô `18,0` tại `(0,2; 0,2)` và nguồn tại `(0,2; 0,15)` với biên độ `source_strength`; nhiệt chảy về phía đĩa tản nhiệt |
| `moving_source` | Nguồn di động | `sink_r = 0`; nguồn quét Lissajous bán kính `0,32` × `0,28` | Nền ở `sink_temp`; nguồn di chuyển liên tục quanh tâm, mỗi bước con cộng nhiệt trong bán kính `0,045` để lại vệt đuôi khuếch tán |
| `cold_spot` | Điểm lạnh | Nền `18,0`; điểm hút tròn `r = 0,15` tại `(0,5; 0,5)` | Toàn miền ấm `18,0`, giữa có đĩa lạnh cố định ở `sink_temp`; nhiệt từ môi trường chảy vào điểm lạnh |

## 4. Chỉ số đo lường và cách đọc

- **Mean Temp (chỉ số chính):** nhiệt độ trung bình toàn lưới `mean = (1/n²) Σ T_i` (hiển thị 2 chữ số thập phân). Theo dõi xu hướng tổng thể: tăng khi có nguồn nhiệt, giảm hoặc tiến về giá trị cân bằng khi có điểm hút lạnh.
- **Max Temp:** nhiệt độ cao nhất trên lưới; cho biết mức đỉnh cục bộ tại nguồn hoặc vùng cọ nóng.
- **Min Temp:** nhiệt độ thấp nhất trên lưới; kiểm tra ảnh hưởng của điểm hút và mức làm lạnh khi kéo chuột phải.
- **Gradient Energy:** `Σ [(T[x+1] − T_i)² + (T[y+1] − T_i)²]` (sai phân tiến, biên phải/dưới bằng 0). Phản ánh độ dốc nhiệt không gian: giá trị cao khi có vùng nóng–lạnh tách biệt rõ; giảm dần khi khuếch tán làm mượt trường nhiệt, tăng vọt khi vẽ thêm vệt tương phản.
- **Steps:** số lần gọi `step()` đã thực hiện (không tính số bước con bên trong).

## 5. Thí nghiệm gợi ý

1. **Quan sát khuếch tán và suy giảm Gradient Energy:** chọn preset `uniform_rod` với `resolution = 64`, `diffusivity = 1,0`, `time_scale = 1,0`. Ghi lại `Gradient Energy` và `Max Temp` lúc đầu, rồi chạy vài trăm bước; sau đó thử lại với `diffusivity = 4,0`. *Câu hỏi:* `Gradient Energy` giảm nhanh hơn bao nhiêu lần khi tăng gấp 4 lần `diffusivity`, và vì sao `Mean Temp` gần như không đổi (hoặc giảm nhẹ nếu có `sink_temp` khác nền)?
2. **Vai trò của vật liệu không đồng nhất trong `composite_wall`:** chọn preset `composite_wall`, bật `view_mode = conductivity` để thấy rõ 3 lớp `0,25k` – `2,5k` – `0,7k`, rồi chuyển sang `flux` và `temperature`. Giảm `sink_temp` xuống `−10` hoặc tăng lên `20`, quan sát dòng nhiệt dồn qua lớp giữa có độ dẫn cao nhất. *Câu hỏi:* Tại sao thông lượng lớn nhất tập trung ở lớp giữa và các mặt tiếp giáp, còn trong lòng lớp dẫn kém `0,25k` gần như cách nhiệt?
3. **Tản nhiệt và nguồn di động:** chạy lần lượt preset `heat_sink` (thử `source_strength = 6` rồi `12`, `sink_temp = 0`) và `moving_source` (thử `diffusivity = 0,5` rồi `3,0`, `view_mode = flux`). Trên `moving_source`, dùng chuột trái vẽ một rào cản nóng hoặc chuột phải vẽ rãnh lạnh cắt ngang quỹ đạo nguồn. *Câu hỏi:* Khi `diffusivity` nhỏ, đuôi nhiệt của nguồn di động mỏng và sắc hơn thế nào, và `Gradient Energy` biến đổi ra sao khi vẽ rãnh lạnh?

## 6. Hạn chế mô hình

- Sơ đồ thời gian là Euler tường minh bậc một với tối đa 12 bước con mỗi lần gọi `step()`; khi `conductivity` và `diffusivity` cùng lớn (`4 × 4`), điều kiện ổn định có thể bị vượt nếu `sub` chạm trần 12, gây dao động số học hoặc kẹp nhiệt về `[−40, 150]`.
- Thay đổi `conductivity` trong giao diện chỉ cập nhật biến `self.conductivity` (và ảnh hưởng số bước con), không ghi lại `k_map` cho đến khi bấm reset/chọn lại preset; tương tự `seed` được lưu nhưng chưa dùng cho quá trình ngẫu nhiên nào.
- Trong preset `heat_sink`, giá trị `source_strength` được ghi vào mảng `source` lúc khởi tạo rồi lại nhân với `source_strength` mỗi bước con, nên công suất nguồn tỷ lệ bình phương theo tham số này; đồng thời `composite_wall` chưa tắt điểm hút mặc định `r = 0,09` tại `(0,2; 0,5)`.
- Chế độ `flux` và `conductivity` hiển thị trực tiếp từ `k_map` (không nhân thêm `diffusivity` hay `conductivity` đang thay đổi động), và hiển thị dùng phép nội suy lân cận gần nhất từ lưới `64`/`96` lên độ phân giải khung hình.
- Mô hình bỏ qua đối lưu, bức xạ nhiệt, chuyển pha và nhiệt dung riêng khác nhau giữa các lớp vật liệu (giả định nhiệt dung đồng nhất).
