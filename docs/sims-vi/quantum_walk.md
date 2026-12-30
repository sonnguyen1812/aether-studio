# Bước đi lượng tử rời rạc (`quantum_walk`)

- **Mã mô phỏng:** `quantum_walk` — **Tên:** Bước đi lượng tử rời rạc (Discrete Quantum Walk)
- **Phân loại:** Lượng tử (Quantum) — **Bảng màu mặc định:** `viridis`
- **Phương trình chính:** `|ψ(t+1)⟩ = S · (I ⊗ C(θ)) |ψ(t)⟩`, với `C(θ)=[[cosθ, sinθ],[sinθ, −cosθ]]`, `S|x,L⟩=|x−1,L⟩`, `S|x,R⟩=|x+1,R⟩`

## 1. Tổng quan và hiện tượng quan sát được

Mô phỏng cài đặt một bước đi lượng tử rời rạc theo thời gian (discrete-time quantum walk, DTQW) một chiều trên lưới `N = 256` điểm. Hạt mang thêm một trạng thái nội tại hai mức (đồng xu — coin) `L` (trái) và `R` (phải), biểu diễn bằng hàm sóng phức tại mỗi vị trí `x`.

Trên màn hình, `256` cột dựng đứng từ đường cơ sở ở gần đáy (`0.86·H`), chiều cao tỉ lệ với `sqrt(p(x) / p_max)` (thang căn bậc hai để thấy rõ đuôi phân bố), tâm tại `x = 128`:

- **Chế độ `probability`:** cột tô màu theo xác suất tương đối `p(x)/p_max` (từ xanh lam nhạt đến đỏ/cam ở đỉnh); các đỉnh có `p > 0.35·p_max` được đánh dấu chấm tròn.
- **Chế độ `phase`:** màu cột mã hóa dấu và độ lớn phần ảo tổng `Im(L_x + R_x)` (xanh lam khi dương, đỏ/cam khi âm), giúp quan sát giao thoa pha giữa hai nhánh truyền.
- **Vạch trắng mảnh:** vị trí kỳ vọng `<x>` (`Mean Position`).

Khác với bước đi ngẫu nhiên cổ điển (phân bố Gauss loe ra chậm với độ lệch chuẩn `σ ∝ √t`), giao thoa lượng tử giữa các đường đi tạo ra hai **sóng xung kích lan ra hai biên với tốc độ gần hằng số**, nên `σ ∝ t` (lan truyền ballistic), kèm các vân giao thoa trong lòng và đỉnh nhọn tại mép ngoài. Khi bật khử kết hợp (dephasing), giao thoa bị phá vỡ và phân bố quay về dạng khuếch tán giống cổ điển.

## 2. Cơ chế vật lý và toán học

Trạng thái tại mỗi bước là cặp biên độ phức `(L_x, R_x) ∈ ℂ²` cho `x = 0..255`. Mỗi bước rời rạc gồm ba pha:

1. **Đồng xu (coin) tổng quát `C(θ)`:** áp dụng độc lập tại từng vị trí `x`:
   `L'_x = cosθ · L_x + sinθ · R_x`, `R'_x = sinθ · L_x − cosθ · R_x`.
   Với `θ = π/4 ≈ 0.785`, `C(π/4) = 1/√2 [[1, 1],[1, −1]]` — chính là ma trận **Hadamard** `H`. Ma trận `C(θ)` là đơn nhất (`C² = I`), bảo toàn chuẩn.
2. **Dịch chuyển `S`:** `L'` dịch sang `x − 1`, `R'` dịch sang `x + 1` (biên `x = 0` và `x = 255` không có ô đích nên biên độ rời khỏi lưới bị mất; đây là biên hở/không tuần hoàn).
3. **Khử kết hợp (dephasing) tùy chọn:** nếu `decoherence > 0`, tại mỗi vị trí `x` rút pha ngẫu nhiên `φ = (r − 0.5)·2π·d·4` với `r ∈ [0,1)` từ RNG xorshift (hạt giống `seed`) rồi quay cả `L_x` và `R_x` cùng góc `φ` (`e^{iφ}`). Pha ngẫu nhiên giống nhau cho cả hai thành phần tại cùng điểm, phá tương quan pha giữa các vị trí qua các bước.

