# Vũ điệu hình ảnh: Hướng dẫn xem các mô phỏng ấn tượng nhất trong Aether

Tài liệu này chọn lọc những cảnh tượng đẹp và giàu ý nghĩa vật lý nhất trong 89 mô phỏng của `aether-core`, kèm mã `sim id`, preset, chế độ xem (`view_mode`) và bảng màu (`colormap`) tối ưu. Mọi thông số bám sát mã nguồn và `docs/simulations*.md`.

> Lưu ý: Các mô phỏng chạy theo đường `DrawList` (`kelvin_helmholtz`, `phyllotaxis`, `magnetic_pendulum`, `quantum_walk`, `ising_3d`) **bỏ qua** bộ chọn colormap; chỉ các mô phỏng `Field` (RGBA) mới dùng 12 bảng màu: `viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`. Bảng phân kỳ như `coolwarm` chỉ đọc đúng dấu khi cửa sổ đối xứng quanh 0.

## 1. Phản ứng–khuếch tán Gray-Scott (`reaction`)
- **Preset**: `coral` (`F=0.0545, k=0.062`), `maze` (`F=0.029, k=0.057`), `mitosis`, `spots`, `solitons`.
- **Xem tốt nhất**: chế độ `Field`, colormap `copper` hoặc `inferno`/`viridis`; `steps_per_frame = 4`.
- **Hình thái**: Nhánh san hô đang mọc, mê cung uốn lượn, đốm phân đôi hoặc sóng xung kích cô lập.
- **Vật lý**: Hệ hai chất Gray-Scott `∂u/∂t = D_u∇²u − uv² + F(1−u)`, `∂v/∂t = D_v∇²v + uv² − (F+k)v` trên lưới tuần hoàn 180 ô; vùng ổn định giữa cấp chất `F` và tiêu diệt `k` quyết định dạng hoa văn.

## 2. Hoa văn Turing Gierer–Meinhardt (`turing`)
- **Preset**: `spots`, `stripes`, `labyrinth`, `holes`, `self_rep`.
- **Xem tốt nhất**: `view_mode = both` (cộng `a + 0.3h`), colormap `viridis`; có thể chuyển `a` hoặc `h` để tách chất hoạt hóa/ức chế.
- **Hình thái**: Chấm đều, sọc song song, mạng mê cung, lỗ rỗng trên nền hoạt hóa cao, hoặc đốm tự nhân đôi.
- **Vật lý**: Cơ chế Turing cổ điển với hoạt hóa tầm ngắn `a` và ức chế tầm dài `h` (`D_h > D_a`, mặc định `D_a=0.15`, `D_h=0.8`); bất ổn định khuếch tán tạo bước sóng hữu hạn trên lưới 128×128.

## 3. Sóng xoắn ốc Belousov–Zhabotinsky (`bz_reaction`)
- **Preset**: `spiral_wave`, `turbulence`, `target_waves`, `pacemaker`.
- **Xem tốt nhất**: `view_mode = both` (`u + 0.6v`), colormap `fire`; `u` cho mặt trước kích thích, `v` cho đuôi trơ.
- **Hình thái**: Các nhánh xoắn ốc quay đều phát ra từ điểm gãy sóng, hoặc hỗn loạn không–thời gian dạng xoáy rối.
- **Vật lý**: Mô hình Oregonator hai biến trên lưới 128×128 tuần hoàn: `∂u/∂t = D_u∇²u + (1/ε)[u − u² − fv(u−q)/(u+q)]`, `∂v/∂t = D_v∇²v + u − v`; vùng trơ phía sau (`v`) khóa hướng truyền và duy trì xoắn ốc.

## 4. Mạng gân nấm nhầy (`slime_mold`)
- **Preset**: `foraging_network`, `maze`, `chemotaxis`, `shuttle`, `habituation`.
- **Xem tốt nhất**: `behavior_mode = foraging` hoặc `maze`, chế độ `Field`, colormap `copper`.
- **Hình thái**: Mạng mạch gân phát sáng nối các ổ thức ăn; trong `maze`, các hành lang thừa bị cắt tỉa chỉ còn đường ngắn nhất.
- **Vật lý**: Agent cảm biến ba điểm (trước, trái, phải) bám theo vết chemoattractant `Φ` khuếch tán–suy giảm trên lưới 160×120; chế độ `maze` dùng mạng dòng chảy Tero–Nakagaki `dD/dt = |Q|^γ − μD`.

