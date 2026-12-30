# Bài tập: Điện từ & Plasma (Aether Studio)

Bộ 12 bài tập từ khái niệm đến nâng cao dựa trên các mô phỏng điện từ, plasma, MHD, sóng điện từ, sóng spin và con lắc từ trong Aether.

---

## Mức 1: Khái niệm

### Bài 1. Phương trình Poisson/Laplace và tụ điện 2D
**Câu hỏi:** Trong `electrostatic` (preset `capacitor`), hai bản cực dẫn được đặt điện thế cố định đối xứng. Vì sao điện trường tập trung mạnh giữa hai bản và hầu như triệt tiêu bên ngoài, và chế độ `equipotential` thể hiện điều đó thế nào?

**Gợi ý thao tác:** Chọn `2D Electrostatics` → Preset `Capacitor`; chuyển `Display Mode` lần lượt sang `Potential`, `Field Magnitude`, `Equipotential Bands`. Quan sát `Total Field Energy` và `Max |Potential|`.

**Đáp án:** Hai bản dẫn có điện thế cố định `+0.6` và `-0.6` nên biên chúng là các mặt đẳng thế; bên ngoài hai bản, đường sức cong ra xa nên mật độ năng lượng `½|E|²` nhanh chóng giảm. Ở chế độ `equipotential`, các dải đẳng thế dày đặc song song giữa hai bản (nơi `|E| = |∇φ|` lớn) và thưa dần ra ngoài.

### Bài 2. Lực Lorentz và quỹ đạo cyclotron
**Câu hỏi:** Trong `plasma` (preset `ExB Drift`), nếu giảm `Electric Field E` (`e_strength`) về `0` với `B = 1.0 T` và `q/m = 1.0`, hạt chuyển động thế nào? Công thức bán kính và tần số cyclotron là gì?

**Gợi ý thao tác:** Chọn `Charged Particle Plasma` → Preset `ExB Drift`; đặt `e_strength = 0`. Đọc các chỉ số `Cyclotron r_c`, `Cyclotron ω_c`, `Mean Kinetic E`.

**Đáp án:** Khi `E = 0`, lực từ `q v × B` không sinh công (`Mean Kinetic E` giữ không đổi) nên hạt chuyển động tròn đều với `ω_c = qB/m` và `r_c = v/ω_c = v/(qB)`. Với `B = 1`, `q = 1`, tốc độ trung bình `v_avg` cho ra `ω_c ≈ 1.000 rad/s` và `r_c ≈ v_avg`.

### Bài 3. Sóng điện từ 1D và cân bằng năng lượng E–B
**Câu hỏi:** Trong sóng điện từ phẳng truyền trong chân không (`em_wave`, preset `Vacuum Pulse`), vì sao năng lượng điện và năng lượng từ luôn bám sát nhau (`E Energy ≈ B Energy`)?

**Gợi ý thao tác:** Chọn `1D Maxwell EM Waves` → Preset `Vacuum Pulse`; chạy vài nhịp và đọc `E Energy`, `B Energy`, `Total Energy`.

**Đáp án:** Trong chân không, phương trình Maxwell cho `E_y` và `B_z` lan truyền cùng tốc độ `c` với tỉ số biên độ `E = cB` và lệch pha 0; do đó mật độ năng lượng điện `½ε₀E²` bằng mật độ năng lượng từ `½B²/μ₀`, nên hai chỉ số `E Energy` và `B Energy` xấp xỉ bằng nhau và tổng năng lượng giảm rất chậm (chỉ do `damping`).

### Bài 4. Dao động plasma và tần số plasma ω_p
**Câu hỏi:** Trong `plasma_pic` (preset `Plasma Oscillation`), khi các electron bị dịch nhẹ khỏi nền ion dương, điều gì xảy ra với `Field Energy`, `Kinetic Energy` và `Total Energy`?

**Gợi ý thao tác:** Chọn `Plasma PIC (1D)` → Preset `Plasma Oscillation`; theo dõi đồ thị pha và bảng chỉ số `Field Energy`, `Kinetic Energy`, `Total Energy`, `Field Peak`.

**Đáp án:** Điện tích dịch chuyển tạo điện trường phục hồi kéo chúng về vị trí cân bằng, nên `Field Energy` và `Kinetic Energy` chuyển hóa tuần hoàn cho nhau với tần số plasma `ω_p = √(q/m · n₀)` (ở đây `QM = 1/64`, `n₀ = n/L`). `Total Energy` gần như bảo toàn (sai số nhỏ do lưới PIC hữu hạn).

