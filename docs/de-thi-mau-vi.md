# Hai đề thi mẫu — Vật lý tính toán với Aether

Tài liệu dành cho giảng viên và sinh viên tham khảo. Mỗi đề gồm **4 câu lý thuyết**, **4 câu bài tập ứng dụng trên Aether** (chỉ rõ mã mô phỏng, preset, điều khiển và chỉ số cần quan sát) và **2 câu nâng cao/mở rộng**, kèm đáp án chi tiết. Thời gian làm bài gợi ý: 90–120 phút. Mọi tên preset và chỉ số dưới đây khớp với các mô phỏng thực tế trong Aether.

---

## ĐỀ A — Cơ học, Hỗn loạn, Chất lưu và Thống kê

### Phần I. Câu hỏi khái niệm (4 câu, 20 điểm)

**Câu 1 (5 điểm).** Trình bày sự khác biệt giữa bộ tích phân symplectic (leapfrog/Velocity Verlet) và Runge–Kutta bậc 4 về bảo toàn năng lượng dài hạn. Giải thích vì sao `Energy Drift` của `nbody` (preset `figure_eight`) và `fpu_chain` (preset `recurrence`) không tăng vô hạn khi `dt` đủ nhỏ.

**Câu 2 (5 điểm).** Nêu định nghĩa số mũ Lyapunov lớn nhất $\lambda$ và ý nghĩa của dấu $\lambda$. Trong mô phỏng `lorenz`, chỉ số `Lyapunov λ` được tính bằng cách nào (phương trình biến phân + tái chuẩn hóa vector tiếp tuyến)?

**Câu 3 (5 điểm).** Giải thích vì sao số Nusselt $Nu \approx 1$ ở chế độ dẫn nhiệt và $Nu > 1$ khi đối lưu hình thành. Liên hệ với ngưỡng Rayleigh tới hạn cổ điển $Ra_c \approx 1708$.

**Câu 4 (5 điểm).** Mô tả chuyển pha trong mô hình Ising 2D: phân biệt pha trật tự ($T < T_c$) và pha mất trật tự ($T > T_c$), nêu vai trò của tham số trật tự $|m|$ và giá trị lý thuyết $T_c = 2J/\ln(1+\sqrt{2}) \approx 2{,}269$.

### Phần II. Bài tập ứng dụng Aether (4 câu, 50 điểm)

**Câu 5 (12 điểm) — Hỗn loạn kép (`pendulum`).**
1. Mở `pendulum`, chọn preset `sensitivity` (4 ghost pendulum, nhiễu $10^{-4}$).
2. Giữ nguyên tham số, quan sát `Max Divergence` và `Lyapunov λ` theo thời gian.
3. Sau đó đặt `sensitivity_ghosts = 0`, `damping = 1.0` và chạy lại.
- **Yêu cầu:** Ghi lại thời điểm hai vệt bắt đầu tách rõ trên màn hình; giải thích tại sao `Energy Drift` âm khi `damping = 1.0` và `Max Divergence` hiển thị `—` khi không có ghost.

**Câu 6 (12 điểm) — Dòng chảy rối và đối lưu (`fluid`, `rayleigh_benard`).**
1. Trong `fluid`, chọn preset `karman` (view `curl`, `omega = 1.72`), rồi giảm dần `omega` từ `1.72` xuống `0.6`. Ghi nhận `Reynolds Re`, `Viscosity ν` và thời điểm vệt xoáy (vortex shedding) biến mất.
2. Trong `rayleigh_benard`, chạy lần lượt preset `conduction` ($Ra_{eff}=500$) và `rolls` ($Ra=8000$); so sánh `Nusselt Number`, `Kinetic Energy` và `Max Speed`.
- **Yêu cầu:** Giải thích mối liên hệ $\nu = (1/\omega - 1/2)/3$ với số Reynolds, và vai trò của `buoyancy`/`viscosity` trong việc tạo $Ra_{eff}$.

