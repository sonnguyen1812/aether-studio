# Bài tập Toán ứng dụng trong mô phỏng (Aether)

Bộ 12 bài tập kết nối toán học với các mô phỏng thực tế trong Aether: fractal, mandelbulb, phyllotaxis, galton, chaos_map, vortex, soliton, bloch, quantum và lenia. Mỗi bài nêu rõ preset, tham số cần chỉnh và chỉ số hiển thị để đối chiếu với lý thuyết.

---

## Mức 1 — Khái niệm

### Bài 1. Tập Mandelbrot và thời gian thoát (fractal)
**Câu hỏi:** Điểm nào thuộc tập Mandelbrot? Vì sao vùng bên trong có `Interior` gần `Max Iter`?
**Thao tác:** Chọn preset **Mandelbrot Seashore** (mặc định `max_iter = 160`, `zoom = 1.0`, tâm `(-0.5, 0.0)`), đọc chỉ số `Interior` và `Mean Escape`; sau đó tăng `Max Iterations` lên `512` và quan sát biên.
**Đáp án:** Với `z_{n+1} = z_n^2 + c`, điểm `c` thuộc tập nếu quỹ đạo không thoát ra khỏi đường tròn bán kính `2` (điều kiện `|z|^2 <= 4`). Điểm không thoát được chạy tới `max_iter` nên đếm vào `Interior`; khi tăng `Max Iterations`, một phần điểm sát biên trước đây bị tính nhầm là "trong tập" sẽ kịp thoát, nên `Interior` giảm nhẹ và biên sắc nét hơn. `Mean Escape` là số bước trung bình của các điểm thoát.

### Bài 2. Góc vàng và xếp chặt hạt (phyllotaxis)
**Câu hỏi:** Góc phân kỳ nào cho mật độ hạt gần đều nhất? Chỉ số nào đo điều đó?
**Thao tác:** Chọn preset **Sunflower** (`divergence_angle = 137.507764°`, `particle_count = 400`, `spiral_pull = 0.15`), đọc `Golden Error`; kéo `Divergence Angle` về `90°` hoặc `0°` rồi so sánh; thử thêm **Fibonacci 610** (`particle_count = 610`, `color_mode = spiral`).
**Đáp án:** Công thức `r_n = sqrt(n/N)`, `θ_n = n·α`. Góc vàng `α = 180°(3 − √5) ≈ 137.507764°` có tỉ lệ vô tỉ "khó xấp xỉ hữu tỉ nhất" (liên phân số toàn 1), nên các hạt không xếp thành các nan hoa thưa mà phân bố đều. `Golden Error` là khoảng cách góc nhỏ nhất giữa `divergence_angle` và góc vàng; ở `137.507764°` chỉ số gần `0.0000°`, còn ở `90°` sai số tăng lên khoảng `47.51°` và các hạt dồn thành 4 nhánh.

### Bài 3. Hội tụ về phân phối chuẩn (galton)
**Câu hỏi:** Vì sao biểu đồ cột của bàn Galton tiến tới đường chuông khi số bi lắng xuống lớn?
**Thao tác:** Chọn preset **Fair Galton** (`rows = 10`, `bias = 0.5`), bật `Normal Curve`, chờ `Balls Landed` đủ lớn và đọc `Mean Bin`, `Std Dev`, `Chi² Error`. Đổi sang **Biased Board** (`bias = 0.68`) và **Gaussian Fit** (`rows = 14`, `bias = 0.5`).
**Đáp án:** Mỗi viên bi là tổng của `n = rows` lần thử Bernoulli độc lập lệch phải với xác suất `p = bias`, nên số ô `k` tuân theo nhị thức `B(k) = C(n,k) p^k (1−p)^(n−k)`, trung bình `np`, phương sai `np(1−p)`. Theo định lý giới hạn trung tâm, khi `n` tăng (preset `rows = 14` hoặc `16`) phân phối tiến gần `N(np, np(1−p))` — đúng đường `Normal Curve`. Fair Galton cho `Mean Bin ≈ 5.0`, `Std Dev ≈ 1.58` (`√(10·0.5·0.5)`); Biased Board cho `Mean Bin ≈ 6.8`; `Chi² Error` càng nhỏ càng khớp đường chuẩn.