## 5. Hoa văn bản Chladni (`chladni`)
- **Preset**: `circular` (`m=3, n=4`, đĩa tròn Bessel), `square` (`m=n=4`), `superposition` (`s=0.55`), `high_freq` (`m=7, n=9`).
- **Xem tốt nhất**: chế độ `Field` (biên độ dao động + hạt cát màu giấy da), colormap `copper`; tăng `damping` thấp để cát tụ nhanh.
- **Hình thái**: Các đường nút đối xứng (hoa thị Bessel hoặc ô vuông) hiện rõ khi hạt cát trôi khỏi bụng dao động.
- **Vật lý**: Mode riêng của tấm mỏng `∇⁴u = k⁴u`; hạt cát chịu lực theo `−gain·u·∇u`, trượt dốc thế năng về các đường nút `u = 0`.

## 6. Mandelbulb 3D (`mandelbulb`)
- **Preset**: `classic` (`p=8, iter=8`), `power3` (thùy mượt), `detail` (`iter=12`), `satellite` (`p=9`).
- **Xem tốt nhất**: `view_mode = shaded` hoặc `orbit` (bắt quỹ đạo), colormap `copper`/`plasma`; xoay bằng kéo chuột.
- **Hình thái**: Khối cầu fractal ba chiều lồi lõm với các rãnh, gai và lỗ tự đồng dạng quay chậm.
- **Vật lý**: Lặp trong tọa độ cầu `(x,y,z) → r^p(sin pθ cos pφ, sin pθ sin pφ, cos pθ) + c`, dò tia bằng ước lượng khoảng cách `DE = 0.5|z|ln|z|/|dz|`.

## 7. Lenia – tự động tế bào liên tục (`lenia`)
- **Preset**: `orbium`, `glider`, `multi_orbium`, `rings`, `bubbles`, `maze`.
- **Xem tốt nhất**: chế độ `Field` (trường sống `A ∈ [0,1]`), colormap `copper` hoặc `neon`/`viridis`.
- **Hình thái**: Sinh vật "orbium" bơi uốn lượn, tự nhân bản hoặc các vòng đồng tâm đập nhịp.
- **Vật lý**: Tự động tế bào liên tục `A(t+1) = clamp(A + dt·G(K*A), 0, 1)` với `G(U) = 2exp(−((U−μ)/σ)²) − 1` và hạt nhân vòng tròn `K(r)`; lưới tuần hoàn tối đa 150 ô.

## 8. Đô-men từ Ising (`ising` và `ising_3d`)
- **Preset**: `ising`: `critical` (`T=2.269`), `ferromagnetic`, `domain_wall`, `nucleation`; `ising_3d`: `critical` (`T=4.51`), `quench`, `domain_wall`.
- **Xem tốt nhất**: `ising` chạy `Field`, colormap `coolwarm` (hoặc `show_domain_walls = true`); `ising_3d` là `DrawList` (cam `+1`, xanh `−1`, không dùng colormap).
- **Hình thái**: Các đô-men lớn dao động gần điểm tới hạn, vách đô-men mỏng, hoặc quá trình thô hóa sau khi dập nhiệt (`quench`).
- **Vật lý**: Hamilton `E = −J∑s_i s_j − H∑s_i`, cập nhật Metropolis `P = min(1, exp(−ΔE/T))`; nhiệt độ tới hạn `T_c ≈ 2.269 J` (2D) và `4.51 J` (3D).

## 9. Phân tách pha Cahn–Hilliard (`cahn_hilliard`)
- **Preset**: `spinodal`, `bicontinuous`, `droplet`, `coarsening`, `stripes`.
- **Xem tốt nhất**: `view_mode = composition`, colormap `copper` hoặc `coolwarm` (nếu cân bằng quanh `c = 0`); `potential` cho trường thế hóa học.
- **Hình thái**: Hai pha tách nhau thành mạng nhầy liên tục rồi thô hóa, giọt lớn nuốt giọt nhỏ (Ostwald), hoặc vân sọc xen kẽ.
- **Vật lý**: `∂c/∂t = ∇·(M∇μ)` với `μ = −ε²∇²c + c³ − c` từ năng lượng tự do hai giếng `f(c) = ¼(c²−1)²`; bước sóng bất ổn định spinodal cực đại `k_max = 1/(√2 ε)`.

