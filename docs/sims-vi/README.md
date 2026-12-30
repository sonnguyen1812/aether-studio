# Aether — Danh mục hướng dẫn mô phỏng (Tiếng Việt)

Tài liệu tiếng Việt cho **89 mô phỏng** trong studio vật lý tính toán **Aether**, nhóm theo lĩnh vực. Mỗi trang mô tả hiện tượng quan sát, phương trình chủ đạo, phương pháp số, điều khiển, chỉ số đo và thí nghiệm gợi ý.

Xem thêm:
- [Hướng dẫn sử dụng Aether (Tiếng Việt)](../huong-dan-vi.md)
- [Chuyên đề Nấm nhầy *Physarum polycephalum*](../slime-mold-vi.md)
- [Chuyên đề chuỗi phi tuyến FPU](../fpu-chain-vi.md)
- [Chuyên đề bước đi lượng tử](../quantum-walk-vi.md)

---

## 1. Cơ học & Vật rắn

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [cloth](cloth.md) | Vải lò xo – khối lượng | Mô phỏng vải bằng Verlet với lò xo kết cấu, cắt, uốn, gió, xé rách và va chạm. |
| [coupled_pendulums](coupled_pendulums.md) | Chuỗi con lắc liên kết | Dãy con lắc nối lò xo yếu: mode chuẩn, truyền năng lượng dạng phách và gói sóng. |
| [double_pendulum](double_pendulum.md) | Con lắc kép hỗn loạn | Hai thanh cứng theo phương trình Lagrange chính xác, bộc lộ nhạy cảm điều kiện đầu. |
| [elastic_beam](elastic_beam.md) | Oằn dầm đàn hồi | Thanh đàn hồi biến dạng lớn (elastica): võng công-xôn, oằn Euler và vòm bật. |
| [fpu_chain](fpu_chain.md) | Chuỗi phi tuyến FPU | Chuỗi 128 hạt lò xo phi tuyến bậc hai α và bậc bốn β: tái diễn Fermi–Pasta–Ulam và nhiệt hóa mode. |
| [pendulum](pendulum.md) | Con lắc kép (RK4) | Con lắc kép tích phân Runge-Kutta bậc 4 với chùm quỹ đạo bóng ma quan sát phân kỳ hỗn loạn. |
| [rigid_body](rigid_body.md) | Động lực học vật rắn | Phương trình Euler 3D quaternion không mô-men ngoài, hiệu ứng lật Dzhanibekov. |

## 2. Chất lỏng & Khí động học

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [airfoil](airfoil.md) | Dòng chảy cánh Joukowski | Dòng thế lý tưởng 2D quanh cánh Joukowski qua ánh xạ bảo giác z = ζ + a²/ζ. |
| [fluid](fluid.md) | Chất lưu Boltzmann mạng | Dòng chảy 2D D2Q9 bằng LBM với va chạm BGK, vật cản phản xạ ngược và lực nổi. |
| [kelvin_helmholtz](kelvin_helmholtz.md) | Bất ổn định Kelvin–Helmholtz | Lớp cắt 2D bằng các xoáy điểm rời rạc cuộn tấm xoáy và sáp nhập xoáy. |
| [ocean_wave](ocean_wave.md) | Sóng biển phi tuyến | Phổ sóng biển Gerstner/Stokes có hướng với tán sắc trọng lực–mao dẫn và phao trôi. |
| [porous_flow](porous_flow.md) | Dòng Darcy trong môi trường xốp | Dòng chảy Darcy 2D qua môi trường xốp không đồng nhất kèm vận chuyển thuốc nhuộm. |
| [rayleigh_benard](rayleigh_benard.md) | Đối lưu Rayleigh–Bénard | Đối lưu nhiệt Boussinesq 2D chuyển từ dẫn nhiệt sang cuộn đối lưu và cột nhiệt. |
| [rayleigh_taylor](rayleigh_taylor.md) | Bất ổn định Rayleigh–Taylor | Chất lưu nặng trên chất lưu nhẹ trên lưới 96×64: gợn sóng lớn thành ngón và cuộn xoáy kiểu nấm. |
| [shock_tube](shock_tube.md) | Ống sốc Euler 1D | Phương trình Euler nén được 1D với thông lượng HLL và bước con CFL. |
| [sph](sph.md) | Hạt lỏng SPH | Thủy động lực học hạt mịn 2D với hạt nhân Poly6, Spiky và lưới băm không gian. |
| [vortex](vortex.md) | Động lực học xoáy điểm | Xoáy điểm lý tưởng 2D theo cơ học Hamilton với lõi làm mềm và lưỡng cực xoáy. |