### Bài 4. Ánh xạ logistic và chế độ tuần hoàn (chaos_map)
**Câu hỏi:** Ở `r = 2.8` và `r = 3.2`, ánh xạ logistic `x_{n+1} = r x_n (1 − x_n)` có chu kỳ bao nhiêu?
**Thao tác:** Trong `chaos_map`, chọn bản đồ `logistic`, đặt `r = 2.8` rồi `r = 3.2` (hoặc preset **Period Doubling** với `view = cobweb`, `r = 3.2`), đọc `Lyapunov λ` và `Regime`.
**Đáp án:** Điểm bất động khác 0 là `x* = 1 − 1/r`; tại `r = 2.8`, `x* ≈ 0.6429`, hệ ổn định (`Period-1`, `λ < 0`). Khi `r > 3`, đạo hàm `f'(x*) = 2 − r` vượt quá `−1` về độ lớn nên điểm bất động mất ổn định và sinh nhánh chu kỳ 2 (`Period-2`, `λ < 0`). Đến `r = 4.0` thì `λ > 0` và hệ chuyển sang `Chaotic`.

---

## Mức 2 — Vận dụng trên Aether

### Bài 5. Mandelbulb 3D và bộ ước lượng khoảng cách (mandelbulb)
**Câu hỏi:** Vì sao ảnh Mandelbulb dựng được bằng ray-marching nhanh mà không cần dò từng bước nhỏ?
**Thao tác:** So sánh preset **Classic Mandelbulb** (`power = 8`, `iterations = 8`, `zoom = 1.6`) với **Cubic Bulb** (`power = 3`, `iterations = 9`, `zoom = 1.8`) và **High Detail** (`power = 8`, `iterations = 12`, `zoom = 1.7`). Đổi `View Mode` giữa `shaded`, `orbit` và `depth`; theo dõi `Mean Iterations`, `Surface Fraction`.
**Đáp án:** Lặp trong tọa độ cầu `z ← z^p + c` cho `r = |z|`, `θ = acos(z_z/r)`, `φ = atan2(z_y, z_x)`, đồng thời lan truyền đạo hàm `dr ← (r^p/r)·p·dr + 1`. Bộ ước lượng `DE = ½ |z| ln|z| / |dz|` cho cận dưới khoảng cách tới mặt fractal, nên tia nhảy bước `t += DE` thay vì bước cố định (`MAX_STEPS = 40`). Tăng `iterations` từ `8` lên `12` (High Detail) làm chi tiết bề mặt sắc hơn, `Mean Iterations` tăng; giảm `power` về `3` (Cubic Bulb) đổi hình dạng từ dạng củ tỏi 8 bậc sang đối xứng bậc ba. Chế độ `depth` mã hóa số vòng lặp trúng, `orbit` mã hóa bán kính quỹ đạo nhỏ nhất.

### Bài 6. Cửa sổ tuần hoàn và bản đồ Hénon (chaos_map)
**Câu hỏi:** Trong vùng hỗn độn của logistic, cửa sổ tuần hoàn biểu hiện thế nào trên đồ thị Lyapunov? Hénon khác logistic ở đâu?
**Thao tác:** Chọn preset **Chaos & Windows** (`view = lyapunov`, `r = 3.9`, `iterations = 240`), quan sát các "vực" nơi đường Lyapunov chuyển từ `COPPER` (`λ > 0`) sang `CYAN` (`λ < 0`), đặc biệt quanh `r ≈ 3.83–3.85`. Sau đó chọn **Hénon Attractor** (`map = henon`, `view = cobweb`, `r = 1.4`, `x0 = 0.1`).
**Đáp án:** Lyapunov `λ = lim (1/N) Σ ln|f'(x_n)|`; `λ > 0` là hỗn độn, `λ < 0` là ổn định/tuần hoàn. Tại cửa sổ tuần hoàn (period-3 bắt đầu quanh `r ≈ 3.828`), `λ` rơi xuống âm rồi tăng trở lại khi `r` tăng. Bản đồ Hénon `x' = 1 − a x^2 + y`, `y' = 0.3 x` là hệ 2 chiều (không còn 1 chiều như logistic): trong chế độ cobweb quỹ đạo cuộn trên mặt phẳng `(x, y)` quanh attractor lạ kỳ thay vì nhảy trên đường thẳng.