## 10. Bất ổn định Kelvin–Helmholtz (`kelvin_helmholtz`)
- **Preset**: `classic`, `double_shear`, `strong_shear`, `low_noise`, `turbulent`.
- **Xem tốt nhất**: `view_mode = vorticity` hoặc `particles` (xanh/cam theo dấu hoàn lưu); chạy `DrawList`, bỏ qua colormap.
- **Hình thái**: Dải xoáy ban đầu uốn sóng rồi cuộn thành các xoáy "billow" và ghép cặp.
- **Vật lý**: Mô phỏng điểm xoáy 2D Biot–Savart với lõi chính quy hóa `r_ij² = Δx² + Δy² + ε²`; lá xoáy khởi tạo `y_i = A sin(2πx_i/0.8)` bất ổn định dưới lực cắt.

## 11. Bất ổn định Rayleigh–Taylor (`rayleigh_taylor`)
- **Preset**: `single_mode`, `multi_mode`, `bubble_spike`, `turbulent`.
- **Xem tốt nhất**: `view_mode = density`, colormap `coolwarm`; chuyển `vorticity`/`speed` để xem cuộn xoáy.
- **Hình thái**: Một "nấm" chất nặng trồi lên và các ngón chất nhẹ chìm xuống, sau đó vỡ thành hỗn loạn trộn.
- **Vật lý**: Hệ Boussinesq biến mật độ 96×64: `Dω/Dt = ν∇²ω − gA ∂ρ/∂x`, `Dρ/Dt = κ∇²ρ`, `∇²ψ = −ω`; số Atwood `A` và nhiễu giao diện `cos(2πx/W)` điều khiển tốc độ tách ngón.

## 12. Giao thoa Maxwell FDTD (`maxwell_2d`)
- **Preset**: `double_slit`, `cavity`, `waveguide`, `lens`, `scattering`.
- **Xem tốt nhất**: `view_mode = ez` (hoặc `hy`) với colormap `coolwarm`; `energy` (`Ez²`) dùng bảng tuần tự như `inferno`/`plasma`.
- **Hình thái**: Vân giao thoa sáng tối từ hai khe, mode đứng trong hốc cộng hưởng, hoặc sóng bị hội tụ qua thấu kính điện môi.
- **Vật lý**: Phương trình Maxwell TMz trên lưới Yee 128×96 (`∂Hx/∂t = −∂Ez/∂y`, `∂Hy/∂t = ∂Ez/∂x`, `∂Ez/∂t = (1/ε)(∂Hy/∂x − ∂Hx/∂y − σEz − Jz)`), nguồn CW hoặc xung Gaussian.

## 13. Xoáy lượng tử GPE (`gpe`)
- **Preset**: `vortex_lattice` (`g=80`, 4 xoáy), `quantum_turbulence` (`g=120`, 12 xoáy), `dark_soliton`, `breathing_condensate`.
- **Xem tốt nhất**: `view_mode = density` (mật độ `|ψ|²`) hoặc `phase` (pha `arg(ψ)`); colormap `copper` hoặc `neon`.
- **Hình thái**: Các lỗ tối của xoáy xếp thành mạng tinh thể vuông/tam giác; ở chế độ pha, mỗi xoáy là một điểm kỳ dị cuộn `2π`.
- **Vật lý**: Phương trình Gross–Pitaevskii 2D `i∂ψ/∂t = [−½∇² + g|ψ|² + V]ψ` trên lưới 64×64, tích phân split-step Fourier bảo toàn chuẩn gần đúng; bẫy điều hòa và in xoáy bằng `tanh(r/0.55)·e^{iqθ}`.

## 14. Góc vàng Phyllotaxis (`phyllotaxis`)
- **Preset**: `golden_sunflower` (`137.5078°`), `pinecone_52_34`, `phyllotaxis_120` (tia thẳng 3 nhánh), `mutant_angle`.
- **Xem tốt nhất**: chế độ `DrawList`, bật `show_parastichies` và `show_rays`; không dùng colormap.
- **Hình thái**: Các chùm xoắn ốc Fibonacci (34, 55) đan xen trên đầu hoa hướng dương; lệch góc nhỏ làm gân xoắn tái kết nối.
- **Vật lý**: Mô hình Vogel `θ_n = nα`, `r_n = c√n`; góc vàng `α = π(3−√5) ≈ 137.507764°` là số vô tỉ "khó xấp xỉ hữu tỉ nhất", tối ưu đóng gói diện tích đĩa.

## 15. Khám phá Fractal (`fractal`)
- **Preset**: `mandelbrot_seashore`, `seahorse_valley` (`zoom=25`), `julia_spiral`, `burning_ship`, `newton`.
- **Xem tốt nhất**: chế độ `Field`, colormap `plasma`/`inferno`/`turbo`; tăng `max_iter` khi zoom sâu.
- **Hình thái**: Bờ biển Mandelbrot tự đồng dạng, thung lũng hải mã xoắn ốc, nhánh Julia, tháp tàu Burning Ship hoặc chuỗi Newton ba bồn hút.
- **Vật lý**: Ánh xạ phức lặp `z_{n+1} = z_n² + c` (hoặc `(|Re|+i|Im|)²+c`, Newton `z³−1`); tô màu theo thời gian thoát trơn `μ = n + 1 − log₂(log|z_n|/ln2)`.

