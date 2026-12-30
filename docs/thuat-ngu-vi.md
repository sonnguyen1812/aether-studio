# Thuật ngữ Anh – Việt trong Aether

Tài liệu này tổng hợp các thuật ngữ khoa học và mô phỏng xuất hiện xuyên suốt Aether (tên tham số, mô tả kịch bản, giải thích trong `web/i18n_sims_*.js` và mã nguồn `crates/aether-core/src/sims/*.rs`). Mỗi dòng gồm thuật ngữ tiếng Anh, cách diễn đạt tiếng Việt thống nhất và giải thích ngắn một câu.

Quy ước: ưu tiên thuật ngữ Hán – Việt đã phổ biến trong giáo trình vật lý Việt Nam; với các từ chuyên ngành chưa có chuẩn hoá rõ (stigmergy, shuttle streaming, boids, breather...) giữ nguyên tiếng Anh kèm chú giải để tránh gây hiểu nhầm.

## 1. Cơ học

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Inertia | Quán tính | Xu hướng của vật giữ nguyên trạng thái chuyển động khi không có ngoại lực. |
| Angular momentum | Mômen động lượng | Đại lượng bảo toàn L = r × p đặc trưng cho chuyển động quay. |
| Torque | Mômen lực | Đại lượng đo tác dụng làm thay đổi trạng thái quay quanh một trục. |
| Normal mode | Mode chuẩn (dạng dao động riêng) | Kiểu dao động đồng pha của hệ nhiều bậc tự do với một tần số riêng xác định. |
| Beating | Phách (giao thoa nhịp) | Biên độ dao động chậm khi hai tần số gần nhau chồng chập lên nhau. |
| Damping | Làm tắt (suy giảm) | Lực tiêu tán năng lượng tỉ lệ với vận tốc làm biên độ giảm dần. |
| Resonance | Cộng hưởng | Biên độ tăng mạnh khi tần số kích thích trùng với tần số riêng của hệ. |
| Elastic collision | Va chạm đàn hồi | Va chạm bảo toàn cả động lượng lẫn động năng. |
| Verlet integration | Tích phân Verlet | Sơ đồ tích phân thời gian đối xứng, bảo toàn năng lượng tốt cho hệ hạt. |
| Mass-spring system | Hệ khối lượng – lò xo | Mô hình rời rạc gồm các khối lượng nối với nhau bằng lò xo đàn hồi. |
| Soliton | Soliton (sóng đơn độc) | Sóng phi tuyến không tán sắc, giữ nguyên dạng và vận tốc khi va chạm. |
| Kink / Antikink | Kink / phản kink | Nghiệm chuyển tiếp tô-pô giữa hai giếng thế của phương trình sine-Gordon. |
| Breather | Breather (sóng thở) | Nghiệm soliton dao động tuần hoàn, co và giãn tại chỗ. |
| Fermi–Pasta–Ulam–Tsingou (FPUT) chain | Chuỗi Fermi–Pasta–Ulam–Tsingou | Chuỗi lò xo phi tuyến mô phỏng sự trở lại năng lượng về mode ban đầu thay vì cân bằng nhiệt. |
| Recurrence | Sự lặp lại năng lượng | Hiện tượng năng lượng tập trung trở lại mode đầu tiên trong chuỗi FPUT yếu phi tuyến. |
| Alpha/beta nonlinearity | Phi tuyến bậc α/β | Số hạng lò xo bậc hai (α) và bậc ba (β) ghép các mode chuẩn trong chuỗi FPUT. |

