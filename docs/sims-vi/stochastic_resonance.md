# Cộng hưởng ngẫu nhiên (`stochastic_resonance`)

Mô phỏng vật lý thống kê về hiện tượng **cộng hưởng ngẫu nhiên** (stochastic resonance): một hệ hạt trong thế hai hố được kích thích tuần hoàn yếu, chịu giảm chấn và nhiễu Gauss, trong đó mức nhiễu tối ưu giúp chuyển động chuyển hố đồng bộ với tín hiệu tuần hoàn.

## 1. Hiện tượng quan sát được trên màn hình

- **Nửa trên màn hình:** đường cong thế năng `V(x)` dạng hai hố đối xứng qua `x = 0` (vẽ trên miền `x ∈ [-2.4, 2.4]`, chuẩn hóa theo `4*barrier`). Các hạt nằm trên 13 làn ngang (`i % 13`), màu **xanh lam nhạt** (`[0.20, 0.85, 0.95]`) khi ở hố phải (`x ≥ 0`) và màu **cam** (`[0.95, 0.55, 0.25]`) khi ở hố trái (`x < 0`); phía sau mỗi hạt là vệt vị trí gần nhất.
- **Nửa dưới màn hình:** đồ thị thời gian gồm đường **vàng cam** biểu diễn tín hiệu kích thích `drive_amp·cos(2π·drive_freq·t)` và đường **xanh trắng** biểu diễn vị trí trung bình của tập hạt `⟨x⟩` (mỗi lịch sử lưu tối đa 120 mẫu).
- **Hành vi điển hình:** khi nhiễu quá nhỏ, hạt bị kẹt gần đáy hố ban đầu; khi nhiễu trung bình, các hạt chuyển hố theo nhịp kích thích nên đường `⟨x⟩` dao động bám theo đường kích thích; khi nhiễu quá lớn, chuyển động ngẫu nhiên lấn át tín hiệu và đường `⟨x⟩` mất tính tuần hoàn rõ rệt.

## 2. Cơ chế vật lý và toán học (theo mã nguồn)

Phương trình thế năng trong `META`:

`V(x) = barrier*(x^2 - x0^2)^2/x0^4 - drive_amp*x*cos(2*pi*drive_freq*t)`

Trong phần cập nhật lực, mã đặt `x0 = 1`, nên thế tĩnh là `barrier*(x^2 - 1)^2` (hai cực tiểu tại `x = ±1` với `V = 0`, rào thế tại `x = 0` có độ cao `barrier`) và lực tổng tác dụng lên mỗi hạt là:

`f = -4*barrier*x*(x^2 - 1) + drive_amp*cos(2*pi*drive_freq*t) - damping*v`

Mỗi bước thời gian `dt` được đổi thành `dt_eff = clamp(dt, 0, 0.05) * time_scale` và chia nhỏ thành `sub = clamp(ceil(dt_eff / 0.008), 1, 8)` bước con với `h = dt_eff / sub`. Tại mỗi bước con, thời gian tăng `h` và mọi hạt được tích phân theo sơ đồ Euler–Maruyama cộng nhiễu Gauss:

- `v ← clamp(v + f*h + sqrt(2*noise*h)·ξ, -25, 25)` với `ξ ~ N(0, 1)` sinh bằng Box–Muller từ bộ sinh xorshift64*.
- `x ← clamp(x + v*h, -4.0, 4.0)` (khi tính lực, `x` được kẹp trong `[-3.5, 3.5]`).
- Hạt đổi hố khi dấu của `x` đổi qua 0 (`well = 1` nếu `x ≥ 0`, `-1` nếu `x < 0`); mỗi lần đổi hố làm `switches` tăng 1.
- Khi khởi tạo (`reset`), số hạt chia đều hai phía (`i` chẵn ở trái, lẻ ở phải) với `x = ±(0.65 + 0.3·rand_f64)` và `v = 0.15·rand_gauss`.