---

## Mức 2: Vận dụng trên Aether

### Bài 5. Lồng Faraday và hội tụ bộ giải SOR
**Câu hỏi:** Trong `electrostatic` (preset `Faraday Cage`), điện tích đặt ngay giữa vòng dây dẫn nối đất. Hãy kiểm chứng hiệu ứng che chắn điện và sự thay đổi của `Solver Residual` khi tăng `SOR Iterations/Step`.

**Gợi ý thao tác:** Chọn `2D Electrostatics` → Preset `Faraday Cage`; chuyển `Display Mode` sang `Field Magnitude`. So sánh `Solver Residual` và `Total Field Energy` ở `solver_iterations = 5`, `20` (mặc định) và `100`. Thử bật/tắt `Mirror Symmetry`.

**Đáp án:** Vòng dẫn nối đất giữ `φ = 0` trên thành lồng nên trường điện bên ngoài gần như bằng 0 (`Field Magnitude` tối), còn bên trong vẫn có trường mạnh quanh điện tích. Tăng `solver_iterations` giúp SOR (`ω = 1.85`) hội tụ nhanh hơn nên `Solver Residual` giảm mạnh về gần 0 và `Total Field Energy` ổn định hơn; bật `Mirror Symmetry` nhân đôi ảnh điện tích phản xạ qua trục giữa, làm thay đổi phân bố trường.

### Bài 6. Gương từ và bẫy Penning
**Câu hỏi:** So sánh hai preset `Magnetic Mirror` và `Penning Trap` trong `plasma`: hạt bị giữ như thế nào trong mỗi cấu hình khi thay đổi `b_strength` và `e_strength`?

**Gợi ý thao tác:** Chọn `Charged Particle Plasma` → Preset `Magnetic Mirror` (`B = 1.2`, `E = 0`), quan sát quỹ đạo phản xạ ở hai đầu nơi `B(x) = B₀(1 + 0.12x²)` tăng lên; sau đó chuyển Preset `Penning Trap` (`B = 1.6`, `E = 0.8`) và giảm `e_strength` về `0.2` rồi tăng lên `1.5`. Đọc `Cyclotron r_c`, `Cyclotron ω_c`, `Mean Kinetic E`.

**Đáp án:** Ở `Magnetic Mirror`, `B` mạnh dần về hai phía `x = ±7`; mômen từ của hạt tương tác với gradient từ gây lực đẩy ngược về giữa (bẫy từ), hạt phản xạ qua lại quanh `x = 0`. Ở `Penning Trap`, từ trường đều dọc trục `z` kết hợp điện trường tĩnh điện hướng tâm (`E = -0.35·E₀(x, y, 0)`) giữ hạt quanh tâm: tăng `e_strength` làm lực hút tâm mạnh hơn, quỹ đạo co nhỏ hơn; tăng `b_strength` làm `ω_c` tăng và `r_c` giảm.

### Bài 7. Suy giảm Landau và bất ổn định hai dòng
**Câu hỏi:** Trong `plasma_pic`, vì sao `Landau Damping` làm `Field Peak` tắt dần dù hệ không có ma sát, trong khi `Two-Stream Instability` làm `Field Energy` tăng bùng nổ?

**Gợi ý thao tác:** Chọn `Plasma PIC (1D)` → Preset `Landau Damping` (`temperature = 1.0`, `drift = 0`), theo dõi `Field Peak` và `Field Energy` qua vài chục bước; sau đó chuyển sang `Two-Stream Instability` (`temperature = 0.05`, hai nửa hạt có vận tốc `±0.9`). Ghi lại `Field Energy`, `Kinetic Energy`, `Momentum`.

**Đáp án:** Ở `Landau Damping`, các hạt có vận tốc gần vận tốc pha của sóng hấp thụ năng lượng trường một cách cộng hưởng (trao đổi năng lượng không hồi phục do hiệu ứng trộn pha), nên `Field Energy` giảm dần và `Kinetic Energy` tăng tương ứng. Ở `Two-Stream`, hai chùm ngược chiều tạo bất ổn định cộng hưởng, các mode nhiễu tăng theo hàm mũ khiến `Field Energy` bùng nổ và `Field Peak` tăng mạnh, trong khi tổng động lượng gần bằng 0 do đối xứng hai chùm.