## 2. Chất lỏng

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Potential flow | Dòng chảy thế | Dòng lý tưởng không xoáy, không nhớt, mô tả bằng thế vận tốc. |
| Stream function | Hàm dòng | Hàm có đường đồng mức chính là các đường dòng của dòng chảy 2D. |
| Vorticity | Độ xoáy | Đại lượng đo mức độ xoáy cục bộ của trường vận tốc (curl u). |
| Circulation | Hoàn lưu | Tích phân đường của vận tốc dọc theo một vòng kín. |
| Point vortex | Xoáy điểm | Mô hình xoáy lý tưởng tập trung toàn bộ hoàn lưu tại một điểm. |
| Vortex dipole | Lưỡng cực xoáy | Cặp xoáy trái dấu gần nhau tạo dòng phun về một phía. |
| Kármán vortex street | Đường xoáy Kármán | Chuỗi xoáy luân phiên trái dấu hình thành sau vật cản. |
| Conformal mapping | Ánh xạ bảo giác | Biến đổi giải tích bảo toàn góc, dùng biến hình trụ thành cánh Joukowski. |
| Angle of attack | Góc tấn | Góc giữa dây cung cánh và chiều dòng chảy tới. |
| Lift | Lực nâng | Thành phần lực khí động vuông góc với dòng chảy tới. |
| Reynolds number | Số Reynolds | Tỉ số lực quán tính trên lực nhớt, đặc trưng cho chế độ chảy. |
| Lattice Boltzmann method | Phương pháp Boltzmann mạng | Rời rạc hoá hàm phân bố hạt trên lưới với bước va chạm – truyền. |
| BGK collision | Va chạm BGK | Xấp xỉ thư giãn đơn thời gian (Bhatnagar–Gross–Krook) về phân bố cân bằng. |
| Bounce-back | Phản hồi (bounce-back) | Điều kiện biên phản xạ quần thể hạt để mô phỏng vật cản không trượt. |
| Smoothed Particle Hydrodynamics (SPH) | Thuỷ động lực học hạt trơn | Phương pháp không lưới xấp xỉ trường bằng nội suy hạt qua hạt nhân làm trơn. |
| Darcy flow | Dòng Darcy | Dòng thấm qua môi trường rỗng tuân theo định luật Darcy u tỉ lệ −∇p. |
| Permeability | Độ thấm | Khả năng cho chất lỏng thấm qua môi trường rỗng. |
| Buoyancy | Lực nổi | Lực hướng lên do chênh lệch áp suất của chất lưu trong trọng trường. |
| Rayleigh–Taylor instability | Bất ổn định Rayleigh–Taylor | Sự đảo trộn khi chất lỏng nặng nằm trên chất lỏng nhẹ trong trọng trường. |
| Kelvin–Helmholtz instability | Bất ổn định Kelvin–Helmholtz | Cuộn xoáy giao diện do chênh lệch vận tốc giữa hai lớp chảy. |
| Boussinesq approximation | Xấp xỉ Boussinesq | Bỏ qua biến thiên mật độ ngoại trừ số hạng lực nổi do nhiệt độ gây ra. |
| Atwood number | Số Atwood | Tỉ số tương phản mật độ At = (ρ₂ − ρ₁)/(ρ₂ + ρ₁) điều khiển tốc độ tăng trưởng bất ổn định Rayleigh–Taylor. |
| Streamfunction–vorticity formulation | Dạng hàm dòng – độ xoáy | Cách viết dòng chảy 2D không nén được theo độ xoáy và hàm dòng qua ∇²ψ = −ω. |

## 3. Sóng và âm học

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Wave equation | Phương trình sóng | Phương trình đạo hàm riêng bậc hai mô tả lan truyền sóng. |
| Interference | Giao thoa | Chồng chập sóng tạo vân cực đại và cực tiểu. |
| Standing wave | Sóng dừng | Sóng có biên độ dao động tại chỗ, hình thành từ sóng tới và sóng phản xạ. |
| Double-slit experiment | Thí nghiệm khe đôi | Thí nghiệm Young cho thấy tính chất sóng khi qua hai khe hẹp. |
| Mach cone | Nón Mach | Mặt bao của sóng xung kích khi nguồn chuyển động nhanh hơn tốc độ âm. |
| Dispersion relation | Quan hệ tán sắc | Liên hệ giữa tần số và số sóng ω(k) của sóng. |
| Refraction | Khúc xạ | Sự đổi hướng lan truyền khi sóng đi qua mặt phân cách môi trường. |
| Snell's law | Định luật Snell | Hệ thức n₁ sin θ₁ = n₂ sin θ₂ mô tả góc khúc xạ. |
| Nodal line | Đường nút | Tập hợp các điểm đứng yên trên màng rung, nơi cát tụ lại (Chladni). |
| Eigenmode | Mode riêng | Dạng dao động dừng của hệ với một tần số riêng xác định. |
| Kymograph | Biểu đồ không – thời gian | Đồ thị trục không gian – thời gian biểu diễn chuyển động của sóng. |
| Absorbing boundary | Biên hấp thụ | Điều kiện biên hấp thụ sóng tới để tránh phản xạ giả (ví dụ điều kiện Mur). |
| Fabry–Perot cavity | Hốc Fabry–Perot | Hốc quang gồm hai gương phản xạ tạo cộng hưởng qua nhiều lần phản xạ. |
| Perfectly matched layer (PML) / Sponge layer | Lớp hấp thụ hoàn hảo (PML) / lớp bọt biển | Vùng biên tiêu tán dần sóng đi ra (qua độ dẫn hoặc tắt dần nhân tạo) để tránh phản xạ giả. |