Tương tác chuột: nhấn/kéo chuột trái hoặc phải vào nửa trái màn hình đẩy mọi hạt sang trái (`v += -kick·(0.5 + 0.5·rand_f64)`), vào nửa phải đẩy sang phải; `kick = 3.5` với nút chuột thường và `kick = 1.5` với con lăn chuột.

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển

| Khóa | Nhãn tiếng Việt | Miền giá trị | Bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `drive_amp` | Biên độ kích thích | 0.0 – 3.0 | 0.05 | 0.9 | Biên độ lực tuần hoàn `drive_amp·cos(2π·drive_freq·t)` |
| `drive_freq` | Tần số kích thích | 0.05 – 2.0 | 0.01 | 0.35 | Tần số góc tín hiệu tuần hoàn (Hz) |
| `noise` | Độ mạnh nhiễu | 0.0 – 1.5 | 0.01 | 0.25 | Hệ số khuếch tán nhiễu: biên độ `sqrt(2*noise*h)` |
| `barrier` | Độ cao rào thế | 0.2 – 4.0 | 0.05 | 1.0 | Độ sâu rào thế giữa hai hố tại `x = 0` |
| `damping` | Giảm chấn | 0.05 – 2.0 | 0.01 | 0.25 | Hệ số ma sát `-damping*v` |
| `particle_count` | Số hạt | 120 – 300 | 10 | 180 | Số hạt mô phỏng (thay đổi sẽ gọi `reset`) |
| `trail_length` | Độ dài vệt | 4 – 40 | 1 | 18 | Số điểm vị trí lưu lại cho vệt mỗi hạt |
| `time_scale` | Tốc độ thời gian | 0.1 – 4.0 | 0.05 | 1.0 | Hệ số nhân thời gian mô phỏng mỗi bước |
| `seed` | Hạt giống ngẫu nhiên | 1 – 9999 | 1 | 1337 | Khóa bộ sinh xorshift64* (đặt lại `rng = seed`) |

### Preset mẫu

`apply_preset` gán 5 tham số `(drive_amp, drive_freq, noise, barrier, damping)` rồi gọi `reset()`:

| Preset ID | Tên tiếng Việt | `drive_amp` | `drive_freq` | `noise` | `barrier` | `damping` |
|---|---|---|---|---|---|---|
| `stochastic_resonance` | Cộng hưởng ngẫu nhiên | 0.9 | 0.35 | 0.25 | 1.0 | 0.25 |
| `bistable_switch` | Chuyển mạch hai trạng thái | 1.4 | 0.2 | 0.15 | 0.8 | 0.3 |
| `periodic_escapes` | Thoát tuần hoàn | 1.8 | 0.15 | 0.08 | 1.0 | 0.2 |
| `kramers_escape` | Thoát Kramers | 0.0 | 0.2 | 0.75 | 1.5 | 0.4 |
| `synchronization` | Đồng bộ hóa | 1.5 | 0.3 | 0.35 | 0.9 | 0.35 |

## 4. Chỉ số đo lường và cách đọc

- **Switching Rate (Tốc độ chuyển hố, chỉ số chính):** `switches / max(time, 0.01)`, đơn vị `/s`. Đây là tổng số lần đổi hố của **tất cả hạt** chia cho thời gian mô phỏng, nên tỉ lệ thuận với `particle_count` khi mỗi hạt cùng tần suất nhảy.
- **Mean Position (Vị trí trung bình):** `⟨x⟩` tức thời của tập hạt, định dạng có dấu (`+0.000`/`-0.000`). Giá trị gần `+1` hoặc `-1` cho thấy tập hạt tập trung ở một hố; dao động quanh 0 cho thấy phân bố cân bằng giữa hai hố.
- **Synchronization (Đồng bộ hóa):** trung bình theo thời gian của `|Σ well_i| / N`, nằm trong `[0, 1]`. Giá trị `1` nghĩa là mọi hạt cùng ở một hố tại cùng thời điểm; `0` nghĩa là chia đều hai hố. Giá trị cao và biến thiên theo chu kỳ kích thích phản ánh chuyển hố đồng bộ với tín hiệu.
- **Energy (Năng lượng):** trung bình mỗi hạt của `0.5*v^2 + barrier*(x^2 - 1)^2`, gồm động năng và thế năng tĩnh.
- **Steps (Số bước):** số lần gọi `step()` đã thực hiện, dùng để đối chiếu độ dài thời gian chạy.

