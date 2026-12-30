# Vật liệu & Vật lý thống kê: Từ Spin đến Tinh thể và Cơ học

## 1. Giới thiệu & mục tiêu học tập

Chuỗi mô phỏng **Vật lý thống kê**, **Mẫu hình** và **Cơ học vật liệu** trong Aether cho phép quan sát trực tiếp cách các quy luật vi mô đơn giản sinh ra trật tự vĩ mô: chuyển pha từ tính, nóng chảy và kết tinh, khuếch tán Brown, phân tách pha, tinh thể giả bán tuần hoàn, tự tổ chức tới hạn, cũng như mất ổn định đàn hồi và động lực học quay 3D.

Sau khi hoàn thành hướng dẫn này, anh sẽ:
- Nhận diện và đo đạc **chuyển pha** qua các đại lượng nhiệt động (`Cv`, `χ`, `Binder U4`, từ hóa, `g(r)`).
- Phân biệt **khuếch tán chuẩn**, **chuyển động có trôi/bẫy**, và **phân tách pha – thô hóa**.
- Hiểu cơ chế hình thành **tinh thể tuần hoàn** và **tinh thể giả (quasicrystal)**.
- Liên hệ **tự tổ chức tới hạn (SOC)**, **ngưỡng thấm**, **mất ổn định Euler** và **hiệu ứng Dzhanibekov**.

---

## 2. Chuẩn bị & giao diện tiếng Việt

- Mở giao diện Aether trên trình duyệt và bật tiếng Việt qua nút **Chuyển sang Tiếng Việt** (hoặc biểu tượng ngôn ngữ ở thanh trên).
- **Bảng Mô phỏng (trái):** dùng thanh lọc để tìm nhanh theo tên hoặc lọc theo lĩnh vực **Vật lý thống kê**, **Thống kê**, **Mẫu hình**, **Cơ học**. Gắn dấu sao (`★` hoặc phím `S`) cho các mô phỏng hay dùng.
- **Bảng Điều khiển (phải):**
  - **Cấu hình mẫu:** chọn preset dựng sẵn để bắt đầu nhanh.
  - **Tham số:** kéo thanh trượt, bật/tắt công tắc hoặc đổi danh sách thả xuống; nhiều mô phỏng còn hỗ trợ kéo chuột trực tiếp trên khung vẽ.
  - **Bảng màu:** đổi bảng màu trường (`copper`, `viridis`…) để làm rõ biên giới pha hoặc đỉnh nhiễu xạ.
  - **Đo lường:** bảng chỉ số tức thời và đồ thị lịch sử theo thời gian.
- **Panel Hiện tượng & Giải thích:** nằm dưới khu vực hiển thị, tự động hiển thị mô tả tiếng Việt về hiện tượng và cơ chế vật lý của mô phỏng đang chọn; nên đọc panel này trước khi chỉnh tham số.
- **Thanh điều khiển mô phỏng:** **Chạy / Tạm dừng (`Space`)**, **Đặt lại (`R`)**, **Tiến một bước (`.`)**, **Toàn màn hình (`F`)**. Nhóm xuất dữ liệu cho phép sao chép URL trạng thái và đổi hạt giống ngẫu nhiên.

---

## 3. Các bài hướng dẫn từng bước

### Bài 1 — Chuyển pha từ tính: Ising 2D và 3D (`ising`, `ising_3d`)

