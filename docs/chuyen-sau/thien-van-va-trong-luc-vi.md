# Thiên văn và Trọng lực vi mô–vĩ mô trong Aether

Tài liệu đi sâu vào 9 mô phỏng trọng lực và tương đối trong `crates/aether-core/src/sims/`, đối chiếu phương trình vật lý với cài đặt số, preset và chỉ số đo đạc thực tế của từng mô-đun.

---

## 1. Tích phân N-body: Trực tiếp, Barnes–Hut và Leapfrog

### Mô hình lực và làm mềm (softening)
`nbody.rs` và `orbital3d.rs` mô phỏng $N$ khối lượng hấp dẫn lẫn nhau với gia tốc được làm mềm:

$$\mathbf{a}_i = \sum_{j \neq i} G m_j \frac{\mathbf{r}_j - \mathbf{r}_i}{\left(|\mathbf{r}_j - \mathbf{r}_i|^2 + \varepsilon^2\right)^{3/2}}$$

Làm mềm $\varepsilon$ tránh kỳ dị khi hai hạt tiến sát nhau. Với $N \le 32$, `NBodySim::compute_accelerations` dùng tổng trực tiếp đối xứng từng cặp $O(N^2)$. Khi $N > 32$, nó dựng **cây tứ phân Barnes–Hut** (`QuadTree`): mỗi nút lưu tổng khối lượng và tâm khối lượng; cây mở rộng tới độ sâu tối đa 28 (hoặc ô cạnh $< 10^{-9}$). Quy tắc chấp nhận ô như một khối lượng điểm là:

$$w^2 < \theta^2 r^2$$

với $w$ là cạnh ô và $r$ là khoảng cách tới tâm khối lượng. Giá trị mặc định $\theta = 0.55$ (thanh trượt $0.1$–$1.2$). Kiểm thử `arena_quadtree_matches_direct_sum` xác nhận khi $\theta = 0$ cây tứ phân khớp tổng trực tiếp tới sai số $< 10^{-9}$.

### Bộ tích phân symplectic (Velocity Verlet)
Cả `nbody.rs` và `orbital3d.rs` dùng **kick–drift–kick (leapfrog)**:

$$\mathbf{v}_{n+1/2} = \mathbf{v}_n + \tfrac{1}{2}\Delta t\,\mathbf{a}(\mathbf{r}_n), \qquad
\mathbf{r}_{n+1} = \mathbf{r}_n + \Delta t\,\mathbf{v}_{n+1/2}, \qquad
\mathbf{v}_{n+1} = \mathbf{v}_{n+1/2} + \tfrac{1}{2}\Delta t\,\mathbf{a}(\mathbf{r}_{n+1})$$

Bộ tích phân này giữ chặt năng lượng trên thang thời gian dài (sai lệch dao động có biên thay vì trôi tuyến tính). `orbital3d.rs` mở rộng sang không gian 3D với camera phối cảnh (yaw/pitch/zoom, tự xoay yaw $+0.22\,\text{rad/s}$), vệt quỹ đạo 3D và sắp xếp chiều sâu.

### Preset và chỉ số đo
- **`nbody.rs`** (8 preset): `galaxy_collision`, `solar_system` (60 vật thể, $\varepsilon=0.15$), `figure_eight` ($\varepsilon=0.1, \Delta t=0.004$), `binary_planets` (sao đôi $m_1=900, m_2=700$), `cluster`, `plummer_cluster` ($N=240$, bán kính lõi $a=80$, lấy mẫu $r = a/\sqrt{u^{-2/3}-1}$), `galactic_merger` (2 đĩa $M=420/380$ quay ngược chiều), `three_body_chaos` ($m=[120,85,55]$).
- Chỉ số: `Bodies`, `Kinetic E`, `Potential E`, `Total E`, `Energy Drift`, `Virial Ratio` $= 2K/|P|$ (cân bằng virial lý tưởng $= 1$), `COM Drift`, `Momentum`, `Steps`.
- **`orbital3d.rs`** (5 preset): `solar_system_3d`, `binary_stars` (độ nghiêng $0.5\,\text{rad}$), `figure_eight_3d`, `trojan_asteroids` (cụm L4/L5 lệch $\pm \pi/3 \pm 0.22\,\text{rad}$ quanh sao Mộc), `inclined_planets` (độ nghiêng $0.15$–$1.0\,\text{rad}$). Chỉ số: `Bodies`, `Total Energy`, `Energy Drift`, `Camera Yaw/Pitch`, `Steps`.

