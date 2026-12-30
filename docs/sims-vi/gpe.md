# Ngưng tụ Bose–Einstein (`gpe`)

- **Mã mô phỏng:** `gpe` — **Tên:** Ngưng tụ Bose–Einstein (Bose-Einstein Condensate)
- **Phân loại:** Lượng tử (Quantum) — **Bảng màu mặc định:** `copper`
- **Phương trình chính:** `i ∂ψ/∂t = [-1/2 ∇² + g|ψ|² + V(r)] ψ`

## 1. Hiện tượng quan sát được trên màn hình

Ở chế độ **Mật độ `|ψ|²`**, màn hình hiển thị một đám mây hàm sóng vĩ mô sáng rực ở trung tâm, bao quanh bởi vùng nền tối. Khi có xoáy lượng tử, các lỗ hổng mật độ tròn tối màu xuất hiện bên trong đám mây và trôi, tương tác hoặc sắp xếp thành mạng quay chậm. Với preset **Soliton tối**, một vệt tối sắc nét cắt ngang qua đám mây rồi uốn cong theo thế bẫy; với **Ngưng tụ thở**, đám mây phình ra – co lại xen kẽ theo chiều dọc và chiều ngang; với **Dao động lưỡng cực**, cả đám mây lệch sang phải rồi đung đưa qua lại quanh tâm bẫy; còn **Rối lượng tử** tạo ra nhiều cặp lỗ hổng hỗn loạn va chạm khắp vùng trung tâm.

Khi chuyển sang chế độ **Pha `arg(ψ)`**, vùng mật độ thấp bị làm mờ (`mask = min(rho/(0.03·peak), 1)`), còn vùng mật độ cao hiện lên dải màu xoắn ốc `[-π, π]`; tại tâm mỗi xoáy lượng tử lộ rõ điểm kỳ dị pha quấn `2π` (xoáy `+1`) hoặc `-2π` (xoáy phản `-1`), còn mặt sóng của soliton tối hiện thành bước nhảy pha `π`.

Người dùng có thể tương tác trực tiếp: **giữ chuột trái** để đặt một gò thế đẩy dạng Gauss cục bộ đẩy nước ngưng tụ ra xa, hoặc **bấm chuột phải** để cấy ngay một cặp xoáy lưỡng cực (`+1`/`-1`) tại vị trí con trỏ.

## 2. Cơ chế vật lý và toán học

Mô phỏng giải phương trình Gross–Pitaevskii 2D phi tuyến trên lưới tuần hoàn `N × N = 64 × 64` trong hộp `L × L = 16 × 16` (`dx = L/N = 0.25`), tọa độ tâm ô `x_i = (i + 0.5)dx − L/2` (`i = 0..63`):

1. **Thế bẫy `V(r)`:** Bẫy điều hòa cộng thêm gò Gauss đẩy khi giữ chuột trái:
   `V(x, y) = 0.5 · harmonic_trap · (r / trap_radius)² + 6.0 · exp(−[(x − x_b)² + (y − y_b)²] / (2 · 0.7²))`, với `r = √(x² + y²)` và `(x_b, y_b)` là vị trí con trỏ quy đổi từ pixel sang `[-L/2, L/2]`.
2. **Trạng thái đầu và cấy xoáy:** Hàm sóng ban đầu là Gauss `ψ(x, y) = exp(−r² / (2w²))` với `w = max(0.42·trap_radius, 1.2)`, sau đó biến đổi theo preset và chuẩn hóa sao cho `N_ψ = ∫|ψ|² d²r = 1`. Hàm `imprint_vortex` nhân biên độ với `tanh(r/ξ)` (`ξ = 0.55`) và xoay pha theo `c · atan2(Δy, Δx)` để tạo xoáy điện tích `c = ±1`.
3. **Tách bước Fourier (Strang splitting):** Mỗi bước thời gian dùng `dt_total = dt · time_scale`, chia đối xứng `kinetic(dt_total/2) → potential(dt_total) → kinetic(dt_total/2)`:
   - **Bước động năng:** biến đổi Fourier 2D (`fft2d`), nhân trong không gian xung lượng với `exp(−i · 0.5 · k² · dt_step)`, rồi nghịch đảo Fourier. Số sóng `k` lấy mẫu từ `dk = 2π/L`.
   - **Bước thế năng + phi tuyến:** tại từng ô, tính mật độ `ρ = |ψ|²`, thế hiệu dụng `V_eff = V(x, y) + g·ρ`, rồi nhân `ψ ← ψ · exp(−i·V_eff·dt_total) · exp(−dissipation·dt_total)`.