**Câu 7 (13 điểm) — Thống kê và tự tổ chức tới hạn (`ising`, `sandpile`).**
1. Trong `ising`, chạy preset `ferromagnetic` ($T=1.2$) rồi dùng cuộn chuột tăng dần `temperature` tới `2.269` và `4.5`. Ghi lại `|Magnetization|`, `Energy / spin`, `Domain walls` tại ba nhiệt độ.
2. Trong `sandpile`, chạy preset `random_rain`, quan sát `Last Avalanche` và `Mean Avalanche`; chuyển `Pattern Mode` sang `topples` ở preset `central_point`.
- **Yêu cầu:** Vẽ sơ đồ xu hướng $|m|(T)$ và giải thích phân bố avalanche dạng lũy thừa (tự tổ chức tới hạn) khác gì với chuyển pha cân bằng Ising.

**Câu 8 (13 điểm) — Dao động phi tuyến FPU (`fpu_chain`).**
1. Chọn preset `recurrence` ($\alpha=0.25, \beta=0.15$), chạy và theo dõi `Recurrence` theo `Steps`; xác định khoảng thời gian để `Recurrence` giảm sâu rồi quay lại gần $1.0$.
2. Giảm `alpha = 0.0`, `beta = 0.0` và so sánh với `alpha_chain`/`beta_chain`.
- **Yêu cầu:** Giải thích hiện tượng tái diễn Fermi và sự khác biệt đối xứng giữa lò xo bậc hai ($\alpha$, bất đối xứng nén–giãn) và bậc bốn ($\beta$, đối xứng $q \mapsto -q$).

### Phần III. Câu hỏi nâng cao/mở rộng (2 câu, 30 điểm)

**Câu 9 (15 điểm).** Trong `fluid` (preset `plume`), hãy thiết kế thí nghiệm thay đổi `buoyancy` từ `0.005` lên `0.04` và `omega` từ `1.80` xuống `1.20`. Dự đoán và giải thích sự chuyển biến từ plume tầng (laminar) sang vỡ vụn rối/mushrooming; chỉ rõ chỉ số nào (`Reynolds Re`, `Max Speed`, `Total Dye`) cần theo dõi.

**Câu 10 (15 điểm).** Thảo luận giới hạn mô hình của `ising` (lưới $96 \times 96$, cập nhật Metropolis) và `sandpile` (biên mở, luật đổ $z \ge th$). Vì sao sai lệch hữu hạn kích thước làm chuyển pha Ising trở nên "trơn" hơn lý thuyết nhiệt động lực học, và vì sao định luật bảo toàn hạt cát phải viết là `grains_added = sum(grid) + lost_grains`?

---

## ĐÁP ÁN ĐỀ A

**Câu 1.** Symplectic (leapfrog/Velocity Verlet) bảo toàn cấu trúc symplectic nên năng lượng dao động biên độ nhỏ quanh $E_0$, không trôi tuyến tính theo thời gian; RK4 chính xác cao cục bộ ($O(dt^4)$) nhưng không symplectic, năng lượng có thể trôi dần (đặc biệt khi damping nhỏ hoặc $dt$ lớn). Ở `nbody` preset `figure_eight`, `dt = 0.004`, `softening = 0.1` giữ `Energy Drift` dưới ~2%; ở `fpu_chain` `recurrence`, Velocity Verlet với $h \le 0.015$ và `damping = 0` giữ `Energy Drift` rất nhỏ.

**Câu 2.** $\lambda = \lim_{t\to\infty} \frac{1}{t}\ln\frac{\|\delta\mathbf{x}(t)\|}{\|\delta\mathbf{x}(0)\|}$; $\lambda > 0$ báo hiệu hỗn loạn (ly tán theo hàm mũ). Trong `lorenz`, code tích phân song song trạng thái $p$ và vector tiếp tuyến $v$ qua Jacobian $J(p)v$ bằng RK4, chuẩn hóa $v$ mỗi bước và cộng $\ln|v|$ để ước lượng $\lambda$ kiểu Benettin.