### Bài 7. Lưỡng cực xoáy và bảo toàn động lượng (vortex)
**Câu hỏi:** Hai xoáy ngược chiều nhau tạo ra chuyển động gì? Chỉ số nào xác nhận tính chất bảo toàn?
**Thao tác:** Chọn preset **Vortex Dipole** (`circulation = 120`, `softening = 3.0`, `dt = 0.016`). Đọc `Total Circulation`, `Momentum`, `Hamiltonian Energy`; thử đặt `softening = 0` và `dt = 0.005`, quan sát vệt quỹ đạo và `Max Speed`. Sau đó chuyển sang **Karman Street** (`vortex_count = 24` mặc định) và **Ring Collapse**.
**Đáp án:** Vận tốc do xoáy `j` gây ra tại điểm `i` là `v_i = Σ Γ_j (y_i−y_j, −(x_i−x_j)) / (r_ij^2 + ε^2)` (lõi mềm `softening = ε` tránh phân kỳ `1/r`). Với cặp `+Γ, −Γ` cách nhau `2d` (`d = 0.09h`), `Total Circulation = 0`, chúng tự đẩy nhau vuông góc với trục nối với tốc độ `U = Γ/(2d)` — cả hai cùng dịch chuyển ngang. Vì tổng lực nội bằng 0, `Momentum = |Σ(−Γ_i y_i, Γ_i x_i)|` bảo toàn, `Hamiltonian Energy` gần như không đổi khi tích phân đủ mịn (`dt` nhỏ, có softening). Karman Street xếp xen kẽ `±Γ` tạo đường đi uốn lượn giống vết xoáy Kármán; Ring Collapse đặt cùng dấu trên vòng tròn nên vòng co lại rồi phân rã.

### Bài 8. Va chạm đàn hồi của soliton KdV (soliton)
**Câu hỏi:** Hai soliton cao thấp khác nhau va chạm thì điều gì xảy ra với biên độ và số đỉnh? Làm sao để soliton tắt dần?
**Thao tác:** Chọn preset **Two-Soliton Collision** (`amplitude1 = 1.4`, `amplitude2 = 0.7`, `dispersion = 1.0`, `nonlinearity = 1.0`, `damping = 0.0`). Theo dõi kymograph và chỉ số `Max Amplitude`, `Peaks`, `L2 Norm`, `Mass`. Sau đó tăng `Damping` lên `0.05`–`0.1` và thử **Single Soliton** (`amplitude1 = 1.2`, `amplitude2 = 0`).
**Đáp án:** Phương trình `∂u/∂t + 6·nl·u ∂u/∂x + disp·∂³u/∂x³ = 0` cân bằng giữa phi tuyến (làm dốc sóng) và tán sắc (làm tán sóng). Nghiệm `u = (2κ²/nl) sech²(κ(x − 2·disp·nl·A·t))` với `κ = √(nl·A/2)`: soliton biên độ `A = 1.4` cao hơn nên có `κ` lớn hơn và chạy nhanh hơn soliton `A = 0.7`, đuổi kịp và va chạm. Va chạm KdV là đàn hồi: sau va chạm hình dạng và biên độ mỗi soliton được giữ nguyên (`Peaks = 2`, `Max Amplitude` trở về xấp xỉ `1.4`), chỉ có pha dịch chuyển. Khi `Damping > 0`, biên độ suy giảm theo `exp(−damping·t)` nên `Max Amplitude` giảm dần.

### Bài 9. Xuyên hầm lượng tử và vân giao thoa (quantum)
**Câu hỏi:** Tăng rào thế hoặc giảm `ħ` ảnh hưởng thế nào đến xuyên hầm? Vân giao thoa và xoáy lượng tử hiện ra ra sao?
**Thao tác:** Chọn preset **Barrier Tunneling** (`barrier_height = 3.0`, `barrier_width = 0.5`, `hbar = 0.5`, `mass = 1.0`), quan sát `|ψ|²` (`color_mode = magnitude`) và chỉ số `Norm`, `Energy`; thử tăng `barrier_height` lên `8.0` và giảm `hbar` xuống `0.2`. Chuyển sang **Double Slit** (`barrier_height = 8.0`, hai khe tại `y = ±1.0`), rồi **Vortex Pair** (`color_mode = phase`, hai xoáy điện tích `±1` tại `x = ±1.8`).
**Đáp án:** Phương trình `iħ ∂ψ/∂t = [−(ħ²/2m)∇² + V]ψ` giải bằng split-step Fourier. Xác suất xuyên hầm xấp xỉ `T ~ exp(−2κd)` với `κ = √(2m(V−E))/ħ`, `d` là bề rộng rào: tăng `barrier_height` hoặc giảm `hbar` làm `κ` tăng nên phần gói sóng vượt qua rào nhỏ đi rõ rệt; `Norm` luôn bảo toàn xấp xỉ `1`. Double Slit tạo hai nguồn kết hợp nên phía sau rào xuất hiện các vân sáng-tối giao thoa; Vortex Pair ở chế độ pha cho thấy pha quay đủ `2π` quanh mỗi lõi xoáy với chiều ngược nhau (điện tích `+1` và `−1`).