## 3. Sóng, Quang học & Địa chấn

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [chladni](chladni.md) | Hình Chladni trên bản rung | Mode riêng bản rung 2D hình chữ nhật/tròn và hạt cát lắng dọc theo đường nút. |
| [em_wave](em_wave.md) | Sóng điện từ Maxwell 1D | Bộ giải Maxwell FDTD 1D trên lưới Yee cho E_y và B_z với biên hấp thụ Mur. |
| [fourier_optics](fourier_optics.md) | Quang học Fourier & nhiễu xạ | Nhiễu xạ vô hướng 2D 64×64 bằng FFT: vân Fraunhofer và Fresnel từ khẩu độ. |
| [rayoptics](rayoptics.md) | Phòng thí nghiệm quang hình học | Truy vết tia sáng 2D: gương cầu, thấu kính mỏng, khúc xạ Snell và tán sắc lăng kính. |
| [seismic](seismic.md) | Sóng đàn hồi địa chấn 2D | Truyền sóng P-SV trên lưới FDTD vận tốc–ứng suất với mặt tự do, vỏ phân tầng và đứt gãy. |
| [sine_gordon](sine_gordon.md) | Soliton Sine-Gordon | Phương trình sine-Gordon 1D với kink, antikink, breather và gói phonon. |
| [soliton](soliton.md) | Soliton KdV | Phương trình Korteweg-de Vries 1D giải bằng Fourier tách bước + RK4, va chạm đàn hồi. |
| [wave](wave.md) | Giao thoa sóng | Phương trình sóng 2D có tắt dần: khe đôi Young, bể sóng, mode dừng và nón Mach. |

## 4. Điện từ & Plasma

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [electrostatic](electrostatic.md) | Tĩnh điện 2D | Bộ giải Poisson/Laplace 2D bằng SOR với điện tích kéo thả và ô dẫn điện nối đất. |
| [maxwell_2d](maxwell_2d.md) | Phương trình Maxwell 2D (FDTD TMz) | Lưới điện từ trường TMz 128×96 bằng FDTD với vật cản điện môi, biên hấp thụ và chế độ xem Ez/Hy/năng lượng. |
| [mhd](mhd.md) | Thủy động lực học từ (MHD) | MHD không nén được 2D dạng xoáy–từ thông với bộ giải Poisson phổ và khuếch tán. |
| [plasma](plasma.md) | Plasma hạt tích điện | Hạt tích điện đẩy bằng bộ tích phân Boris trong điện–từ trường: trôi ExB, bẫy từ, bẫy Penning. |
| [plasma_pic](plasma_pic.md) | Plasma PIC (1D) | Mô phỏng PIC tĩnh điện tuần hoàn 1D với phân bổ CIC, trường Poisson E và leapfrog. |
| [spin_wave](spin_wave.md) | Sóng spin & magnon | Chuỗi spin Heisenberg cổ điển 1D theo Landau–Lifshitz–Gilbert dưới trao đổi và Zeeman. |