1. **Chọn mô phỏng & preset:** mở **Mô hình Ising** (`ising`), chọn lần lượt `critical` (Điểm tới hạn `Tc = 2.269`, Checkerboard) và `paramagnetic` (Thuận từ, `T = 4.5`). Sau đó mở **Mô Hình Ising 3D** (`ising_3d`) và chọn `critical` (`T = 4.5`) rồi `quench` (Quench nhiệt).
2. **Điều chỉnh tham số:**
   - Ở `ising`: đặt `temperature = 2.269`, `coupling = 1.0`, `field = 0.0`, `sweep_speed = 4`–`8`, bật `Domain Walls`. Hạ `temperature` dần qua `2.1 → 1.8 → 1.2` (có thể cuộn chuột trên canvas để chỉnh ±0.1).
   - Thử đổi `dynamics_mode` giữa **Checkerboard**, **Metropolis**, **Kawasaki** (bảo toàn tổng spin) và **Wolff Cluster** (chọn preset `wolff_critical`). Thử thêm `disorder = 0.7` (`spin_glass`).
   - Ở `ising_3d`: lưới lập phương `10×10×10` có `Tc ≈ 4.51 J`; chỉnh `sweeps = 4`–`8`, `time_scale = 1.0`–`2.0`, thử `field` từ `-2` đến `+2`.
3. **Quan sát hiện tượng:** dưới `Tc`, các miền spin cùng chiều (màu đồng ở 3D) lớn dần và vách domain (vạch xanh ngọc ở 2D) co lại; tại `Tc` xuất hiện đám thăng giáng nhiều thang kích thước; trên `Tc` hệ mất trật tự, `|Magnetization|` về gần `0`, `Domain walls` tăng mạnh. Ở `ising`, `Specific Heat Cv`, `Susceptibility chi` vọt lên gần `Tc` còn `Binder U4` chuyển từ `~2/3` (trật tự) xuống `~0` (mất trật tự).
4. **Giải thích cơ chế:** năng lượng `E = −Σ J_ij s_i s_j − H Σ s_i`; mỗi bước lật spin được chấp nhận theo xác suất `min(1, exp(−ΔE/T))`. `Kawasaki` đổi chỗ cặp spin khác dấu nên giữ nguyên tổng từ hóa, còn `Wolff` lật cả cụm spin liên kết giúp thoát chậm trễ gần `Tc`. Ở 3D, mỗi spin có 6 láng giềng nên liên kết mạnh hơn và `Tc` cao hơn đáng kể so với 2D (`4.51` so với `2.269`).
5. **Câu hỏi:** Vì sao `Cv` và `χ` đạt đỉnh quanh `Tc`? Khi chuyển sang `Kawasaki`, tại sao `Magnetization` gần như không đổi dù các miền vẫn tách pha? Ở preset `quench` của 3D, nhiệt độ giảm mượt từ `7.0` xuống `1.5` trong 240 khung — vì sao các miền tạo thành chậm hơn so với hạ nhiệt tức thời?

### Bài 2 — Khí, lỏng, tinh thể & Maxwell–Boltzmann (`molecular_dynamics`, `hard_disks`)

1. **Chọn mô phỏng & preset:** mở **Động lực học phân tử Lennard-Jones** (`molecular_dynamics`), lần lượt chọn `gas` (`ρ = 0.08`, `T = 1.8`), `liquid` (`ρ = 0.72`, `T = 0.9`), `crystal` (`ρ = 0.85`, `T = 0.15`, mạng lục giác), `coexistence` (`ρ = 0.45`, `T = 0.75`) và `cluster_collapse` (`ρ = 0.12`, `T = 0.25`). Tiếp theo mở **Động lực học phân tử đĩa cứng** (`hard_disks`) và thử `piston` (Nén bằng pít-tông), `heating` (`T = 2.8`), `lorentz` (Khí Lorentz).
2. **Điều chỉnh tham số:**
   - Ở `molecular_dynamics`: giữ `thermostat = Berendsen`, bật `show_gr`, `cutoff = 2.5`, `dt = 0.004`; tăng dần `temperature` từ `0.15` lên `0.5 → 1.5` trên preset `crystal`. Thử đổi `thermostat` sang `Langevin` hoặc `None` (bảo toàn năng lượng) và giảm `dt` xuống `0.001`.
   - Ở `hard_disks`: thử `particle_count = 120`, `radius = 0.018`, bật `show_mb_curve`, tăng `temperature` từ `0.5` lên `3.0`; quan sát đỉnh phân bố tốc độ dịch sang phải.
