# Mô hình Ising (Ising Model)

- **Mã mô phỏng:** `ising`
- **Danh mục:** Vật lý thống kê (Statistical)
- **Phương trình hiển thị trong META:** `E = -sum J_ij s_i s_j - H sum s_i,  P = min(1, exp(-dE/T))`
- **Bảng màu mặc định:** `copper` (spin `+1` → `1.0`, spin `-1` → `0.0`; vách domain vẽ đè màu xanh ngọc)

## 1. Hiện tượng quan sát được trên màn hình

Lưới spin 2D tuần hoàn kích thước cố định `96 × 96 = 9.216` spin `s_i = ±1`, tô theo bảng màu `copper` (sáng là `+1`, tối là `-1`). Khi bật **Domain Walls**, các cạnh nơi hai spin kề nhau khác dấu được phủ vạch xanh ngọc (trộn 70% màu `(67, 137, 147)` lên ảnh).

- **Dưới nhiệt độ tới hạn** (`T < 2.269` với `J = 1, H = 0`): các miền spin cùng chiều lớn hình thành, vách domain co lại để giảm năng lượng; `|Magnetization|` gần `1`, `Energy / spin` âm sâu.
- **Tại `T ≈ 2.269`**: các đám spin thăng giáng trên nhiều thang kích thước, vách domain nhấp nhô liên tục, `Cv` và `χ` tăng vọt.
- **Trên `T_c`**: hệ mất trật tự, màn hình nhiễu vụn, `Magnetization` trung bình về `0` và vách domain dày đặc.
- **Các preset tạo hình thái riêng:** `ferromagnetic` gần như đơn miền sáng; `quench` hạ nhiệt đột ngột từ nền ngẫu nhiên nên miền thô hóa dần; `domain_wall` có đường biên thẳng giữa nửa `+1` và nửa `-1`; `nucleation` có đĩa mầm `+1` tròn ở giữa nền `-1` dưới trường `H = 0.35`; `spin_glass` cho các miền nhỏ vụn do liên kết ngẫu nhiên; `kawasaki` tách pha nhưng giữ nguyên tổng từ hóa; `wolff` lật cả cụm lớn trong một bước.

**Tương tác chuột:** kéo chuột trái lật các spin trong đĩa bán kính `r = 2` ô quanh con trỏ (mảng `painted` đảm bảo mỗi ô chỉ lật một lần trong một lần kéo); cuộn con lăn chỉnh `temperature` thêm/bớt `0,1` (kẹp `[0,2; 5,0]`).

## 2. Cơ chế vật lý / toán học theo code

