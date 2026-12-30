# Sóng & Lượng tử: từ giao thoa, soliton đến gói sóng và quỹ đạo nguyên tử

> **Lộ trình thực hành tiếng Việt cho bộ mô phỏng Sóng và Lượng tử trong Aether.** Bạn sẽ tự tay tạo vân giao thoa, uốn cong tia sáng trong tinh thể, cho soliton va chạm đàn hồi, làm cát xếp thành hoa văn Chladni, rồi bước vào thế giới lượng tử với gói sóng Schrödinger, orbital hydro và dao động Bloch.

---

## 1. Giới thiệu & mục tiêu học tập

Sóng là sợi chỉ xuyên suốt vật lý: nước gợn trên mặt biển, ánh sáng đi qua khe hẹp, xung điện từ chạy trong sợi quang, và cả hàm sóng xác suất của electron quanh hạt nhân. Chương này gom **11 mô phỏng** thuộc các nhóm Sóng, Điện từ, Quang học, Âm học, Chất lưu và Lượng tử để bạn tự kiểm chứng các nguyên lý cốt lõi bằng mắt và bằng số liệu:

| Nhóm | Mô phỏng (mã) | Điều bạn sẽ khám phá |
|---|---|---|
| Sóng cơ học | `wave`, `chladni` | Giao thoa khe đôi, sóng dừng, vân Chladni |
| Phi tuyến | `soliton`, `sine_gordon`, `ocean_wave` | Soliton KdV, kink–antikink, sóng biển Gerstner |
| Điện từ & Quang học | `em_wave`, `maxwell_2d`, `fourier_optics` | Tấm điện môi, khoang Fabry–Perot, thấu kính, nhiễu xạ Fraunhofer/Fresnel |
| Lượng tử | `quantum`, `hydrogen`, `bloch` | Gói sóng, xuyên hầm, orbital nguyên tử, dao động Bloch |

**Sau khi hoàn thành, bạn có thể:**
- Giải thích quan hệ bước sóng – tần số – tốc độ và vì sao vân giao thoa thay đổi khi đổi tần số hoặc khoảng cách khe.
- Phân biệt nhiễu xạ trường xa (Fraunhofer) và trường gần (Fresnel), và cách kích thước khẩu độ định hình phổ.
- Nhận ra dấu hiệu của soliton: hình dạng giữ nguyên, va chạm đàn hồi, xung cao chạy nhanh hơn.
- Đọc được các chỉ số của gói sóng lượng tử (chuẩn `Norm`, phần truyền qua `Transmitted`), orbital hydro (`Nodes`, `Mean Radius ⟨r⟩`, `Energy Eₙ`) và mạng tuần hoàn (`Group Velocity`).

---

## 2. Chuẩn bị & giao diện tiếng Việt

**Cách mở nhanh:** trên thanh trái, gõ mã mô phỏng vào ô tìm kiếm (ví dụ `wave`, `quantum`, `hydrogen`). Nhấn `Space` để chạy/tạm dừng, `R` để đặt lại, `.` để bước từng khung, `F` để toàn màn hình; phím `[` / `]` chuyển vòng cấu hình mẫu.

**Cột phải — nơi bạn thao tác chính:**
1. **Cấu hình mẫu (Preset):** các nút preset như `Double Slit`, `Fabry-Perot Cavity`, `Barrier Tunneling`… Bấm để nạp ngay tham số và trạng thái ban đầu.
2. **Tham số:** thanh trượt và hộp chọn cập nhật trực tiếp vào engine Rust/WASM.
3. **Bảng màu:** `cyanotype`, `copper`, `coolwarm`, `ocean`… là màu mặc định của từng mô phỏng; đổi màu không ảnh hưởng vật lý.
4. **Đo lường & Xuất dữ liệu:** đồ thị chỉ số chính, bảng chỉ số, xuất PNG/CSV, **Sao chép URL** để lưu trạng thái, **Sổ thí nghiệm** để chụp lại các bước quan trọng.
5. **Hiện tượng & Giải thích:** khối chữ cuối cột phải tự cập nhật theo mô phỏng và ngôn ngữ, tóm tắt cơ chế vật lý cùng ý nghĩa các chỉ số — hãy đọc panel này sau mỗi lần đổi preset hoặc tham số lớn.

