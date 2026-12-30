# Hấp dẫn lạ (`lorenz`) — Hỗn loạn

Mô phỏng bốn hệ hấp dẫn lạ 3D cổ điển gồm **Lorenz**, **Rössler**, **Aizawa** và **Thomas**, tích phân bằng phương pháp Runge-Kutta bậc 4 (RK4) kèm vectơ tiếp tuyến biến phân để theo dõi độ kéo giãn và ước lượng số Lyapunov.

## 1. Hiện tượng quan sát được trên màn hình

- Trên nền tối (`STAGE_BG`), một vệt quỹ đạo 3D liên tục uốn lượn, không bao giờ tự cắt trong không gian pha và không khép kín tuần hoàn.
- Vệt đổi màu theo tuổi đoạn (`trail_color`): từ xanh lam tối ở đuôi → đồng tại 55% chiều dài → vàng kem sáng ở đầu; độ mờ tăng theo bình phương tuổi (`age²`), các đoạn gần đầu (`age > 0.72`) có thêm nét mảnh gợi chiều sâu phối cảnh.
- Điểm đầu hiện tại đánh dấu bằng lõi sáng màu giấy da kèm hai vòng quầng đồng đồng tâm.
- Ba trục tọa độ mờ (x – sage, y – cyanotype, z – đồng) định hướng góc nhìn 3D. Mặc định camera tự xoay chậm quanh trục đứng (`yaw += 0.0035 rad/frame`); kéo chuột trái để xoay tự do (`pitch` giới hạn `±1.45 rad`), cuộn chuột để thu phóng (`zoom` trong `[0.3, 4.0]`).
- Với Lorenz cổ điển, quỹ đạo chuyển qua lại giả ngẫu nhiên giữa hai cánh bướm; các hệ Rössler, Aizawa, Thomas tạo hình xoắn ốc, bong bóng lồng và lốc xoáy ba trục.

## 2. Cơ chế vật lý / toán học (theo code)

Hệ là phương trình vi phân thường phi tuyến 3 chiều `dp/dt = f(p)`. `LorenzSim` tích phân đồng thời vị trí `p` và vectơ tiếp tuyến `v` thỏa phương trình biến phân `dv/dt = J(p)·v` với `J` là ma trận Jacobian (`jac_vec`):

- **Lorenz** (`attractor = lorenz`, mặc định): `dx/dt = σ(y − x)`, `dy/dt = x(ρ − z) − y`, `dz/dt = xy − βz`. Mặc định `σ = 10.0`, `ρ = 28.0`, `β = 8/3 ≈ 2.667`. Điểm đầu `(0.1 ± 0.02, ±0.02, 0.1 ± 0.02)` quanh gốc.
- **Rössler** (`rossler`): `dx/dt = −y − z`, `dy/dt = x + a·y`, `dz/dt = b + z(x − c)`. Mặc định `a = 0.2`, `c = 5.7`, `b = 0.2`; điểm đầu `(1 ± 0.02, 1 ± 0.02, 1 ± 0.02)`.
- **Aizawa** (`aizawa`): `dx/dt = (z − b)x − d·y`, `dy/dt = d·x + (z − b)y`, `dz/dt = c + a·z − z³/3 − (x² + y²)(1 + e·z) + f·z·x³`, với `c = 0.6`, `e = 0.25`, `f = 0.1` cố định trong code. Mặc định `a = 0.95`, `d = 3.5`, `b = 0.7`; điểm đầu `(0.1 ± 0.01, ±0.01, ±0.01)`.
- **Thomas** (`thomas`): `dx/dt = sin(y) − b·x`, `dy/dt = sin(z) − b·y`, `dz/dt = sin(x) − b·z`, chỉ dùng `b` (mặc định `b = 0.208186`; `σ = 10.0`, `ρ = 28.0` có lưu nhưng không tham gia phương trình). Điểm đầu `(0.1 ± 0.02, 0.05 ± 0.02, ±0.02)`.

Mỗi khung hình (`step`) chạy cố định `STEPS_PER_FRAME = 4` bước RK4 (`dt` mặc định `0.004`). Khi `reset()`, mô phỏng chạy trước `min(trail_length, 600)` bước khởi động (`WARMUP_STEPS = 600`) theo RK4 để quỹ đạo ổn định trên tập hút, sau đó mới bắt đầu ghi `trail`, `time`, `step_count` và đo chỉ số. Mỗi bước trong `advance_one`:
- Sau khi RK4 cập nhật `pos` và `tangent`, độ dài `tlen = |tangent|` được cộng `ln(tlen)` vào `lyap_sum` và `dt` vào `lyap_time`, rồi chuẩn hóa `tangent` về độ dài 1 (nếu `tlen ≤ 10⁻¹²` hoặc không hữu hạn thì đặt lại `(1, 0, 0)`).
- Nếu tọa độ hoặc `tangent` không hữu hạn hoặc `|p|² > 10⁸` (`is_blown_up`), mô phỏng tự động gọi `reset()`.