- **Hamiltonian:** `E = −Σ_<i,j> J_ij s_i s_j − H Σ_i s_i` trên lưới vuông tuần hoàn 4 láng giềng; chỉ số hiển thị là mật độ `e = E / N` (`N = 9.216`).
- **Liên kết nhiễu:** khi `disorder = σ > 0`, mỗi liên kết được gán `J_ij = J · (1 + g)` với `g ∈ [−σ, +σ]` ngẫu nhiên đều (nên `J_ij ∈ [J(1−σ); J(1+σ)]`); `σ = 0` cho `J_ij = J` đồng nhất. Liên kết được dựng lại khi đổi `coupling`, `disorder`, `seed` hoặc gọi `reset()`.
- **Tiêu chí Metropolis:** lật `s_i → −s_i` tốn `ΔE = 2 s_i (J_eff Σ_nn s_j + H)`, trong đó `J_eff` là trung bình 4 liên kết cục bộ quanh ô; chấp nhận nếu `ΔE ≤ 0` hoặc với xác suất `exp(−ΔE / T)` (`T` luôn kẹp sàn `0.05`).
- **`metropolis`:** mỗi lượt quét thử `N` ô chọn ngẫu nhiên có hoàn lại (`rng % N`), nên một ô có thể được thử 0 hoặc nhiều lần.
- **`checkerboard`:** chia lưới thành hai phụ mạng bàn cờ chẵn/lẻ, quét lần lượt từng phụ mạng bằng tiêu chí Metropolis; mỗi ô được cập nhật đúng một lần/lượt và các láng giềng trong cùng pha không chồng lấn.
- **`kawasaki`:** mỗi lượt chọn `N` cặp ô ngẫu nhiên `(a, b)`; nếu hai spin khác dấu thì thử đổi chỗ với `ΔE = 2(s_1 − s_2)(J_1 h_1 − J_2 h_2)` (`h_k` là tổng 4 láng giềng) theo tiêu chí Metropolis; tổng từ hóa được bảo toàn và `H` không xuất hiện trong `ΔE`.
- **`wolff`:** chọn một hạt mầm ngẫu nhiên, mọc cụm spin cùng chiều bằng DFS với xác suất `p_add = 1 − exp(−2J / T)` (kẹp `[0; 1]`), rồi lật toàn bộ cụm; mỗi lượt quét lật đúng một cụm, dùng `coupling` đồng nhất và bỏ qua `disorder` lẫn `field`.
- **Nhịp bước:** mỗi khung hình cộng `acc += sweep_speed · min(dt · 60, 4)`, chạy `sweeps = min(floor(acc), 24)` lượt quét (`dt` kẹp `[0; 0,1]` s, mặc định `1/60`), rồi trừ phần lẻ khỏi `acc`.
- **Khởi tạo (`reset`):** RNG xorshift64* hạt giống `seed ^ 0x9E3779B97F4A7C15`; `Ordered` điền toàn `+1`; `DomainWall` đặt `+1` cho `j < n/2` và `-1` cho nửa còn lại; `Nucleation` đặt đĩa `+1` bán kính `n/6` tại tâm trên nền `-1`; `Random` gieo `±1` đều. `reset()` đồng thời dựng lại liên kết và xóa mọi bộ tích lũy quan sát.
- **Thay đổi tham số:** đổi `temperature` không reset tích lũy; đổi `field`/`coupling`/`disorder` tính lại quan sát tức thời (riêng `coupling`/`disorder` còn dựng lại liên kết); đổi `seed` chỉ đặt lại RNG và liên kết.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `temperature` | Nhiệt độ | Nhiệt độ `T` theo đơn vị `J/k_B`; cuộn chuột ±0,1 | 0,2–5,0 (bước 0,01) | 2.269 |
| `field` | Từ trường ngoài | Trường `H` thiên áp spin, phá đối xứng `+1`/`-1` | −1,0–1,0 (bước 0,01) | 0,0 |
| `coupling` | Hằng số ghép J | Độ mạnh liên kết `J`; đổi sẽ dựng lại liên kết | 0,2–2,0 (bước 0,05) | 1,0 |
| `disorder` | Nhiễu J | Biên độ nhiễu `σ` quanh `J` | 0,0–1,0 (bước 0,02) | 0,0 |
| `sweep_speed` | Tốc độ quét | Số lượt quét Monte Carlo mỗi khung 60 Hz (tối đa 24/khung) | 1–24 (bước 1) | 6 |
| `seed` | Hạt giống | Hạt giống RNG xorshift64*; đổi sẽ dựng lại liên kết | 1–9999 (bước 1) | 1337 |
| `dynamics_mode` | Động lực học cập nhật | Thuật toán: `metropolis`, `checkerboard`, `kawasaki`, `wolff` | 4 lựa chọn | `checkerboard` |
| `show_domain_walls` | Hiển thị vách domain | Bật/tắt lớp vẽ vách xanh ngọc giữa spin khác dấu | bật / tắt | bật |

### Cấu hình mẫu (presets)

Mọi preset đều đặt `coupling = 1.0` và gọi `reset()`.

| ID | Tên (VI) | `T` | `H` | `σ` | Tốc độ | Động lực học | Vách | Khởi tạo |
|---|---|---|---|---|---|---|---|---|
| `ferromagnetic` | Sắt từ | 1,2 | 0,05 | 0,0 | 6 | Checkerboard | bật | Trật tự toàn `+1` |
| `critical` | Điểm tới hạn (Tc=2.269) | 2,269 | 0,0 | 0,0 | 4 | Checkerboard | bật | Ngẫu nhiên |
| `quench` | Làm nguội bậc nhất | 0,5 | 0,0 | 0,0 | 8 | Metropolis | bật | Ngẫu nhiên |
| `domain_wall` | Vách domain | 1,5 | 0,0 | 0,0 | 4 | Checkerboard | bật | Nửa trái `+1` / nửa phải `-1` |
| `wolff_critical` | Wolff tới hạn | 2,269 | 0,0 | 0,0 | 4 | Wolff | bật | Ngẫu nhiên |
| `spin_glass` | Thủy tinh spin (J ngẫu nhiên) | 1,2 | 0,0 | 0,7 | 4 | Metropolis | bật | Ngẫu nhiên |
| `paramagnetic` | Thuận từ | 4,5 | 0,0 | 0,0 | 6 | Metropolis | tắt | Ngẫu nhiên |
| `nucleation` | Tạo mầm | 2,0 | 0,35 | 0,0 | 8 | Metropolis | bật | Đĩa `+1` bán kính `n/6` trên nền `-1` |

## 4. Chỉ số đo lường và cách đọc