> **Mẹo chuẩn bị:** mở **Sổ thí nghiệm → Lưu ảnh chụp** tại 3 thời điểm (đầu, giữa, cuối) để so sánh trước–sau; dùng **Xuất trạng thái JSON** nếu muốn nộp lại đúng cấu hình cho bạn học.

---

## 3. Các bài hướng dẫn từng bước

### Bài 1 — Giao thoa khe đôi và nhiễu xạ Fourier (`wave`, `fourier_optics`)

**Bước 1 — Sóng nước khe đôi.** Mở `wave` (Wave Interference), chọn preset `Double Slit` (mặc định: `wave_speed` 150, `frequency` 1.4 Hz, `damping` 0.22, `source_mode` = Double Coherent, `barrier` bật, biên Absorbing). Chạy và quan sát hai nguồn kết hợp ở bên trái, rào chắn có hai khe ở giữa, và các **dải vân giao thoa** loe ra phía sau. Bảng chỉ số hiển thị `Wavelength` (tính bằng `c/f`), `Peak |u|` và `Wave Energy`.
- Kéo `frequency` từ 1.4 xuống 0.7 Hz rồi lên 2.8 Hz (giữ `wave_speed` 150): bước sóng tăng gấp đôi hoặc giảm một nửa, số vân thưa dần hoặc dày lên.
- Tắt `barrier` (Slit Barrier) để biến thành hai nguồn điểm trong bể sóng, hoặc chọn preset `Ripple Tank` (một nguồn điểm, biên phản xạ) rồi nhấn/kéo chuột lên canvas để gõ xung; cuộn chuột chỉnh tần số ±0.15 Hz.
- Chọn preset `Standing Modes` (`source_mode` = Manual Only, biên phản xạ, `damping` 0.02), hạ `time_scale` xuống 0.25, bấm chuột trái một lần để tạo xung — các sóng phản xạ giao thoa tạo **hoa văn sóng dừng** ổn định. Tăng `damping` lên 0.5 để thấy năng lượng tắt dần.

**Bước 2 — Nhiễu xạ ánh sáng.** Chuyển sang `fourier_optics` (Fourier Optics & Diffraction). Lần lượt bấm các preset:
- `Single Slit` (Fraunhofer, `slit_width` 0.25): một vân trung tâm sáng rộng kèm các cực đại bậc hai yếu. Thu nhỏ `slit_width` về 0.1 → vân trung tâm nở rộng (tỉ lệ nghịch giữa bề rộng khe và bề rộng vân).
- `Double Slit` (Fresnel, `slit_width` 0.25, `slit_separation` 0.45, `wavelength` 1.5 µm, `propagate_z` 30): vân mịn bên trong đường bao nhiễu xạ khe đơn. Tăng `slit_separation` lên 0.8 → vân mịn xít lại; giảm `propagate_z` về 10 → chuyển dần sang trường gần.
- `Airy Disk` (aperture Circular, Fraunhofer): đốm tròn trung tâm với các vòng đồng tâm. `Grating` (aperture Grating, `slit_width` 0.35): nhiều cực đại sắc nét — nguyên lý cách tử nhiễu xạ.
- Kéo chuột trên canvas để dịch khẩu độ; tăng `log_gain` lên 8–12 để làm rõ các vân phụ rất yếu.