---

## 2. Choreography ba vật thể hình số 8

`three_body.rs` tích phân bài toán 3 vật thể khối lượng bằng nhau ($m_1=m_2=m_3=1$, $G=1$) bằng velocity Verlet chia 8 bước con mỗi khung hình, $h = \min(\Delta t/8, 0.002)$. Nghiệm tuần hoàn **hình số 8** của Moore (1993) và Chenciner–Montgomery (2000) có điều kiện đầu chính xác:

$$\mathbf{r}_1 = (-0.97000436,\, 0.24308753), \quad \mathbf{r}_2 = -\mathbf{r}_1, \quad \mathbf{r}_3 = (0,0)$$
$$\mathbf{v}_1 = \mathbf{v}_2 = (0.46620368,\, 0.43236573), \quad \mathbf{v}_3 = -2\mathbf{v}_1 = (-0.93240737,\,-0.86473146)$$

Động lượng tổng bằng $0$ nhờ $\mathbf{v}_3 = -2\mathbf{v}_1$. Cả ba vật đuổi nhau dọc theo cùng một đường cong số 8 khép kín, chu kỳ vô hướng $T \approx 6.3259$ (đơn vị $G=m=1$). Với làm mềm $\varepsilon=0.01$, kiểm thử xác nhận trôi năng lượng $< 10^{-3}$ và sai số trở về sau một chu kỳ $< 0.2$.

Các preset khác:
- `lagrange`: tam giác đều bán kính $r=1$, góc $i \cdot 2.0943951\,\text{rad}$ ($120^\circ$), vận tốc tiếp tuyến $v=0.5$.
- `burrau` (bài toán Pythagore 3–4–5 của Burrau, 1913): khối lượng $[3, 4, 5]$ đặt tại $(1,3), (-2,-1), (1,-1)$, đứng yên ban đầu.
- `chaotic`: va chạm gần hỗn loạn với vận tốc nhỏ ban đầu.
- `hierarchical`: hệ sao đôi nội bộ bán kính 1 kèm vật thứ ba ở $r=3$.
- Chỉ số: `Energy` (chuẩn hóa $E/E_0$), `Momentum`, `Min Distance`, `Steps`.

---

## 3. Cộng hưởng quỹ đạo và lỗ hổng Kirkwood

`orbital_resonance.rs` giải bài toán **ba vật thể hạn chế tròn** (CR3BP) cho tới 600 tiểu hành tinh khối lượng không đáng kể dưới tác dụng của Mặt Trời và một hành tinh kiểu Mộc tinh chuyển động tròn bán kính $R_p$ (`planet_radius`, mặc định 2.5), tốc độ góc $\omega = R_p^{-3/2}$. Gia tốc trong hệ quy chiếu quán tính gồm lực hút Mặt Trời và hành tinh cộng số hạng gián tiếp:

$$\ddot{\mathbf{r}} = -\frac{\mathbf{r}}{r^3} + GM_p\left[\frac{\mathbf{r}_p - \mathbf{r}}{|\mathbf{r}_p - \mathbf{r}|^3} - \frac{\mathbf{r}_p}{R_p^3}\right]$$

Hành tinh tiến đúng theo $\theta_p = \omega t$; các tiểu hành tinh được tích phân bằng leapfrog 4 bước con ($h \le 0.015$). Theo định luật Kepler thứ ba, tỉ số chu kỳ (số nguyên $k$) tại bán kính $r$ là:

$$k = \left(\frac{R_p}{r}\right)^{3/2} \implies r_k = \frac{R_p}{k^{2/3}}$$

Các vành cộng hưởng được vẽ trực tiếp: **3:1**, **5:2**, **7:3**, **2:1** (lỗ hổng Kirkwood trong vành đai tiểu hành tinh). Chỉ số `Resonant Fraction` đếm các hạt nằm trong $|k-2|<0.10$, $|k-3|<0.14$ hoặc $|k-1.5|<0.10$. Hạt văng quá $r > 12$ bị đánh dấu `escaped_flag` và hồi sinh về bán kính ban đầu.