- **Magnetization (chỉ số chính):** `m = (1/N) Σ s_i ∈ [−1; 1]`, hiển thị có dấu `±0.000`.
- **|Magnetization|:** `|m|`; gần `1` là pha sắt từ có trật tự, gần `0` là pha thuận từ / mất trật tự (với Kawasaki, `m` có thể lệch khỏi `0` do tổng spin được bảo toàn).
- **Energy / spin:** mật độ năng lượng `e = (−Σ J_ij s_i s_j − H Σ s_i) / N`; càng âm càng trật tự.
- **Domain walls:** phần trăm cạnh lân cận khác dấu trên tổng `2N` cạnh (`walls / (2N) × 100%`); `0%` khi đơn miền, xấp xỉ `50%` khi hỗn loạn hoàn toàn.
- **Temperature / Field:** giá trị `T` (`J/kB`) và `H` (`h`) hiện hành.
- **Specific Heat Cv:** `Cv = Var(e) · N / T²` tích lũy từ lần `reset()` gần nhất; đỉnh quanh `T_c` báo hiệu chuyển pha.
- **Susceptibility chi:** `χ = Var(m) · N / T`; tăng vọt gần `T_c` do từ hóa thăng giáng mạnh.
- **Binder U4:** `U4 = 1 − ⟨m⁴⟩ / (3⟨m²⟩²)` (trả `0` nếu `⟨m²⟩ ≤ 1e-12`); pha trật tự đồng nhất tiến tới `2/3 ≈ 0,667`, pha mất trật tự đối xứng tiến tới `0`.
- **Acceptance:** tỉ lệ chấp nhận `acc_accepts / acc_attempts × 100%` tích lũy từ lần `reset()`; với `wolff`, cả cụm được tính vào cả hai bộ đếm nên luôn hiển thị `100.0%`.

## 5. Thí nghiệm gợi ý

1. **Quét nhiệt qua điểm tới hạn:** chọn preset `critical` (`T = 2.269`, Checkerboard) để quan sát thăng giáng đa thang; sau đó chọn `paramagnetic` (`T = 4.5`), rồi hạ `temperature` dần qua `2.4 → 2.269 → 2.1 → 1.8`, mỗi mức chọn lại preset `critical` hoặc chờ hệ cân bằng trước khi đọc `Cv`, `χ`, `U4`. Quan sát `|Magnetization|` nhảy từ `~0` lên gần `1`, `Domain walls` giảm mạnh và `Cv`/`χ` vọt lên quanh `2.269`. *Câu hỏi:* Vì sao `Cv` và `χ` đạt đỉnh gần `2.269`, và đường cong `Binder U4` chuyển từ `~2/3` xuống `~0` như thế nào?
2. **Wolff cụm so với cập nhật đơn hạt tại `T_c`:** chạy `critical` (`T = 2.269`, Checkerboard, tốc độ 4) ghi lại thời gian hình thành và lật miền, sau đó chọn `wolff_critical` (`T = 2.269`, Wolff, tốc độ 4) và quan sát các cụm lớn lật tức thời, `Acceptance` luôn `100.0%`, `|Magnetization|` thay đổi nhanh và không bị kẹt lâu trong một miền đối kháng. *Câu hỏi:* Vì sao lật cả cụm giúp hệ thoát trạng thái chậm trễ gần `T_c` nhanh hơn cập nhật từng spin?
3. **Kawasaki bảo toàn từ hóa và tách pha:** chọn `critical` (khởi tạo ngẫu nhiên), đổi `dynamics_mode = kawasaki`, hạ `temperature` xuống `0.8–1.0` (hoặc thử `spin_glass` với `disorder = 0.7` rồi chuyển sang Kawasaki). Quan sát `Magnetization` gần như giữ nguyên giá trị ban đầu dù các miền `+1`/`-1` tách pha thành vùng lớn có vách cong, và `Acceptance` thấp hơn Metropolis do chỉ cặp khác dấu mới được xét. *Câu hỏi:* Vì sao Kawasaki không thể đưa `Magnetization` về `0` hay `±1`, và vì sao tăng `field` không làm thay đổi `ΔE` của phép đổi chỗ?

## 6. Hạn chế mô hình

- Lưới cố định `96 × 96` (`N = 9.216`); hiệu ứng kích thước hữu hạn làm chuyển pha nhòe và `T_c` lệch so với giá trị vô hạn `2.269`, đồng thời không có ước lượng sai số hay thời gian tự tương quan.
- `wolff` dùng `coupling` đồng nhất, bỏ qua `disorder` và `field`, mỗi lượt chỉ lật một cụm; `Acceptance` bị thổi phồng thành `100%` do tính cả cụm làm cả attempt lẫn accept; chưa có thuật toán cụm cho Kawasaki.
- `metropolis` chọn `N` ô ngẫu nhiên có hoàn lại nên phân bố số lần thử không đều; `J_eff` lấy trung bình 4 liên kết quanh ô; `kawasaki` bỏ qua `H` trong `ΔE` và dùng `bonds[idx]` cục bộ khi tính năng lượng đổi chỗ.
- Các bộ tích lũy `Cv`, `χ`, `U4`, `Acceptance` chỉ được xóa trong `reset()` (chọn preset hoặc khởi tạo lại); kéo `temperature` giữa chừng mà không reset sẽ trộn dữ liệu nhiều nhiệt độ làm các đại lượng nhiệt động bị sai lệch.
