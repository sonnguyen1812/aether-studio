# Hướng dẫn thực hành: Trường & Quang học

> Chuỗi 5 bài thí nghiệm tương tác trên Aether, kết nối 9 mô phỏng thuộc điện tĩnh, plasma, MHD, từ học, quang hình, nhiễu xạ Fourier, sóng địa chấn và hỗn loạn con lắc từ.

## 1. Giới thiệu & mục tiêu học tập

Các hiện tượng điện từ, quang học và sóng đàn hồi thường được trình bày tách rời nhau trên giấy. Trong **Aether**, bạn có thể thay đổi điều kiện biên, mật độ hạt, chiết suất, bước sóng hoặc ranh giới địa chất ngay trên trình duyệt rồi đối chiếu trực tiếp giữa hình ảnh trường, chỉ số đo lường và cơ chế toán học.

Sau khi hoàn thành hướng dẫn này, bạn sẽ:
- Đọc được bản đồ điện thế, dải đẳng thế, vector điện trường và hiểu vai trò của điều kiện biên dẫn điện (lồng Faraday, tụ bản song song).
- Phân biệt được quỹ đạo hạt thử trong điện–từ trường (`E×B`, gương từ) với hệ plasma tự tương tác 1D (PIC: tắt dần Landau, bất ổn hai dòng).
- Theo dõi chuyển hóa năng lượng giữa từ trường và động năng trong MHD 2D, đồng thời nhận biết chế độ cộng hưởng và sóng magnon trong chuỗi spin Heisenberg.
- So sánh quang hình (khúc xạ Snell, tán sắc lăng kính, thấu kính mỏng) với quang học Fourier (nhiễu xạ Fraunhofer/Fresnel bằng FFT).
- Quan sát sóng đàn hồi P–S trong môi trường phân tầng/bồn địa và nhận diện độ nhạy điều kiện đầu cùng lưu vực phân dạng ở con lắc từ.

## 2. Chuẩn bị & giao diện tiếng Việt

- **Khởi chạy studio**: chạy máy chủ cục bộ (`aether-server`) và mở trình duyệt tại `http://127.0.0.1:4173/` (xem `README.md` nếu cần lệnh build).
- **Ngôn ngữ tiếng Việt**: bật giao diện song ngữ Việt/Anh để tên tham số, cấu hình mẫu và chỉ số hiển thị rõ ràng hơn.
- **Panel “Hiện tượng & Giải thích”**: khung bên cạnh mô tả trực tiếp hiện tượng quan sát được và cơ chế vật lý của mô phỏng đang chạy — nên đọc lướt trước khi kéo thanh trượt.
- **Các khu vực điều khiển**: chọn mô phỏng ở danh sách bên trái, chọn **cấu hình mẫu (preset)** hoặc kéo **bảng điều khiển** ở thanh bên, xem **chỉ số đo lường (metrics)** và đồ thị telemetry trực tiếp. Có thể lưu/khôi phục ảnh chụp trạng thái trong **Lab Notebook**, xuất ảnh PNG/CSV hoặc đổi giao diện Sáng/Tối.
- **Tương tác chuột & bảng màu**: mô phỏng trường (`electrostatic`, `mhd`, `fourier_optics`, `seismic`) dùng bản đồ nhiệt (`coolwarm` cho `electrostatic`, `copper` cho phần lớn mô phỏng, `inferno` cho `plasma_pic`); mô phỏng hạt/vector (`plasma`, `plasma_pic`, `rayoptics`, `spin_wave`, `magnetic_pendulum`) vẽ trực tiếp bằng nét và điểm.

## 3. Các bài hướng dẫn từng bước

### Bài 1 — Trường tĩnh điện, tụ điện và lồng Faraday (`electrostatic`)