## 5. Thiên văn, Hấp dẫn & Tương đối

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [blackhole](blackhole.md) | Thấu kính hấp dẫn lỗ đen | Bẻ cong tia sáng Schwarzschild từng pixel: bóng tối, vòng photon, vòng Einstein và đĩa bồi tụ. |
| [grav_wave](grav_wave.md) | Sóng hấp dẫn Chirp | Hệ đôi sao/lỗ đen co quỹ đạo phát sóng hấp dẫn tứ cực với tần số tăng dần. |
| [nbody](nbody.md) | Trọng lực N vật thể | Hệ N thiên thể dùng cây tứ phân Barnes-Hut và bước symplectic leapfrog bảo toàn năng lượng. |
| [orbital3d](orbital3d.md) | Cơ học quỹ đạo 3D | Phòng thí nghiệm quỹ đạo 3D tương tác với camera phối cảnh và vệt quỹ đạo 3D. |
| [orbital_resonance](orbital_resonance.md) | Cộng hưởng quỹ đạo | Bài toán 3 vật thể hạn chế với hành tinh kiểu Sao Mộc và tiểu hành tinh: khe Kirkwood và cụm Trojan L4/L5. |
| [precession](precession.md) | Tiến động quỹ đạo | Tiến động điểm cận nhật tương đối tính dưới hiệu chỉnh 1/r⁴ (Sao Thủy / sao S2). |
| [relativity](relativity.md) | Hiệu ứng Doppler tương đối | Mặt sóng ánh sáng nguồn chuyển động: chùm mặt sóng, dịch Doppler, quang sai và giãn nở thời gian. |
| [spiral_galaxy](spiral_galaxy.md) | Sóng mật độ thiên hà xoắn ốc | Mô hình sóng mật độ Lin–Shu 2D trong thế năng lôgarit với đường cong quay phẳng. |
| [three_body](three_body.md) | Bài toán ba vật thể | Ba khối điểm hút nhau: quỹ đạo hình số tám, tam giác Lagrange và tán xạ hỗn loạn. |

## 6. Lượng tử & Vật liệu

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [bloch](bloch.md) | Dao động Bloch | Gói sóng lượng tử 1D trên vòng tuần hoàn trong thế mạng cosin và lực không đổi. |
| [cahn_hilliard](cahn_hilliard.md) | Phân tách pha Cahn-Hilliard | Phân tách spinodal và thô hóa của hỗn hợp nhị phân trên lưới tuần hoàn 64×64. |
| [crystal_growth](crystal_growth.md) | Mọc tinh thể nhánh cây | Kết tinh nhánh cây giới hạn khuếch tán có dị hướng, siêu lạnh và đối xứng 6/4/đẳng hướng. |
| [gpe](gpe.md) | Ngưng tụ Bose–Einstein | Phương trình Gross–Pitaevskii 2D split-step Fourier: xoáy lượng tử, soliton tối và rối lượng tử. |
| [hydrogen](hydrogen.md) | Quỹ đạo nguyên tử Hydro | Mặt cắt 2D hàm sóng Hydro \|ψ_nlm\|² với cầu điều hòa thực, đa thức Laguerre và tô màu pha. |
| [phonon_lattice](phonon_lattice.md) | Mạng phonon 2D | Mạng vuông 2D khối lượng–lò xo: mode chuẩn, đường tán sắc và dao động nhiệt. |
| [quantum](quantum.md) | Gói sóng lượng tử | Schrödinger 2D bằng tách bước Fourier: khe đôi, xuyên hầm rào, bẫy điều hòa. |
| [quantum_walk](quantum_walk.md) | Bước đi lượng tử | Bước đi lượng tử lan truyền ballistic với giao thoa lượng tử, so sánh với bước đi ngẫu nhiên cổ điển. |
| [quasicrystal](quasicrystal.md) | Quasicrystal & nhiễu xạ | Mẫu sóng phẳng bán tuần hoàn n tia và ảnh nhiễu xạ FFT tương ứng. |

