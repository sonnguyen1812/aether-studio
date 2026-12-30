# Dao động Bloch (`bloch`)

- **Mã mô phỏng:** `bloch` — **Tên:** Dao động Bloch (Bloch Oscillations)
- **Phân loại:** Lượng tử (Quantum) — **Bảng màu mặc định:** `copper`
- **Phương trình chính:** `i ∂ψ/∂t = [-1/2 ∂²/∂x² + V₀ cos(2πx/a) - F x] ψ`

## 1. Hiện tượng quan sát được trên màn hình

Màn hình chia làm hai vùng theo chiều dọc:

- **Vùng trên (chiếm ~3/4 chiều cao — ảnh không gian–thời gian / kymograph):** trục ngang là tọa độ `x ∈ [0, 64]` trên vòng tuần hoàn, trục dọc là lịch sử theo thời gian từ trên xuống dưới (tối đa `HIST = 96` mẫu gần nhất, mỗi hàng được chuẩn hóa riêng theo `max |ψ|²` của hàng đó). Gói sóng ban đầu hiện thành vệt sáng uốn lượn: khi có lực `F` và mạng tuần hoàn, vệt sáng đi qua lại tuần hoàn (dao động Bloch) thay vì chạy thẳng mãi; khi lực mạnh hoặc mạng sâu, vệt sáng dao động rất hẹp quanh một vị trí hoặc tách thành các dải đứng (bị giam Wannier–Stark); khi `F = 0`, gói sóng loe rộng rồi co–giãn (thở) mà không trôi.
- **Dải dưới (chiếm ~1/4 chiều cao):** biên độ tức thời `|ψ(x)|` chuẩn hóa theo `max |ψ|`, vẽ đối xứng qua trục giữa thành dải sáng trên nền tối (ô trong đường bao nhận giá trị `1.0`, ngoài đường bao là `0.0`).
- **Tương tác chuột:** giữ chuột trái và kéo ngang để truyền thêm pha tuyến tính (xung lượng) `Δk = (x/width − 0.5) · 6.0` vào hàm sóng; kéo sang phải làm gói sóng lệch `+k`, kéo sang trái lệch `−k` (mỗi sự kiện `Move` khi đang kéo cộng thêm pha).

## 2. Cơ chế vật lý và toán học

Mô phỏng tiến hóa hàm sóng phức 1D trên vòng tuần hoàn `N = 256` điểm, chiều dài `L = 64.0` (`dx = L/N = 0.25`), tọa độ tâm ô `x_i = (i + 0.5)·dx` (`i = 0..255`), với `ℏ = 1`, khối lượng hiệu dụng `m = 1`:

1. **Thế năng (`rebuild_potential`):**
   `V(x_i) = V₀ · cos(2π · x_i / a) − F · (x_i − L/2)`
   với `a = max(lattice_period, 0.5)` (khi gán tham số `lattice_period` còn bị kẹp `≥ 1.0`). Thành phần `−F(x − L/2)` là độ nghiêng tuyến tính đối xứng quanh tâm `x = L/2 = 32` (sai khác `-F x` bởi hằng số `-F·L/2`; trên vòng tuần hoàn tạo bước nhảy thế `F·L` tại biên `x = 0/L`).
2. **Trạng thái đầu (`reset`):** gói sóng Gauss tại `x₀ = L/2 = 32`, bề rộng `σ = 3.0`, xung lượng trung tâm `k₀ = 1.6`:
   `ψ(x_i) = exp(−d_i² / (2σ²)) · exp(i [k₀ x_i + 0.15·(r_i − 0.5)])`, với `d_i` là khoảng cách ngắn nhất trên vòng tuần hoàn (`|d_i| ≤ L/2`) và `r_i ∈ [0, 1)` từ bộ sinh xorshift64 với hạt giống `seed ^ 0x9e37_79b9_7f4a_7c15`. Hàm sóng được chuẩn hóa sao cho `Σ |ψ|² = 1`.
3. **Bước tiến hóa tách bước Fourier (`step`):** bước thời gian hiệu dụng
   `h = clamp(dt_frame · time_scale · dt / 0.01, 1e-4, 0.05)` (với `dt_frame` là thời gian khung hình do vòng lặp truyền vào). Mỗi bước dùng tách Strang đối xứng `exp(−iV h/2) → FFT → exp(−i k² h/2) → FFT⁻¹ → exp(−iV h/2)`:
   - **Kick thế năng nửa bước:** `ψ_i ← ψ_i · exp(−i V(x_i) · h/2)`.
   - **Bước động năng:** biến đổi Fourier thuận 1D radix-2 (`fft1d`, không chuẩn hóa), nhân `ψ̂_k ← ψ̂_k · exp(−i · 0.5 · k² · h)` với `k_m = m·2π/L`, `m = 0..128, −127..−1`, rồi biến đổi Fourier nghịch (chuẩn hóa `1/N`).
   - **Kick thế năng nửa bước:** nhân lại `exp(−i V(x_i) · h/2)`, sau đó tăng `steps`, cộng `time += h`, đo chỉ số và ghi vào lịch sử ảnh.
   Vì các phép nhân mô-đun pha và FFT ngược có chuẩn hóa là đơn nhất, chuẩn `Norm` được bảo toàn (sai số kiểm thử `< 1e-6`).