1. **Chọn mô phỏng & preset**: mở `electrostatic` (*2D Electrostatics*), chọn preset `capacitor` (*Tụ điện*), bật `show_vectors = true`, đặt `potential_mode = equipotential` rồi `field`.
2. **Điều chỉnh tham số**: giữ `charge_strength = 1.5`, tăng `solver_iterations = 60` (mặc định `20`), sau đó chuyển sang preset `faraday_cage` (*Lồng Faraday*). Nhấp trái kéo điện tích `+1` trong lòng lồng về sát thành; nhấp phải để thêm/gỡ khối `2×2` ô dẫn nối đất (`φ = 0`).
3. **Quan sát**: ở `capacitor`, các dải đẳng thế gần song song giữa hai bản (`+0.6` sáng và `-0.6` tối), mũi tên điện trường màu vàng nhạt vuông góc với chúng và loe ra ở hai mép trên/dưới. Ở `faraday_cage`, vỏ xám tối giữ `φ = 0` khiến trường bên ngoài gần như không đổi khi bạn kéo điện tích bên trong, còn sát thành lồng xuất hiện vùng trường khu trú rất mạnh.
4. **Cơ chế**: lưới `128×96` giải phương trình Poisson/Laplace `∇²φ = -ρ/ε₀` bằng phương pháp giãn liên tiếp (SOR) với `ω = 1.85`; điện trường lấy từ `E = -∇φ`. Chỉ số `Solver Residual` giảm dần qua các bước, `Total Field Energy` phản ánh tổng `½∑|E|²`.
5. **Câu hỏi**: Vì sao đổi `charge_strength` trên preset `capacitor` không tạo hiệu ứng cho đến khi bạn tự đặt thêm điện tích bằng chuột? Nếu chọn `dipole` rồi bật `symmetry`, vì sao điện thế gần như triệt tiêu hoàn toàn?

### Bài 2 — Plasma động lực hạt & plasma PIC 1D (`plasma` và `plasma_pic`)

1. **Phần A — `plasma`**: chọn preset `exb` (`B = 1.0 T`, `E = 0.6 V/m`, `q/m = 1.0`), giảm `particle_count = 2`, tăng `trail_length = 300` và `time_scale = 2.0`.
2. **Điều chỉnh & quan sát (`plasma`)**: theo dõi hạt vừa quay cyclotron vừa trôi theo phương `−y` với tốc độ lý thuyết `E/B = 0.6`; đổi `charge = -1.0` để thấy chiều quay đảo ngược nhưng chiều trôi `E×B` giữ nguyên. Chuyển sang preset `mirror` (`B = 1.2 T`, `E = 0`, `particle_count = 36`) để thấy các hạt bị phản xạ giữa hai nút thắt `x = ±7`. Nhấp chuột trái tạo xung vận tốc hướng tâm, cuộn chuột để thu phóng `0.4×–3.0×`.
3. **Phần B — `plasma_pic`**: chọn preset `landau` (*Tắt dần Landau*, `temperature = 1.0`, `n = 256`, `dt = 0.02`). Quan sát `Field Energy` và `Field Peak` giảm dần trong khi `Total Energy` gần như bảo toàn và không gian pha `(x, v)` bị kéo thành các dải mảnh. Sau đó chọn `two_stream` (`temperature = 0.05`, hai dòng `v = ±0.9`): `Field Energy` tăng vọt và không gian pha cuộn thành các ổ xoáy. Nhấp/kéo chuột nửa trên (`dv = -1.5`) hoặc nửa dưới (`dv = +1.5`) để kích xung vận tốc cục bộ.
4. **Cơ chế**: `plasma` tích phân lực Lorentz `m dv/dt = q(E + v×B)` bằng bộ đẩy Boris bậc 2 (bảo toàn năng lượng tốt trong `B` tĩnh). `plasma_pic` là hệ 1D tuần hoàn tự tương tác: nạp mật độ CIC lên `64` ô, giải `dE/dx = ρ - n₀`, rồi đẩy hạt leapfrog kick–drift–kick với `q/m = 1/64` (tần số plasma `ω_p ≈ 0.798`).
5. **Câu hỏi**: Trong `landau`, năng lượng trường biến đi đâu khi không có va chạm? Vì sao ở preset `coulomb` của `plasma` (`B = 0`) chỉ số `Cyclotron r_c` vọt rất lớn dù hạt chuyển động nhanh?

### Bài 3 — MHD 2D & sóng spin magnon (`mhd` và `spin_wave`)