## 4. Điện từ và quang học

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Maxwell's equations | Phương trình Maxwell | Hệ phương trình mô tả sự liên hệ và biến thiên của điện trường, từ trường. |
| FDTD | Sai phân hữu hạn miền thời gian | Phương pháp rời rạc hoá không gian – thời gian để giải phương trình Maxwell. |
| Yee grid | Lưới Yee | Lưới so le đặt E và B lệch nửa bước để bảo toàn chính xác rô-to. |
| Dielectric | Điện môi | Vật liệu phân cực được, làm chậm và phản xạ một phần sóng điện từ. |
| Plasma | Plasma | Khí ion hoá gồm ion và electron tự do, dẫn điện mạnh. |
| Debye length | Độ dài Debye | Thang độ dài che chắn điện tích trong plasma. |
| Particle-in-Cell (PIC) | Hạt – trong – ô | Phương pháp lai hạt/lưới mô phỏng plasma, dùng trọng số CIC. |
| Ray tracing | Truy vết tia | Mô phỏng đường truyền tia sáng bằng hình học tia. |
| Thin lens | Thấu kính mỏng | Mô hình thấu kính lý tưởng tuân theo công thức ảnh 1/f. |
| Dispersion (prism) | Tán sắc (lăng kính) | Chiết suất phụ thuộc bước sóng làm các màu lệch khác nhau. |
| Aberration | Quang sai | Biến dạng góc của tia sáng do nguồn chuyển động tương đối tính. |
| 2D Maxwell FDTD | FDTD Maxwell 2D | Sơ đồ lưới Yee hai chiều tích phân phương trình Maxwell theo bước thời gian nhảy cóc. |
| TMz polarization | Phân cực TMz | Mode điện từ 2D có từ trường H_z vuông góc mặt phẳng và điện trường (E_x, E_y) trong mặt phẳng. |

## 5. Lượng tử

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Wave packet | Gói sóng | Chồng chập các sóng phẳng tạo nên hạt lượng tử khu trú trong không gian. |
| Schrödinger equation | Phương trình Schrödinger | Phương trình cơ bản mô tả tiến hoá của hàm sóng theo thời gian. |
| Split-step Fourier | Tách bước Fourier | Sơ đồ số luân phiên toán tử động năng (FFT) và toán tử thế năng. |
| Bloch oscillation | Dao động Bloch | Hạt trong mạng tuần hoàn dưới lực không đổi dao động tuần hoàn thay vì trôi. |
| Wannier–Stark ladder | Thang Wannier–Stark | Phổ năng lượng rời rạc cách đều của hạt trong thế tuần hoàn cộng điện trường. |
| Landau–Zener transition | Chuyển mức Landau–Zener | Xác suất chuyển trạng thái khi hệ đi qua điểm giao cắt tránh được. |
| Quantum tunneling | Xuyên hầm lượng tử | Hạt xuyên qua hàng rào thế có độ cao lớn hơn năng lượng của nó. |
| Wavefunction | Hàm sóng | Hàm phức mô tả trạng thái lượng tử, bình phương môđun là mật độ xác suất. |
| Band structure | Cấu trúc vùng | Các dải năng lượng được phép của electron trong tinh thể tuần hoàn. |
| Discrete-time quantum walk | Bước đi lượng tử rời rạc thời gian | Tương tự lượng tử của bước đi ngẫu nhiên: toán tử coin quay trạng thái trong rồi dịch chuyển có điều kiện trên lưới. |
| Coin operator | Toán tử coin | Phép quay unita trên trạng thái nội tại được áp ở mỗi bước của bước đi lượng tử rời rạc. |
| Hadamard coin | Coin Hadamard | Toán tử coin hai trạng thái đối xứng H = (1/√2)[[1, 1], [1, −1]] tạo lan toả ballistic cân bằng. |
| Ballistic vs diffusive spreading | Lan toả ballistic và khuếch tán | Phân biệt độ rộng gói sóng tăng tỉ lệ t (lượng tử kết hợp) với tỉ lệ √t (bước ngẫu nhiên/khuếch tán). |
| Decoherence / Dephasing | Mất kết hợp / Khử pha | Mất đồng bộ pha lượng tử do tương tác môi trường hoặc đo lường, chuyển lan toả ballistic thành khuếch tán. |
| Inverse participation ratio (IPR) | Tỉ số tham gia nghịch (IPR) | Đại lượng đo mức khu trú của hàm sóng, bằng 1/N khi delocalized và tiến tới 1 khi khu trú tại một điểm. |

