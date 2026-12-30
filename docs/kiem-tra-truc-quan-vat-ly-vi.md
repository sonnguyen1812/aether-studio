# Kiểm tra trực quan vật lý trong trình duyệt (tiếng Việt)

Danh sách kiểm tra thủ công dành cho người dùng trình duyệt: sau khi mở một mô phỏng và chọn preset, quan sát hình ảnh kết hợp bảng Metrics để xác nhận mô hình hành xử đúng vật lý. Các ngưỡng tham chiếu lấy từ `crates/aether-core/tests/physics_validation.rs` và `docs/validation-catalog.md`.

## Nguyên tắc chung khi kiểm tra

- Mọi chỉ số trong bảng Metrics phải hữu hạn (không `NaN`, không `inf`); quỹ đạo/nút/vòng tròn phải nằm gọn trong khung canvas.
- Phân biệt hai đường dựng hình: mô phỏng **trường RGBA** có áp dụng bảng màu và alpha luôn 255; mô phỏng **DrawList** bỏ qua bảng màu, vẽ đoạn thẳng/hình tròn trực tiếp trên nền tối.
- Ghi lại preset, seed và số bước (`Steps`) khi báo lỗi để tái lập; các bài kiểm thử tự động đã chạy cùng phép đo này theo seed cố định.

## 1. Hỗn loạn và cơ học

### Lorenz (`lorenz`)
- [ ] Tắt `auto_rotate` để quan sát rõ quỹ đạo; sau 5000 bước quỹ đạo kẹp trong hai cánh bướm, không văng khỏi khung.
- [ ] Chỉ số `Lyapunov` (chỉ số chính) nằm trong khoảng `(0.2, 2.0)`; `Divergence` âm; `Speed |v|` hữu hạn.
- [ ] Tọa độ `Position` (x, y, z) bị chặn: `|x| < 40`, `|y| < 45`, `-5 < z < 70`.
- [ ] Vệt mới sáng nhất, chuyển màu theo tuổi từ xanh lam-teal → đồng → giấy da; hai seed lệch nhau rất nhỏ phải tách nhánh rõ rệt sau vài trăm bước.

### Con lắc kép (`double_pendulum`)
- [ ] Chọn preset `chaotic`, đặt `damping = 0`, `theta1 = 120°`, `theta2 = 0°`: chuyển động hỗn loạn nhưng không suy giảm biên độ.
- [ ] Sau 200 bước, `Energy` hữu hạn và sai lệch tương đối so với ban đầu `< 1%` (ngưỡng `< 1e-2`); bán kính hình tròn quả lắc phản ánh khối lượng.
- [ ] Đặt `damping > 0`: biên độ giảm dần và con lắc dừng hẳn; đưa `damping = 0` trở lại phải giữ được năng lượng.
- [ ] Thử hai lần chạy lệch nhau `1e-6 rad` ở `theta1`: sau 900 bước đầu mút tách xa nhau hơn `1 px` (độ nhạy hỗn loạn).
- [ ] Với `pendulum` preset `classic` (không tắt dần), `Energy Drift` sau 1000 bước phải nhỏ hơn `0.1%` (`1e-3`).

### N thể / Ba thể (`nbody`, `three_body`)
- [ ] `nbody` preset `figure_eight`: 3 thiên thể chạy chung quỹ đạo số 8; sau 600 bước sai lệch năng lượng tương đối `< 2%` và mọi thiên thể ở bán kính `< 200 px`.
- [ ] `three_body` preset `figure_eight`: `Energy` hữu hạn, trôi `< 1e-2` sau 150 bước; khối tâm 3 vật giữ trong `2 px` quanh tâm khung (bảo toàn động lượng).
- [ ] Bật `show_vectors` (nếu có): vector vận tốc cyan bám sát hướng chuyển động, không giật cục.