1. **Phần A — `mhd`**: chọn preset `current_sheet` (*Lớp dòng điện mỏng*), giữ `alfven_speed = 1.0`, `viscosity = 0.002`, `dt = 0.01`, `time_scale = 1.0`, `seed = 42`. Lần lượt xem `view_mode = current`, `bmag` và `vorticity`.
2. **Điều chỉnh & quan sát (`mhd`)**: giảm `resistivity` từ `0.002` xuống `0.0006` rồi `0.0002`: lớp dòng điện mỏng bị nén dốc hơn, `Max Current` tăng mạnh và thời điểm đứt thành đảo từ lùi lại. Thử chuyển sang `orszag_tang` với `alfven_speed = 0.2` rồi `2.5` và so sánh `Magnetic Energy` với `Kinetic Energy`. Nhấp trái/phải chuột để bơm cặp xoáy–thế vectơ ngược dấu. Kiểm tra `div B residual` luôn ở mức cực nhỏ (`~10⁻¹²–10⁻¹⁰`).
3. **Phần B — `spin_wave`**: chọn preset `packet` (*Gói sóng spin*, `J = 1.0`, `B = 0.5`, `K = 0.2`, `α = 0.02`), đặt `damping = 0.0`, `time_scale = 2.0`. Quan sát gói magnon tách thành hai xung lan về hai đầu chuỗi 56 spin; tăng `exchange_j = 2.0` thấy tốc độ lan tăng. Tiếp đó chọn `ferromagnetic_resonance` (`J = 0.4`, `B = 1.0`, `K = 0.1`, `drive_amp = 0.35`, `drive_freq = 1.0`) và quét `drive_freq` từ `0.4` đến `2.0` (bước `0.2`) để theo dõi `Precession amplitude` và `Mz magnetization`. Kéo chuột dọc chuỗi rồi thả để tạo/lật vách miền; cuộn chuột chỉnh `field_b ±0.1`.
4. **Cơ chế**: `mhd` tiến hóa trường xoáy `ω` và thế vectơ `A` trên lưới tuần hoàn `64×64` bằng giải Poisson phổ FFT và RK2, tự đảm bảo `∇·B = 0`; `spin_wave` tiến hóa phương trình Landau–Lifshitz–Gilbert `ds_i/dt = -s_i×H_eff - α s_i×(s_i×H_eff)` với tương tác trao đổi lân cận, trường Zeeman, dị hướng đơn trục và kích hình sin.
5. **Câu hỏi**: Khi giảm `resistivity` 10 lần ở `mhd`, vì sao `Max Current` tăng mạnh? Ở `spin_wave`, vì sao `Precession amplitude` đạt cực đại quanh `drive_freq ≈ 1.0` (xấp xỉ `field_b`) khi `exchange_j` và `anisotropy` nhỏ?

### Bài 4 — Quang hình & nhiễu xạ Fourier (`rayoptics` và `fourier_optics`)

1. **Phần A — `rayoptics`**: chọn cảnh `convex_lens`, đặt `ray_count = 9`, `lens_focal = 0.22`, `bounces = 6`. Lần lượt giảm `lens_focal = 0.10` rồi tăng `0.45` (hoặc kéo trực tiếp thấu kính) để thấy tiêu điểm vàng dịch lại gần/xa thấu kính. Chuyển sang `prism`, đặt `ray_count = 21`, lần lượt thử `dispersion = 0`, `0.04`, `0.12` và đọc `Dispersion Angle`. Thử `concave_mirror` với `show_normals = true`, `bounces = 6` và `mirror_curvature = 0.32`, rồi `tir` (*Phản xạ toàn phần*, `n = 1.50`).
2. **Phần B — `fourier_optics`**: chọn preset `single_slit` (`mode = fraunhofer`, `slit_width = 0.25`). Lần lượt đặt `slit_width = 0.15` rồi `0.50`, ghi lại `Central Width` và `First Minimum`. Chọn `double_slit` (`mode = fresnel`, `wavelength = 1.5`, `slit_separation = 0.45`, `propagate_z = 30.0`), sau đó chuyển `mode` sang `fraunhofer`, quay lại `fresnel` với `propagate_z = 80.0` và `wavelength = 3.0`. Thử `grating` hoặc `airy_disk`, kéo chuột để dịch khẩu độ và tăng `log_gain = 20.0` để làm rõ các vân yếu.
3. **Quan sát & cơ chế**: ở `rayoptics`, tia tuân theo định luật Snell `n₁sinθ₁ = n₂sinθ₂` và phản xạ gương; lăng kính gán chiết suất `ng = 1.52 + dispersion·(lam - 0.5)·4` cho từng tia nên `Dispersion Angle` tăng rõ khi `dispersion > 0` (bằng `0°` khi `dispersion = 0`). Ở `fourier_optics`, lưới `64×64` tính `I = |FFT(aperture)|²` (Fraunhofer) hoặc nhân pha bậc hai `exp(-iπ λ z · 32(fx²+fy²))` rồi IFFT (Fresnel), sau đó nén log `ln(1 + g·I)`.
4. **Câu hỏi**: Khi tăng `slit_width` từ `0.15` lên `0.50`, vân trung tâm co lại hay giãn ra? Vì sao đổi `propagate_z` không làm thay đổi hình nhiễu xạ khi đang ở `mode = fraunhofer`?