## 7. Hỗn loạn & Phân dạng

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [billiards](billiards.md) | Bi-a hỗn loạn | Bi-a 2D trên bàn Sinai, Bunimovich, hình tròn, hình nấm với phân kỳ Lyapunov hàm mũ. |
| [chaos_map](chaos_map.md) | Ánh xạ hỗn loạn & phân nhánh | Ánh xạ rời rạc Logistic, Hénon, Standard, Tent với giản đồ phân nhánh và mạng nhện. |
| [chua_circuit](chua_circuit.md) | Mạch Chua | Mạch hỗn loạn tự trị với điốt Chua tạo hấp dẫn hai cuộn xoáy (double scroll) 3D. |
| [fractal](fractal.md) | Khám phá Fractal | Mandelbrot, Julia, Burning Ship, Newton, Tricorn, Celtic, Phoenix và Multibrot. |
| [lorenz](lorenz.md) | Hấp dẫn lạ | Bốn hấp dẫn lạ 3D cổ điển (Lorenz, Rössler, Aizawa, Thomas) tích phân RK4. |
| [magnetic_pendulum](magnetic_pendulum.md) | Hỗn loạn con lắc từ | Quả lắc từ tính 2D chịu lực hút nam châm, tắt dần, kích tuần hoàn và lưu vực phân dạng. |
| [mandelbulb](mandelbulb.md) | Phân dạng Mandelbulb 3D | Mandelbulb 3D dò tia bằng ước lượng khoảng cách với ánh sáng bóng và tô màu bẫy quỹ đạo. |
| [raymarch3d](raymarch3d.md) | Fractal 3D dò tia hình cầu | Phòng trưng bày SDF 3D: Mandelbulb, Mandelbox, Menger, Gyroid và Nút xuyến. |
| [rossler_attractor](rossler_attractor.md) | Hệ hút Rössler | Hệ Rössler 3D tích phân RK4: xoắn ốc nở ra rồi gập theo trục z tạo dải băng hỗn loạn. |

## 8. Vật lý thống kê & Nhiệt động

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [brownian](brownian.md) | Chuyển động Brown & Langevin | Hạt Langevin 2D với lực cản, nhiễu nhiệt, bẫy quang, tự đẩy và đồ thị MSD(t). |
| [galton](galton.md) | Bàn Galton & Monte Carlo | Bi rơi qua lưới chốt tạo phân bố nhị thức, kèm Monte Carlo ước lượng Pi và bước ngẫu nhiên. |
| [hard_disks](hard_disks.md) | Động lực học đĩa cứng | Khí đĩa cứng 2D va chạm đàn hồi, điều nhiệt và phân bố tốc độ Maxwell-Boltzmann. |
| [heat_engine](heat_engine.md) | Động cơ nhiệt | Động cơ piston khí lý tưởng với giản đồ P–V và hai nguồn nhiệt nóng/lạnh. |
| [heat_flow](heat_flow.md) | Truyền nhiệt | Khuếch tán nhiệt 2D không đồng nhất với nguồn, điểm hút và cọ vẽ. |
| [ising](ising.md) | Mô hình Ising | Monte Carlo Ising 2D (Metropolis, checkerboard, Kawasaki, Wolff), đo Cv/χ/Binder trực tuyến. |
| [ising_3d](ising_3d.md) | Mô hình Ising 3D | Ising lập phương 3D bằng Metropolis: từ hóa tự phát, vách đô-men và chuyển pha Tc ≈ 4,51 J. |
| [molecular_dynamics](molecular_dynamics.md) | Động lực học phân tử Lennard-Jones | Chất lỏng Lennard-Jones 2D với Verlet vận tốc, bộ điều nhiệt và hàm phân bố xuyên tâm g(r). |
| [percolation](percolation.md) | Thấm & cụm liên kết | Thấm nút/cạnh 2D với union-find, phát hiện cụm xuyên mạng và ngưỡng tới hạn p_c ≈ 0,5927. |
| [sandpile](sandpile.md) | Đống cát Abel | Đống cát Abel 2D ngưỡng đổ 4, theo dõi sự kiện lở và tự tổ chức tới trạng thái tới hạn. |
| [stochastic_resonance](stochastic_resonance.md) | Cộng hưởng ngẫu nhiên | Hạt trong thế hai hố được kích thích tuần hoàn, có giảm chấn và nhiễu Gauss. |