- **Preset**: `kirkwood` (vành đai $r \in [1.6, 3.6]$), `trojan` (bám quanh điểm L4 tại $\theta = \pi/3 \pm 0.12\,\text{rad}$, $r \approx R_p$), `plutinos` ($r \approx 3.9 \pm 0.05$), `inner_belt` ($r \in [1.4, 2.0]$), `scattered` ($r \in [2.0, 5.5]$).
- **Chỉ số**: `Mean Radius`, `Resonant Fraction`, `Escaped Fraction`, `Steps`.

---

## 4. Thiên hà xoắn ốc và đường cong quay phẳng

`spiral_galaxy.rs` mô phỏng sóng mật độ Lin–Shu 2D trong thế năng logarit:

$$\Phi(r, \theta, t) = v_c^2 \ln r + A\cos\!\big(m(\theta - \Omega_p t) - k\ln r\big), \qquad k = \frac{m}{\tan i}$$

với $v_c = 1$ cố định, $m$ là số nhánh tay xoắn (`arm_count`, mặc định 2), $i$ là góc nghiêng tay xoắn (`pitch_angle`, mặc định $20^\circ$), $\Omega_p$ là tốc độ mẫu (`pattern_speed`). Vì $\Phi \propto \ln r$, vận tốc quay tròn là:

$$v_c(r) = \sqrt{r \frac{\partial \Phi}{\partial r}} = \text{hằng số}$$

tái tạo **đường cong quay phẳng** của các thiên hà thực (đòi hỏi quầng vật chất tối, thay vì suy giảm kiểu Kepler $v \propto r^{-1/2}$). Kiểm thử `rotation_curve_flat_and_bounded` kiểm tra vận tốc tròn tại $r \in \{0.4, 0.8, 1.2, 1.8, 2.4\}$ giữ gần $1.0$ với độ tán xạ $< 0.6$.

Gia tốc nhiễu loạn từ sóng mật độ: $s = A\,\frac{0.45\,r}{1+r^2}\sin\psi$, tách thành thành phần hướng tâm $f_r = s k/r$ và tiếp tuyến $f_\theta = -s m/r$. Ngoài ra còn các thành phần:
- **Thanh trung tâm** (`barred`): thế điều hòa $\propto e^{-r^2/2}$ kéo vào trong.
- **Vành tròn** (`ring`): rãnh Gauss quanh $r = 2.1$ với lực xuyên tâm $\propto (r-2.1)e^{-4(r-2.1)^2}/r$.
- **Vệ tinh tương tác** (`m51_interaction`): khối lượng điểm nằm tại $(2.2, 1.4)$ với vận tốc $(-0.35, 0.25)$, tạo cầu nối thủy triều kiểu thiên hà Xoáy Nước M51.

Các ngôi sao được khởi tạo có thiên lệch pha nhẹ vào nhánh xoắn, tích phân bằng velocity Verlet 2 bước con. Chỉ số `Arm Contrast` đo độ tương phản 4 khoang theo pha $\cos(m(\theta - \text{phase}(r)))$ trong $r \in [0.4, 2.8]$.
- **Preset**: `grand_design` ($m=2, i=18^\circ, A=0.35, \Omega_p=0.30$), `flocculent` ($m=6, i=32^\circ, A=0.45, \Omega_p=0.20$), `barred` ($m=2, i=22^\circ, A=0.30$, bật thanh), `m51_interaction` ($m=2, i=25^\circ, A=0.40$, vệ tinh), `ring` ($m=3, i=12^\circ, A=0.15$, bật vành).
- **Chỉ số**: `Pattern Speed`, `Arm Contrast`, `Mean Radius`, `Energy`, `Steps`.

---

## 5. Thấu kính hấp dẫn lỗ đen Schwarzschild

`blackhole.rs` dựng ảnh trường mỗi pixel (độ phân giải tối đa 220 px cạnh ngang) mô phỏng uốn cong tia sáng Schwarzschild:

$$\alpha = \frac{4GM}{c^2 b} = \frac{4R_s}{b}, \qquad b_{\text{crit}} = \frac{3\sqrt{3}}{2} R_s \approx 2.598076\,R_s, \qquad \theta_E = \sqrt{\frac{4R_s}{D}}$$