### Bài 10. Dao động Bloch và thang Wannier–Stark (bloch)
**Câu hỏi:** Vì sao hạt trong mạng tuần hoàn dưới lực không đổi lại dao động thay vì chạy thẳng?
**Thao tác:** Chọn preset **Bloch Oscillation** (`force = 0.35`, `lattice_depth = 2.0`, `lattice_period = 8.0`), quan sát kymograph và đọc `Position`, `Group Velocity`, `Norm`, `Energy`. Thử tăng `force` lên `0.8` (hoặc preset **Wannier-Stark Ladder**: `force = 0.8`, `lattice_depth = 3.5`, `lattice_period = 6.0`).
**Đáp án:** Hàm sóng chịu thế `V(x) = V₀ cos(2πx/a) − F x`. Lực không đổi làm vận tốc nhóm tuần hoàn theo định luật tăng tốc Bloch `ħ dk/dt = F`, nên khi `k` chạy qua vùng Brillouin, vận tốc nhóm đổi dấu và tâm gói sóng dao động với chu kỳ `T_B = 2π/F` (với `F = 0.35`, `T_B ≈ 17.95`). Tăng `F` làm chu kỳ ngắn lại và biên độ dao động nhỏ đi; ở chế độ Wannier–Stark mạnh, phổ tách thành các mức cách đều (thang `ΔE = F·a`). Vì toán tử tiến hóa unita, `Norm` giữ ở `1.000000`.

### Bài 11. Tự tổ chức trong Lenia (lenia)
**Câu hỏi:** Hàm tăng trưởng Gaussian điều khiển gì? Vì sao `Orbium` tự di chuyển còn `Rings` lại co giãn?
**Thao tác:** Chọn preset **Orbium** (`mu = 0.10`, `sigma = 0.035`, `kernel_radius = 13`, `dt = 0.1`) và **Glider** (`mu = 0.11`, `sigma = 0.035`, `kernel_radius = 13`, `dt = 0.1`), theo dõi `Biomass`, `Active %`, `Center of Mass`, `Entropy`. Thử tăng `mu` lên `0.2` hoặc `sigma` lên `0.06`; sau đó chọn **Rings** (`mu = 0.10`, `sigma = 0.04`, `kernel_radius = 12`) và **Maze** (`mu = 0.12`, `sigma = 0.04`, `kernel_radius = 9`, `dt = 0.12`).
**Đáp án:** Mỗi bước cập nhật `A(t+1) = clamp(A + dt·(2 exp(−((K*A − μ)/σ)²) − 1), 0, 1)`, trong đó `K*A` là năng lượng lân cận sau khi chập với vòng kernel bán kính `R`. Hàm Gaussian đạt cực đại `+1` khi `K*A ≈ μ` và âm khi lệch xa: `μ` là "mức sống lý tưởng", `σ` là độ dung sai. `Orbium` có tham số nằm trong vùng ổn định nên tự duy trì và trượt đều (`Center of Mass` dịch chuyển), `Biomass` ổn định; tăng `μ` lên `0.2` khiến vùng nào cũng thiếu năng lượng nên sinh khối giảm mạnh. `Rings` có `σ = 0.04` rộng hơn và bán kính `12`, tạo các vòng đồng tâm co giãn; `Maze` với `R = 9`, `μ = 0.12` hình thành mạng mê cung ổn định.

---

## Mức 3 — Nâng cao và mở rộng suy luận

### Bài 12. Từ số nhân logistic đến hằng số Feigenbaum (chaos_map)
**Câu hỏi:** Dùng đạo hàm để giải thích ngưỡng `r = 3` và ước lượng tỉ lệ các điểm phân nhánh đôi `r₁, r₂, ...`.
**Thao tác:** Dùng `chaos_map` ở chế độ `bifurcation` (preset **Logistic Bifurcation**, `r = 3.7`), quan sát các điểm phân nhánh trên trục `r` và đối chiếu với `Lyapunov λ` ở chế độ `lyapunov`.
**Đáp án:** Tại điểm bất động `x* = 1 − 1/r`, số nhân là `f'(x*) = r(1 − 2x*) = 2 − r`. Ổn định khi `|2 − r| < 1`, tức `1 < r < 3`; tại `r = 3`, `f'(x*) = −1` nên phân nhánh flip sinh chu kỳ 2. Tiếp tục phân nhánh `r_n → r_∞ ≈ 3.56995` với tỉ lệ `(r_n − r_{n−1})/(r_{n+1} − r_n) → δ ≈ 4.6692` (hằng số Feigenbaum) — phổ quát cho lớp ánh xạ 1 chiều có cực trị bậc hai, không phụ thuộc chi tiết hàm. Khi `λ > 0` (màu `COPPER`) là vùng hỗn độn, xen các cửa sổ tuần hoàn.