Trước khi vẽ, tọa độ được đưa về khung chuẩn hóa theo từng hệ (`normalized`): Lorenz dùng `span = max(ρ − 1, 8)` và `inv = 1 / (3.2·√span + 5)`, dịch trục `z` quanh `0.88·span`; Rössler chia `13.5` và dịch `z − 11`; Aizawa chia `1.7` và dịch `z − 0.77`; Thomas dịch `−1.35` và chia `2.6`.

## 3. Bảng điều khiển & Cấu hình mẫu

### Khóa điều khiển

| Khóa | Nhãn UI | Kiểu | Miền giá trị / tùy chọn | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `attractor` | Hấp dẫn lạ | select | `lorenz`, `rossler`, `aizawa`, `thomas` | `lorenz` | Chọn họ hấp dẫn lạ; đổi hệ sẽ tự nạp bộ `(σ, ρ, β)` mặc định của hệ đó và `reset()` |
| `sigma` | σ / a | range | `0.05` – `30.0`, bước `0.05` | `10.0` | Hệ số `σ` (Lorenz), `a` (Rössler, Aizawa) |
| `rho` | ρ / c / d | range | `0.1` – `80.0`, bước `0.1` | `28.0` | Hệ số `ρ` (Lorenz), `c` (Rössler), `d` (Aizawa) |
| `beta` | β / b | range | `0.05` – `8.0`, bước `0.05` | `2.6667` (`8/3`) | Hệ số `β` (Lorenz), `b` (Rössler, Aizawa, Thomas) |
| `dt` | Bước thời gian | range | `0.0005` – `0.02`, bước `0.0005` | `0.004` | Bước thời gian RK4 mỗi lần tích phân |
| `trail_length` | Độ dài vệt quỹ đạo | range | `100` – `6000`, bước `100` | `2200` | Số điểm 3D tối đa lưu trong vệt (`VecDeque`) |
| `zoom` | Thu phóng | range | `0.3` – `4.0`, bước `0.05` | `1.0` | Hệ số phóng to hình chiếu; cuộn chuột tăng ×1.1 / giảm ×0.9 |
| `auto_rotate` | Tự động xoay | toggle | bật / tắt | `true` | Tự quay `yaw` chậm mỗi frame (tạm dừng khi kéo chuột) |

### Cấu hình mẫu (preset)

| Preset ID | Tên hiển thị (VI) | Hệ & tham số | `dt` | `trail_length` | `zoom` | Đặc trưng |
|---|---|---|---|---|---|---|
| `lorenz_classic` | Cánh bướm Lorenz | Lorenz: `σ=10.0, ρ=28.0, β=8/3` | `0.004` | `2200` | `1.0` | Hai cánh bướm hỗn loạn kinh điển |
| `rossler_spiral` | Xoắn ốc Rössler | Rössler: `a=0.2, c=5.7, b=0.2` | `0.008` | `3000` | `1.0` | Dải xoắn ốc gần phẳng kèm nhịp bật trục `z` |
| `aizawa_bubble` | Bong bóng Aizawa | Aizawa: `a=0.95, d=3.5, b=0.7` | `0.006` | `2600` | `1.0` | Cấu trúc bong bóng xoắn nhiều lớp quanh trục `z` |
| `thomas_cyclone` | Lốc xoáy Thomas | Thomas: `b=0.208186` | `0.012` | `2600` | `1.0` | Quỹ đạo tuần hoàn-hỗn loạn đối xứng ba trục |
| `lorenz_wide` | Cánh rộng Lorenz | Lorenz: `σ=16.0, ρ=45.92, β=4.0` | `0.004` | `2400` | `0.85` | Cặp tham số Lorenz mở rộng cho cánh bướm rộng, thu nhỏ nhẹ |

Mọi preset đều đặt `auto_rotate = true` và gọi `reset()` sau khi áp dụng.

## 4. Chỉ số đo lường (metrics) và cách đọc

- **Attractor**: tên hấp dẫn lạ đang chạy (`Lorenz`, `Rössler`, `Aizawa`, `Thomas`).
- **Position**: vị trí pha hiện tại `(x, y, z)` trong tọa độ hệ gốc (1 chữ số thập phân) — đối chiếu pha của quỹ đạo giữa các cánh/lớp.
- **Speed |v|**: độ lớn vận tốc pha `|f(p)| = |dp/dt|` tại vị trí hiện tại; dao động liên tục cho thấy quỹ đạo tăng tốc ở vùng chuyển tiếp và chậm dần ở lõi xoắn.
- **Divergence**: độ phân kỳ `∇·f` tại vị trí hiện tại (có dấu `+/-`). Lorenz luôn hằng `−(σ + 1 + β)` (mặc định `≈ −13.67`); Thomas luôn `−3b` (`≈ −0.625`); Rössler là `a + x − c` (đổi dấu khi `x` vượt `c − a`); Aizawa phụ thuộc `x, y, z`. Giá trị âm nghĩa là thể tích pha co lại cục bộ.
- **Lyapunov λ** *(chỉ số chính)*: ước lượng số Lyapunov lớn nhất `λ = lyap_sum / lyap_time` từ phương trình biến phân. `λ > 0` là dấu hiệu hỗn loạn (khoảng cách giữa hai quỹ đạo lân cận tăng theo hàm mũ); Lorenz cổ điển ổn định quanh `λ ≈ 0.9` (kiểm thử code chấp nhận `0.2 < λ < 2.0`). `λ ≤ 0` chỉ ra điểm cố định hoặc chu trình tuần hoàn ổn định.
- **Time**: thời gian mô phỏng tích lũy `Σ dt` sau khi hết bước khởi động (không tính `WARMUP_STEPS`).