Trong đơn vị màn hình, bán kính Schwarzschild $R_s = 0.14 M$ (`mass` $0.3$–$2.5$). Vùng $d_1 < b_{\text{crit}}$ là **bóng đen** (bắt photon). Ngoài bóng đen, phép xạ ảnh ngược tia sáng dùng phương trình thấu kính điểm $r_{\text{src}} = \left|d_1 - r_E^2/d_1\right|$ với $r_E = \sqrt{2 R_s}$, cộng góc lệch $\alpha = 4 R_s/d_1$ để lấy mẫu trường sao thủ tục (`stars_at`). Kết quả tạo **vành Einstein**, **vành photon** (hai vân Gauss tại $1.05\,b_{\text{crit}}$ và $1.16\,b_{\text{crit}}$) và ảnh bội của nền sao.

Đĩa bồi tụ nằm trong khoảng $r \in [2.6 R_s,\, 2.6 R_s + 0.85]$ (vành sáng sát mép trong $2.6 R_s$ – tương ứng vùng bền ISCO của lỗ đen Schwarzschild là $3 R_s$), nghiêng theo `disk_tilt` với hệ số ép dọc $\max(1 - 0.82\,\text{tilt}, 0.08)$. Độ sáng đĩa mô hình hóa **dịch chuyển Doppler và beaming tương đối tính**:

$$I \propto (1 - t)^{1.4}\min\!\left(\frac{t}{0.06}, 1\right)\cdot \max(1 + 0.36\cos\phi,\, 0.12)^{2.6}$$

nên phía tiến tới gần người quan sát sáng và trắng xanh hơn phía lùi xa. Preset `binary_blackhole` thêm lỗ đen thứ cấp tại $(0.62, 0.12)$ với $R_{s2} = 0.75 R_s$ và cộng dồn góc lệch hai tâm.

- **Preset**: `starfield_lens`, `einstein_ring` ($M=1.6$, đĩa tắt), `accretion_disk` ($M=1.1$, cường độ đĩa 1.5), `binary_blackhole` ($M=0.85$, hai lỗ đen), `extreme_shadow` ($M=2.2$, zoom 1.35).
- **Chỉ số**: `Lensing Deflection` ($4 R_s$ rad đổi độ), `Shadow Radius` (px), `Disk Flux`, `Photon Steps`.

---

## 6. Sóng hấp dẫn từ hệ đôi co lại (inspiral chirp)

`grav_wave.rs` mô phỏng phát xạ **tứ cực** của hai vật thể đặc co lại theo thời gian. Tần số quỹ đạo và tần số sóng hấp dẫn:

$$f_{\text{orb}} = \sqrt{\frac{GM}{a^3}}, \qquad f_{\text{GW}} = 2 f_{\text{orb}}, \qquad h \propto \frac{M}{a D}\cdot\frac{1}{1-e^2}$$

Tốc độ co lại của bán kính quỹ đạo theo công thức Peters–Mathews (có hệ số hiển thị $0.015$ trong mã):

$$\frac{da}{dt} = -0.015\cdot\frac{64}{5}\frac{m_1 m_2 M}{a^3 (1-e^2)^{7/2}}\,\text{time\_scale}$$

Do đó tần số tăng dần kèm tốc độ chirp $\dot{f} = 1.5\,f_{\text{GW}}\,\dot{a}/a$. Khi $a \le 0.28$, hệ chuyển sang pha **ringdown** suy giảm $\propto e^{-2.5t}$ rồi tự đặt lại sau $t > 3$.

Trường hiển thị (colormap `plasma`) gồm sóng tứ cực xoắn ốc $\cos(2(\theta-\phi) + kr)$ cộng trường gần $\cos(2(\theta-\phi))\,A a/(r^2+0.18)$, hai lỗ đen quay quanh khối tâm, và dải quang phổ thời gian–tần số ở cạnh dưới cho thấy đường chirp đi lên. Ba chế độ xem: `strain`, `chirp`, `ringdown`.

- **Preset**: `binary_inspiral` ($m_1=0.6, m_2=0.5, e=0.1, a=1.4$), `chirp` ($m_1=0.8, m_2=0.7, e=0, a=0.95$, time scale 2.0), `ringdown` ($a=0.32$, bắt đầu ngay pha tắt dần), `circular_orbit` ($e=0$, $a=1.15$), `extreme_mass_ratio` ($m_1=1.8, m_2=0.2, e=0.2, a=1.5$).
- **Chỉ số**: `GW Frequency` (Hz), `Strain Amplitude`, `Chirp Rate` (Hz/s), `Separation` ($R$), `Steps`.

