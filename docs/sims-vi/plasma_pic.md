# Plasma PIC (1D)

## 1. Hiện tượng quan sát được trên màn hình

Mô phỏng theo dõi 200–400 hạt tích điện chuyển động trên một vòng tuần hoàn 1D dài `L = 2π` (`x ∈ [0, 2π)`), tự tương tác qua trường điện tĩnh điện tự sinh. Màn hình gồm hai khung:

- **Khung trên — Không gian pha `(x, v)`**: mỗi chấm tròn (bán kính `2.4` px) biểu diễn một hạt; trục ngang là vị trí `x`, trục dọc là vận tốc `v` quanh đường giữa `v = 0` với thang tự co giãn `vmax = max(1.5, max |v|) × 1.1`. Màu chấm biến thiên theo `v`: xanh lam/cyan khi `v < 0` và chuyển dần sang vàng/cam đỏ khi `v > 0`.
- **Khung dưới — Biên dạng điện trường `E(x)`**: đường gấp khúc màu vàng cam nối giá trị trường trên `64` ô lưới, dao động quanh `E = 0` với biên độ chuẩn hóa theo `emax = max(0.5, max |E|)`.
- **Hình thái điển hình**: hạt được khởi tạo với nhiễu mật độ hình sin bậc `m = 1`. Ở chế độ tắt dần Landau, `E(x)` yếu dần trong khi không gian pha bị kéo thành các dải mảnh (filamentation). Ở bất ổn hai dòng hoặc bướu trên đuôi, phân bố pha gấp nếp rồi cuộn thành các ổ xoáy (phase-space vortices) kèm biên độ trường tăng mạnh.
- **Tương tác chuột**: nhấn giữ hoặc kéo chuột tác động một xung vận tốc hình nón bán kính `0.25L` quanh vị trí ngang của con trỏ: nửa trên màn hình (`y < h/2`) đẩy `dv = −1.5`, nửa dưới (`y ≥ h/2`) đẩy `dv = +1.5`, giảm tuyến tính theo `(1 − d/rad)`; trường điện được tính lại ngay sau đó.

## 2. Cơ chế vật lý và toán học

Phương trình mô hình ghi trong `META`:

```text
dE/dx = rho - n0,    dv/dt = E,    dx/dt = v
```

- **Lưới và chuẩn hóa**: miền tuần hoàn 1D `[0, L)` với `L = 2π ≈ 6.2832`, chia đều `NCELL = 64` ô (`dx = L / 64 ≈ 0.0982`). Tỉ số điện tích/khối lượng `QM = 0.015625 = 1/64`; trong bước đẩy vận tốc code dùng `dv/dt = QM · E(x)`. Nền ion bất động trung hòa có mật độ `n0 = n / L`.
- **Khởi tạo hạt (`init_particles`)**: sinh số ngẫu nhiên bằng bộ LCG từ `seed`. Vị trí ban đầu đặt đều `u0 = (i + 0.5)/n · L`, cộng nhiễu ngẫu nhiên nhỏ `(rnd − 0.5) · 0.02 · L/n` và nhiễu mật độ `amp · sin(u0)` với `amp = 0.02` (preset `plasma_osc`) hoặc `0.05` (các preset khác). Vận tốc:
  - Preset `two_stream`: nửa đầu `v0 = +0.9`, nửa sau `v0 = −0.9`, cộng nhiễu đều `(rnd − 0.5)√temperature`.
  - Các preset khác: `beam_fraction` phần trăm hạt đầu tiên tạo thành chùm với `v0 = beam_v + 0.5·g·√temperature` (`beam_v = 3.2` cho `bump_on_tail`, `2.0` cho `ion_sheath`, `1.6` cho các preset còn lại); phần còn lại `v0 = drift + g·√temperature`, với `g = (rnd₁ + rnd₂ + rnd₃ − 1.5) · 1.1547` (xấp xỉ Gauss, đơn vị phương sai, có biên).