**Câu 3.** $Nu = \overline{(T_{bottom}-T_{top})/\Delta x}$ (chuẩn hóa theo thông lượng dẫn thuần): khi chỉ dẫn nhiệt, $Nu \approx 1$. Khi $Ra > Ra_c \approx 1708$, bất ổn định nổi–chìm sinh cuộn đối lưu, tải nhiệt tăng nên $Nu > 1$, kèm `Max Speed` và `Kinetic Energy` tăng từ gần 0. Preset `conduction` ($Ra_{eff}=500 < 1708$) vẫn dẫn nhiệt; `rolls` ($Ra=8000$) có cuộn ổn định.

**Câu 4.** Dưới $T_c$: tương tác sắt từ thắng nhiệt, spin định hướng đồng nhất, $|m| \approx 1$, năng lượng/spin thấp, ít domain wall. Trên $T_c$: nhiệt phá trật tự, $|m| \approx 0$, năng lượng/spin cao, domain wall dày đặc. Tại $T_c \approx 2.269$ (với $J=1, H=0$), hệ có thăng giáng mạnh, cụm phân bố theo luật lũy thừa; trên lưới hữu hạn $96\times 96$ chuyển pha bị làm trơn.

**Câu 5.** Với nhiễu ban đầu $10^{-4}$, hai quỹ đạo gần như trùng nhau vài giây đầu rồi tách rõ trong khoảng $t \approx 5\text{–}10\text{ s}$ (tùy tham số); `Lyapunov λ` dương (cỡ vài $s^{-1}$). Khi `damping = 1.0`, ma sát làm `Total Energy` giảm nên `Energy Drift` âm. Khi `sensitivity_ghosts = 0`, không có ghost để so sánh nên `Max Divergence` là `—`.

**Câu 6.** Với LBM D2Q9, $\nu = (1/\omega - 1/2)/3$; `omega` giảm làm $\nu$ tăng, `Reynolds Re = 0.1 ny / nu` giảm. Khi Re thấp dưới ngưỡng bất ổn định, dòng sau trụ tròn trở lại dừng, vortex shedding biến mất (thường ở `omega` thấp, gần `0.6–0.8`, tùy `ny`). Trong `rayleigh_benard`, $Ra_{eff} = \max(Ra \cdot buoyancy, 100)$ điều khiển $\nu, \kappa$: `conduction` có $Nu \approx 1$, động năng ~0; `rolls` có $Nu > 1$, `Max Speed` và `Kinetic Energy` tăng rõ.

**Câu 7.** `|Magnetization|` giảm từ $\approx 1$ ($T=1.2$) qua giá trị trung gian/thăng giáng lớn ($T=2.269$) xuống $\approx 0$ ($T=4.5$); `Energy / spin` tăng (ít âm hơn), `Domain walls` tăng từ vài % lên ~50%. Sandpile tự tổ chức tới trạng thái tới hạn không cần tinh chỉnh $T$: đa số hạt gây avalanche nhỏ nhưng hiếm khi có avalanche lớn phủ toàn hệ, phân bố kiểu lũy thừa, khác chuyển pha cân bằng có nhiệt độ tới hạn xác định.

**Câu 8.** `Recurrence` là cosine $\langle q, q_0\rangle/(\|q\|\|q_0\|)$: ban đầu $1$, giảm gần 0 khi năng lượng chảy sang nhiều mode, rồi quay lại gần $1$ sau một chu kỳ tái diễn (phụ thuộc $\alpha,\beta$). Khi $\alpha=\beta=0$, hệ tuyến hòa, mode cơ bản dao động tuần hoàn vĩnh viễn, `Recurrence` dao động quanh 1. $\alpha>0$ tạo hài chẵn, bất đối xứng; $\beta>0$ giữ đối xứng $q \mapsto -q$, tạo hài lẻ và soliton khi biên độ lớn.

**Câu 9.** Tăng `buoyancy` làm lực nổi mạnh hơn, plume tăng tốc (`Max Speed` tăng); giảm `omega` làm giảm độ nhớt (tăng Re), khuếch tán số ít hơn, đầu plume cuộn thành nấm và vỡ vụn rối. `Total Dye` tăng theo thời gian (nguồn liên tục), `Reynolds Re` tăng khi $\nu$ giảm. Ở `buoyancy = 0.005` plume mỏng, ổn định; ở `0.04` + `omega` thấp dòng chảy bất ổn định mạnh.