## 6. Nhiệt động lực học

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Thermodynamics | Nhiệt động lực học | Ngành vật lý nghiên cứu năng lượng, nhiệt và entropy. |
| Heat equation | Phương trình nhiệt | Phương trình khuếch tán ∂T/∂t = α∇²T mô tả truyền nhiệt. |
| Thermal diffusion | Khuếch tán nhiệt | Sự lan toả nhiệt từ vùng nóng sang vùng lạnh. |
| Heat capacity | Nhiệt dung | Lượng nhiệt cần để tăng nhiệt độ thêm một đơn vị. |
| Adiabatic | Đoạn nhiệt | Quá trình không trao đổi nhiệt với môi trường. |
| Isothermal | Đẳng nhiệt | Quá trình xảy ra ở nhiệt độ không đổi. |
| Heat engine | Động cơ nhiệt | Thiết bị chuyển nhiệt thành công cơ học giữa hai nguồn nhiệt. |
| PV diagram | Giản đồ P–V | Đồ thị áp suất theo thể tích của chu trình nhiệt động. |
| Carnot efficiency | Hiệu suất Carnot | Giới hạn hiệu suất tối đa 1 − T_lạnh/T_nóng của động cơ nhiệt. |
| Thermostat | Bộ điều nhiệt | Cơ chế duy trì nhiệt độ của hệ hạt trong mô phỏng (ví dụ co giãn vận tốc). |
| Maxwell–Boltzmann distribution | Phân bố Maxwell–Boltzmann | Phân bố thống kê tốc độ hạt trong khí cân bằng nhiệt. |

## 7. Hỗn loạn và hệ phức hợp

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Chaos | Hỗn loạn | Hệ tất định nhưng nhạy cảm phi tuyến với điều kiện đầu. |
| Lyapunov exponent | Số mũ Lyapunov | Tốc độ phân kỳ theo hàm mũ của các quỹ đạo lân cận. |
| Strange attractor | Hấp dẫn kỳ lạ | Hấp dẫn có cấu trúc phân hình với chiều không nguyên. |
| Rössler attractor | Hấp dẫn Rössler | Hệ ba chiều kéo – gấp quanh một điểm bất ổn định. |
| Hénon map | Ánh xạ Hénon | Ánh xạ rời rạc hai chiều mẫu mực cho hỗn loạn. |
| Bifurcation | Phân nhánh | Sự thay đổi cấu trúc nghiệm khi biến tham số đi qua điểm tới hạn. |
| Period doubling | Nhân đôi chu kỳ | Chuỗi phân nhánh chu kỳ dẫn tới hỗn loạn (kịch bản Feigenbaum). |
| Logistic map | Ánh xạ logistic | Mô hình rời rạc x_{n+1} = r x_n(1 − x_n) của tăng trưởng dân số. |
| Sinai billiard | Bi-a Sinai | Bàn bi-a vuông có chướng ngại tròn, mẫu mực của hỗn loạn Hamilton. |
| Ergodicity | Tính ergodic | Trung bình theo thời gian bằng trung bình theo tập trong không gian pha. |
| Cellular automaton | Tự động tế bào | Hệ lưới rời rạc cập nhật trạng thái theo quy tắc địa phương. |
| Rule 110 | Luật 110 | Tự động tế bào 1D có khả năng tính toán phổ dụng (đầy đủ Turing). |
| Percolation | Thấm (percolation) | Sự xuất hiện cụm liên thông bao trùm khi tăng xác suất mở ô. |
| Critical threshold (p_c) | Ngưỡng tới hạn | Giá trị xác suất mà tại đó xảy ra chuyển pha thấm. |
| Turing pattern | Hoa văn Turing | Hoa văn hình thành từ hệ khuếch tán – phản ứng có hoạt chất và chất ức chế. |
| Reaction–diffusion | Khuếch tán – phản ứng | Lớp phương trình kết hợp phản ứng hoá học với khuếch tán. |
| Belousov–Zhabotinsky reaction | Phản ứng Belousov–Zhabotinsky | Phản ứng hoá học dao động tạo sóng xoắn ốc và sóng đích. |
| FitzHugh–Nagumo model | Mô hình FitzHugh–Nagumo | Mô hình hai biến của môi trường kích thích lan truyền điện thế hoạt động. |
| Refractory period | Thời kỳ trơ | Khoảng thời gian môi trường kích thích không thể đáp ứng trở lại. |
| Spiral wave | Sóng xoắn ốc | Sóng tự duy trì quay quanh một tâm xoắn trong môi trường kích thích. |
| Stochastic resonance | Cộng hưởng ngẫu nhiên | Nhiễu giúp tín hiệu yếu được khuếch đại trong thế hai giếng. |
| Spinodal decomposition | Phân tách spinodal | Tách pha tự phát không cần mầm trong hỗn hợp bất ổn nhiệt động. |
| Cahn–Hilliard equation | Phương trình Cahn–Hilliard | Phương trình mô tả tách pha và thô hoá vi cấu trúc. |