## 5. Thí nghiệm gợi ý

1. **Tìm ngưỡng hỗn loạn theo `ρ` trên Lorenz**: chọn `lorenz_classic`, giữ `σ = 10.0`, `β ≈ 2.667`, `dt = 0.004`, tắt `auto_rotate` nếu muốn cố định góc nhìn. Giảm `ρ` xuống lần lượt `0.5`, `1.0`, `13.0`, `24.0`, rồi tăng lên `28.0` và thử `lorenz_wide` (`σ=16, ρ=45.92, β=4`). Quan sát quỹ đạo chuyển từ hút về một điểm cân bằng, sang hai xoắn ốc ổn định (hai điểm cố định đối xứng) rồi bùng sang hấp dẫn lạ hai cánh. *Câu hỏi*: Ở khoảng `ρ` nào thì `Lyapunov λ` chuyển từ âm/xấp xỉ 0 sang dương rõ rệt?
2. **Đối chiếu hình học pha và divergence giữa bốn họ hấp dẫn lạ**: lần lượt áp dụng `rossler_spiral`, `aizawa_bubble`, `thomas_cyclone` và kéo chuột trái xoay góc nhìn 3D ở nhiều góc. Ghi lại dáng quỹ đạo và `Divergence` hiển thị khi đầu chạy ở các vùng khác nhau (ví dụ `rossler_spiral`: `x` lớn cho `a + x − c > 0`, `x` nhỏ cho `< 0`; `lorenz_classic`: không đổi `−13.67`; `thomas_cyclone`: không đổi `−0.625`). *Câu hỏi*: Vì sao cả bốn hệ đều có độ phân kỳ trung bình âm (co thể tích pha) nhưng vẫn có `Lyapunov λ > 0`?
3. **Độ chính xác của bước tích phân `dt` và lỗi tràn số**: trên `lorenz_classic`, so sánh `dt = 0.0005`, `0.004` và `0.02`; sau đó thử `dt = 0.02` cùng `rho = 80.0` (biên trên). Theo dõi sự lệch pha của quỹ đạo, thay đổi của `Lyapunov λ` và hiện tượng vệt bị cắt/khởi động lại khi chạm bảo vệ `|p|² > 10⁸`. Thử tăng `trail_length` lên `6000` để thấy dài hơn vệt trước đó. *Câu hỏi*: Khi giảm `dt` 8 lần, `Time` tăng chậm hơn bao nhiêu lần và `λ` có tiến gần giá trị ổn định hơn không?

## 6. Hạn chế của mô hình

- Chỉ hiển thị một quỹ đạo đơn kèm vectơ tiếp tuyến; không dựng nhiều quỹ đạo bóng ma để minh họa trực tiếp khoảng cách phân kỳ theo hàm mũ.
- Chiếu 3D lên màn hình 2D không có z-buffer che khuất hoàn chỉnh (chỉ chỉnh độ mờ theo độ sâu ước lượng), nên các nhánh khác độ sâu có thể trông như đang giao cắt nhau về mặt 2D dù quỹ đạo 3D không tự cắt.
- Tích phân RK4 bước cố định (`dt` tay, đúng 4 bước/frame), không thích ứng theo sai số. Với `dt` lớn hoặc tham số cực đoan (`ρ` cao, `σ` lớn), sai số tích lũy nhanh, quỹ đạo tách khỏi nghiệm tham chiếu và có thể kích hoạt `is_blown_up` khiến mô phỏng tự `reset()`.
- `Lyapunov λ` chỉ là ước lượng trên hướng tiếp tuyến ban đầu `(1, 0, 0)` và bắt đầu từ `0` sau mỗi lần `reset()` (không tính thời gian warmup), nên cần chạy đủ lâu (hàng nghìn bước) mới hội tụ; nó không cho phổ Lyapunov đầy đủ.
- Ở hệ Thomas, hai thanh trượt `sigma` và `rho` không có tác dụng vì phương trình chỉ dùng `beta` (`b`); ở Aizawa, `c = 0.6`, `e = 0.25`, `f = 0.1` được cố định trong code. Tùy tổ hợp tham số, hệ có thể rời khỏi chế độ hấp dẫn lạ và thoát về vô cực hoặc tự reset.