**Câu 10.** Lưới hữu hạn $96\times 96$ giới hạn độ dài tương quan $\xi$, làm đỉnh nhiệt dung và độ nhạy $|m|$ quanh $T_c$ bị mở rộng thành đường cong trơn thay vì nhảy bậc ở nhiệt động lực học. Với `sandpile` biên mở, mỗi lần đổ mất 4 hạt cho láng giềng nhưng hạt ở biên có thể rơi ra ngoài; nếu `threshold > 4` còn mất thêm `th - 4` hạt mỗi lần đổ. Vì vậy bảo toàn đúng phải kể phần mất: `grains_added = sum(grid) + lost_grains`, không phải `sum + 4*topples` như trên lưới kín vô hạn.

---

## ĐỀ B — Lượng tử, Sinh học, Thiên văn và Đi bộ lượng tử

### Phần I. Câu hỏi khái niệm (4 câu, 20 điểm)

**Câu 1 (5 điểm).** Trình bày phương pháp split-step Fourier giải phương trình Schrödinger phụ thuộc thời gian trong `quantum` và `gpe`. Vì sao phương pháp này bảo toàn chuẩn $\|\psi\|^2 = 1$ (khi không có tiêu tán)?

**Câu 2 (5 điểm).** So sánh lan truyền trong bước đi lượng tử rời rạc (`quantum_walk`) và bước đi ngẫu nhiên cổ điển: $\sigma(t) \propto t$ (ballistic) so với $\sigma(t) \propto \sqrt{t}$ (khuếch tán). Vai trò của pha đồng xu $C(\theta)$ và hiện tượng khử kết hợp (`decoherence`).

**Câu 3 (5 điểm).** Giải thích cơ chế hình thành mạng lưới của nấm nhầy Physarum (`physarum`): phản hồi dương giữa di chuyển, tiết pheromone, cảm nhận ba điểm (`sensor_offset`, `sensor_angle_deg`) và khuếch tán–suy giảm (`diffusion_rate`, `decay_rate`).

**Câu 4 (5 điểm).** Nêu sự khác biệt giữa xấp xỉ thấu kính mỏng trong `blackhole` (`b_crit = (3√3/2)Rs`, `α = 4Rs/b`, `r_ein = 2√Rs`) với mô phỏng N-body Newton (`nbody`, `orbital3d`). Vì sao bán kính bóng tối tỉ lệ tuyến tính với khối lượng còn bán kính vòng Einstein tỉ lệ $\sqrt{R_s}$?

### Phần II. Bài tập ứng dụng Aether (4 câu, 50 điểm)

**Câu 5 (12 điểm) — Gói sóng lượng tử (`quantum`, `gpe`).**
1. Trong `quantum`, chọn preset `free_packet` (`hbar = 0.5`, `mass = 1.0`, `kx = 3.0`). Theo dõi `Centroid` và `Width σ` theo thời gian; kiểm chứng tốc độ nhóm $v_x = \hbar k_x / m = 1.5$.
2. Chuyển sang preset `barrier` ($V_0 = 3$) và tăng `barrier_height` lên `8`. Quan sát `Energy ⟨H⟩` và phần truyền qua/rạng phản xạ.
3. Trong `gpe`, chạy preset `vortex_lattice` (`g = 80`, `vortex_count = 4`), chuyển `view_mode` giữa `density` và `phase`, rồi tăng `nonlinearity` lên `160`.
- **Yêu cầu:** Giải thích vì sao `Width σ` tăng khi gói tự do lan, điều kiện xuyên hầm khi $\langle H\rangle < V_0$, và vì sao lõi xoáy có điểm kỳ dị pha quấn $2\pi$.