**Cơ chế:** `wave` giải phương trình `∂²u/∂t² + 2γ ∂u/∂t = c²∇²u + S` bằng sai phân hữu hạn; hiệu quang trình giữa hai khe quyết định cực đại/cực tiểu. `fourier_optics` tính ảnh Fourier 2D 64×64: chế độ Fraunhofer là `I = |FFT(aperture)|²`, còn Fresnel nhân thêm pha bậc hai `exp(−iπλz(fx²+fy²))` rồi nghịch đảo FFT; hiển thị nén log `ln(1 + g·I)` để thấy cả vân yếu.

**Câu hỏi:** Nhân đôi tần số nguồn ở `wave` (cố định `wave_speed` 150) làm khoảng cách vân thay đổi thế nào so với dự đoán `λ = c/f`? Trong `fourier_optics`, vì sao tăng `slit_width` làm vân trung tâm hẹp lại còn tăng `slit_separation` làm vân con dày lên?

---

### Bài 2 — Sóng điện từ, tấm điện môi và quang học tinh thể (`em_wave`, `maxwell_2d`)

**Bước 1 — Xung 1D và tấm điện môi.** Mở `em_wave` (1D Maxwell EM Waves), chọn `Vacuum Pulse` (`n_dielectric` 1.0, `slab_width` 0, `source_mode` = Gaussian Pulse). Quan sát kymograph không–thời gian: xung E (và B) chạy qua không bị phản xạ. Đổi sang `Dielectric Slab` (`n_dielectric` 2.0, `slab_width` 60): xuất hiện **xung phản xạ** đi ngược lại và **xung truyền qua** chậm hơn bên trong tấm. Bảng chỉ số cho `Reflection`, `Transmission`, `E Energy`, `B Energy`, `Total Energy`.
- Thử `Impedance Mismatch` (`n_dielectric` 3.5, `slab_width` 30, `pulse_width` 10) rồi `Fabry-Perot Cavity` (`n_dielectric` 2.5, `slab_width` 90, `source_mode` = Continuous Wave, `pulse_freq` 0.035): tăng dần `pulse_freq` lên 0.06 và quan sát các đỉnh truyền qua cộng hưởng.
- Chọn `Standing Wave` (liên tục, biên phản xạ, `damping` 0): sóng tới và sóng dội tạo nút–bụng đứng yên. Tăng `n_dielectric` hoặc `slab_width` để xem độ trễ và biên độ thay đổi.
- Giữ `dt` (CFL) ở 0.5; nếu thấy bất ổn định số (nhiễu vỡ), giảm `dt` về 0.3.

**Bước 2 — Maxwell 2D.** Mở `maxwell_2d` (2D Maxwell FDTD). Lần lượt thử các preset `Double Slit Interference`, `Dielectric Lens`, `Waveguide`, `Scattering`, `Resonant Cavity` với `frequency` mặc định 12.0, `epsilon_bg` 1.0, `epsilon_obs` 4.0. Đổi `view_mode` giữa Electric Field Ez, Magnetic Field Hy và Energy Density để thấy trường từ vuông góc với trường điện và mật độ năng lượng tập trung ở đâu.
- Ở `Dielectric Lens`, tăng `epsilon_obs` từ 4 lên 8–10 để thấy tia bị hội tụ mạnh hơn.
- Nhấn chuột trái để bắn một gói Ez = 2.0; giữ chuột phải để **vẽ vật cản điện môi** với εr = `epsilon_obs` ngay trên đường truyền. Chỉ số `Field Energy` và `Max |Ez|` phản ánh phản xạ và phân bố năng lượng.

**Cơ chế:** `em_wave` là sơ đồ Yee 1D cho `E_y`, `B_z` với biên hấp thụ Mur; bước nhảy chiết suất `n = √ε` gây phản xạ theo hệ số `(Z₂ − Z₁)/(Z₂ + Z₁)` với `Z ∝ 1/n`, còn khoang Fabry–Perot cộng hưởng khi chiều dài tấm là bội số nửa bước sóng trong môi trường. `maxwell_2d` giải hệ TMz (`Hx`, `Hy`, `Ez`) với nguồn đặt tại `source_x`.