## 8. Mạng, sinh học và nấm nhầy (slime mold)

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Stigmergy | Stigmergy (phối hợp qua dấu vết) | Phối hợp gián tiếp qua dấu vết môi trường mà cá thể để lại. |
| Chemotaxis | Hoá hướng động | Chuyển động định hướng theo gradient nồng độ hoá chất. |
| Negative chemotaxis / Aversion | Hoá hướng động âm (né tránh) | Di chuyển tránh xa chất hoá học bất lợi. |
| Pheromone trail | Vệt pheromone | Dấu hoá chất do cá thể tiết ra để dẫn đường cho đồng loại. |
| Physarum polycephalum | Nấm nhầy đa đầu | Loài nấm nhầy dùng làm mô hình mạng vận chuyển thông minh. |
| Plasmodium | Thể biến dạng (plasmodium) | Khối nguyên sinh chất đa nhân của nấm nhầy. |
| Vein network | Mạng gân (mạng ống) | Mạng ống nội bào dẫn chất dinh dưỡng trong nấm nhầy. |
| Adaptive conductance network | Mạng dẫn truyền thích nghi | Mô hình Tero–Nakagaki cập nhật độ dẫn của ống theo lưu lượng. |
| Conductance | Độ dẫn | Đại lượng D tỉ lệ giữa lưu lượng và chênh lệch áp suất trong ống. |
| Poiseuille flow | Dòng Poiseuille | Dòng nhớt trong ống tròn có lưu lượng tỉ lệ với bán kính luỹ thừa bốn. |
| Kirchhoff current law | Định luật Kirchhoff về dòng | Tổng lưu lượng vào một nút bằng tổng lưu lượng ra (bảo toàn khối lượng). |
| Tube reinforcement / pruning | Củng cố / cắt tỉa ống | Ống nhiều lưu lượng nở ra, ống ít dùng teo đi: dD/dt = Q^γ − μD (Q là lưu lượng). |
| Shuttle streaming | Dòng chảy con thoi | Dòng nguyên sinh chất đảo chiều tuần hoàn trong mạng ống nấm nhầy. |
| Peristaltic contraction | Co bóp nhu động | Sóng co cơ actomyosin bóp ống tạo chênh lệch áp suất. |
| Actomyosin oscillator | Dao động actomyosin | Bộ tạo nhịp hoá – cơ gây co bóp tuần hoàn của thành ống. |
| Kuramoto phase coupling | Ghép pha Kuramoto | Mô hình đồng bộ pha giữa các dao động tử liên kết. |
| Shear stress | Ứng suất cắt | Lực ma sát trên đơn vị diện tích do dòng chảy tác lên thành ống. |
| Habituation | Quen hoá (thích nghi) | Giảm dần phản ứng với kích thích lặp lại không gây hại. |
| Spontaneous recovery | Hồi phục tự phát | Phản ứng quay trở lại sau thời gian không còn kích thích. |
| Anticipation | Dự đoán (đón trước) | Phản ứng chuẩn bị trước với kích thích định kỳ, ví dụ sốc khô. |
| Foraging | Kiếm ăn | Tìm kiếm và khai thác các nguồn dinh dưỡng phân tán. |
| Sensor angle / Sensor offset | Góc cảm biến / Độ lệch cảm biến | Ba điểm dò trước, trái, phải mà tác nhân nấm nhầy lấy mẫu vệt. |
| Trail decay and diffusion | Suy giảm và khuếch tán vệt | Vệt pheromone mờ dần theo thời gian và lan sang các ô lân cận. |
| Morphogenesis | Phát sinh hình thái | Quá trình tạo hình dạng mô trong phát triển sinh vật. |
| Activator–inhibitor | Hoạt chất – ức chế | Cơ chế Gierer–Meinhardt với hoạt chất tác dụng ngắn và chất ức chế lan xa. |
| Boids / Flocking | Đàn Boids / lập bầy | Mô hình bầy đàn Reynolds với tách xa, căn chỉnh và gắn kết. |
| Emergence | Tính nổi lên (emergence) | Hành vi tập thể phức tạp nảy sinh từ tương tác cục bộ đơn giản. |
| Hopfield network | Mạng Hopfield | Mạng nơ-ron hồi quy lưu mẫu bằng luật Hebb và hạ dần năng lượng. |
| Hebbian learning | Học Hebb | Quy tắc tăng trọng số synapse khi hai nơ-ron kích hoạt đồng thời. |
| Izhikevich neuron | Nơ-ron Izhikevich | Mô hình nơ-ron bắn xung hai biến đơn giản, tái tạo nhiều kiểu bắn. |
| Action potential | Điện thế hoạt động | Xung điện lan truyền dọc sợi thần kinh. |
| Tonic spiking | Bắn xung đều đặn (tonic spiking) | Kiểu nơ-ron bắn xung liên tục, đều đặn khi nhận dòng kích thích không đổi. |
| Bursting | Bắn xung theo cụm (bursting) | Xen kẽ các đợt bắn xung nhanh với giai đoạn im lặng phục hồi. |
| Synaptic coupling | Ghép synapse | Truyền dòng kích thích giữa các nơ-ron qua trọng số synapse để phối hợp hoạt động mạng. |
| Synchronization index | Chỉ số đồng bộ | Đại lượng đo mức đồng pha (như tham số trật tự Kuramoto) giữa các dao động tử hoặc nơ-ron. |
| Kuramoto order parameter | Tham số trật tự Kuramoto | Thước đo r e^{iψ} = (1/N) Σ e^{iθⱼ} lượng hoá mức đồng bộ pha toàn cục (r = 0 rối loạn, r = 1 đồng bộ hoàn toàn). |