**Câu 6 (12 điểm) — Đi bộ lượng tử và dao động (`quantum_walk`, `fpu_chain`).**
1. Trong `quantum_walk`, chạy preset `hadamard_ballistic`, ghi `Spread (σ)` tại các mốc `Steps ≈ 10, 20, 40`; sau đó chuyển sang `decoherent` (`decoherence = 0.12`) và lặp lại. So sánh quy luật tăng của $\sigma$.
2. Thử preset `localized` (`coin_angle = 0.001`) và `grover_coin` (`coin_angle ≈ 1.539`); quan sát `Mean Position`, `Peak Probability`, `Inverse IPR`.
- **Yêu cầu:** Chứng minh xu hướng $\sigma \propto t$ khi `decoherence = 0` và tiến gần $\sqrt{t}$ khi khử kết hợp mạnh; giải thích vì sao `localized` giữ hạt gần chỗ cũ.

**Câu 7 (13 điểm) — Nấm nhầy Physarum (`physarum`).**
1. Chạy preset `network` (mặc định), thử lần lượt `diffusion_rate = 0.0`, `0.5`, `1.0` và `decay_rate = 0.01` so với `0.15`; ghi lại `Total Trail Mass` và `Heading Entropy`.
2. Chạy `aggregation` và `swirl`, so sánh `Heading Entropy` theo thời gian.
3. Chạy `maze` (`sensor_offset = 14`), giữ chuột phải cắt ngang một đường mòn đang hình thành.
- **Yêu cầu:** Giải thích khi nào mạng giữ nét mảnh hoặc bị nhòe/đứt, vì sao `maze` cần `sensor_offset` lớn hơn `aggregation`, và hiện tượng đàn tự mọc lại đường vòng sau khi bị cắt.

**Câu 8 (13 điểm) — Thiên văn và hấp dẫn (`nbody`, `orbital3d`, `blackhole`).**
1. Trong `nbody`, chạy `figure_eight` với `dt = 0.004`, `softening = 0.1`; sau đó tăng `dt = 0.02` và giảm `softening = 0.01`. Ghi nhận `Energy Drift` và mô tả quỹ đạo.
2. Trong `orbital3d`, chạy `solar_system_3d` ở `dt = 0.0005` rồi `dt = 0.02`, `time_scale = 4.0`; so sánh `Energy Drift %`.
3. Trong `blackhole`, chạy preset `einstein_ring` (`mass = 1.6`), rồi tăng `mass` lên `2.2`; quan sát `Lensing Deflection` và `Shadow Radius`.
- **Yêu cầu:** Liên hệ sai số tích phân với độ trôi năng lượng; giải thích quan hệ $b_{crit} = (3\sqrt{3}/2)R_s$ và `Lensing Deflection` $\approx 32{,}1^\circ \times mass$.

### Phần III. Câu hỏi nâng cao/mở rộng (2 câu, 30 điểm)

**Câu 9 (15 điểm).** Trong `quantum_walk`, hãy thiết kế khảo sát quét `decoherence` từ `0.0` đến `0.3` (các mức `0.02, 0.06, 0.12, 0.25`) ở `coin_angle = 0.785`. Dự đoán và giải thích sự thay đổi của `Spread (σ)`, `Peak Probability`, `Inverse IPR`, `Entropy`; xác định ngưỡng gần đúng nơi vân giao thoa biến mất.

**Câu 10 (15 điểm).** So sánh mô hình `gpe` (lưới $64\times 64$, `dissipation` toàn cục nhân $e^{-\gamma dt}$) với `quantum` (split-step FFT $128\times 128$, biên tuần hoàn). Phân tích giới hạn của mỗi mô hình (lưới thô, biên tuần hoàn, tiêu tán nhân tạo, cấy xoáy thủ công `tanh(r/ξ)e^{icθ}`) và đề xuất một cải tiến cụ thể cho một trong hai mô phỏng.

---

## ĐÁP ÁN ĐỀ B

