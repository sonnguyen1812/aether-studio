# Soliton Sine-Gordon (Sine-Gordon Solitons)

## 1. Hiện tượng quan sát được trên màn hình

Mô phỏng trường vô hướng 1D `u(x, t)` trên một vòng tuần hoàn dài `L = 64` với `256` điểm lưới. Khung hình được chia làm hai phần theo chiều dọc (bảng màu mặc định `copper`):

- **Biểu đồ không–thời gian (kymograph)** chiếm khoảng 3/4 chiều cao phía trên: trục ngang là vị trí `x` trên vòng tuần hoàn, trục dọc là thời gian (hàng mới nhất ở dưới cùng, lưu tối đa `HIST = 192` khung gần nhất). Các vạch sáng–tối nghiêng tạo thành **đường thẳng** biểu diễn kink/antikink chuyển động không tán sắc; **dải uốn lượn qua lại** là breather; các **vân giao thoa tần số cao** là gói phonon lan truyền với tốc độ nhóm.
- **Dạng sóng tức thời** ở dải dưới cùng (`h/4`): đường sáng biểu diễn giá trị hiện tại `u(x)` theo trục ngang `x`. Thang màu được tự động cân đối quanh `0` theo `[-1.2·peak, +1.2·peak]` với `peak = max(0.5, max|u|)`.
- **Tương tác chuột**: nhấn giữ hoặc kéo chuột theo chiều ngang để cộng thêm một biên dạng kink `4·atan(exp(wrap(i − cx)/w))` vào trường (nhấn mạnh `scale = 1.0`, kéo `scale = 0.35`).

## 2. Cơ chế vật lý và toán học

Phương trình trong `META`:

```text
∂²u/∂t² = c² ∂²u/∂x² − m·sin(u) − γ ∂u/∂t
```

- **Lưới không gian**: `N = 256`, `L = 64.0`, `DX = L/N = 0.25`, điều kiện biên tuần hoàn. Laplacian rời rạc bằng sai phân trung tâm bậc hai: `lap_i = (u_{i-1} + u_{i+1} − 2u_i) / DX²`. Gia tốc: `a_i = c²·lap_i − m·sin(u_i) − γ·v_i`.
- **Tích phân thời gian**: velocity-Verlet leapfrog (cập nhật `v` nửa bước, `u` một bước, tính lại `a`, rồi `v` nửa bước còn lại). Trong `step(dt)`, số bước con `n_sub = clamp(round(dt·60·time_scale), 1, 16)`; trong `substep(h)` có chốt ổn định `h_max = 0.4·DX / max(c, 0.05)` và tự chia nhỏ tối đa `32` bước Verlet (`hs = h/n`).
- **Hồ sơ kink và tham số**: độ rộng `w = 1/√(max(m, 0.05))`; hệ số Lorentz `g = 1/√(1 − r²)` với `r = clamp(v/c, −0.95, 0.95)`. Biên dạng kink: `u(x) = sign·4·atan(exp(g·wrap(x − x0)/w))` (bước nhảy `2π`), vận tốc ban đầu lấy từ đạo hàm theo thời gian `kink_dt`.
- **Khởi tạo theo preset**:
  - `kink_antikink`: kink `+1` tại `0.25L` bay sang phải và antikink `−1` tại `0.75L` bay sang trái, tốc độ `spd = max(|initial_velocity|, 0.2)`.
  - `breather`: `u = 0`, `v = 4η / cosh(η·wrap(x − 0.5L))` với `η = 0.5·√(max(m, 0.05))`.
  - `kink_collision`: hai kink `+1` tại `0.25L` và `0.75L` bay ngược chiều nhau với tốc độ `spd = max(|initial_velocity|, 0.2)`, trừ nền xoắn `2π·x/L` để tuần hoàn hóa.
  - `phonon_packet`: gói Gaussian bán rộng `2.8` tại `0.5L`, số sóng `k0 = 4·2π/L`, pha ngẫu nhiên theo `seed`, biên độ `amp = 0.6 + 0.3·|initial_velocity|`, `v` đặt lệch pha `−π/2` với tốc độ `c`.
  - `sine_gordon_chain`: bốn kink/antikink xen kẽ dấu tại `x_k = L·(0.125 + 0.25k)` (`k = 0..3`), tốc độ `initial_velocity·dir`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Ý nghĩa | Miền giá trị (bước) | Mặc định |
|---|---|---|---|
| `wave_speed` | Tốc độ truyền sóng `c` (đổi sẽ đặt lại mô phỏng) | `0.2 – 2.5` (`0.05`) | `1.0` |
| `mass_term` | Khối lượng `m` trong thế `m(1 − cos u)`, quyết định `w = 1/√m` (đặt lại) | `0.1 – 3.0` (`0.05`) | `1.0` |
| `damping` | Hệ số giảm chấn `γ` (không đặt lại) | `0.0 – 0.3` (`0.005`) | `0.0` |
| `initial_velocity` | Vận tốc ban đầu dùng khi khởi tạo preset (đặt lại) | `−0.9 – 0.9` (`0.05`) | `0.4` |
| `dt` | Bước thời gian mỗi bước con (không đặt lại) | `0.002 – 0.03` (`0.001`) | `0.02` |
| `time_scale` | Hệ số nhân tốc độ thời gian mỗi khung hình (không đặt lại) | `0.1 – 3.0` (`0.1`) | `1.0` |
| `seed` | Hạt giống ngẫu nhiên cho pha của `phonon_packet` (đặt lại) | `1 – 9999` (`1`) | `42` |