3. **Quan sát hiện tượng:** ở `molecular_dynamics`, khí có `g(r)` gần phẳng mức `1`; lỏng và tinh thể cho các đỉnh sắc nét (đỉnh đầu gần `r ≈ 1`); nóng chảy làm các đỉnh `g(r)` nhòe dần. `Total Energy` gần như phẳng khi `thermostat = None` và `dt` nhỏ, còn `Pressure` tăng theo nhiệt độ/mật độ. Ở `hard_disks`, biểu đồ tốc độ tiến sát đường Maxwell–Boltzmann 2D; ở `piston`, pít-tông dao động làm `Pressure` và `Collisions` biến thiên rõ rệt.
4. **Giải thích cơ chế:** hạt tương tác qua thế Lennard-Jones `U(r) = 4ε[(σ/r)^12 − (σ/r)^6]`, tích phân bằng velocity-Verlet trên hộp tuần hoàn. `g(r)` đo mật độ cặp hạt theo khoảng cách chuẩn hóa theo mật độ lý tưởng. Ở `hard_disks`, va chạm đàn hồi cùng khối lượng trao đổi vận tốc pháp tuyến, bảo toàn động lượng và động năng, cho phân bố `f(v) = (v/T) e^(−v²/2T)` với `T = ⟨v²⟩/2`.
5. **Câu hỏi:** Vì sao `g(r)` vẫn có đỉnh thứ hai, thứ ba dù chất lỏng không còn trật tự tinh thể? Khi tắt bộ điều nhiệt (`None`), giảm `dt` ảnh hưởng thế nào đến độ trôi của `Total Energy`? Vì sao mẫu số `(v/T)` khác với phân bố Maxwell–Boltzmann 3D?

### Bài 3 — Khuếch tán & thống kê ngẫu nhiên (`brownian`, `galton`)

1. **Chọn mô phỏng & preset:** mở **Chuyển động Brown & Langevin** (`brownian`), bắt đầu với `free_diffusion` (`T = 6.0`, `γ = 0.6`), rồi chuyển sang `optical_trap` (`k = 3.5`), `drift_flow` (`drift_x = 30`), `active_matter` (`active_speed = 55`) và `colloid_mix`. Sau đó mở **Bàn Galton & Monte Carlo** (`galton`) và thử `fair`, `biased` (`bias = 0.68`), `wide` (`16` hàng) và `monte_carlo_pi`.
2. **Điều chỉnh tham số:**
   - Ở `brownian`: đặt `particle_count = 150`, `trail_length = 50`, `dt = 0.016`; thử tăng `temperature` lên `12.0` hoặc `drag` lên `2.0`; bật `trap_strength = 3.0`; thử kéo chuột để tạo xoáy hút hạt về phía con trỏ.
   - Ở `galton`: chọn `mode = galton`, đặt `rows = 10`, `balls_per_frame = 12`, `bias = 0.5`, bật `show_curve`; sau đó đổi `bias = 0.68` hoặc chuyển `mode = monte_carlo_pi` và giữ chuột để bơm thêm điểm.