**Câu hỏi:** Với `Impedance Mismatch` (`n = 3.5`), giá trị `Reflection` đo được có gần với `(n − 1)/(n + 1) ≈ 0.56` không? Trong `maxwell_2d`, đổi `source_mode` từ Continuous Wave sang Gaussian Pulse giúp tách các xung phản xạ tốt hơn ở đâu?

---

### Bài 3 — Soliton và sóng phi tuyến (`soliton`, `sine_gordon`)

**Bước 1 — Soliton KdV.** Mở `soliton` (KdV Solitons). Bắt đầu với `Single Soliton` (`amplitude1` 1.2, `amplitude2` 0): trên kymograph cuộn, một vệt xung `sech²` chạy đều, không loang và không đổi hình. Tăng `amplitude1` lên 2.0 → soliton cao và hẹp hơn, vệt dốc hơn (chạy nhanh hơn).
- Chuyển `Two-Soliton Collision` (`amplitude1` 1.4, `amplitude2` 0.7, `dispersion` 1.0, `nonlinearity` 1.0): hai soliton đuổi nhau, chồng lấp, rồi **tách ra giữ nguyên biên độ và hình dạng**, chỉ lệch pha nhẹ. Theo dõi `Max Amplitude`, `L2 Norm`, `Peaks`.
- Thử `Soliton Train` (1.1/0.6), `KdV Turbulence` (1.0/0.0) và `Wave Breaking` (1.6/0.8). Nhấn/kéo chuột trên canvas để chèn thêm xung Gauss; tăng `damping` lên 0.02 để thấy soliton suy giảm; thử `nonlinearity` 0.3 hoặc `dispersion` 0.4 để phá vỡ cân bằng và xem xung tản sắc hoặc vỡ.

**Bước 2 — Sine-Gordon.** Mở `sine_gordon` (Sine-Gordon Solitons). Chọn `Kink-Antikink Collision` (mặc định, `initial_velocity` 0.4, `wave_speed` 1.0, `mass_term` 1.0, `damping` 0): kink và antikink lao vào nhau rồi bật ra hoặc tạo dao động. Chuyển `Breather Oscillation` (`initial_velocity` 0) → một cặp kink–antikink liên kết dao động tại chỗ. Thử `Kink-Kink Collision` (`initial_velocity` 0.45) và `Phonon Wave Packet` (`initial_velocity` 0.3). Nhấn chuột để chèn thêm kink; theo dõi `Soliton Energy`, `Kink Count`, `Speed`.

**Cơ chế:** `soliton` giải phương trình Korteweg–de Vries `u_t + 6·nl·u u_x + disp·u_xxx = 0` bằng split-step Fourier; cân bằng giữa phi tuyến (làm dốc sóng) và tán sắc (làm loang sóng) tạo xung bền vững, va chạm đàn hồi nhờ tính khả tích. `sine_gordon` giải `u_tt = c²u_xx − m·sin(u) − γu_t` bằng velocity-Verlet trên vòng tuần hoàn; kink là bước nhảy pha 2π, còn breather là trạng thái liên kết kink–antikink.

**Câu hỏi:** Trong `soliton`, khi tăng `amplitude1` từ 0.8 lên 2.0, độ dốc của vệt kymograph thay đổi thế nào? Ở `sine_gordon`, vì sao đặt `initial_velocity = 0` lại tạo breather thay vì đứng yên mãi?

---

### Bài 4 — Sóng dừng, bản Chladni và sóng biển (`chladni`, `ocean_wave`)