## 16. Bồn hút con lắc từ (`magnetic_pendulum`)
- **Preset**: `fractal_basins` (`show_basins = true`, giảm chấn thấp `0.02`), `three_magnets`, `driven_swirl`, `chaotic_swarm`.
- **Xem tốt nhất**: chế độ `DrawList` với bản đồ bồn hút 24×18 phủ mờ phía sau quỹ đạo; không dùng colormap.
- **Hình thái**: Ranh giới ba màu nam châm đan xen dạng fractal; con lắc dao động hỗn loạn trước khi bị hút vào một nam châm.
- **Vật lý**: `dv/dt = −γv − g·r + ∑ k(r_i − r)/(|r_i − r|² + ε²)^{3/2}` (lực nghịch đảo lập phương có làm mềm `ε² = 0.015`); độ nhạy cực lớn gần biên bồn hút khiến quỹ đạo lân cận rơi vào nam châm khác nhau.

## 17. Giao thoa bước đi lượng tử (`quantum_walk`)
- **Preset**: `hadamard_ballistic` (coin Hadamard `π/4`), `grover_coin`, `localized` (`coin_angle=0.001`), `decoherent` (`0.12`), `wide_packet`.
- **Xem tốt nhất**: `view_mode = probability` (đỉnh sóng hai mép, so với đường Gaussian cổ điển màu cam) hoặc `phase` (màu pha `arg(ψ)`); `DrawList`, không dùng colormap.
- **Hình thái**: Hai mặt trước xác suất lan ra với vận tốc không đổi và các vân giao thoa nhấp nhô; tắt giao thoa bằng decoherence sẽ biến về phân bố khuếch tán `√t`.
- **Vật lý**: Toán tử bước đi lượng tử 1D trên 256 vị trí `|ψ(t+1)⟩ = S(I⊗C(θ))|ψ(t)⟩`; khi không suy giảm, tính unitarity cho lan truyền ballistic `σ ~ t` thay vì `√t`.

---

## Bảng tra nhanh

| Sim ID | Preset nên thử đầu | View / Colormap | Điểm nhấn thị giác |
|---|---|---|---|
| `reaction` | `coral`, `maze` | Field / `copper` | San hô & mê cung Gray-Scott |
| `turing` | `labyrinth`, `spots` | `both` / `viridis` | Chấm và vằn Turing |
| `bz_reaction` | `spiral_wave` | `both` / `fire` | Xoắn ốc hóa học quay |
| `slime_mold` | `foraging_network`, `maze` | `foraging` / `copper` | Mạng gân & đường ngắn nhất |
| `chladni` | `circular`, `superposition` | Field / `copper` | Hoa văn cát trên tấm rung |
| `mandelbulb` | `classic`, `detail` | `shaded` / `copper` | Khối cầu fractal 3D |
| `lenia` | `orbium`, `glider` | Field / `copper` | Sinh vật tự động liên tục |
| `ising` / `ising_3d` | `critical`, `quench` | Field `coolwarm` / DrawList | Đô-men từ & vách đô-men |
| `cahn_hilliard` | `bicontinuous`, `spinodal` | `composition` / `copper` | Tách pha & thô hóa |
| `kelvin_helmholtz` | `classic`, `double_shear` | `vorticity` / DrawList | Cuộn xoáy lực cắt |
| `rayleigh_taylor` | `single_mode`, `turbulent` | `density` / `coolwarm` | Nấm & ngón trộn chất lỏng |
| `maxwell_2d` | `double_slit`, `cavity` | `ez` / `coolwarm` | Vân giao thoa EM |
| `gpe` | `vortex_lattice`, `quantum_turbulence` | `phase` / `copper` | Mạng xoáy & cuộn pha 2π |
| `phyllotaxis` | `golden_sunflower` | DrawList | Chùm xoắn Fibonacci |
| `fractal` | `seahorse_valley`, `julia_spiral` | Field / `plasma` | Bờ Mandelbrot & Julia |
| `magnetic_pendulum` | `fractal_basins` | DrawList + `show_basins` | Bồn hút hỗn loạn |
| `quantum_walk` | `hadamard_ballistic` | `probability` / `phase` | Vân giao thoa ballistic |