3. **Quan sát hiện tượng:** ở `brownian`, đồ thị nhỏ góc trên phải vẽ `MSD(t)` bám sát đường lý thuyết `4Dt` (`D = kT/γ`) khi không có bẫy/trôi/active; bật bẫy quang học làm đám hạt co quanh tâm và `MSD` bão hòa; chế độ `active_matter` chuyển sang màu xanh ngọc và có chuyển động tự đẩy có hướng. Ở `galton`, cột biểu đồ xếp thành phân bố nhị thức tiến gần đường chuẩn; `Chi² Error` giảm khi số bi tăng, còn `bias > 0.5` làm đỉnh dịch phải.
4. **Giải thích cơ chế:** phương trình Langevin quá giảm `dx = (v_drift − (k/γ)x + v_active)dt + √(2kT/γ) dW` cân bằng giữa lực trôi/cản và nhiễu nhiệt Gauss, cho `MSD(t) = 4Dt` trong 2D. Ở Galton, mỗi viên bi thực hiện `n` phép thử Bernoulli với xác suất lệch phải `p = bias`, tạo `B(k) = C(n,k)p^k(1−p)^(n−k)` hội tụ về Gauss. Ở chế độ Monte Carlo Pi, tỉ lệ điểm rơi trong đường tròn trên hình vuông `[-1,1]²` xấp xỉ `π/4`.
5. **Câu hỏi:** Tại sao tăng `temperature` gấp đôi và giảm `drag` một nửa đều làm `MSD` tăng? Vì sao `MSD(t)` bão hòa khi bật `trap_strength`? Với cùng số bi, vì sao `Chi² Error` dao động quanh `1` thay vì bằng đúng `0`?

### Bài 4 — Tách pha, tinh thể giả, thác lở & thấm (`cahn_hilliard`, `quasicrystal`, `sandpile`, `percolation`)

1. **Chọn mô phỏng & preset:**
   - **Phân tách pha Cahn–Hilliard** (`cahn_hilliard`): chọn `spinodal`, `droplets`, `bicontinuous`, `coarsening` và `wetting`.
   - **Quasicrystal & Nhiễu xạ** (`quasicrystal`): chọn `five_fold`, `ten_fold`, `diffraction` (Đỉnh nhiễu xạ).
   - **Đống cát Abel** (`sandpile`): chọn `avalanche` (xả ngẫu nhiên) và `inverted_hole`.
   - **Thấm & cụm liên kết** (`percolation`): chọn `random_site` (`p = 0.5927`), `spanning` (`p = 0.68`), `invasion` và `lattice` (Bond).
2. **Điều chỉnh tham số:**
   - `cahn_hilliard`: giữ `view_mode = c`, `time_scale = 1.0`; tăng `kappa` từ `1.0` lên `2.0`–`3.0` hoặc `mobility` lên `2.0`; đổi sang `view_mode = mu` để xem thế hóa học; kéo chuột trái/phải để vẽ/xóa pha.
   - `quasicrystal`: đặt `fold = 5`, `wave_number = 6.0`, `resolution = 128`, đổi `mode` giữa **Không gian thực** và **Nhiễu xạ (FFT)**; kéo `phason` từ `0` lên `3.14` hoặc kéo chuột trên canvas.
   - `sandpile`: thử `threshold = 4` so với `6`, `add_rate = 12`–`32`, đổi `pattern_mode` giữa **Final Height** và **Topple Count**, bật `Avalanche Highlight`.
   - `percolation`: quét `occupancy` qua `0.55 → 0.5927 → 0.65` ở `mode = site`; thử `mode = invasion` với `growth_rate = 4.0` và theo dõi thanh vạch xanh/đỏ dưới lưới.