**Câu 1.** Strang splitting tách toán tử tiến hóa thành nửa bước động năng (chéo trong không gian Fourier) – bước thế năng – nửa bước động năng. Trong không gian Fourier, bước động năng nhân $\exp(-i\frac{\hbar k^2}{2m}dt)$, là toán tử unita (mô đun 1); bước thế năng nhân pha $\exp(-iVdt/\hbar)$ cũng unita. Tích các toán tử unita bảo toàn chuẩn $\|\psi\|^2$ (sai khác nhỏ kiểu làm tròn số, `< 1e-4`), khi `dissipation = 0`; trong `gpe`, `dissipation > 0` nhân thêm $e^{-\gamma dt}$ làm chuẩn giảm dần.

**Câu 2.** Bước đi cổ điển: các bước ngẫu nhiên không tương quan, phương sai tăng tuyến tính $\sigma^2 \propto t \Rightarrow \sigma \propto \sqrt{t}$. Bước đi lượng tử: biên độ đường đi giao thoa với nhau qua toán tử đồng xu unita $C(\theta)$ rồi dịch chuyển $S$; giao thoa lượng tử tạo hai front lan với vận tốc gần hằng số nên $\sigma \propto t$. Khử kết hợp thêm pha ngẫu nhiên mỗi bước, phá tương quan pha, làm mất giao thoa và quay về khuếch tán $\propto \sqrt{t}$.

**Câu 3.** Mỗi tác nhân cảm nhận trường pheromone $\Phi$ tại 3 điểm (trước, trái, phải) cách `sensor_offset`; nếu trái/phải mạnh hơn thì quay $\pm\Delta\theta$ (`turn_angle_deg`), nếu bằng nhau thì xoay ngẫu nhiên nhỏ. Sau khi tiến `move_speed` ô, tác nhân cộng `deposit_amount` vào ô đích. Trường được khuếch tán bằng hạt nhân 3×3 với `diffusion_rate` và suy giảm theo `decay_rate`. Phản hồi dương "đi theo vệt mạnh → củng cố vệt" hình thành các đường mòn mạng lưới; khuếch tán quá cao hoặc suy giảm quá lớn làm vệt không kịp củng cố.

**Câu 4.** `blackhole` dùng xấp xỉ thấu kính mỏng Schwarzschild từng pixel (không tích phân trắc địa), còn `nbody`/`orbital3d` tích phân lực Newton có làm mềm Plummer bằng leapfrog. Trong đơn vị chuẩn hóa `rs = 0.14·mass`; `b_crit = (3√3/2)Rs ≈ 2.598 Rs` nên `Shadow Radius` tỉ lệ tuyến tính với `mass`; `r_ein = 2√Rs` (từ $\theta_E = \sqrt{4R_s/D}$ với $D=1$) nên tỉ lệ $\sqrt{mass}$. `Lensing Deflection` = $4rs$ rad đổi sang độ $\approx 32{,}1^\circ \times mass$.

**Câu 5.** Trong `free_packet`, centroid di chuyển với $v_x = \hbar k_x/m = 0.5\times 3.0/1.0 = 1.5$ đơn vị/đơn vị thời gian; gói Gauss lan theo $\sigma(t) = \sigma_0\sqrt{1+(\hbar t/(2m\sigma_0^2))^2}$ nên `Width σ` tăng. Ở `barrier`, khi `Energy ⟨H⟩ < V_0` vẫn có một phần biên độ truyền qua do hiệu ứng xuyên hầm (hàm sóng suy giảm theo hàm mũ trong rào), phần còn lại phản xạ; tăng $V_0$ làm truyền qua giảm. Trong `gpe`, xoáy có `phase` quấn $2\pi$ quanh lõi (điểm kỳ dị pha), `density` có lỗ tối tại lõi; tăng `g` làm lõi xoáy nở rộng vì tương tác đẩy mạnh hơn.

**Câu 6.** Với `hadamard_ballistic`, $\sigma$ tăng gần tuyến tính theo `Steps` (ballistic). Với `decoherent`, pha ngẫu nhiên phá giao thoa, $\sigma$ tăng chậm dần theo $\sqrt{t}$ và phân bố gần Gauss. Ở `localized` ($\theta=0.001$), $C(\theta) \approx \sigma_z$ nên hạt gần như giữ nguyên vị trí, $\sigma$ rất nhỏ, `Peak Probability` cao, `Inverse IPR ≈ 1`. Ở `grover_coin` ($\theta \approx \pi/2$), `Mean Position` lệch một phía, `Spread (σ)` tăng nhanh nhưng bất đối xứng.

