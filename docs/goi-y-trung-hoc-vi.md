# Aether — Gợi ý mô phỏng cho học sinh và giáo viên THPT (lớp 10–12)

Tài liệu hướng dẫn chọn mô phỏng, thiết kế thí nghiệm ngắn và thảo luận trong giờ Vật lí THPT (Chương trình GDPT 2018). Mỗi mục chỉ dùng các mô phỏng, preset, thanh trượt và chỉ số đã có trong Aether.

Tài liệu liên quan:
- [Hướng dẫn sử dụng Aether (Tiếng Việt)](huong-dan-vi.md) — giao diện, phím tắt, Sổ thí nghiệm, xuất CSV/PNG/JSON.
- [Danh mục hướng dẫn mô phỏng (Tiếng Việt)](sims-vi/README.md) — chi tiết phương trình, tham số, chỉ số và hạn chế từng mô phỏng.
- [Tutorials theo chủ đề](tutorials-vi/README.md) và [Bộ bài tập thực hành](bai-tap-vi/README.md).

---

## 1. Chọn mô phỏng theo chủ đề lớp 10–12

| Chủ đề | Mô phỏng (`mã`) & preset gợi ý | Chỉ số chính cần đọc |
|---|---|---|
| Dao động | `coupled_pendulums` (`fundamental`, `second`, `beat`, `localized`) | `Total Energy`, `Max Angle`, `Mean Angle` |
| Dao động phi tuyến | `pendulum` (`near_periodic`, `classic`, `sensitivity`) | `Total Energy`, `Max Divergence`, `Lyapunov λ` |
| Sóng cơ & giao thoa | `wave` (`double_slit`, `ripple_tank`, `standing_modes`, `corner_reflection`) | `Frequency`, `Wavelength`, `Wave Energy`, `Peak \|u\|` |
| Sóng dừng & âm học | `chladni` (`rectangular`, `square`, `circular`, `superposition`) | `Mode`, `Nodal Fraction`, `Sand Concentration`, `Plate Energy` |
| Quang hình học | `rayoptics` (`convex_lens`, `concave_mirror`, `prism`, `tir`, `bench`) | `Focal Estimate`, `Dispersion Angle`, `Max Bounces` |
| Nhiễu xạ & sóng điện từ | `fourier_optics`, `em_wave` (`dielectric_slab`, `fabry_perot`, `standing_wave`), `maxwell_2d` (`double_slit`, `waveguide`) | `Reflection`, `Transmission`, `Total Energy`, `Field Energy` |
| Tĩnh điện | `electrostatic` (`dipole`, `capacitor`, `faraday_cage`, `point_pair`) | `Total Field Energy`, `Max \|Potential\|`, `Solver Residual` |
| Điện từ & lực Lorentz | `plasma` (`exb`, `mirror`, `penning`, `coulomb`) | `Cyclotron r_c`, `Cyclotron ω_c`, `Avg Speed`, `Mean Kinetic E` |
| Nhiệt động & động cơ nhiệt | `heat_engine` (`carnot`, `stirling`, `otto`, `diesel`, `rankine`), `heat_flow` (`uniform_rod`, `composite_wall`, `heat_sink`) | `Efficiency`, `Work Output`, `Mean Temp`, `Gradient Energy` |
| Khí lí tưởng & chuyển pha | `hard_disks` (`gas_equilibrium`, `heating`, `piston`), `ising` (`ferromagnetic`, `critical`, `paramagnetic`) | `Temperature`, `Pressure`, `Mean Speed`, `\|Magnetization\|`, `Cv`, `χ` |
| Vật lí nguyên tử & lượng tử | `hydrogen` (`1s`, `2s`, `2p`, `3d`, `hybrid`), `quantum` (`double_slit`, `barrier`, `resonant_double_barrier`, `free_packet`) | `Energy Eₙ`, `Mean Radius ⟨r⟩`, `Nodes`, `Norm ⟨ψ\|ψ⟩`, `Energy ⟨H⟩`, `Width σ`, `Transmitted` |
| Tương đối hẹp & thiên văn | `relativity` (`doppler_shift`, `relativistic_jet`, `twin_clock`, `aberration_cone`), `grav_wave` (`chirp`, `ringdown`) | `Doppler Factor`, `Gamma`, `Time Dilation`, `GW Frequency`, `Strain Amplitude` |

---

## 2. Tám thí nghiệm ngắn trên lớp (15–20 phút)

1. **Phách năng lượng và tắt dần (`coupled_pendulums`)**
   - Nạp preset `beat`, đặt `count = 24`, `damping = 0.0`; chạy lần lượt `coupling = 0.05`, `0.2`, `0.8`. So sánh tốc độ truyền năng lượng giữa hai nửa chuỗi qua `Total Energy` và `Max Angle`.
   - Tăng `damping = 0.05` rồi đặt về `0.0` với preset `fundamental`: quan sát `Total Energy` giảm dần khi có cản và gần như giữ nguyên khi `damping = 0.0`.