### Bài 8. Bản điện môi, trở kháng sai khác và khoang Fabry–Perot
**Câu hỏi:** Trong `em_wave`, hãy xác định cách `n_dielectric` và `slab_width` ảnh hưởng đến `Reflection` và `Transmission`, và tại sao `Fabry–Perot Cavity` có cộng hưởng nhiều lần trong bản?

**Gợi ý thao tác:** Chọn `1D Maxwell EM Waves` → Preset `Dielectric Slab` (`n = 2.0`, `slab_width = 60`). Lần lượt đổi `n_dielectric` lên `3.5` (tương tự preset `Impedance Mismatch`) và giảm `slab_width` xuống `20`, `30`. Sau đó chọn Preset `Fabry–Perot Cavity` (`n = 2.5`, `slab_width = 90`, chế độ `continuous`, `damping = 0.0001`). Đọc `Reflection`, `Transmission`, `E Energy`, `B Energy`.

**Đáp án:** Trở kháng điện môi tỉ lệ `1/n`; chênh lệch `n` càng lớn thì hệ số phản xạ tại mặt phân cách càng cao. Bản càng dày (`slab_width` lớn) càng làm phản xạ giữa hai mặt cộng kết rõ hơn. Ở `Fabry–Perot Cavity`, sóng liên tục bị bẫy phản xạ qua lại nhiều lần giữa hai gương mặt điện môi, tạo các đỉnh năng lượng cộng hưởng khi pha vòng tròn phù hợp.

---

## Mức 3: Nâng cao & mở rộng suy luận

### Bài 9. MHD 2D, bảo toàn ∇·B = 0 và điện trở từ
**Câu hỏi:** Trong `mhd`, vì sao `div B residual` luôn rất nhỏ (cỡ `10⁻¹⁶` trở xuống) dù trường dòng chảy rất hỗn loạn? Tăng `resistivity` η làm thay đổi `Magnetic Energy` và `Max Current` thế nào?

**Gợi ý thao tác:** Chọn `Magnetohydrodynamics` → Preset `Current Sheet` (hoặc `Orszag-Tang Vortex`). Đặt `view_mode = bmag` rồi `current`. So sánh `resistivity = 0.0002` và `0.02`, đồng thời thử tăng `alfven_speed` từ `1.0` lên `2.0`. Đọc `Magnetic Energy`, `Kinetic Energy`, `Max Current`, `div B residual`.

**Đáp án:** Mô phỏng tiến hóa thế vector `A` rồi tính `B = ∇ × A` dạng phổ/differencing trên lưới tuần hoàn nên `∇·(∇×A) = 0` luôn được duy trì chính xác đến sai số làm tròn (`div B residual` ~ `0`). Tăng `resistivity` η làm khuếch tán từ (`A_t = ... + η∇²A`) mạnh hơn, triệt tiêu dòng điện và giảm `Max Current` cũng như `Magnetic Energy` nhanh hơn; tăng `alfven_speed` tăng tốc độ truyền sóng Alfvén và tăng cường độ trao đổi `{A, j}` giữa từ trường và dòng chảy.

### Bài 10. Giao thoa khe đôi và tán xạ trong FDTD 2D (`maxwell_2d`)
**Câu hỏi:** Trong `maxwell_2d`, thay đổi `frequency` và `epsilon_obs` ảnh hưởng thế nào đến hình ảnh giao thoa ở preset `Double Slit Interference` và sự dẫn sóng ở `Waveguide`?

**Gợi ý thao tác:** Chọn `2D Maxwell FDTD` → Preset `Double Slit Interference`; chọn `source_mode = cw` và `view_mode = ez`. Quan sát vân giao thoa khi tăng `frequency` từ `6` lên `12` rồi `20` (bước sóng λ ngắn dần, vân dày hơn). Đổi sang Preset `Waveguide` và Preset `Dielectric Lens`, thay đổi `epsilon_obs` từ `2.0` lên `8.0`. Đọc `Field Energy`, `Max |Ez|`.