### Bài 5 — Sóng địa chấn & con lắc từ hỗn loạn (`seismic` và `magnetic_pendulum`)

1. **Phần A — `seismic`**: chọn preset `lamb` (*Bài toán Lamb*), đặt `damping = 0.0`, `vp = 160`, `vs = 70`, `time_scale = 0.5`. Quan sát vòng sóng dọc P chạy ngoài nhanh hơn vòng sóng ngang S bên trong; tăng `vs = 150` và kiểm chứng bằng `P/S Front Radius` rằng `vs` tự bị kẹp ở `0.68 × vp`. Chuyển sang `layered`, giữ `damping = 0.0`, `layer_depth = 0.5`, so sánh `layer_contrast = 1.7` với `0.6` để thấy nhánh phản xạ dội lên và khúc xạ đổi tốc độ ở lớp dưới. Chọn `basin`, so sánh `damping = 0.04` với `0.5`: sóng bị bẫy và giao thoa kéo dài trong bồn elip tốc độ `0.42×`. Nhấp/kéo chuột kích xung mới, cuộn chuột chỉnh `source_strength ±0.1`.
2. **Phần B — `magnetic_pendulum`**: chọn preset `chaotic_swarm` (`magnet_strength = 6.0`, `damping = 0.02`, `initial_x = 0.01`), chạy vài giây rồi reset. Đổi `initial_x = 0.015` (chênh `0.005`) và reset: hai quỹ đạo tách xa dần và có thể kết thúc ở nam châm khác (`Nearest Magnet` đổi). Sau đó chọn `fractal_basins` (`show_basins = true`, `damping = 0.02`) để xem lưới lưu vực `24×18 = 432` chấm ba màu; tăng `damping = 0.25` rồi reset để thấy vùng ổn định quanh mỗi nam châm mở rộng và biên phân dạng co lại. Thử `two_magnets` và `driven_swirl`, hoặc kéo chuột để ném quả lắc với vận tốc tỉ lệ độ dịch chuyển con trỏ.
3. **Cơ chế**: `seismic` giải hệ đàn hồi 2D P–SV trên lưới FDTD vận tốc–ứng suất lệch nửa ô, có mặt tự do phía trên và đới sponge hấp thụ quanh biên; `magnetic_pendulum` tích phân RK4 phương trình `a = -k·pull·r - c·v + ∑ s(m_i - r)/(|m_i - r|² + ε²)^(3/2)` (`ε² = 0.015`) dưới lực hút `1/r³` của các nam châm.
4. **Câu hỏi**: Ở `seismic`, đổi `layer_contrast` từ `1.7` xuống `0.6` làm đảo pha sóng phản xạ ra sao? Ở `magnetic_pendulum`, vì sao giảm `damping` khiến biên lưu vực giữa ba nam châm trở nên nhạy với vị trí xuất phát?

## 4. Mẹo & lỗi thường gặp