### Bi-a và đĩa cứng (`billiards`, `hard_disks`)
- [ ] `billiards` preset `sinai`: quả cầu phản xạ đàn hồi trong bàn, `Speed |v|` gần như không đổi (lệch `< 1e-2`), `Bounces` tăng dần, `Lyapunov λ` hữu hạn.
- [ ] `hard_disks` preset `gas_equilibrium`: sau 120 bước, động năng trôi `< 1e-4`, `Temperature` ổn định quanh `1.0` (lệch `< 1e-3`), `Collisions > 0`, `Pressure > 0`.

## 2. Lượng tử và sóng

### Bước đi lượng tử (`quantum_walk`)
- [ ] Preset `hadamard_ballistic`: sau 80 bước, `Norm` xấp xỉ `1` (lệch `< 0.05`) và `Spread (σ) > 5`.
- [ ] Quan sát biểu đồ cột: đỉnh xác suất lan nhanh theo đường bao tuyến tính (ballistic), vượt xa đường Gauss màu cam của random walk cổ điển; chiều cao cột tỉ lệ `sqrt(p/pmax)`, màu cột mã hóa pha `arg(ψ)`.
- [ ] So sánh với `localized` và `decoherent` sau 40–60 bước: `Spread (σ)` nhỏ hơn rõ rệt so với `hadamard_ballistic`, trong khi `Norm` vẫn ≈ `1`.
- [ ] Thử `grover_coin` và `wide_packet`: hình vẫn cân đối, không vỡ nét hay ra giá trị vô hạn.

### Gói sóng và hydro (`quantum`, `hydrogen`)
- [ ] `quantum` preset `free_packet`: `Norm ⟨ψ|ψ⟩` bắt đầu ≈ `1` và sau 60 bước trôi `< 1e-4`; gói sóng lan ra mượt.
- [ ] `hydrogen` với `n = 1..4`: `Energy Eₙ` khớp `-13.6 / n²` (sai số `< 1e-3`).
- [ ] Preset `1s`: đỉnh sáng tập trung tại tâm; preset `2p` (đặt `phase_mix = 0`): thấy rõ mặt nút góc tối giữa hai múi.

### Maxwell 2D và sóng điện từ (`maxwell_2d`, `em_wave`)
- [ ] `maxwell_2d` preset `double_slit`: sau 30 bước `Field Energy > 0`, `Max |Ez| < 25`; bảng `coolwarm` cho `ez` (cửa sổ cố định `[-2, 2]`) và `hy` (`[-1, 1]`) nên xám trung tính là `0`.
- [ ] Quan sát xung điện từ lan từ nguồn, tới hai khe tạo vân giao thoa rõ và phản xạ ở biên mà không nổ biên độ.
- [ ] `em_wave` preset `vacuum_pulse`: đỉnh xung dịch chuyển đúng tốc độ `c` (`dt = 0.5`, `60` bước dịch ~30 ô); `Total Energy > 0`.
- [ ] `em_wave` preset `dielectric_slab` (`n_dielectric = 2.0`, `slab_width = 40`): xung tách thành phần phản xạ và phần truyền qua; `Reflection + Transmission ≈ 1` (sai số `< 0.01`).

### Chuỗi FPU (`fpu_chain`)
- [ ] Preset `alpha_chain`: ban đầu năng lượng tập trung ở mode thấp (`Mode Energy Spread < 0.01`), sau 240 bước lan sang nhiều mode (`> 0.02`) và xuất hiện hồi phục gần như ban đầu (`Recurrence` trong `[-1.1, 1.1]`).
- [ ] `Total Energy` trôi `< 5%` (preset `recurrence` cho phép `< 10%` sau 200 bước); `Max Displacement` hữu hạn.
- [ ] Quan sát vòng tròn nút dọc chuỗi: bán kính phản ánh năng lượng cục bộ — ban đầu phồng ở đầu chuỗi, sau đó lan dọc chuỗi rồi tụ lại khi hồi phục.
- [ ] Thử `localized_packet` (`Mode Energy Spread > 0.2`) và `beta_chain`, `thermal`: không nút nào biến mất hay văng khỏi khung.