## 9. Thống kê và phương pháp số

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Brownian motion | Chuyển động Brown | Chuyển động ngẫu nhiên của hạt do va chạm liên tục với phân tử môi trường. |
| Langevin equation | Phương trình Langevin | Phương trình chuyển động có lực ma sát và nhiễu nhiệt ngẫu nhiên. |
| Overdamped | Quá tắt (quá ngưỡng) | Chế độ mà quán tính không đáng kể so với ma sát nhớt. |
| Optical trap / tweezers | Bẫy quang (nhíp quang) | Giữ hạt bằng lực gradient của chùm laser hội tụ. |
| Mean squared displacement (MSD) | Dịch chuyển bình phương trung bình | ⟨Δr²⟩ ≈ 4Dt cho chuyển động khuếch tán 2D. |
| Diffusion coefficient | Hệ số khuếch tán | Đại lượng D đo tốc độ lan toả ngẫu nhiên của hạt. |
| Active matter | Vật chất chủ động | Hệ hạt tự sinh lực hoặc tự đẩy, tiêu tốn năng lượng. |
| Monte Carlo | Monte Carlo | Phương pháp lấy mẫu ngẫu nhiên để ước lượng tích phân hoặc xác suất. |
| Random walk | Bước đi ngẫu nhiên | Chuỗi bước rời rạc ngẫu nhiên tích luỹ thành khuếch tán. |
| Molecular dynamics | Động lực học phân tử | Tích phân phương trình Newton cho tập hạt tương tác. |
| Lennard-Jones potential | Thế Lennard-Jones | Thế cặp hút tầm xa và đẩy rất mạnh tầm ngắn. |
| Radial distribution function | Hàm phân bố xuyên tâm g(r) | Mật độ hạt theo khoảng cách tính từ một hạt tham chiếu. |
| Velocity rescaling | Co giãn vận tốc | Bộ điều nhiệt chuẩn hoá động năng về nhiệt độ đích. |
| Spatial hash grid | Lưới băm không gian | Cấu trúc dữ liệu tăng tốc tìm kiếm các hạt lân cận. |
| Binomial distribution | Phân bố nhị thức | Phân bố xác suất số lần thành công trong n phép thử độc lập. |
| Central limit theorem | Định lý giới hạn trung tâm | Tổng nhiều biến ngẫu nhiên độc lập tiến tới phân bố chuẩn. |
| CFL condition | Điều kiện CFL | Giới hạn Courant–Friedrichs–Lewy về bước thời gian để sóng không vượt quá một ô lưới mỗi bước. |
| SOR Poisson solver | Bộ giải Poisson SOR | Lặp quá giãn liên tiếp (successive over-relaxation) với hệ số ω để tăng tốc hội tụ khi giải ∇²φ = nguồn. |