**Bước 1 — Hoa văn Chladni.** Mở `chladni` (Chladni Plate Modes), chọn preset `Rectangular Modes` (`mode_m` 3, `mode_n` 4, `shape` = Rectangular, `frequency` 1.2 Hz, `damping` 0.15, `sand_particles` 2400). Quan sát các hạt cát chạy khỏi vùng rung mạnh và **tụ dọc theo đường nút** (`|ψ| ≈ 0`), tạo hoa văn đối xứng. Chỉ số `Nodal Fraction` và `Sand Concentration` đo độ tập trung.
- Đổi `mode_m`, `mode_n` (ví dụ 5 và 2, hoặc 7 và 9) để xem số ô hoa văn tăng theo `(m−1)(n−1)`.
- Chọn `Square Symmetry` (4,4), `Circular Plate` (`shape` = Circular, mode 3,4 — hoa văn vòng tròn kiểu Bessel), `Superposition` (`superposition` 0.55, mode 3,5 — hoa văn bất đối xứng) và `High-Frequency Sand` (7,9, 3.2 Hz, 5000 hạt).
- Cuộn chuột để chỉnh `frequency` ±0.2 Hz; tăng `damping` lên 0.6 để cát bám nút chậm và yếu hơn; nhấn/kéo chuột để khuấy cát và tăng `pointer_boost`.

**Bước 2 — Sóng biển phi tuyến.** Mở `ocean_wave` (Nonlinear Ocean Waves). Thử lần lượt các preset `Swell` (sóng dài hiền hòa: `wave_height` 0.7 m, `wavelength` 48 m, `wind_speed` 5 m/s), `Storm Sea` (1.8 m, 22 m, gió 24 m/s, `spectrum_width` 0.9), `Rogue Wave` (2.6 m, 36 m, gió 14 m/s) và `Capillary Ripples` (0.15 m, 5 m, `capillary` 0.15).
- Quan sát bảng chỉ số `Wave Height`, `Steepness` (`h·k`), `Period` và `Wave Energy`. Nhấn hoặc kéo chuột lên mặt biển để tạo gói sóng vòng tròn lan tỏa rồi tắt sau vài giây.
- Thử giảm `gravity` xuống 2.0 với preset `Capillary Ripples` để thấy vai trò mao dẫn trong tán sắc `ω² = gk + σk³`; đổi `seed` để có phổ pha khác.

**Cơ chế:** `chladni` dựng mode riêng của bản rung: chữ nhật `sin(mπx)sin(nπy)`, tròn `J_m(kr)cos(mθ)`, và mô phỏng cát trượt theo gradient thế năng về các đường nút. `ocean_wave` cộng phổ Gerstner/Stokes có hướng theo quan hệ tán sắc trọng lực–mao dẫn, kèm phao trôi theo quỹ đạo tròn.

**Câu hỏi:** Với bản chữ nhật, số đường nút tăng thế nào khi tăng `mode_m` và `mode_n`? Ở `ocean_wave`, vì sao sóng mao dẫn (`Capillary Ripples`) có chu kỳ ngắn hơn nhiều so với `Swell` dù cùng `gravity` 9.81?

---

### Bài 5 — Gói sóng lượng tử, orbital hydro và mạng tinh thể (`quantum`, `hydrogen`, `bloch`)

**Bước 1 — Gói sóng Schrödinger.** Mở `quantum` (Quantum Wave Packet), chọn `Free Packet`: gói Gauss vừa trôi vừa **loang rộng** do tán sắc. Đổi `color_mode` giữa Probability |ψ|², Phase arg ψ và Real Part Re ψ để thấy mặt đầu sóng phẳng và các điểm kỳ dị pha.
- Chọn `Barrier Tunneling` (`barrier_height` 3.0, `barrier_width` 0.5): dù năng lượng gói thấp hơn rào, một phần xác suất vẫn **xuyên hầm** sang phải. Tăng `barrier_height` lên 8 hoặc `barrier_width` lên 0.8 → phần truyền qua (chỉ số `Transmitted`) giảm rất nhanh.
- Thử `Resonant Double Barrier` (`barrier_height` 6.0): xuất hiện cộng hưởng xuyên hầm khi điều chỉnh `packet_width` hoặc `phase_kick` (thử Δk = ±0.5). So sánh `Double Slit` và `Triple Slit` (vân giao thoa chính–phụ).
- Chọn `Harmonic Trap` (`potential_strength` 1.0): gói sóng dao động qua lại trong thế parabol. Thử `Vortex Pair` (chế độ xem Phase) để thấy vết xoắn pha ±2π. Nhấn chuột trên canvas để vẽ thêm gói sóng mới; thử giảm `mass` hoặc `hbar` để xem tán sắc và xuyên hầm thay đổi.