## 5. Thí nghiệm gợi ý

1. **Quét nhiễu để tìm đỉnh cộng hưởng ngẫu nhiên:** Chọn preset `stochastic_resonance` (`drive_amp = 0.9`, `drive_freq = 0.35`, `barrier = 1.0`). Giữ cố định các tham số khác và lần lượt đặt `noise` = 0.01, 0.15, 0.25, 0.6, 1.2 (nhấn `reset` hoặc giữ cùng `seed = 1337`). Quan sát đường `⟨x⟩` so với tín hiệu kích thích và chỉ số **Synchronization** / **Switching Rate**. Ở `noise` rất nhỏ hạt bị kẹt trong hố nên `⟨x⟩` gần như phẳng và `Synchronization` thấp; ở mức trung bình đường `⟨x⟩` dao động bám nhịp kích thích và `Synchronization` đạt cực đại; ở `noise` lớn chuyển hố ngẫu nhiên lấn át tín hiệu. Câu hỏi: mức `noise` nào cho **Synchronization** cao nhất và đỉnh đó dịch thế nào khi tăng `drive_freq`?
2. **Thoát nhiệt Kramers không có kích thích:** Chọn preset `kramers_escape` (`drive_amp = 0.0`, `noise = 0.75`, `barrier = 1.5`, `damping = 0.4`). Đường kích thích nằm ngang bằng 0; hạt chỉ chuyển hố nhờ nhiễu. Thay đổi `barrier` (ví dụ 0.5, 1.5, 2.5) rồi `damping` (0.1 và 1.5), ghi lại **Switching Rate** sau cùng số bước. Câu hỏi: **Switching Rate** giảm nhanh thế nào khi tăng `barrier` và `damping` ảnh hưởng ra sao đến thời gian chuyển hố?
3. **Đồng bộ hóa và khóa pha theo tần số kích thích:** Chọn preset `synchronization` (`drive_amp = 1.5`, `drive_freq = 0.3`, `noise = 0.35`, `barrier = 0.9`, `damping = 0.35`), sau đó đổi `drive_freq` lần lượt 0.1, 0.3 và 1.0; thử thêm `periodic_escapes` (`drive_amp = 1.8`, `noise = 0.08`). Quan sát độ lệch pha giữa `⟨x⟩` và đường kích thích, đồng thời thử nhấp chuột vào nửa trái/phải để đẩy hạt và xem khả năng kéo hệ về nhịp kích thích. Câu hỏi: khi `drive_freq` quá cao hoặc quá thấp so với tốc độ chuyển hố tự nhiên, đường `⟨x⟩` mất khóa pha như thế nào?

## 6. Hạn chế mô hình

- Thế năng luôn đặt `x0 = 1` trong động lực học; phương trình `META` chỉ giữ `x0` ở dạng ký hiệu, không có tham số điều khiển `x0`.
- Đây là mô hình nhiễu trắng cộng tính rời rạc theo sơ đồ Euler–Maruyama với bước con tối đa `h ≈ 0.008` (và tối đa 8 bước con mỗi lần gọi), đồng thời kẹp cứng `x ∈ [-4, 4]` và `v ∈ [-25, 25]`; không có tương tác giữa các hạt hay trường trung bình tự nhất quán.
- **Switching Rate** cộng dồn theo toàn bộ hạt nên phụ thuộc trực tiếp vào `particle_count`; **Synchronization** được lấy mẫu một lần sau mỗi lần gọi `step()` (không phải sau từng bước con), và lịch sử đồ thị chỉ giữ 120 mẫu gần nhất.