**Trạng thái đầu (`reset`):** tâm `center = 128` (điều chỉnh được bằng chuột), bề rộng `σ = initial_width`. Nếu `σ > 0.05`: bao Gauss `g(x) = exp(−(x − c)² / (4σ²))`; nếu `σ = 0`: delta tại `x = c`. Trạng thái đồng xu khởi tạo `(|L⟩ + i|R⟩)/√2` (`L_x = g/√2`, `R_x = i·g/√2`), chuẩn hóa `Σ g² = 1`.

**Nhịp bước (`step`):** mỗi khung hình thực hiện `n = clamp(round(dt·60·time_scale), 1, 8)` bước rời rạc, sau đó tính lại các chỉ số.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Nhãn | Ý nghĩa | Miền giá trị (bước) | Mặc định |
|---|---|---|---|---|
| `coin_angle` | Coin Angle | Góc đồng xu `θ` trong `C(θ)`; `π/4 ≈ 0.785` là đồng xu Hadamard | `0.0` – `1.57` (`0.01`) | `0.785` |
| `decoherence` | Decoherence | Cường độ pha ngẫu nhiên mỗi vị trí mỗi bước (tỉ lệ `4d` radian); `0` = đơn nhất hoàn toàn | `0.0` – `0.3` (`0.005`) | `0.0` |
| `initial_width` | Initial Width | Bề rộng `σ` của gói Gauss đầu; `0` = nguồn điểm delta tại tâm (đổi giá trị sẽ reset) | `0.0` – `20.0` (`0.5`) | `0.0` |
| `time_scale` | Time Scale | Hệ số nhân số bước rời rạc mỗi khung hình | `0.25` – `4.0` (`0.25`) | `1.0` |
| `view_mode` | View Mode | Chế độ hiển thị: `Probability` (xác suất) hoặc `Phase` (dấu pha) | `probability`, `phase` | `probability` |
| `seed` | Seed | Hạt giống RNG cho pha khử kết hợp (đổi giá trị sẽ reset) | `1` – `9999` (`1`) | `1337` |

### Cấu hình mẫu (Presets)

Mỗi preset đặt `(coin_angle, decoherence, initial_width)` rồi gọi `reset()` (không đổi `seed`, `time_scale`, `view_mode`, vị trí `center`):

| ID | Tên | `(coin_angle, decoherence, initial_width)` | Chế độ vật lý |
|---|---|---|---|
| `hadamard_ballistic` | Hadamard Ballistic | `(π/4, 0.0, 0.0)` | Đồng xu Hadamard chuẩn; hai đỉnh lan ra ballistic đối xứng với vân giao thoa ở giữa |
| `grover_coin` | Grover Coin | `(0.98·π/2, 0.0, 0.0)` | `θ ≈ 1.539` gần `π/2` (giới hạn Grover coin 2 mức); lan nhanh, phân bố lệch về một phía |
| `localized` | Localized (Zeno-like) | `(0.001, 0.0, 0.0)` | Đồng xu gần như đồng nhất (`C ≈ σ_z`); hạt gần như bị giữ tại chỗ, lan cực chậm |
| `decoherent` | Dephased / Classical-like | `(π/4, 0.12, 0.0)` | Hadamard kèm pha ngẫu nhiên mạnh; giao thoa bị xóa, phân bố chuyển sang dạng Gauss khuếch tán |
| `wide_packet` | Wide Gaussian Packet | `(π/4, 0.0, 8.0)` | Gói Gauss rộng `σ = 8` ban đầu; tách thành hai bờ rõ rệt khi lan ra |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| `Spread (σ)` (chính) | `sqrt(Σ p_x (x − <x>)²)` với `p_x = |L_x|² + |R_x|²` chuẩn hóa | Độ lệch chuẩn không gian; tăng gần tuyến tính theo `steps` (`σ ∝ t`) khi `decoherence = 0`, chậm dần kiểu `√t` khi khử kết hợp mạnh |
| `Mean Position` | `Σ p_x x / Σ p_x` | Tâm khối lượng; ban đầu `128.0`; lệch dần về phía trái/phải tùy đồng xu hoặc chạm biên |
| `Norm` | `Σ_x (|L_x|² + |R_x|²)` | Xấp xỉ `1.0000` khi chưa chạm biên; giảm dần khi sóng lan tới `x = 0` hoặc `x = 255` và thoát khỏi lưới hở |
| `Peak Probability` | `max_x p_x` | Xác suất đỉnh tại một điểm; giảm khi gói lan rộng, giữ cao ở `localized` |
| `Inverse IPR` | `1 / Σ p_x²` (với `p_x` đã chuẩn hóa) | Số vị trí hiệu dụng tham gia; `≈ 1` khi còn định xứ tại một điểm, tăng theo độ rộng gói sóng |
| `Entropy` | `−Σ_{p_x>10⁻¹²} p_x ln p_x` | Entropy Shannon của phân bố vị trí (nats); tăng theo mức lan tỏa và độ phẳng |
| `Steps` | Số bước rời rạc đã thực hiện | Đếm trực tiếp số lần áp dụng `S·C(θ)` từ lần `reset()` gần nhất |