**Bước 2 — Orbital nguyên tử hydro.** Mở `hydrogen` (Hydrogen Atom Orbitals). Bấm lần lượt `1s Ground State` (`n` 1, `l` 0, `m` 0, `zoom` 12), `2s` (zoom 24), `2p` (mặc định), `3d` (zoom 40), `4f` (zoom 60). Quan sát mặt cắt sáng tối của `|ψ|²`; đọc `Energy Eₙ = −13.6/n² eV`, `Mean Radius ⟨r⟩`, `Max Density |ψ|²` và `Nodes = n − 1`. Kéo chuột để pan, cuộn để zoom, chuột phải để xoay mặt cắt `xz → xy → yz`. Thử `Hybrid Superposition` (`superposition` bật, `n` 2, `l` 1, `m` 0) và tăng `phase_mix` lên 0.8 để thấy vân pha chồng chập; đổi `m` khác 0 với `l ≥ 1` để thấy nút góc.

**Bước 3 — Dao động Bloch.** Mở `bloch` (Bloch Oscillations). Chọn `Bloch Oscillation` (`force` 0.35, `lattice_depth` 2.0, `lattice_period` 8, `dt` 0.01): dưới lực không đổi, gói sóng không trôi mãi mà **dao động tuần hoàn** qua lại; theo dõi `Position` và `Group Velocity` đổi dấu liên tục, `Norm` giữ ≈ 1. Tăng `force` lên 0.8 → chu kỳ ngắn hơn, biên độ nhỏ hơn; thử `Wannier-Stark Ladder` (0.8, 3.5, 6), `Band Transport` (0.15, 0.8, 12), `Breathing Packet` (`force` 0, 2.5, 8) và `Landau-Zener` (0.6, 1.5, 10, `dt` 0.008). Kéo chuột trên canvas để dời xung lượng ban đầu.

**Cơ chế:** `quantum` tiến hóa hàm sóng 2D bằng split-step Fourier cho `iℏ∂ψ/∂t = [−(ℏ²/2m)∇² + V]ψ`; gói sóng mới do chuột vẽ có xung lượng `k_x = 2.0`. `hydrogen` tính `ψ_nlm = R_nl(r)Y_lm(θ,φ)` với đa thức Laguerre và cầu điều hòa thực: tổng số nút là `n − 1` (gồm `n − l − 1` nút xuyên tâm và `l` nút góc). `bloch` giải gói sóng 1D trên vòng tuần hoàn với thế `V₀cos(2πx/a) − Fx`; dao động Bloch có chu kỳ tỉ lệ nghịch với `F·a`.

**Câu hỏi:** Vì sao ở `Barrier Tunneling` phần `Transmitted` nhạy hơn nhiều với `barrier_height` so với `barrier_width`? Ở `hydrogen`, khi tăng `n` với `l` cố định, `Nodes` và `Mean Radius ⟨r⟩` thay đổi ra sao? Ở `bloch`, tăng `lattice_period a` lên 12 làm chu kỳ dao động Bloch dài ra hay ngắn lại?

---

## 4. Mẹo & lỗi thường gặp