## 10. Thiên văn và hấp dẫn

| English | Tiếng Việt | Giải thích ngắn |
|---|---|---|
| Gravitational lensing | Thấu kính hấp dẫn | Sự bẻ cong ánh sáng bởi khối lượng lớn theo thuyết tương đối tổng quát. |
| Schwarzschild metric | Metric Schwarzschild | Nghiệm cầu đối xứng mô tả lỗ đen không quay. |
| Event horizon | Chân trời sự kiện | Biên mà từ đó không gì, kể cả ánh sáng, thoát khỏi lỗ đen. |
| Photon ring | Vòng photon | Ảnh sáng quanh rìa bóng lỗ đen từ các quỹ đạo photon gần ổn định. |
| Einstein ring | Vòng Einstein | Ảnh vòng của nguồn sáng phía sau một thiên thể nặng căn chỉnh thẳng hàng. |
| Accretion disk | Đĩa bồi tụ | Đĩa vật chất nóng xoáy quanh lỗ đen hoặc sao đặc. |
| Doppler beaming | Tăng cường Doppler | Bức xạ mạnh lên theo hướng chuyển động tương đối tính của nguồn. |
| Gravitational wave | Sóng hấp dẫn | Dao động của không – thời gian do khối lượng tăng tốc phát ra. |
| Chirp | Tín hiệu chirp | Sóng hấp dẫn có tần số và biên độ tăng dần khi đôi sao xoáy sít. |
| Perihelion precession | Tiến động điểm cận nhật | Sự quay chậm của trục quỹ đạo elip, bằng chứng của thuyết tương đối tổng quát. |
| Three-body problem | Bài toán ba vật | Chuyển động của ba khối lượng hấp dẫn nhau, nói chung là hỗn loạn. |
| Figure-eight choreography | Vũ đạo hình số 8 | Quỹ đạo tuần hoàn hình số 8 của ba vật cùng khối lượng. |
| Density wave theory | Lý thuyết sóng mật độ | Sóng xoắn ốc hình thành từ bất ổn định sóng mật độ (Lin–Shu). |
| Time dilation | Giãn nở thời gian | Đồng hồ chuyển động chạy chậm hơn so với đồng hồ đứng yên. |
| Lorentz contraction | Co ngắn Lorentz | Vật chuyển động bị co ngắn theo phương chuyển động. |
| Restricted three-body problem | Bài toán ba vật hạn chế | Chuyển động của hạt thử không khối lượng dưới trường hấp dẫn của hai vật chính quay quanh khối tâm. |
| Orbital resonance | Cộng hưởng quỹ đạo | Tỉ số chu kỳ quỹ đạo hữu tỉ gây nhiễu loạn tuần hoàn (ví dụ 2:1, 3:2) làm biến đổi quỹ đạo. |
| Kirkwood gaps | Khoảng trống Kirkwood | Các vùng thưa tiểu hành tinh bị dọn bởi cộng hưởng quỹ đạo với Sao Mộc. |
| L4/L5 Trojans | Thiên thể Trojan L4/L5 | Hai điểm cân bằng ổn định hình tam giác (lệch 60°) trong bài toán ba vật hạn chế tròn, nơi tiểu hành tinh Trojan cư trú. |