## 5. Tương tác chuột

Nhấn chuột trái (`PointerKind::Down`) tại vị trí ngang `x` trên khung hình sẽ ánh xạ `nx = round((x/width)·256)`, đặt tâm khởi tạo `center = clamp(nx, 4, 251)` rồi gọi `reset()` — tức đặt lại nguồn phát/gói sóng tại điểm vừa nhấn. Sự kiện kéo/`Move` không xử lý; muốn đổi đồng xu hoặc khử kết hợp thì điều chỉnh thanh trượt.

## 6. Thí nghiệm gợi ý

1. **Ballistic vs. khuếch tán:** chọn `hadamard_ballistic`, theo dõi `Spread (σ)` theo `Steps`; ghi lại `σ` tại `steps ≈ 10, 20, 40`. Sau đó chuyển sang `decoherent` (hoặc tăng `decoherence` lên `0.15`) và lặp lại. *Câu hỏi:* Ở chế độ đơn nhất `σ` có tăng tỉ lệ thuận với `steps` không, còn khi khử kết hợp thì tiến gần `√steps` như thế nào?
2. **Quét góc đồng xu `coin_angle`:** từ `localized` (`θ = 0.001`), tăng dần `coin_angle` qua `0.4`, `0.785` (Hadamard), `1.2`, `1.57`. Quan sát `Spread (σ)`, `Mean Position` và hình dạng hai đỉnh. *Câu hỏi:* Tại sao `θ ≈ 0` và `θ ≈ π/2` đều giữ hạt gần chỗ cũ (lệch một bước mỗi 2 bước), còn `θ = π/4` cho lan xa nhất và đối xứng nhất?
3. **Giao thoa và chế độ `phase`:** chạy `hadamard_ballistic`, đổi `view_mode` sang `phase`. Quan sát các dải xanh/đỏ xen kẽ trong khoảng giữa hai biên lan. *Câu hỏi:* Vùng nào có biên độ gần như triệt tiêu do giao thoa triệt tiêu, và màu pha thay đổi ra sao giữa `hadamard_ballistic` và `grover_coin`?
4. **Hiệu ứng khử kết hợp tăng dần:** cố định `coin_angle = 0.785`, quét `decoherence` từ `0.0` đến `0.3` theo các mức `0.02, 0.06, 0.12, 0.25`; ghi lại `Spread (σ)`, `Peak Probability`, `Inverse IPR`, `Entropy`. *Câu hỏi:* Ở ngưỡng nào vân giao thoa biến mất hoàn toàn và `σ` chuyển sang quy luật khuếch tán?
5. **Gói rộng và tâm chuột:** chọn `wide_packet` (`initial_width = 8`) rồi nhấn chuột gần mép trái `x ≈ 0.2·width` để dời tâm. *Câu hỏi:* Gói rộng tách thành hai bờ như thế nào, và vì sao đặt tâm gần biên khiến `Norm` tụt nhanh do biên độ thoát khỏi lưới?

## 7. Hạn chế mô hình

- Lưới cố định `N = 256`, biên hở (biên độ rời `x < 0` hoặc `x > 255` bị bỏ, làm `Norm` giảm), không có biên tuần hoàn hay phản xạ.
- Đồng xu 2 mức dạng thực `C(θ)`; không có đồng xu phức tổng quát (như Fourier/Grover 3×3) hay mạng nhiều chiều.
- Khử kết hợp là pha ngẫu nhiên đồng nhất theo vị trí (áp cùng góc cho `L` và `R`), không phải kênh nhiệt hay đo lường gián tiếp đầy đủ.
- Hiển thị dùng thang căn bậc hai `sqrt(p/p_max)` nên chiều cao cột không tỉ lệ tuyến tính với xác suất thật.