## 3. Chất lưu, nhiệt và plasma

### Đối lưu Rayleigh–Bénard (`rayleigh_benard`)
- [ ] Preset `rolls` (Ra cao): sau 80 bước hình thành các cuộn đối lưu rõ rệt; `Nusselt Number > 1` (truyền nhiệt đối lưu mạnh hơn dẫn nhiệt thuần) và `Kinetic Energy > 0`.
- [ ] `Max Speed` hữu hạn, không có ô lưới nhảy vọt vô hạn; bảng `inferno` cho thấy dòng nóng đỏ cam dâng lên và dòng lạnh tối chìm xuống.
- [ ] Preset `conduction`: không có cuộn đối lưu, gradient nhiệt ổn định theo chiều dọc; `Nusselt Number > 0`, `Kinetic Energy >= 0`, mọi chỉ số hữu hạn.

### Chất lưu, xoáy và plasma (`fluid`, `vortex`, `plasma`, `plasma_pic`)
- [ ] `fluid` preset `swirl`: sau 40 bước `Total Dye` trôi `< 12%`, `Max Speed` trong `(0, 1.0)`, `Mean Speed` trong `(0, 0.5)`; thuốc nhuộm xoáy cuộn đẹp, không tràn biên.
- [ ] `vortex` preset `dipole`: hai lõi xoáy đối xứng tịnh tiến ngang đều; `Total Circulation = 0`, `Momentum` trôi `< 5%`, tốc độ khớp `Γ/(2d)` trong `2%`.
- [ ] `plasma` preset `exb` với `e_strength = 0`, `b_strength = 1`: hạt quay tròn đều trong từ trường tĩnh, động năng trôi `< 1e-4` sau 400 bước.
- [ ] `plasma_pic`: preset `plasma_osc` dao động tập thể với tần số lệch `< 25%` so với `ω_p`; preset `landau` cho mode đầu tiên suy giảm biên độ hơn `50%` trong khi `Field Energy` vẫn hữu hạn, dương.

## 4. Sinh học, mạng và vật liệu

### Nấm nhầy Physarum (`slime_mold`)
- [ ] Preset `maze` (`flow_gamma = 2.0`, `mortality = 0.35`): ban đầu mạng mạch dày đặc, sau ~250 bước các nhánh chết bị tỉa dần, chỉ còn tuyến chính nối hai đầu mê cung.
- [ ] `Active Veins` không tăng vượt `1.25×` so với ban đầu; `Path Length` giảm dần về đường ngắn nhất và `Mean Flow > 0`.
- [ ] Preset `shuttle`: dòng chảy qua lại đồng bộ theo pha (`Sync Order` trong `[0.5, 1.0]`, `Trail Mass > 0.15`, `Mean Flow > 0`); vệt sáng co giãn nhịp nhàng, không đứng yên.

### Mạng nơ-ron Izhikevich (`izhikevich_network`)
- [ ] Preset `tonic_spiking`: sau 200 bước, `Firing Rate` trong `[0, 1]` với cả giá trị đỉnh lẫn trung bình `> 0.01`; các nơ-ron phát xung đều đặn.
- [ ] `Mean Voltage` hữu hạn, đường điện thế có gai nhọn (spike) rồi về nghỉ, không bão hòa vô hạn.
- [ ] So sánh `synchronized_burst` (các nơ-ron bùng nổ đồng loạt, `Sync Index` cao) với `asynchronous` (phát xung rải rác); kiểm tra thêm `chattering` và `fast_spiking` đều hữu hạn.