### Bài 13. Chứng minh tốc độ lưỡng cực và vai trò lõi mềm (vortex)
**Câu hỏi:** Với hai xoáy `+Γ` tại `(0, −d)` và `−Γ` tại `(0, +d)`, hãy tính vận tốc của mỗi xoáy và giải thích vì sao cần `softening`.
**Thao tác:** Chọn **Vortex Dipole** (`circulation = 120`), đặt `softening = 0`, `dt = 0.005`, `time_scale = 1.0`, đọc `Max Speed` và quan sát quỹ đạo; sau đó tăng `softening` lên `3.0` và `10.0`, so sánh `Hamiltonian Energy` và độ mượt.
**Đáp án:** Vận tốc do xoáy kia gây ra: tại `+Γ` ở `(0, −d)`, vector tới `−Γ` là `(0, 2d)`, `r² = 4d²`, nên `dx/dt = Σ Γ_j (y_i − y_j)/r² = (−Γ)(−2d)/(4d²) = Γ/(2d)`, `dy/dt = 0`. Tương tự tại `−Γ` cũng nhận `vx = Γ/(2d)`: cả cặp dịch chuyển ngang với `U = Γ/(2d)` (khớp với `circulation / (2·d)` khi `d = 0.09h`). Năng lượng Hamilton `H = −Σ_{i<j} Γ_i Γ_j ln r_ij` và xung lượng `P = (−Σ Γ_i y_i, Σ Γ_i x_i)` là tích phân chuyển động. Khi hai xoáy lại gần nhau (`r → 0`), vận tốc `∝ 1/r` phân kỳ; thêm `softening ε` vào `r² + ε²` (tương ứng mô hình lõi Rankine/Lamb) giữ vận tốc và `Max Speed` hữu hạn, ổn định tích phân RK2.

### Bài 14. Cân bằng tán sắc – phi tuyến và bất định lượng tử (soliton, quantum, bloch)
**Câu hỏi:** (a) Trong KdV, điều kiện nào để có soliton bền? (b) Trong `quantum`, thay đổi `packet_width` ảnh hưởng gì tới `RMS width` và động năng? (c) Vì sao split-step Fourier bảo toàn chuẩn?
**Thao tác:** (a) Trong `soliton` preset **Single Soliton** (`amplitude1 = 1.2`), giảm `dispersion` xuống `0.2` rồi tăng lên `2.0`, đọc `Max Amplitude`, `Peaks`, `L2 Norm`; (b) trong `quantum` preset **Free Packet** (`packet_width = 0.7`, `hbar = 0.5`, `mass = 1.0`), thử `packet_width = 0.3` và `1.5`, theo dõi `RMS width` / `Energy`; (c) ở `bloch` preset **Band Transport** (`force = 0.15`, `lattice_depth = 0.8`, `lattice_period = 12.0`), quan sát `Norm` qua nhiều bước.
**Đáp án:** (a) Soliton tồn tại khi `dispersion > 0` và `nonlinearity > 0`; phương trình `u_t + 6·nl·u u_x + disp·u_xxx = 0` có cân bằng giữa số hạng tán sắc và phi tuyến, tạo `sech²` với `κ = √(nl·A/2)` không đổi biên độ theo thời gian. Nếu `dispersion` quá nhỏ, hiệu ứng phi tuyến dốc sóng chiếm ưu thế gây vỡ sóng thay vì soliton ổn định; `dispersion = 2.0` làm soliton rộng hơn và chậm hơn (tốc độ `∝ disp·nl·A`). (b) Gói Gaussian có độ rộng ban đầu `σ` càng nhỏ thì phổ `Δk ~ 1/(2σ)` càng rộng, theo bất định Heisenberg `Δx·Δk ≥ 1/2`; động năng `⟨p²⟩/(2m)` tỉ lệ `∝ ħ²/(2mσ²)` tăng mạnh khi giảm `packet_width` về `0.3`, và gói nở nhanh hơn theo thời gian; `packet_width = 1.5` cho gói rộng, động năng nhỏ hơn. (c) Split-step Fourier tách toán tử tiến hóa `U ≈ e^{−iVh/2ħ} · F⁻¹ e^{−i(ħk²/2m)h} F · e^{−iVh/2ħ}`: mỗi bước pha `e^{−iθ}` có môđun 1 và FFT là biến đổi unita (định lý Parseval), nên `‖ψ‖² = 1` được bảo toàn tới sai số làm tròn (`Norm ≈ 1.000000`), đồng thời bậc chính xác là bậc 2 theo thời gian (Strang splitting).