Các cấu hình mẫu (`presets`, mỗi lần chọn sẽ đặt `wave_speed = 1.0`, `mass_term = 1.0`, `damping = 0.0`, `dt = 0.02`, `time_scale = 1.0`, giữ nguyên `seed`):

- **`kink_antikink` — Va chạm kink–antikink**: `initial_velocity = 0.4`; kink và antikink lao vào nhau tại `0.5L`, có thể triệt tiêu hoặc tạo breather dao động tùy vận tốc.
- **`breather` — Dao động breather**: `initial_velocity = 0.0`; xung vận tốc cục bộ tại giữa vòng sinh dao động soliton–phản soliton liên kết, bức xạ ít phonon.
- **`kink_collision` — Va chạm kink–kink**: `initial_velocity = 0.45`; hai kink cùng dấu tiến lại rồi tán xạ đàn hồi, giữ nguyên hình dạng sau va chạm.
- **`phonon_packet` — Gói sóng phonon**: `initial_velocity = 0.3`; gói sóng mang tuyến tính lan truyền và tản sắc nhẹ trên vòng tuần hoàn.
- **`sine_gordon_chain` — Chuỗi sine-Gordon**: `initial_velocity = 0.35`; bốn soliton xen kẽ dấu chuyển động và va chạm nhiều lần quanh vòng.

## 4. Chỉ số đo lường và cách đọc

- **Max Amplitude** (`max_amp`): giá trị lớn nhất `max_i |u_i|` (4 chữ số thập phân). Với kink đơn lẻ, `u` nằm trong `[0, 2π]` nên giá trị xấp xỉ `π ≈ 3.1416`.
- **Soliton Energy** (`energy`, chỉ số chính): năng lượng tích phân rời rạc
  `E = DX · Σ_i [ ½v_i² + ½c²((u_{i+1} − u_{i-1})/(2DX))² + m(1 − cos u_i) ]`.
  Không có giảm chấn (`γ = 0`) thì `E` gần như bảo toàn; khi bật `damping > 0`, `E` giảm dần theo thời gian.
- **Kink Count**: số điểm lưới thỏa `cos(u_i) < −0.8` và `cos(u_{i−1}) ≥ −0.8`, đếm các biên độ gần đỉnh `u ≈ ±π` (tâm kink/antikink) theo chiều tăng `x`.
- **Speed**: vận tốc RMS `√(mean(v_i²))` của toàn trường, phản ánh mức chuyển động trung bình của sóng.
- **Steps**: số lần gọi `substep` kể từ lần đặt lại gần nhất (mỗi khung hình có thể tăng thêm `n_sub` bước).

## 5. Thí nghiệm gợi ý

1. **Triệt tiêu hay tạo breather trong va chạm kink–antikink**: chọn preset `kink_antikink`, ghi lại `Soliton Energy` và dạng kymograph ở `initial_velocity = 0.4`, sau đó thử `initial_velocity = 0.2` và `0.8`. Quan sát thời điểm hai soliton gặp nhau tại `0.5L`: ở vận tốc thấp chúng thường bị hút và triệt tiêu (hoặc để lại breather dao động nhỏ), ở vận tốc cao chúng bật xuyên qua nhau. *Câu hỏi*: vì sao vận tốc ban đầu quyết định biên độ của chế độ liên kết sau va chạm?
2. **Ảnh hưởng của khối lượng `m` lên độ rộng soliton**: giữ preset `kink_collision`, lần lượt đặt `mass_term = 0.25`, `1.0`, rồi `3.0` và quan sát độ dốc các vệt trên kymograph cùng `Max Amplitude`. *Câu hỏi*: khi `m` tăng, độ rộng `w = 1/√m` thay đổi thế nào và vì sao kink trở nên dốc hơn?
3. **Bảo toàn và tiêu tán năng lượng**: chọn preset `breather`, chạy vài giây ở `damping = 0.0` rồi tăng `damping = 0.1` (hoặc `0.2`). Theo dõi `Soliton Energy` và biên độ dao động trên dạng sóng dưới. *Câu hỏi*: năng lượng giảm theo quy luật nào khi có ma sát nhớt `γ·u_t`, và `Kink Count` thay đổi ra sao khi breather tắt dần?

## 6. Hạn chế mô hình

- Mô hình 1D trên lưới cố định `N = 256` với sai phân bậc hai; chưa có chiều không gian thứ hai, lực ngoài, nhiễu nhiệt hay thế không đồng nhất.
- Preset `breather` dùng xung vận tốc gần đúng (`u = 0`, `v` dạng `sech`) thay vì nghiệm breather giải tích chính xác, nên ban đầu có bức xạ phonon nhỏ trước khi ổn định.
- `kink_count` chỉ đếm chuyển mức `cos(u) < −0.8` nên có thể bỏ sót kink–antikink áp sát nhau hoặc đếm nhầm khi biên độ dao động lớn; hàm `cos` không phân biệt được `u ≈ +π` và `u ≈ −π`.
- `kink_antikink` và `kink_collision` lấy `|initial_velocity|` với ngưỡng sàn `0.2`, nên giá trị âm không đảo chiều chuyển động; riêng `sine_gordon_chain` mới dùng trực tiếp dấu của `initial_velocity`.
- Tương tác chuột dùng hiệu chỉ số lưới `i − cx` thay vì tọa độ vật lý `x`, khiến biên dạng chèn vào hẹp hơn độ rộng kink chuẩn theo tỉ lệ `DX = 0.25`.
- Kymograph chỉ lưu `192` khung gần nhất và thang màu tự co giãn theo `peak` lịch sử hiện có, nên biên độ nhỏ có thể bị khuếch đại thị giác.