4. **Tiêu tán và chuẩn hóa:** Khi `dissipation = 0`, tiến trình là Hamilton và chuẩn được bảo toàn sai khác rất nhỏ. Khi `dissipation > 0`, hệ số `exp(−γ·dt)` làm giảm biên độ mỗi bước, kéo nước ngưng tụ về trạng thái dừng năng lượng thấp (khác với tiến hóa bảo toàn chuẩn).
5. **Hiển thị trường:** `density` vẽ `|ψ|²` ánh xạ trên `[0, display_max]` (tự động co giãn theo `display_max = max(0.9·display_max, 1.05·peak, 1e-4)`); `phase` vẽ `arg(ψ) · min(ρ/(0.03·peak), 1)` trên `[−π, π]`. Lưới `64 × 64` được lấy mẫu lân cận gần nhất lên bộ đệm vẽ.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Tên hiển thị (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `nonlinearity` | Phi tuyến g | Cường độ tương tác đẩy `g|ψ|²`; `g = 0` là hệ tuyến tính (tương tự Schrödinger tự do/bẫy) | `0.0` – `200.0` (bước `1.0`) | `80.0` |
| `harmonic_trap` | Độ mạnh bẫy điều hòa | Hệ số `0.5·harmonic_trap` của thế bẫy parabol | `0.0` – `2.0` (bước `0.05`) | `1.0` |
| `trap_radius` | Bán kính bẫy | Thang bán kính `R` trong `(r/R)²` và định cỡ đám mây ban đầu, mạng xoáy | `1.0` – `7.5` (bước `0.1`) | `5.0` |
| `vortex_count` | Số xoáy | Số xoáy cấy cho preset `vortex_lattice` (thực tế kẹp `[1, 16]` khi cấy) | `0.0` – `16.0` (bước `1.0`) | `4.0` |
| `dissipation` | Tiêu tán γ | Tốc độ tắt dần biên độ `exp(−γ·dt_total)` mỗi bước thế năng; `0` bảo toàn chuẩn | `0.0` – `0.5` (bước `0.01`) | `0.0` |
| `dt` | Bước thời gian dt | Bước tích phân thô; `dt_total = dt · time_scale` | `0.005` – `0.08` (bước `0.005`) | `0.02` |
| `time_scale` | Tốc độ thời gian | Hệ số nhân tốc độ tiến hóa thời gian mỗi khung hình | `0.1` – `3.0` (bước `0.05`) | `1.0` |
| `view_mode` | Chế độ xem | `density` (Mật độ `|ψ|²`) hoặc `phase` (Pha `arg(ψ)`) | `density` / `phase` | `density` |
| `seed` | Hạt giống | Khởi tạo bộ sinh xorshift cho nhiễu pha và vị trí cặp xoáy (`quantum_turbulence`) | `1` – `9999` (bước `1`) | `1337` |

- **Tương tác chuột:** giữ chuột trái và kéo để đặt gò thế Gauss đẩy cao `6.0`, rộng `σ = 0.7`; thả chuột để tắt; bấm chuột phải để cấy cặp xoáy `+1` (bên trái) và `-1` (bên phải), cách nhau `1.7` đơn vị rồi chuẩn hóa lại.

### Cấu hình mẫu (Presets)

| ID | Tên (VI) | Đặc điểm tham số và trạng thái đầu |
|---|---|---|
| `vortex_lattice` | Mạng xoáy lượng tử | `g=80`, `harmonic_trap=1.0`, `trap_radius=5.0`, `vortex_count=4`, `dissipation=0`; cấy `n` xoáy `+1` trên lưới vuông đều cách `1.15·0.38·trap_radius` |
| `dark_soliton` | Soliton tối | `g=60`, `harmonic_trap=1.0`, `trap_radius=5.0`, `dissipation=0`; nhân `ψ` với `tanh(x/0.85)` tạo rãnh tối dọc `x = 0` |
| `breathing_condensate` | Ngưng tụ thở | `g=40`, `harmonic_trap=1.4`, `trap_radius=5.0`, `dissipation=0`; biến dạng tứ cực `1 + 0.18(x²−y²)/(x²+y²)` kích mode thở |
| `dipole_oscillation` | Dao động lưỡng cực | `g=35`, `harmonic_trap=1.2`, `trap_radius=5.0`, `dissipation=0`; đám mây Gauss dịch phải `0.35·trap_radius`, bề rộng `max(0.32·trap_radius, 1.0)` |
| `quantum_turbulence` | Rối lượng tử | `g=120`, `harmonic_trap=1.2`, `trap_radius=5.5`, `vortex_count=12`, `dissipation=0`; pha ngẫu nhiên từng ô + 6 cặp xoáy `±1` cách nhau `1.8` trong vùng `[-2.5, 2.5]²` |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Tên (VI) | Công thức trong code | Cách đọc |
|---|---|---|---|
| `Norm` (chỉ số chính) / `Norm (particles)` | Chuẩn hạt | `dx² · Σ |ψ|²` | Khởi tạo bằng `1.0000`; gần như cố định khi `dissipation = 0`, giảm theo thời gian khi bật `dissipation` hoặc mất ổn định số |
| `Energy` | Năng lượng | `dx² · Σ [ 0.5|∇ψ|² + V_trap|ψ|² + 0.5·g|ψ|⁴ ]` (sai phân trung tâm tuần hoàn) | Tổng động năng + thế năng + tương tác; dao động nhỏ khi bảo toàn và giảm dần khi tăng `dissipation` |
| `Peak Density` | Mật độ đỉnh | `max |ψ|²` trên lưới | Bằng `|ψ(0)|²` vùng đông đặc nhất; giảm khi `g` tăng và tăng vọt tại các rãnh khuếch đại |
| `Vortices` | Số xoáy | Đếm ô `2×2` tuần hoàn có `max(|ψ|²) ≥ 10⁻⁴·max_rho` và tổng độ quấn pha kẹp `|w| > π` | Tổng số xoáy `+1` và `-1` hiện có; quan sát cặp xoáy sinh–hủy và tàn lụi về 0 khi có tiêu tán |
| `Time` | Thời gian mô phỏng | `Σ (dt · time_scale)` mỗi bước | Thời gian vật lý tích lũy (đơn vị mô phỏng), tăng tuyến tính theo số bước |
| `Steps` | Số bước | Số lần gọi `step()` kể từ lúc reset | Đếm bước tích phân split-step đã thực hiện |

## 5. Thí nghiệm gợi ý

1. **Quan sát mạng xoáy và điểm kỳ dị pha:** Chọn preset `vortex_lattice`, đặt `vortex_count = 4`, để chạy không tiêu tán (`dissipation = 0`), sau đó chuyển qua lại giữa `view_mode = density` và `phase`, rồi tăng `nonlinearity` từ `80` lên `160`. *Câu hỏi:* Vì sao trong chế độ `density` mỗi xoáy là một lỗ tối, còn trong `phase` pha quấn đủ `2π` quanh lõi; và vì sao các lõi xoáy nở rộng khi `g` tăng?
2. **Soliton tối và bẫy mềm:** Chọn `dark_soliton`, chạy vài giây với `harmonic_trap = 1.0`, rồi hạ `harmonic_trap` xuống `0.0` và tăng lên `2.0`. Quan sát `Peak Density`, `Energy`, `Norm` và bật `view_mode = phase` để thấy bước nhảy pha `π` tại vạch tối. *Câu hỏi:* Vì sao mặt soliton uốn cong khi bị bẫy nhốt, và vì sao nghiệm soliton tối lý tưởng cần miền tuần hoàn/nền đồng nhất mà bẫy điều hòa phá vỡ tính đối xứng đó?
3. **Khuấy rối lượng tử và tắt dần xoáy:** Chọn `quantum_turbulence` với `seed = 1337`, ghi lại số `Vortices`, sau đó đặt `dissipation = 0.15` (hoặc `0.25`) và theo dõi `Vortices`, `Norm`, `Energy`; thử bấm chuột phải để cấy thêm cặp lưỡng cực hoặc giữ chuột trái kéo qua đám mây. *Câu hỏi:* Các cặp xoáy hủy nhau hay di chuyển ra biên nhanh hơn khi bật tiêu tán, và vì sao `Norm` cũng giảm dần chứ không chỉ tách cặp xoáy?

## 6. Hạn chế mô hình

- **Lưới thô `64 × 64` trên miền tuần hoàn `16 × 16`:** Sai phân hữu hạn và mật độ lưới giới hạn độ phân giải lõi xoáy, soliton và các mode động lực ngắn bước sóng; biên tuần hoàn khác với điều kiện thực nghiệm biên cứng hoặc hở.
- **Tiêu tán là nhân biên độ toàn cục:** `dissipation` chỉ nhân `exp(−γ·dt)` đều khắp miền ở bước thế năng, làm giảm cả chuẩn chứ không phải mô hình nhiệt độ hữu hạn hay tán xạ phonon thực tế.
- **Nhiễu và cấy xoáy theo công thức thủ công:** `imprint_vortex` áp đặt cấu hình `tanh(r/ξ)·e^{icθ}` không hoàn toàn thỏa nghiệm cân bằng của GPE với từng `g`, tạo thành phần dao động bức xạ ban đầu; ở `quantum_turbulence`, `vortex_count` được lưu trong tham số nhưng trạng thái khởi tạo dùng cố định 6 cặp xoáy ngẫu nhiên.
- **Bước thời gian cố định:** Không có bộ điều khiển thích nghi; nếu `dt` quá lớn kết hợp `g` cao hoặc tương tác mạnh có thể xuất hiện sai số tần số cao (aliasing) và mất ổn định.
- **Mô hình không chiều 2D và không có nhiệt độ động lực:** Bỏ qua chiều trục còn lại, hiệu ứng lượng tử nhiệt (vùng suy giảm ngưng tụ), cũng như tương tác tầm xa ngoài hàm sóng trung bình Gross–Pitaevskii.