2. **Giao thoa khe đôi và bước sóng (`wave`)**
   - Chọn `double_slit` (`wave_speed = 150`, `frequency = 1.4 Hz`, `Wavelength ≈ 107 ô`). Tăng `frequency` lên `2.4 Hz` (`Wavelength ≈ 62.5 ô`) và tắt `barrier`: so sánh khoảng cách vân và cấu trúc trường sau rào.
   - Chuyển sang `standing_modes` (`damping = 0.02`): đổi `wave_speed` từ `175` lên `260`, theo dõi `Wave Energy` và số bụng sóng trong hộp.

3. **Tiêu cự thấu kính và tán sắc lăng kính (`rayoptics`)**
   - Chọn `convex_lens`, `ray_count = 9`, đổi `lens_focal` lần lượt `0.22 → 0.10 → 0.45`; đối chiếu vị trí điểm hội tụ với `Focal Estimate`.
   - Chọn `prism`, `ray_count = 21`, tăng `dispersion` từ `0.0` lên `0.04` và `0.12`; ghi `Dispersion Angle` để thấy khi `dispersion = 0` chùm tia chỉ lệch hướng mà không tách màu.

4. **Điện trường tụ điện và lồng Faraday (`electrostatic`)**
   - Chọn `capacitor`, bật `show_vectors`, chuyển `potential_mode` giữa `potential`, `equipotential` và `field`; quan sát đường sức gần đều ở giữa hai bản và hiệu ứng viền ở hai mép.
   - Chọn `faraday_cage`, kéo điện tích `+1` bên trong lại gần thành vỏ và đọc `Max |Potential|`, `Total Field Energy`; quan sát trường bên ngoài gần như không đổi.

5. **Chuyển động cyclotron và trôi ExB (`plasma`)**
   - Chọn `exb`, đặt `b_strength = 1.0`, `charge = 1.0`; so sánh `e_strength = 0.0` (quỹ đạo tròn) với `e_strength = 0.6` (trôi đều sang `+y`). Tăng `b_strength` lên `2.0` và đọc `Cyclotron r_c`, `Cyclotron ω_c`.
   - Đổi `charge = -1.0`: kiểm tra chiều quay cyclotron đảo ngược còn chiều trôi `E × B` giữ nguyên.

6. **Chu trình Carnot và so sánh động cơ nhiệt (`heat_engine`)**
   - Chọn `carnot` (`t_hot = 600 K`, `t_cold = 300 K`), chờ `Efficiency` ổn định quanh `50%`. Nâng `t_hot = 1200 K` (reset) để thấy `Efficiency → 75%`.
   - So sánh `otto` và `diesel` cùng `t_hot = 900 K`, `t_cold = 300 K`, `compression_ratio = 8`: đối chiếu `Efficiency` với giới hạn Carnot `66,7%` và hình dạng giản đồ P–V.

7. **Nguyên tử Hydro và xuyên hầm lượng tử (`hydrogen`, `quantum`)**
   - Trong `hydrogen`, chuyển `1s → 2s → 2p`: ghi `Energy Eₙ` (`−13.6 eV` → `−3.4 eV`), `Mean Radius ⟨r⟩` (`1.5 a₀` → `6.0 a₀`) và `Nodes` (`0` → `1`). Bật `phase_mix` ở `2p` để thấy đường nút và vùng dấu đỏ/xanh.
   - Trong `quantum`, chọn `barrier` (`V₀ = 3.0`, `barrier_width = 0.5`), chạy tới khi gói qua rào và đọc `Transmitted`. Tăng `barrier_height` lên `6.0`, `9.0` rồi thử `resonant_double_barrier`: so sánh mức truyền qua và kiểm tra `Norm ⟨ψ|ψ⟩ ≈ 1`.

8. **Dịch Doppler tương đối và giãn nở thời gian (`relativity`)**
   - Chọn `twin_clock` (`view_mode = clocks`), tăng `beta` từ `0.6` lên `0.8` rồi `0.92`; đối chiếu kim đồng hồ phòng thí nghiệm với đồng hồ riêng và đọc `Gamma`, `Time Dilation`.
   - Chọn `relativistic_jet` (`view_mode = doppler`): quan sát mặt sóng phía trước nén xanh, phía sau giãn đỏ và ghi `Doppler Factor`.

---

## 3. Câu hỏi thảo luận trên lớp