3. **Quan sát hiện tượng:** `cahn_hilliard` tạo vân sáng/tối xen kẽ rồi thô hóa — `Free Energy` giảm đơn điệu, `Domain Count` và `Interface Length` giảm dần khi các miền hợp nhất; `Mean Composition` bảo toàn trừ khi vẽ bằng chuột. `quasicrystal` cho đối xứng quay bậc `n` (5, 7, 8, 10 tia) không tuần hoàn, còn ảnh FFT xuất hiện các đỉnh Bragg sắc nét với `Contrast` tăng và `Entropy` giảm. `sandpile` duy trì trạng thái tới hạn với các thác lở cục bộ, `Last Avalanche` và `Mean Avalanche` nhảy bậc. `percolation` chuyển từ nhiều cụm nhỏ sang một cụm khổng lồ xuyên biên (màu vàng) đúng quanh `p_c ≈ 0.5927`, khiến `Order Parameter` bật tăng.
4. **Giải thích cơ chế:** Cahn–Hilliard giải `∂c/∂t = M ∇²μ` với `μ = c³ − c − κ∇²c` bằng sơ đồ bán ẩn Fourier, bảo toàn trung bình `c`. Quasicrystal là tổng `n` sóng phẳng đều góc cộng pha phason theo tỉ lệ vàng `φ`; FFT biến trật tự tầm xa thành đỉnh Bragg rời rạc. Sandpile thực hiện luật lật `z ≥ 4 ⇒ z −= 4`, cộng `1` cho 4 láng giềng — hệ tự kéo về trạng thái tới hạn bất kể khởi đầu. Percolation dùng union-find dán nhãn cụm trên lưới `96×96` và kiểm tra kết nối hai cạnh đối diện.
5. **Câu hỏi:** Vì sao `Mean Composition` gần như bất biến trong Cahn–Hilliard nhưng đổi khi anh vẽ bằng chuột? Tại sao tinh thể thông thường chỉ có đối xứng quay 1, 2, 3, 4, 6 tia còn `quasicrystal` có được 5 hay 7 tia? Ở `sandpile`, tăng `threshold` lên `6` làm hình thái thác lở thay đổi ra sao? Vì sao ở `percolation` chỉ cần thay đổi `p` nhỏ quanh `0.5927` cũng làm cụm lớn nhất nhảy vọt?

### Bài 5 — Cơ học vật liệu & động lực học quay (`elastic_beam`, `rigid_body`)

1. **Chọn mô phỏng & preset:** mở **Elastic Beam Buckling** (`elastic_beam`), thử lần lượt `cantilever_sag` (Cantilever Sag), `buckling_column` (Buckling Column), `bridge_span` (Bridge Span), `driven_oscillator` (Driven Oscillator) và `snap_arch` (Snap Arch). Tiếp theo mở **Động lực học vật rắn** (`rigid_body`) và chọn `dzhanibekov`, `stable_spin`, `precessing_gyro`.
2. **Điều chỉnh tham số:**
   - `elastic_beam`: ở `buckling_column`, tăng `compression` từ `0.0` lên `0.15 → 0.35 → 0.5` với `gravity = 0`, `stiffness = 2.0`, `damping = 0.04`; thử `node_count = 24`–`48`, `drive_amp = 18`, `drive_freq = 1.2`; kéo chuột để uốn thanh trực tiếp.
   - `rigid_body`: giữ `dzhanibekov` (`I = [1.0, 2.5, 3.5]`, `ω = (0.25, 3.0, 0.05)`), tăng `spin1` lên `1.0`–`1.5` hoặc `damping = 0.05`; thử `precessing_gyro` và tăng `gravity_torque` từ `1.5` lên `3.0`–`5.0`; giữ chuột phải kéo để đẩy thêm vận tốc góc.
3. **Quan sát hiện tượng:** `elastic_beam` cho thấy thanh chịu nén vượt tải Euler bất ổn định và võng ngang mạnh (`Max Deflection`, `End Shortening`, `Mode` tăng lên `≥ 2`), thanh công-xôn võng xuống dưới trọng lực, vòm `snap_arch` bật qua lại. `rigid_body` cho thấy hộp quay quanh trục trung gian `I₂` đột ngột lật `~180°` khi `ω₂` đổi dấu rồi lặp lại, trong khi `Rotational energy` và `Angular momentum L` gần như bảo toàn và `Quat norm error` ở mức `~10⁻¹⁶`.
4. **Giải thích cơ chế:** `elastic_beam` rời rạc hóa thanh đàn hồi (`ρAü = ∂/∂x(EI ∂²u/∂x²) + ρAg`) với lực uốn bậc bốn, ràng buộc chiều dài đoạn không giãn và ma sát nhớt. `rigid_body` tích phân phương trình Euler 3D `I₁ω̇₁ = (I₂−I₃)ω₂ω₃ − γω₁ + τ₁` cùng phương trình quaternion `q̇ = ½ q ⊗ (0, ω)` bằng RK4 bốn bước con. Quay quanh trục quán tính lớn nhất/nhỏ nhất ổn định, còn trục trung gian bất ổn định (hiệu ứng Dzhanibekov).
5. **Câu hỏi:** Với cùng `stiffness`, vì sao tăng `compression` làm thanh đột ngột võng sang bên thay vì nén thẳng? Trong `rigid_body`, vì sao `|ω|` thay đổi khi lật mà năng lượng quay `E` vẫn gần như giữ nguyên? Khi bật `gravity_torque`, `Angular momentum L` có còn bảo toàn không?