- **Phân bổ mật độ CIC và giải Poisson**: mỗi hạt tại `s = x / dx` đóng góp tuyến tính vào ô `c = floor(s) % 64` trọng số `(1 − f)/dx` và ô `(c + 1) % 64` trọng số `f/dx` (`f = s − floor(s)`). Trường điện tích phân rời rạc `e[c] = e[c−1] + (rho[c−1] − n0)·dx` cho `c = 1..63`, sau đó trừ trung bình `mean(e)` để đảm bảo `E` có trung bình `0` trên miền tuần hoàn.
- **Nội suy trường và đẩy leapfrog**: `field_at(x)` nội suy tuyến tính CIC giữa hai nút lưới kề nhau. Mỗi bước con `pic_step(h)` thực hiện sơ đồ kick–drift–kick:
  1. Nửa cú đẩy vận tốc: `v += QM · E(x) · h/2`.
  2. Dịch chuyển vị trí: `x = (x + v·h) mod L`.
  3. Phân bổ lại mật độ và giải lại `E`.
  4. Nửa cú đẩy còn lại: `v += QM · E(x) · h/2`.
- **Chia bước thời gian (`step`)**: mỗi khung hình đặt `total = dt_frame × time_scale`, chia thành `nsub = max(1, ceil(total / dt))` bước con đều nhau `h = total / nsub`, rồi chạy `nsub` lần `pic_step(h)`.
- **Thang dao động plasma**: với `QM = 1/64` và `n = 256`, tần số plasma `ω_p = √(QM · n / L) ≈ 0.798` (chu kỳ `T_p ≈ 7.88`), là thang thời gian dao động tự nhiên của `E(x)`.

## 3. Bảng điều khiển và cấu hình mẫu

Lưu ý: mọi thay đổi tham số hoặc chọn preset đều gọi `reset()`, đưa `Steps` về `0` và khởi tạo lại hạt từ `seed`.

| Khóa | Ý nghĩa | Miền giá trị (bước) | Mặc định |
|---|---|---|---|
| `particle_count` | Số hạt `n` (kẹp `[200, 400]`) | `200 – 400` (bước `8`) | `256` |
| `temperature` | Nhiệt độ `T` (phương sai vận tốc nhiệt) | `0.01 – 2.0` (bước `0.05`) | `0.15` |
| `drift` | Vận tốc trôi trung bình của nền hạt chính | `-3.0 – 3.0` (bước `0.05`) | `0.0` |
| `beam_fraction` | Tỉ lệ hạt thuộc chùm nhanh (kẹp `[0, 0.5]`) | `0.0 – 0.5` (bước `0.01`) | `0.0` |
| `dt` | Bước thời gian mục tiêu của bước con | `0.005 – 0.05` (bước `0.001`) | `0.02` |
| `time_scale` | Hệ số nhân tốc độ thời gian | `0.1 – 3.0` (bước `0.1`) | `1.0` |
| `seed` | Hạt giống ngẫu nhiên LCG (`≥ 1`) | `1 – 9999` (bước `1`) | `1337` |

Các cấu hình mẫu (`presets`) — tất cả đặt `n = 256`, `dt = 0.02` (giữ nguyên `time_scale` và `seed`):

- **`landau` — Tắt dần Landau**: `temperature = 1.0`, `beam_fraction = 0.0`, `drift = 0.0`, `amp = 0.05`. Nền nhiệt cao làm sóng điện trường bậc `m = 1` tắt dần không va chạm.
- **`two_stream` — Bất ổn hai dòng**: `temperature = 0.05`, `beam_fraction = 0.0`, `drift = 0.0`; nửa hạt `v = +0.9`, nửa sau `v = −0.9`. Tạo bất ổn hai dòng đối xứng.
- **`plasma_osc` — Dao động plasma**: `temperature = 0.01`, `beam_fraction = 0.0`, `drift = 0.0`, `amp = 0.02`. Dao động gần điều hòa quanh `ω_p`.
- **`bump_on_tail` — Bướu trên đuôi phân bố**: `temperature = 0.25`, `beam_fraction = 0.2`, `drift = 0.0`; 20% hạt chùm có `beam_v = 3.2`, độ tản nhiệt chùm bằng `0.5√T`.
- **`ion_sheath` — Lớp vỏ ion**: `temperature = 0.2`, `beam_fraction = 0.25`, `drift = 0.5`; 25% hạt chùm có `beam_v = 2.0`, 75% hạt còn lại trôi `drift = 0.5`.

## 4. Chỉ số đo lường và cách đọc