1. **Dự đoán trước khi chạy:** Trong `coupled_pendulums` preset `beat`, nếu `coupling = 0` thì hai nửa chuỗi còn trao đổi năng lượng không? Hãy dự đoán dựa trên phương trình trước khi tăng thanh trượt.
2. **Tỉ lệ và giới hạn:** Trong `rayoptics` (`prism`), vì sao tia lệch ít hơn ở bước sóng dài khi tăng `dispersion`? Trong `wave` (`double_slit`), khoảng cách vân thay đổi thế nào khi tăng `frequency` ở `wave_speed` cố định?
3. **Bảo toàn và năng lượng:** Vì sao trong `coupled_pendulums` (`damping = 0`) và `quantum` (`Norm`), năng lượng hoặc chuẩn gần như bảo toàn, còn trong `heat_engine` `Work Output = Heat In − Heat Out`?
4. **Chuyển pha và thăng giáng:** Trong `ising`, vì sao `Cv` và `χ` tăng vọt quanh `T ≈ 2.269 J/k_B` trên lưới hữu hạn `96 × 96`, và cần reset khi đổi `temperature`?
5. **Liên hệ thực tiễn:** Mô hình `plasma` (`exb`, `mirror`) giải thích hiện tượng cực quang hoặc bẫy từ trong tokamak ở mức khái niệm như thế nào? `heat_flow` (`composite_wall`, `heat_sink`) tương ứng kết cấu cách nhiệt hay tản nhiệt nào trong đời sống?
6. **Giới hạn quan sát:** Trong `chladni`, vì sao `frequency` không làm thay đổi hình dạng đường nút như thực nghiệm tấm rung thật? Trong `em_wave` (`standing_wave`), vì sao `Total Energy` tăng liên tục theo `Steps`?

---

## 4. An toàn và đạo đức khi diễn giải mô hình

- **Mô hình lý tưởng hóa không phải hiện tượng thật:** Aether mô phỏng các phương trình đã lược giản (không ma sát, không không gian 3D đầy đủ, không sai số thiết bị đo). Luôn hỏi "mô hình bỏ qua yếu tố nào?" trước khi kết luận từ kết quả quan sát.
- **Đơn vị chuẩn hóa và không chuẩn SI:** Nhiều mô phỏng dùng đơn vị rời rạc hoặc chuẩn hóa: ô lưới (`wave`, `rayoptics`, `chladni`), đơn vị rời rạc không chuẩn SI (`electrostatic`), `R = 1` (`heat_engine`), `ħ` tùy chỉnh (`quantum`), `C = 0.85` (`relativity`). Học sinh cần dùng chỉ số để so sánh xu hướng và tỉ lệ, không chép nguyên số đọc làm số liệu đo SI thực tế.
- **Hạn chế số học và giả thiết mô hình:** Lưới hữu hạn gây sai số tán sắc và hiệu ứng kích thước hữu hạn (`wave`, `ising`); biên tuần hoàn làm gói sóng quấn mép (`quantum`, `bloch`); biên hấp thụ sponge/Mur chỉ gần đúng (`wave`, `em_wave`). Một số preset mang tính minh họa: `wave` preset `sonic_boom` không có vật chuyển động siêu âm; `rayoptics` preset `tir` cố định góc khiến mọi tia đều phản xạ toàn phần; `heat_engine` preset `rankine` là công thức hiện tượng luận; `chladni` dùng mode giải tích dựng sẵn.
- **Liêm chính học thuật và tái lập:** Khi báo cáo kết quả, ghi rõ mã mô phỏng, preset, giá trị tham số và `seed`; lưu ảnh PNG hoặc xuất CSV/JSON từ bảng Xuất & Dữ liệu hoặc Sổ thí nghiệm để giáo viên kiểm chứng. Không dùng kết quả mô phỏng thay thế hoàn toàn cho thí nghiệm vật lí thực hành bắt buộc.
- **An toàn số và vận hành:** Chỉ nhập tệp JSON trạng thái (`Import State JSON`) do chính mình hoặc giáo viên tạo; không mở tệp lạ. Trên máy cấu hình thấp, tránh bật đồng thời nhiều mô phỏng nặng (`fluid`, `sph`, `maxwell_2d`) để giữ nhiệt độ thiết bị ổn định.

---

## 5. Mẹo tổ chức tiết học

- **Giao bài nhanh qua URL:** Nút Chia sẻ liên kết tạo URL dạng `?sim=<mã>&preset=<preset>&lang=vi` để học sinh mở thẳng đúng mô phỏng và preset trên trình duyệt.
- **Phím tắt tối thiểu:** `Space` chạy/tạm dừng, `R` đặt lại, `.` tiến một khung, `[` / `]` chuyển preset, `F` toàn màn hình, `Ctrl+K` mở bảng lệnh nhanh.
- **Quy trình 3 bước trên lớp:** Đặt dự đoán → chạy và đọc chỉ số (kết hợp đồ thị lịch sử) → đổi đúng một tham số để kiểm chứng nguyên nhân. Có thể giao phiếu thực hành tương ứng trong `docs/bai-tap-vi/` theo từng chủ đề.