## 9. Hoa văn, Sinh học & Hệ phức hợp

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [boids](boids.md) | Đàn chim Boids (Flocking) | Mô phỏng đàn chim Reynolds với tách đàn, đồng hướng, kết tụ và điểm hút/đẩy. |
| [bz_reaction](bz_reaction.md) | Phản ứng Belousov–Zhabotinsky | Môi trường Oregonator dễ kích thích: sóng chất hoạt hóa tự xúc tác và sóng xoắn ốc. |
| [dla](dla.md) | Kết tụ giới hạn khuếch tán (DLA) | Hạt bước ngẫu nhiên dính vào cụm tạo cấu trúc phân dạng: DLA hướng tâm, Eden, thấm ngẫu nhiên. |
| [epidemic](epidemic.md) | Mô phỏng dịch bệnh SIR không gian | Tự động thể dịch bệnh SIR/SEIR không gian với thao tác lây nhiễm và cách ly. |
| [fitzhugh_nagumo](fitzhugh_nagumo.md) | Môi trường kích thích FitzHugh–Nagumo | Nơ-ron hai biến trên mô 2D: xung điện thế hoạt động, vệt trơ và sóng xoắn ốc tự quay. |
| [hopfield](hopfield.md) | Trí nhớ mạng Hopfield | Mạng nơ-ron hồi quy lưu mẫu chữ cái bằng trọng số Hebb và khôi phục từ trạng thái nhiễu. |
| [izhikevich_network](izhikevich_network.md) | Mạng nơ-ron tăng vọt Izhikevich | Mạng 100 nơ-ron với synapse hưng phấn/ức chế: điện thế màng, pháo hiệu và nhịp đồng bộ. |
| [kuramoto](kuramoto.md) | Đồng bộ hóa Kuramoto | Các bộ dao động pha ghép nối trên vòng tròn: tự đồng bộ và động lực tham số trật tự. |
| [lenia](lenia.md) | Tự động thể liên tục Lenia | Tự động thể di động liên tục 2D với hạt nhân vòng và hàm tăng trưởng Gauss. |
| [lotka_volterra](lotka_volterra.md) | Mô hình săn mồi–con mồi Lotka–Volterra | Quần thể săn mồi–con mồi với quỹ đạo khép kín trên mặt phẳng pha và dao động lệch pha. |
| [phyllotaxis](phyllotaxis.md) | Sắp xếp lá góc vàng | Các mầm mô phân sinh phát ra theo góc phân kỳ với lực kéo xoắn ốc. |
| [physarum](physarum.md) | Nấm nhầy Physarum | Hàng nghìn tác nhân cảm nhận chất dẫn dụ ba hướng, tiết pheromone tạo mạng lưới vận chuyển. |
| [reaction](reaction.md) | Phản ứng – Khuếch tán | Gray-Scott, FitzHugh-Nagumo, Brusselator và Barkley tạo hoa văn san hô, mê cung, sóng xoắn. |
| [slime_mold](slime_mold.md) | Nấm nhầy *Physarum polycephalum* | Bốn chế độ sinh học: foraging, giải mê cung Tero–Nakagaki, shuttle streaming và trí nhớ. |
| [turing](turing.md) | Hoa văn Turing | Phản ứng–khuếch tán Gierer–Meinhardt giữa chất hoạt hóa ngắn và ức chế dài tạo chấm, sọc, mê lộ. |

## 10. Tự động ô bào, Giao thông & Địa vật lý

| Mô phỏng | Tên tiếng Việt | Mô tả |
|---|---|---|
| [celauto](celauto.md) | Vườn tự động ô bào | Conway Life, HighLife, Brian's Brain, Rule 110, Wireworld và Kiến Langton có cọ vẽ. |
| [erosion](erosion.md) | Xói mòn địa hình thủy lực | Bản đồ độ cao fractal bị hàng nghìn giọt nước bào mòn trầm tích và bồi lắng thung lũng. |
| [falling_sand](falling_sand.md) | Cát rơi tự động ô bào | Hộp cát vật liệu: cát, nước, lửa bén dầu, hơi nước ngưng tụ và cây hút nước. |
| [traffic](traffic.md) | Giao thông ô tô (CA Nagel–Schreckenberg) | Tự động thể giao thông đa làn trên đường vành đai với xe tự lái, chuyển làn và tắc nghẽn ma. |
| [wildfire](wildfire.md) | Lan truyền cháy rừng tự động ô bào | Cháy rừng trên bản đồ độ cao với nhiên liệu, tàn lửa bay theo gió và dải nước chặn lửa. |