- **Field Energy** (chỉ số chính): năng lượng trường điện `0.5 · dx · Σ e[c]²` (4 chữ số thập phân). Tăng mạnh khi bất ổn phát triển (`two_stream`, `bump_on_tail`), giảm dần khi tắt dần Landau, dao động tuần hoàn ở `plasma_osc`.
- **Kinetic Energy**: động năng tổng của hạt `0.5 · Σ v[i]²` (khối lượng chuẩn hóa `m = 1`).
- **Total Energy**: tổng `Field Energy + Kinetic Energy`. Với mô hình bảo toàn và bước thời gian đủ nhỏ, tổng năng lượng gần như không đổi; dao động nhỏ phản ánh sai số rời rạc hóa CIC/leapfrog và nhiễu hạt hữu hạn.
- **Momentum**: tổng động lượng hạt `Σ v[i]` (3 chữ số thập phân). Trong hệ tuần hoàn với nền ion bất động và trường trung hòa, `Momentum` gần như được bảo toàn (trừ khi dùng chuột).
- **Field Peak**: biên độ đỉnh `max |e[c]|` của trường điện trên lưới (3 chữ số thập phân), nhạy với các đỉnh trường cục bộ.
- **Steps**: tổng số bước con `pic_step` đã thực hiện kể từ lần reset gần nhất (không phải số khung hình); thời gian vật lý trôi qua xấp xỉ `Steps × dt`.

## 5. Thí nghiệm gợi ý

1. **Tắt dần Landau không va chạm**: chọn preset `landau` (`temperature = 1.0`, `dt = 0.02`, `time_scale = 1.0`, `seed = 1337`). Theo dõi `Field Energy` và `Field Peak` giảm dần trong khi `Total Energy` gần như giữ nguyên và khung trên xuất hiện các dải mảnh cuộn dọc trục `x`. *Câu hỏi*: năng lượng trường biến đi đâu khi không có va chạm giữa các hạt? Thử giảm `temperature` xuống `0.15` để xem tốc độ tắt dần thay đổi ra sao.
2. **Bất ổn hai dòng và ổ xoáy**: chọn preset `two_stream` (`temperature = 0.05`, hai chùm `±0.9`), chạy vài trăm bước. Quan sát `Field Energy` tăng rõ rệt so với ban đầu và không gian pha gấp nếp thành các ổ xoáy. *Câu hỏi*: nếu tăng `temperature` lên `0.5` hoặc `2.0` (hoặc đổi `seed`), tốc độ tăng `Field Energy` và thời điểm bão hòa biến đổi thế nào?
3. **Dao động plasma và bướu trên đuôi**: chọn `plasma_osc` (`temperature = 0.01`, `amp = 0.02`) để quan sát `E(x)` dao động tuần hoàn; đối chiếu chu kỳ đếm theo `Steps × 0.02` với `T_p ≈ 7.88` (khoảng 394 bước). Sau đó chuyển sang `bump_on_tail` (`beam_fraction = 0.2`, `temperature = 0.25`, `beam_v = 3.2`), thử tăng `beam_fraction` lên `0.4` rồi về `0.0`. *Câu hỏi*: khi `beam_fraction = 0`, hệ có còn bất ổn bướu trên đuôi không?

## 6. Hạn chế mô hình

- Chỉ là PIC tĩnh điện 1D tuần hoàn một loài hạt với nền ion bất động, lưới cố định `NCELL = 64`, miền cố định `L = 2π`, không có va chạm, từ trường hay hiệu ứng tương đối tính.
- Số hạt nhỏ (`200–400`) gây nhiễu hạt hữu hạn đáng kể; tổng năng lượng có thể trôi nhẹ theo thời gian và nhiễu số có thể tự kích hoạt các bất ổn vốn yếu.
- Khởi tạo luôn áp nhiễu mật độ hình sin bậc `m = 1` (`amp · sin(u0)`), không hỗ trợ nạp phân bố vận tốc tùy ý; ở preset `two_stream`, `drift` và `beam_fraction` bị bỏ qua, còn nhiễu nhiệt dùng phân bố đều thay vì Gauss.
- Chọn preset đặt lại `n = 256` và các thông số chính (giữ nguyên `time_scale` và `seed`), đồng thời xóa tiến trình cũ về `Steps = 0`.
- Chuột tạo xung vận tốc ngoại sinh theo nửa màn hình (nửa trên `−1.5`, nửa dưới `+1.5`), không mô phỏng một điện cực hay nguồn vật lý cụ thể.