---

## 4. Mẹo & lỗi thường gặp

- **Luôn `Đặt lại (R)` hoặc chọn lại preset sau khi đổi tham số khởi tạo.** Ở `ising`, các bộ tích lũy `Cv`, `χ`, `Binder U4` và `Acceptance` chỉ xóa khi reset — kéo `temperature` giữa chừng sẽ trộn dữ liệu nhiều nhiệt độ và làm chỉ số sai lệch. Ở `molecular_dynamics`, đổi `particle_count` hoặc `density` tự khởi tạo lại hệ.
- **Tắt bộ điều nhiệt đúng cách khi kiểm tra bảo toàn năng lượng.** Trong `molecular_dynamics`, chọn `thermostat = None` và giảm `dt` (`0.001`–`0.002`) để `Total Energy` ít trôi; `Berendsen` chỉ là bộ điều khiển vận tốc mục vụ.
- **Đọc đúng đại lượng chính và phạm vi.** Ở `ising`, `Acceptance` với `Wolff` luôn báo `100.0%` do tính cả cụm vào cả hai bộ đếm; ở `quasicrystal`, `Rotational Order` chỉ phản ánh tham số `fold`, còn `Peak Count` phụ thuộc ngưỡng đếm cực đại cục bộ nên nhạy với độ phân giải.
- **Đừng nhầm hiệu ứng hữu hạn với vật lý vô hạn.** Lưới `ising` cố định `96×96` và `ising_3d` là `10×10×10` khiến chuyển pha nhòe và lệch nhẹ so với `Tc` lý thuyết; ở `cahn_hilliard`, lưới `64×64` không phân giải chi tiết dưới vài ô.
- **Tương tác chuột cần chú ý nút trái/phải.** `brownian` và `elastic_beam` phản hồi kéo chuột trái; `cahn_hilliard` kéo trái vẽ pha dương (`c → +1`), kéo phải xóa/vẽ pha âm (`c → −1`); `rigid_body` kéo trái xoay camera, giữ chuột phải kéo mới đẩy vận tốc góc.
- **Nếu chạy chậm hoặc bước bị bỏ qua:** giảm `time_scale` (hoặc `sweep_speed`, `balls_per_frame`) thay vì tăng quá lớn `dt`; ở `molecular_dynamics` mỗi khung giới hạn tối đa 12 bước Verlet.

---

## 5. Liên kết tài liệu liên quan

- [Danh mục mô phỏng tiếng Việt](../sims-vi/README.md)
- **Chuyển pha & nhiệt động:** [ising](../sims-vi/ising.md) · [ising_3d](../sims-vi/ising_3d.md) · [molecular_dynamics](../sims-vi/molecular_dynamics.md) · [hard_disks](../sims-vi/hard_disks.md)
- **Khuếch tán & xác suất:** [brownian](../sims-vi/brownian.md) · [galton](../sims-vi/galton.md)
- **Mẫu hình & tách pha:** [cahn_hilliard](../sims-vi/cahn_hilliard.md) · [quasicrystal](../sims-vi/quasicrystal.md) · [sandpile](../sims-vi/sandpile.md) · [percolation](../sims-vi/percolation.md)
- **Cơ học vật liệu:** [elastic_beam](../sims-vi/elastic_beam.md) · [rigid_body](../sims-vi/rigid_body.md)