- **Màn hình vỡ nhiễu / nổ số:** giảm `dt` (ở `em_wave` là `CFL dt`, ở `quantum`/`soliton`/`sine_gordon` là `Time Step`), hoặc giảm `time_scale` trước khi quay video/quan sát.
- **Không thấy vân giao thoa ở `wave`:** kiểm tra `barrier` đang bật và `source_mode` là Double Coherent cho khe đôi; nếu biên `Absorbing` làm sóng phản xạ yếu, đổi sang `Reflective` để thấy rõ sóng dội.
- **`wave` chạy quá nhanh hoặc quá chậm:** nhớ rằng bước sóng là `λ = c/f`; muốn thấy rõ vân hãy giữ `wave_speed` 150 và `frequency` 1.0–2.0 Hz, còn muốn "nhiễu xạ mạnh" hãy hạ `frequency` xuống 0.6–0.8 Hz.
- **`fourier_optics` tưởng như không đổi khi kéo tham số:** trong chế độ Fraunhofer, `propagate_z` và `wavelength` không tham gia pha; chỉ `slit_width`, `slit_separation` và `aperture` đổi hình. Còn `seed` và `time_scale` không làm đổi ảnh tĩnh (thuật toán tất định).
- **`quantum` / `bloch` không thấy gì sau khi kéo chuột:** kéo nhẹ hoặc chỉ nhấn một lần; ở `quantum` mỗi lần vẽ cộng thêm một gói Gauss, còn ở `bloch` kéo chuột chỉ xoay pha (dời xung lượng), không tạo hạt mới.
- **`hydrogen` bị tràn khỏi màn hình:** dùng `zoom` (hoặc cuộn chuột) để thu/phóng; đổi `resolution` lên 256–384 nếu muốn nét hơn, nhưng sẽ chậm hơn trên máy yếu.
- **`chladni` cát bay lộn xộn mãi:** tăng `damping` (0.3–0.6) hoặc giảm `frequency`; đợi vài giây cho cát ổn định rồi hãy chụp ảnh.
- **`ocean_wave` quá phẳng hoặc quá dữ:** điều chỉnh `wave_height` và `wind_speed`; `Steepness` gần hoặc vượt 1 báo hiệu sóng sắp vỡ mào (phù hợp với preset `Rogue Wave`/`Storm Sea`).
- **Mẹo ghi dữ liệu:** dùng **Ghi lại** (CSV) hoặc **Xuất CSV** trong panel Đo lường rồi mở bằng bảng tính để vẽ đường cong `Reflection`, `Transmitted`, `Position` theo thời gian.

---

## 5. Liên kết tài liệu liên quan

**Tài liệu chi tiết từng mô phỏng (tiếng Việt):**
- [wave.md](../sims-vi/wave.md) · [fourier_optics.md](../sims-vi/fourier_optics.md)
- [em_wave.md](../sims-vi/em_wave.md) · [maxwell_2d.md](../sims-vi/maxwell_2d.md)
- [soliton.md](../sims-vi/soliton.md) · [sine_gordon.md](../sims-vi/sine_gordon.md)
- [chladni.md](../sims-vi/chladni.md) · [ocean_wave.md](../sims-vi/ocean_wave.md)
- [quantum.md](../sims-vi/quantum.md) · [hydrogen.md](../sims-vi/hydrogen.md) · [bloch.md](../sims-vi/bloch.md)

**Tài liệu nền & thực hành:**
- [Hướng dẫn sử dụng Aether (tiếng Việt)](../huong-dan-vi.md) — bố cục giao diện, phím tắt, sổ thí nghiệm.
- [Danh mục vật lý (tiếng Việt)](../danh-muc-vat-ly-vi.md) — xếp loại toàn bộ mô phỏng theo lĩnh vực.
- [Thí nghiệm gợi ý (tiếng Việt)](../experiments-vi.md) — các bài B4–B8 cho sóng, EM, hydro, Bloch.
- [Thuật ngữ (tiếng Việt)](../thuat-ngu-vi.md) · [Câu hỏi thường gặp (tiếng Việt)](../faq-vi.md) · [Bảng màu & hiển thị](../visual-design.md).