- **`electrostatic`**: `capacitor` không chứa điện tích điểm nên `charge_strength` chỉ có tác dụng sau khi bạn tự đặt thêm điện tích bằng chuột trái. `symmetry` nhân bản điện tích cùng dấu qua trục `x' = 127 - x`, vì vậy bật nó trên `dipole`/`quadrupole` sẽ làm trường triệt tiêu gần hết. Khi kéo điện tích, `Solver Residual` chỉ cập nhật ở bước kế tiếp; hãy chạy thêm vài bước hoặc tăng `solver_iterations` nếu trường chưa hội tụ.
- **`plasma` & `plasma_pic`**: `plasma` là hạt thử, không tự sinh trường; `Cyclotron r_c` và `ω_c` chỉ tính từ `b_strength`/`charge` nên vô nghĩa khi `B = 0` (`coulomb`) hoặc trường biến thiên (`mirror`, `dipole`). Đừng tăng đồng thời `b_strength` và `charge` với `dt` lớn kẻo lệch pha quay cyclotron. Ở `plasma_pic`, mọi lần đổi tham số/preset đều reset `Steps = 0` và `n = 256`; preset `two_stream` bỏ qua `drift`/`beam_fraction`, còn số hạt nhỏ (`200–400`) gây nhiễu hạt hữu hạn và trôi nhẹ `Total Energy`.
- **`mhd` & `spin_wave`**: ở `mhd`, đặt `viscosity`/`resistivity` quá nhỏ trên lưới `64×64` dễ sinh dao động bước lưới; khi `dt × time_scale` vượt quá `8` bước con CFL, thời gian chạy chậm hơn danh nghĩa. Màu `mhd` tự chuẩn hóa `[min, max]` mỗi khung nên không đo biên độ tuyệt đối. Ở `spin_wave`, preset `antiferromagnetic` đặt `exchange_j = -1.0` (ngoài thanh trượt `[0, 2]`); kéo thanh trượt sẽ kẹp giá trị về `0`. Hình chiếu chỉ vẽ `(s_x, -s_z)`, còn `s_y` chỉ hiện gián tiếp qua kênh màu xanh lá.
- **`rayoptics` & `fourier_optics`**: `rayoptics` là mô hình tĩnh 2D thuần quang hình; cảnh `bench` dùng chung thuật toán thấu kính mỏng như `convex_lens` chỉ đổi vị trí ban đầu, còn cảnh `tir` có `n = 1.50` và góc tới `≈ 76° > 41.81°` nên luôn phản xạ toàn phần. Ở `fourier_optics`, `seed` không ảnh hưởng kết quả (tất định) và lưới `64×64` không zero-padding dễ rò rỉ phổ; các chỉ số trên hàng giữa (`y = 32`) sẽ đọc sai nếu kéo khẩu độ lệch dọc hoặc làm đỉnh rời hàng giữa. `propagate_z` và `wavelength` chỉ thay đổi hình ảnh ở `mode = fresnel`.
- **`seismic` & `magnetic_pendulum`**: ở `seismic`, `vs` luôn bị kẹp vào `[0.35 vp, 0.68 vp]`, `P/S Front Radius` chỉ là ước lượng theo tốc độ trung bình, và độ sáng tự chuẩn hóa theo `|v|_max` từng khung. Ở `magnetic_pendulum`, `two_magnets` và `driven_swirl` chỉ bật được qua preset (preset khác sẽ tắt cả hai cờ); nếu đang bật `show_basins` rồi kéo tham số vật lý, bản đồ lưu vực `24×18` cũ vẫn giữ nguyên cho tới khi nhấn reset.

## 5. Liên kết tài liệu liên quan

- **Tài liệu chi tiết từng mô phỏng (tiếng Việt)**:
  - [Tĩnh điện 2D — electrostatic](../sims-vi/electrostatic.md)
  - [Plasma hạt tích điện — plasma](../sims-vi/plasma.md) · [Plasma PIC 1D — plasma_pic](../sims-vi/plasma_pic.md)
  - [Thủy động lực học từ — mhd](../sims-vi/mhd.md) · [Sóng spin & magnon — spin_wave](../sims-vi/spin_wave.md)
  - [Phòng thí nghiệm quang hình — rayoptics](../sims-vi/rayoptics.md) · [Quang học Fourier & nhiễu xạ — fourier_optics](../sims-vi/fourier_optics.md)
  - [Sóng đàn hồi địa chấn 2D — seismic](../sims-vi/seismic.md) · [Hỗn loạn con lắc từ — magnetic_pendulum](../sims-vi/magnetic_pendulum.md)
- **Tài liệu nền tảng của Aether**: [README.md](../../README.md) · [docs/physics.md](../physics.md) · [docs/user-guide.md](../user-guide.md) · [docs/experiments.md](../experiments.md) · [docs/simulations.md](../simulations.md) · [docs/simulations-extended.md](../simulations-extended.md)