4. **Vật lý:** dưới lực không đổi `F`, xung lượng tinh thể biến thiên tuyến tính `k(t) = k₀ + F·t`; trong mạng tuần hoàn, vận tốc nhóm `v_g = ∂E/∂k` tuần hoàn theo `k` với chu kỳ vùng Brillouin `2π/a`, nên gói sóng dao động Bloch với chu kỳ `T_B = 2π/(F·a)` thay vì tăng tốc vô hạn. Khi mạng sâu hoặc lực mạnh (`F·a` lớn), phổ tách thành các bậc thang Wannier–Stark cách nhau `ΔE = F·a`, gói sóng bị định xứ cục bộ.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Tên hiển thị (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `force` | Lực F | Lực không đổi `F` gây nghiêng thế `-F(x − L/2)` và dịch xung lượng `dk/dt = F` | `-2.0` – `2.0` (bước `0.01`) | `0.35` |
| `lattice_depth` | Độ sâu mạng V₀ | Biên độ thế mạng cosin `V₀`; `0` tương ứng hạt tự do | `0.0` – `8.0` (bước `0.1`) | `2.0` |
| `lattice_period` | Chu kỳ mạng a | Chu kỳ không gian `a` của thế mạng cosin (thực tế kẹp `≥ 1.0`) | `2.0` – `32.0` (bước `0.5`) | `8.0` |
| `dt` | Bước thời gian dt | Bước thời gian cơ sở, nhân với `time_scale` và `dt_frame/0.01` rồi kẹp `[1e-4, 0.05]` | `0.001` – `0.05` (bước `0.001`) | `0.01` |
| `time_scale` | Tốc độ thời gian | Hệ số nhân tốc độ tiến hóa thời gian mỗi khung hình (`≥ 0.05`) | `0.1` – `4.0` (bước `0.05`) | `1.0` |
| `seed` | Hạt giống ngẫu nhiên | Hạt giống xorshift64 cho nhiễu pha ban đầu `±0.075` tại mỗi ô | `1` – `9999` (bước `1`) | `1337` |

### Cấu hình mẫu (Presets)

Mỗi preset đặt lại `(force, lattice_depth, lattice_period, dt, time_scale)` rồi gọi `reset()` (không đổi `seed` và luôn dùng cùng công thức trạng thái đầu `x₀ = 32, σ = 3.0, k₀ = 1.6`):

| ID | Tên (VI) | Tham số `(F, V₀, a, dt, time_scale)` | Chế độ vật lý nổi bật |
|---|---|---|---|
| `bloch_oscillation` | Dao động Bloch | `(0.35, 2.0, 8.0, 0.01, 1.0)` | Lực trung bình, mạng trung bình; gói sóng dao động tuần hoàn điển hình |
| `wannier_stark` | Bậc thang Wannier-Stark | `(0.8, 3.5, 6.0, 0.01, 1.0)` | Lực mạnh và mạng sâu (`F·a = 4.8`); gói sóng bị giam hẹp, dao động biên độ nhỏ |
| `band_transport` | Vận chuyển trong dải | `(0.15, 0.8, 12.0, 0.01, 1.2)` | Mạng nông, lực nhỏ, chu kỳ lớn; gói sóng trải và trôi chậm qua dải |
| `breathing_packet` | Gói sóng thở | `(0.0, 2.5, 8.0, 0.01, 1.0)` | Không có lực (`F = 0`); gói sóng loe rộng, giao thoa và co–giãn tuần hoàn |
| `landau_zener` | Landau-Zener | `(0.6, 1.5, 10.0, 0.008, 1.5)` | Quét nhanh qua vùng dải với mạng trung bình; chuyển mức Zener giữa các dải |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Tên (VI) | Công thức trong code | Cách đọc |
|---|---|---|---|
| `Position` (chỉ số chính) | Vị trí | `Σ x_i |ψ_i|² / Σ |ψ_i|²` | Tâm khối lượng của gói sóng trên `[0, 64]`; dao động điều hòa/trôi cho thấy chu kỳ và biên độ dao động Bloch |
| `Group Velocity` | Vận tốc nhóm | `Σ_k k |ψ̂_k|² / Σ_i |ψ_i|²`, với `ψ̂ = fft1d(ψ, false)` | Dấu và nhịp đổi chiều cho biết gói sóng tới biên vùng Brillouin và bị phản xạ Bragg; lưu ý `fft1d` thuận không chia `N` nên giá trị bị phóng đại thang `N = 256` (vì `Σ|ψ̂|² = N Σ|ψ|²`), nên đọc theo xu hướng/dấu và tần số dao động thay vì độ lớn tuyệt đối |
| `Norm` | Chuẩn | `Σ_i |ψ_i|²` | Khởi tạo `1.000000`; được bảo toàn gần như tuyệt đối bởi tiến trình đơn nhất, giảm hoặc lệch báo hiệu lỗi số |
| `Energy` | Năng lượng | `(Σ_k 0.5·k²·|ψ̂_k|² + Σ_i V(x_i)|ψ_i|²) / Σ_i |ψ_i|²` | Năng lượng kỳ vọng; gần bảo toàn khi tham số giữ nguyên, nhảy tức thời khi đổi `force`, `lattice_depth` hoặc `lattice_period` (do `rebuild_potential()` và `measure()` chạy ngay) |
| `Steps` | Số bước | Số lần gọi `step()` từ lần `reset()` gần nhất | Đếm số bước split-step đã tích phân |

## 5. Thí nghiệm gợi ý

1. **Kiểm chứng chu kỳ Bloch theo lực `F`:** chọn `bloch_oscillation` (`F = 0.35, V₀ = 2.0, a = 8.0`), theo dõi `Position` và `Group Velocity` trong ~1–2 giây đầu; sau đó tăng `force` lên `0.7` rồi `1.4` (giữ nguyên `V₀ = 2.0, a = 8.0`) và ghi lại độ lệch thời gian giữa hai lần `Group Velocity` đổi dấu liên tiếp. *Câu hỏi:* Chu kỳ dao động có giảm tỉ lệ nghịch với `F` đúng như dự đoán `T_B = 2π/(F·a)` không? Vì sao khi `F` tăng mạnh biên độ `Position` lại thu hẹp?
2. **Chuyển từ dao động sang định xứ Wannier–Stark:** chọn `wannier_stark` (`F = 0.8, V₀ = 3.5, a = 6.0`), quan sát kymograph trở thành các dải đứng hẹp; sau đó giảm `force` dần về `0.2` hoặc đổi sang `band_transport` (`F = 0.15, V₀ = 0.8, a = 12.0`) để so sánh biên độ `Position` và mức trải của `ψ`. *Câu hỏi:* Tỉ số `F·a` so với độ rộng dải năng lượng điều khiển mức độ định xứ như thế nào, và ở đâu xảy ra chuyển tiếp giữa trôi dải rộng và giam cục bộ?
3. **Gói sóng thở khi không có lực và tác động của cú kéo chuột:** chọn `breathing_packet` (`F = 0.0, V₀ = 2.5, a = 8.0`), quan sát `Position` đứng yên trong khi dải biên độ dưới phình–co theo thời gian; sau đó giữ chuột trái kéo nhanh sang phải để tiêm thêm `Δk > 0` rồi thả ra, hoặc chỉnh `lattice_depth` về `0.0` để thấy hạt chuyển sang tiến hóa tự do. *Câu hỏi:* Vì sao `F = 0` gói sóng vẫn co–giãn mà không trôi, và cú kéo chuột làm thay đổi vận tốc nhóm cũng như chu kỳ Bloch sau đó thế nào?

## 6. Hạn chế mô hình

- **Vòng tuần hoàn kết hợp thế nghiêng tuyến tính:** miền không gian là vòng tuần hoàn `L = 64` nhưng `−F(x − L/2)` bị gián đoạn bước nhảy `F·L` tại đường ghép `x = 0/L`; nếu gói sóng trôi tới biên sẽ gặp bước nhảy thế nhân tạo và có thể phản xạ/khúc xạ số.
- **Lưới cố định `N = 256`, `dx = 0.25` và bước thời gian kẹp `h ≤ 0.05`:** độ phân giải xung lượng và không gian hữu hạn (`k_max = 4π`), không có lưới thích nghi hay điều kiện biên hở; bước Strang chỉ chính xác bậc hai theo `h`.
- **Thế không phụ thuộc thời gian trong mỗi bước:** `F` và `V₀` cố định khi tiến hóa (không có quét điện trường theo thời gian thực), nên hiệu ứng Landau–Zener chỉ xuất hiện gián tiếp qua tương tác giữa các dải khi xung lượng quét qua vùng tránh giao và thay đổi tham số tức thời ngoài `step()`.
- **Mọi preset dùng chung trạng thái đầu:** không có hàm sóng đầu riêng cho từng preset (chỉ khác bộ tham số); nhiễu pha ban đầu `±0.075` theo từng ô và chuẩn hóa lưới rời rạc làm mất một phần đối xứng lý tưởng.
- **Vận tốc nhóm và động năng trong code thiếu hệ số `1/N` của FFT thuận:** `velocity` và phần động năng của `energy` bị nhân thang `N = 256` so với định nghĩa kỳ vọng chuẩn (trong khi `position` và `Norm` thì chuẩn), cần lưu ý khi so sánh định lượng tuyệt đối với lý thuyết.