### Ising và đống cát (`ising`, `ising_3d`, `sandpile`)
- [ ] `ising` preset `ferromagnetic` (nhiệt độ thấp): sau 20 bước `|Magnetization| > 0.9`, miền spin đồng nhất chiếm ưu thế.
- [ ] `ising` preset `paramagnetic` (nhiệt độ cao): sau 40 bước `|Magnetization| < 0.2`, ảnh nhiễu loạn không có trật tự dài.
- [ ] `ising_3d`: cam ấm = spin `+1`, cyan lạnh = spin `−1`; ở `T = 1` có `|Magnetization| > 0.8`, ở `T = 8` có `|Magnetization| < 0.3`, `Energy per Spin` hữu hạn.
- [ ] `sandpile` preset `central_point` (`add_rate = 10`): sau 25 bước `Grains Added = 250`, `Lost to Sink = 0`, `Total Topples > 0`; đống cát dốc tự sụp ổn định, không mất hạt oan.

## 5. Kiểm tra nhanh các mô phỏng tiêu biểu khác

- [ ] **Cộng hưởng quỹ đạo (`orbital_resonance`, preset `kirkwood`)**: các vòng đồng tâm mờ đánh dấu cộng hưởng `3:1, 5:2, 7:3, 2:1`; tiểu hành tinh bị dọn thành khe Kirkwood tại các bán kính đó và luôn nằm trong `r < 25`; `Mean Radius`, `Resonant Fraction` hữu hạn.
- [ ] **Sóng và Chladni (`wave`, `chladni`)**: `wave` preset `double_slit` ổn định ở `dt` tối đa, năng lượng `< 1e3`, `Peak |u|` trong `(0, 50)`, xung phản xạ ở biên; `chladni` bật `sand_particles = 1200` cho hạt cát tụ dọc đường nút (`Sand Concentration` tăng), `Plate Energy > 0`.
- [ ] **Cahn–Hilliard và phản ứng–khuếch tán (`cahn_hilliard`, `reaction`)**: `cahn_hilliard` preset `spinodal` giữ `Mean Composition` trôi `< 1e-4`, `Free Energy` giảm, `Interface Length` tăng, có `Domain Count > 0`; `reaction` có khối lượng `V mass` tăng, `Peak V <= 1.2`, `Coverage` trong `[0, 100]%`.
- [ ] **Khí động và sốc (`airfoil`, `shock_tube`)**: `airfoil` preset `symmetric_airfoil` cho `Lift Coefficient Cl > 0` ở góc tấn dương, `≈ 0` ở `0°` và `< 0` ở góc âm; `shock_tube` preset `sod` có `CFL <= 1`, `Max Density > 0`, `Max Pressure > 0`, `Shock Speed > 0` và `strong_shock` mạnh/nhanh hơn rõ rệt.
- [ ] **Động cơ nhiệt và tương đối (`heat_engine`, `relativity`)**: `heat_engine` preset `carnot` (`t_hot = 600`, `t_cold = 300`) cho `Efficiency ≈ 50%` (lệch `< 2%`), `Work Output > 0`; `relativity` với `beta = 0.75` cho `Gamma` và `Doppler Factor` khớp công thức trong `1e-3`, `Wavefront Count >= 4`, các mặt sóng dồn về phía trước.
- [ ] **Thiên hà xoắn ốc (`spiral_galaxy`)**: với `perturbation = 0`, tốc độ quay vòng của 1200 ngôi sao phẳng quanh `1.0` (lệch `< 2%`); các preset `grand_design`, `flocculent`, `barred`, `m51_interaction`, `ring` có `Arm Contrast` trong `[0, 1]` và nhánh xoắn rõ ràng.
- [ ] **Thiên thể mềm, rơi cát và tự động máy (`cloth`, `falling_sand`, `celauto`)**: `cloth` dưới trọng lực và gió không rách lưới (`Nodes = 192`, `Mean Depth > 0`, `Kinetic E >= 0`); `falling_sand` bảo toàn số hạt cát và nước dập tắt lửa tạo hơi; `celauto` mẫu blinker dao động chu kỳ 2 còn khối `2×2` đứng yên.