---

## 7. Tiến động điểm cận nhật (Mercury, S2, sao xung đôi)

`precession.rs` cộng hiệu chỉnh tương đối tính vào lực Newton tạo hoa thị quỹ đạo:

$$\mathbf{a} = -\frac{GM\,\mathbf{r}}{r^3} - g\,\frac{GM\,h^2\,\mathbf{r}}{r^5}, \qquad h = x v_y - y v_x$$

với tham số không thứ nguyên $g$ (`gr_strength`, $0$–$0.2$, mặc định $0.02$). Trong thuyết tương đối rộng, số hạng bổ sung là $3GM h^2/(c^2 r^5)$; tiến động mỗi vòng quỹ đạo xấp xỉ:

$$\Delta\varphi \approx \frac{6\pi GM}{a(1-e^2)c^2}$$

Tích phân dùng **Runge–Kutta bậc 4 (RK4)** 8 bước con mỗi khung hình. Điểm cận nhật được phát hiện khi vận tốc hướng tâm $\mathbf{r}\cdot\mathbf{v}$ đổi dấu từ âm sang dương, nội suy tuyến tính góc và thời điểm; `Perihelion Advance` cộng dồn độ lệch góc giữa hai lần cận nhật liên tiếp.

- **Preset**: `mercury` ($g=0.015, e=0.2056, a=1$), `s2_star` (sao S2 quanh Sgr A*, $g=0.008, e=0.884$), `binary_pulsar` ($g=0.012, e=0.617, a=0.9, M=1.3$), `eccentric_comet` ($g=0.01, e=0.8, a=1.3$), `newtonian_control` ($g=0$, $e=0.5$ – kiểm chứng quỹ đạo đóng không tiến động).
- **Chỉ số**: `Perihelion Advance` (°), `Orbital Period`, `Eccentricity`, `Energy`, `Steps`.

---

## 8. Tương đối hẹp: Doppler, quang sai và giãn thời gian

`relativity.rs` mô phỏng nguồn phát sóng ánh sáng chuyển động với $\beta = v/c \in [0, 0.95]$, phát mặt sóng tròn với tốc độ $C = 0.85$ (đơn vị mô phỏng). Hệ số Doppler tương đối tính theo góc phát $\theta$:

$$D(\beta, \theta) = \frac{1}{\gamma\left(1 - \beta\cos\theta\right)}, \qquad \gamma = \frac{1}{\sqrt{1-\beta^2}}$$

Phía trước ($\theta=0$) có dịch xanh $D = \sqrt{(1+\beta)/(1-\beta)}$ và mặt sóng nén dồn về phía trước (hiệu ứng đèn pha / headlight effect); phía sau ($\theta=\pi$) dịch đỏ $D^{-1}$. Chế độ `doppler` tô màu từng đoạn mặt sóng bằng thang `doppler_rgb`; `aberration` vẽ 24 tia biến đổi theo công thức quang sai tương đối tính:

$$\cos\theta_{\text{lab}} = \frac{\cos\theta' + \beta}{1 + \beta\cos\theta'}, \qquad \sin\theta_{\text{lab}} = \frac{\sin\theta'}{\gamma(1 + \beta\cos\theta')}$$

Chế độ `clocks` hiển thị hai đồng hồ: đồng hồ phòng thí nghiệm cộng $\Delta t$ và đồng hồ riêng của nguồn cộng $\Delta t/\gamma$, nên chỉ số `Time Dilation` $= t_{\text{lab}}/t_{\text{proper}} \approx \gamma$. Các chỉ số khác: `Doppler Factor` (phía trước), `Gamma`, `Wavefront Count`, `Steps`.

- **Preset**: `doppler_shift` ($\beta=0.6$, chế độ wavefronts), `relativistic_jet` ($\beta=0.92$, chế độ doppler), `twin_clock` ($\beta=0.8$, chế độ clocks), `aberration_cone` ($\beta=0.75$, chế độ aberration), `light_cone` ($\beta=0.4$, wavefronts).