**Câu 7.** Ở `diffusion_rate = 0.0`, vệt không lan sang ô lân cận, mạng rời rạc/nhòe ít; `diffusion_rate = 1.0` làm vệt nhòe mạnh, khó giữ nét mảnh; `decay_rate = 0.15` xóa vệt nhanh nên mạng đứt, `Total Trail Mass` thấp. `aggregation` tụ về tâm nên `Heading Entropy` giảm nhanh; `swirl` tạo vành xoáy có trật tự nên entropy giảm ở mức trung bình. `maze` cần `sensor_offset = 14` để tác nhân cảm nhận được mồi ở xa và bắc cầu qua lưới rộng; khi cắt bằng chuột phải, các vệt xung quanh vẫn còn nên đàn có thể tìm đường vòng mới.

**Câu 8.** Ở `figure_eight`, `dt = 0.004`, `softening = 0.1` giữ `Energy Drift` nhỏ (< ~2%) và quỹ đạo số 8 lặp lại đẹp; tăng `dt = 0.02` hoặc giảm `softening = 0.01` làm sai số tích phân và tiếp cận gần tăng, quỹ đạo vỡ và `Energy Drift` tăng. Trong `orbital3d`, `dt = 0.0005` cho `Energy Drift %` gần 0; `dt = 0.02`, `time_scale = 4.0` làm bước hiệu dụng lớn, drift tăng mạnh và quỹ đạo méo/văng ra. Trong `blackhole`, `Lensing Deflection` tỉ lệ tuyến tính với `mass` (~32,1° × mass), `Shadow Radius = b_crit · camera_zoom · (rh/2)` tăng theo `mass`; vòng Einstein nằm ngoài mép bóng tối vì $b_{crit} \propto R_s$ còn $r_{ein} \propto \sqrt{R_s}$.

**Câu 9.** Khi `decoherence` tăng từ 0 lên 0.3: `Spread (σ)` chuyển từ tăng tuyến tính ($\propto t$) sang chậm dần ($\propto \sqrt{t}$); `Peak Probability` giảm (phân bố loe rộng hơn nhưng ít đỉnh nhọn hơn); `Inverse IPR` tăng (nhiều vị trí hiệu dụng hơn) nhưng tốc độ tăng chậm dần khi mất giao thoa; `Entropy` tăng nhanh rồi bão hòa. Vân giao thoa bắt đầu mờ rõ ở mức `decoherence` khoảng `0.06–0.12`, gần như biến mất hoàn toàn ở `0.12–0.25` (tùy `Steps`).

**Câu 10.** `gpe` dùng lưới thô $64\times 64$ trên miền tuần hoàn $16\times 16$ ($dx = 0.25$), sai phân hữu hạn + split-step FFT, `dissipation` là nhân biên độ toàn cục $e^{-\gamma dt}$ làm giảm cả chuẩn chứ không phải nhiệt độ hữu hạn; cấy xoáy bằng $\tanh(r/\xi)e^{ic\theta}$ không hoàn toàn là nghiệm cân bằng nên gây dao động bức xạ ban đầu; `vortex_count` trong `quantum_turbulence` không được dùng (cố định 6 cặp xoáy). `quantum` dùng lưới $128\times 128$ trên $[-4,4]^2$, biên tuần hoàn nên gói nhanh cuộn vòng thay vì bị hấp thụ; thêm gói bằng chuột không chuẩn hóa lại nên `Norm` tăng. Cải tiến gợi ý: thay `dissipation` toàn cục bằng bẫy hấp thụ biên (sponge layer) hoặc thuật toán hạ nhiệt kiểu imaginary-time / phép chiếu năng lượng; với `quantum`, thêm biên hấp thụ PML để tránh cuộn vòng tuần hoàn.