**Đáp án:** Tần số nguồn tỉ lệ với `frequency`, nên bước sóng `λ ∝ 1/f` giảm khi tăng `frequency`, khoảng cách vân giao thoa tỉ lệ thuận với `λ` do đó co hẹp lại. Tăng `epsilon_obs` làm tăng chiết suất `n = √ε` trong vật cản/lăng kính, làm chậm pha và bẻ cong đường truyền mạnh hơn (`c_eff = c/n`); trong `Waveguide`, vận tốc pha giảm còn bước sóng dẫn bị nén lại trong kênh. Chuyển `source_mode` từ `cw` sang `pulse` cho thấy gói sóng lan truyền rõ rệt theo thời gian thay vì vân dừng ổn định.

### Bài 11. Sóng spin, cộng hưởng sắt từ và phương trình LLG
**Câu hỏi:** Trong `spin_wave`, vì sao `Precession amplitude` đạt cực đại ở preset `Ferromagnetic Resonance` và `Mz magnetization` tiến về `+1` khi tăng `damping`? Điều gì xảy ra với `Domain wall width` khi tăng `exchange_j`?

**Gợi ý thao tác:** Chọn `Spin Waves & Magnons` → Preset `Ferromagnetic Resonance` (`J = 0.4`, `B = 1.0`, `K = 0.1`, `α = 0.01`, `drive_amp = 0.35`, `drive_freq = 1.0`). Quan sát `Precession amplitude`, `Mz magnetization`, `Total energy`; sau đó tăng `damping` lên `0.2` hoặc tắt `drive_amp = 0`. Chuyển sang Preset `Domain Wall` và tăng `exchange_j` từ `1.0` lên `2.0` rồi giảm về `0.2`, đọc `Domain wall width` và `|s| norm error`.

**Đáp án:** Phương trình Landau–Lifshitz–Gilbert (`ds/dt = -s×H_eff - α s×(s×H_eff)`) gồm mômen tiến động quanh `H_eff` và mômen tắt dần kéo `s` về phía trường hiệu dụng `+z`. Khi `drive_freq ≈ B` (cộng hưởng sắt từ), biên độ tiến động được bơm năng lượng mạnh nên `Precession amplitude` cao; khi tắt nguồn hoặc tăng `α`, hạt chuyển động xoắn ốc vào `+z` nên `Mz` tiến tới `1`. Ở `Domain Wall`, tương tác trao đổi `J` càng mạnh thì spin lân cận càng muốn song song, làm thành miền mỏng đi (`Domain wall width` giảm); sai số chuẩn `|s| norm error` luôn cỡ `10⁻⁷` nhờ chuẩn hóa sau mỗi bước.

### Bài 12. Con lắc từ hỗn loạn và bể hút fractal
**Câu hỏi:** Trong `magnetic_pendulum`, vì sao preset `Fractal Basins` tạo biên bể hút phức tạp và `Chaotic Swarm` nhạy cảm cực lớn với `initial_x`? Khi tăng `damping`, `Energy` biến đổi ra sao?

**Gợi ý thao tác:** Chọn `Magnetic Pendulum Chaos` → Preset `Fractal Basins` (`magnet_strength = 5.0`, `damping = 0.02`, `gravity_pull = 0.3`, `show_basins = true`). Thử nhấp chuột đặt quả lắc ở các điểm sát nhau trên biên giữa các màu; quan sát `Nearest Magnet`, `Distance`, `Energy`, `Speed`. Sau đó chuyển Preset `Chaotic Swarm` (`ms = 6.0`, `damping = 0.02`), thay đổi `initial_x` rất nhỏ (`0.01` vs `0.015`) rồi tăng `damping` lên `0.5` và quan sát `Energy`.

**Đáp án:** Lực từ mỗi nam châm suy giảm theo `1/r²` (`∝ (r² + ε²)⁻³ᐟ²`); khi quả lắc đi qua vùng cân bằng lực giữa các nam châm, dù dịch chuyển ban đầu rất nhỏ cũng bị khuếch đại theo hàm mũ (hỗn loạn tất định), khiến các điểm lân cận rơi vào nam châm khác nhau và tạo biên bể hút fractal. Ở `Chaotic Swarm` (`damping` thấp `0.02`), quỹ đạo gần như bảo toàn năng lượng nên bay lâu và phân kỳ nhanh; tăng `damping` làm tiêu tán năng lượng (`Energy` giảm dần), kéo `Speed` về `0` và quả lắc dừng gần nam châm gần nhất (`Distance` nhỏ).
