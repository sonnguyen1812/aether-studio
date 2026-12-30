# Lượng tử và sóng vi mô trong Aether

Tài liệu này đi sâu vào 10 mô phỏng lượng tử, từ tính, soliton phi tuyến và điện từ học trong `crates/aether-core/src/sims/`, đối chiếu chính xác phương trình, lược đồ số, preset, điều khiển và chỉ số đo lường của từng mô-đun.

---

## 1. Gói sóng lượng tử 2D (`quantum`)

- **Phương trình**: $i\hbar\,\partial_t\psi = \left[-\dfrac{\hbar^2}{2m}\nabla^2 + V(x,y)\right]\psi$ trên lưới $128\times128$, miền $[-8,8]^2$ ($\Delta x = 0.125$).
- **Phương pháp số**: Split-step Fourier đối xứng (Strang splitting): nửa bước thế năng $e^{-iV\Delta t/(2\hbar)}$ → FFT2D → bước động năng đầy đủ $e^{-i\hbar k^2\Delta t/(2m)}$ → IFFT2D → nửa bước thế năng. Toán tử unita bảo toàn chính xác chuẩn $\langle\psi|\psi\rangle=1$.
- **Vật lý trọng tâm**:
  - *Tán sắc gói sóng*: Bất định Heisenberg làm bề rộng RMS nở theo $\sigma(t)=\sigma_0\sqrt{1+(\hbar t/2m\sigma_0^2)^2}$. Xung pha ban đầu `phase_kick` $\Delta k$ truyền vận tốc nhóm $v_g=\hbar\Delta k/m$.
  - *Xuyên hầm lượng tử*: Qua rào chữ nhật cao $V_0$, rộng $a$, hệ số suy giảm $\kappa=\sqrt{2m(V_0-E)}/\hbar$ và xác suất truyền qua xấp xỉ $T\approx[1+V_0^2\sinh^2(\kappa a)/(4E(V_0-E))]^{-1}$. Ở `resonant_double_barrier` (hai rào $V_0=6$ tại $x=\pm0.7$), cộng hưởng Fabry–Pérot xảy ra khi pha giữa hai rào thỏa $kL=n\pi$, khiến $T\to1$.
  - *Trap điều hòa*: Coherent state dao động điều hòa với tần số $\omega=\sqrt{\alpha/m}$. *Vortex pair* (`vortex_pair`) có dây pha $\ell=\pm1$ và chuyển động lưỡng cực Kelvin dưới tương tác dòng xoáy ngược dấu.
- **Preset & tham số chính**: `free_packet`, `harmonic` ($\alpha=1$), `double_slit` ($V_0=8$, khe tại $y=\pm1.0$), `barrier` ($V_0=3$, rộng $0.5$), `resonant_double_barrier` ($V_0=6$), `triple_slit` ($V_0=8$, khe $y=0,\pm1.2$), `vortex_pair`.
- **Điều khiển**: `hbar` (0.1–2.0), `mass` (0.2–4.0), `potential_strength` (0–5), `barrier_height` (0–12), `barrier_width` (0.1–0.8), `phase_kick` (-2–2), `packet_width` $\sigma$ (0.3–1.5), `dt` (0.005–0.1), `time_scale` (0.1–4.0), `color_mode` (`magnitude`, `phase`, `real`). Nhấp/kéo chuột tiêm gói sóng Gaussian ($\sigma=0.45$, $k_x=2.0$).
- **Chỉ số**: `Norm ⟨ψ|ψ⟩`, `Energy ⟨H⟩`, `Kinetic E`, `Potential E`, `Centroid`, `Width σ` (RMS), `Transmitted` (xác suất bên phải rào).

---

## 2. Ngưng tụ Bose–Einstein — Gross–Pitaevskii (`gpe`)

- **Phương trình**: $i\partial_t\psi = \left[-\dfrac{1}{2}\nabla^2 + g|\psi|^2 + V(r)\right]\psi$ ($\hbar=m=1$) trên lưới $64\times64$, $L=16$.
- **Phương pháp số**: Split-step Fourier 3 bước (`kinetic(half)` → `potential(dt)` → `kinetic(half)`). Số hạng tắt dần $\gamma$ nhân hệ số $e^{-\gamma\Delta t}$ ở bước thế năng. Thế bẫy điều hòa $V(r)=\tfrac{1}{2}k_{\text{trap}}(r/R_{\text{trap}})^2$.
- **Vortex & soliton tối**:
  - Cấy xoáy bằng biên độ $\tanh(r/\xi)$ ($\xi=0.55$) và pha $\ell\arctan2(y-y_v,x-x_v)$; bộ đếm phát hiện lỗ hổng mật độ và cuộn pha $\oint\nabla\arg\psi\cdot d\mathbf{r}>\pi$ trên ô lưới.
  - `dark_soliton` cấy $\tanh(x/0.85)$: lõi mật độ bằng 0 truyền với tốc độ âm thanh cục bộ.
  - `dipole_oscillation` (lệch tâm $0.35R_{\text{trap}}$) tuân theo định lý Kohn: tần số dao động lưỡng cực trùng tần số bẫy, không phụ thuộc $g$.
- **Preset**: `vortex_lattice` ($g=80$, 4 xoáy), `dark_soliton` ($g=60$), `breathing_condensate` ($g=40$, kích thích tứ cực $(x^2-y^2)/r^2$), `dipole_oscillation` ($g=35$), `quantum_turbulence` ($g=120$, nhiễu pha + 6 cặp xoáy–phản xoáy).
- **Điều khiển**: `nonlinearity` $g$ (0–200), `harmonic_trap` (0–2), `trap_radius` (1–7.5), `vortex_count` (0–16), `dissipation` $\gamma$ (0–0.5), `dt` (0.005–0.08), `time_scale` (0.1–3.0), `view_mode` (`density`, `phase`), `seed`. Chuột trái kéo đặt vật cản Gaussian đẩy; chuột phải cấy cặp xoáy–phản xoáy cách nhau $d=0.85$.
- **Chỉ số**: `Norm (particles)`, `Energy` (động năng + thế năng + tương tác $\frac{1}{2}g\rho^2$), `Peak Density`, `Vortices`, `Time`, `Steps`.

---

## 3. Orbital nguyên tử Hydro (`hydrogen`)

- **Mô hình**: Đánh giá giải tích $\psi_{nlm}(r,\theta,\varphi)=R_{nl}(r)Y_{lm}(\theta,\varphi)$ bằng đa thức Laguerre liên kết và cầu điều hòa thực ($\cos(m\varphi)$) trên mặt cắt 2D.
- **Năng lượng & bán kính**: $E_n=-13.6/n^2\text{ eV}$; bán kính trung bình $\langle r\rangle=\frac{1}{2}[3n^2-l(l+1)]\,a_0$. Tổng số nút là $n-1$: $n-l-1$ nút hướng tâm và $l$ mặt nút góc. Orbital $s$ ($l=0$) khác 0 tại gốc; orbital $l>0$ triệt tiêu như $r^l$.
- **Preset**: `1s` ($n=1,l=0,m=0$, zoom 12), `2s`, `2p` ($n=2,l=1$), `3d` ($n=3,l=2$), `4f` ($n=4,l=3$), `hybrid` (chồng chập `2p` với orbital đối tác hệ số $\pm0.8$).
- **Điều khiển**: `n` (1–4), `l` (0–$n-1$), `m` (0–$l$), `slice` (`xz`, `xy`, `yz`), `superposition`, `phase_mix` (tô sắc dấu dương/âm và viền nút), `zoom` (4–80 $a_0$), `resolution` (64–512), `seed`. Kéo chuột dịch chuyển, cuộn phóng to/thu nhỏ, chuột phải đổi mặt cắt.
- **Chỉ số**: `n`, `l`, `m`, `Energy Eₙ`, `Mean Radius ⟨r⟩`, `Max Density |ψ|²`, `Nodes`.

---

## 4. Dao động Bloch trong mạng tuần hoàn (`bloch`)

- **Phương trình**: $i\partial_t\psi = \left[-\dfrac{1}{2}\partial_x^2 + V_0\cos(2\pi x/a) - F(x-L/2)\right]\psi$ trên vòng tuần hoàn $N=256$, $L=64$.
- **Phương pháp số**: Split-step Fourier 1D. Chỉnh chuột ngang truyền cú huých xung lượng $\Delta k\in[-3,3]$.
- **Vật lý**: Dưới lực hằng $F$, định lý gia tốc cho $\dot{k}=F$; gói sóng tăng tốc tới biên vùng Brillouin rồi bị nhiễu xạ Bragg, đảo vận tốc nhóm và dao động tuần hoàn với chu kỳ Bloch $T_B=2\pi/F$ và tần số $\omega_B=F$. Khi mạng sâu ($V_0$ lớn), phổ tách thành thang Wannier–Stark với bước năng lượng $\Delta E=Fa$; xuyên hầm Landau–Zener xuất hiện khi khe vùng nhỏ so với lực.
- **Preset**: `bloch_oscillation` ($F=0.35,V_0=2,a=8$), `wannier_stark` ($F=0.8,V_0=3.5,a=6$), `band_transport` ($F=0.15,V_0=0.8,a=12$), `breathing_packet` ($F=0,V_0=2.5$), `landau_zener` ($F=0.6,V_0=1.5,a=10$).
- **Điều khiển**: `force` $F$ (-2–2), `lattice_depth` $V_0$ (0–8), `lattice_period` $a$ (2–32), `dt` (0.001–0.05), `time_scale` (0.1–4.0), `seed`.
- **Chỉ số & hiển thị**: `Position`, `Group Velocity`, `Norm`, `Energy`, `Steps`; đồ thị gồm kymograph không–thời gian và biên dạng $|\psi(x)|$ tức thời.

---

## 5. Sóng spin & magnon — Phương trình LLG (`spin_wave`)

- **Lưu ý mô hình**: Mô-đun này mô phỏng **tiến động spin** trên mặt cầu đơn vị $|\mathbf{s}_i|=1$ của chuỗi Heisenberg 1D ($N=56$ spin), không có sơ đồ mặt cầu Bloch hai mức riêng.
- **Phương trình Landau–Lifshitz–Gilbert**:
  $$\frac{d\mathbf{s}_i}{dt} = -\mathbf{s}_i\times\mathbf{H}_{\text{eff}} - \alpha\,\mathbf{s}_i\times(\mathbf{s}_i\times\mathbf{H}_{\text{eff}}),\quad \mathbf{H}_{\text{eff}} = J(\mathbf{s}_{i-1}+\mathbf{s}_{i+1}) + (B+Ks_{i,z})\hat{z} + h_{\text{drive}}\sin(\omega t)\hat{x}$$
- **Phương pháp số**: Euler bậc 1 chia bước nhỏ ($h\le0.008$) kèm chuẩn hóa lại $|\mathbf{s}_i|=1$ sau mỗi bước. Với $J=0,K=0$, tiến động Larmor có tần số $\omega_L\approx B$; tắt dần $\alpha>0$ kéo spin về dọc trục trường.
- **Preset**: `packet` (gói magnon cục bộ), `domain_wall` (vách miền $\theta=2\arctan(12(u-0.5))$), `ferromagnetic_resonance` (FMR kích từ tuần hoàn $h=0.35$), `antiferromagnetic` ($J=-1$, spin xen kẽ $\pm\hat{z}$), `spin_glass` (liên kết $J$ ngẫu nhiên $\pm1$).
- **Điều khiển**: `exchange_j` $J$ (0–2), `field_b` $B$ (0–2), `anisotropy` $K$ (0–1.5), `damping` $\alpha$ (0–0.3), `twist_angle` (-3.14–3.14), `drive_freq` (0–4), `drive_amp` (0–2), `time_scale` (0.05–4.0), `seed`. Chuột trái kéo xoắn cục bộ spin, nhả chuột đảo $\pi$; cuộn chuột đổi $B$.
- **Chỉ số**: `Mz magnetization`, `Total energy` ($-\frac{1}{2}\sum\mathbf{s}_i\cdot\mathbf{H}_{\text{eff}}$), `Precession amplitude` ($\langle|\mathbf{s}\times\mathbf{H}_{\text{eff}}|\rangle$), `Domain wall width`, `|s| norm error`, `Steps`.

---

## 6. Soliton KdV — Phi tuyến cân bằng tán sắc (`soliton`)

- **Phương trình**: $\partial_t u + 6\,\text{nl}\,u\,\partial_x u + \text{disp}\,\partial_x^3 u = 0$ trên vòng tuần hoàn $N=256$, $L=64$.
- **Phương pháp số**: Split-step Fourier (bước tán sắc nửa bước trong không gian $k$ với pha $\propto \text{disp}\,h k^3/2$) xen bước phi tuyến RK4 trên $-3\,\text{nl}(u_{i+1}^2-u_{i-1}^2)/(2\Delta x)$, chia bước thích nghi theo CFL.
- **Nghiệm đơn soliton**: $u(x,t)=A\,\text{sech}^2\big(\kappa(x-ct)\big)$ với $\kappa=\sqrt{\text{nl}\,A/2}$ và $c=2\,\text{disp}\,\text{nl}\,A$ — **soliton cao hơn chạy nhanh hơn**. Khi hai soliton va chạm, chúng truyền xuyên qua nhau chỉ kèm dịch pha (tán xạ đàn hồi), bảo toàn khối lượng $\int u\,dx$ và chuẩn $L^2$.
- **Preset**: `two_soliton` ($A_1=1.4, A_2=0.7$), `single_soliton` ($A_1=1.2$), `soliton_train` (5 soliton giảm dần biên độ), `kdv_turbulence` (phổ Fourier ngẫu nhiên bậc thấp), `wave_breaking` (bậc tanh + gồ ghề $\text{sech}^2$).
- **Điều khiển**: `amplitude1` (0.1–2.5), `amplitude2` (0–2.5), `dispersion` (0.2–2.0), `nonlinearity` (0.1–2.0), `damping` (0–0.2), `dt` (0.002–0.03), `time_scale` (0.1–3.0), `seed`. Nhấp/kéo chuột thêm gồ ghề Gaussian vào $u$.
- **Chỉ số**: `Max Amplitude`, `L2 Norm`, `Mass`, `Peaks`, `Steps`; hiển thị dạng kymograph cuộn 192 dòng.

---

## 7. Soliton Sine–Gordon — Kink, phản kink và breather (`sine_gordon`)

- **Phương trình**: $\partial_t^2 u = c^2\partial_x^2 u - m\sin u - \gamma\partial_t u$ trên vòng tuần hoàn $N=256$, $L=64$.
- **Phương pháp số**: Leapfrog Velocity–Verlet với chia bước CFL $h_{\max}=0.4\,\Delta x/c$. Mật độ năng lượng $\mathcal{E}=\frac{1}{2}u_t^2+\frac{1}{2}c^2u_x^2+m(1-\cos u)$; kink tĩnh có năng lượng nghỉ $E_0=8c\sqrt{m}$.
- **Vật lý topo**:
  - Kink: $u(x,t)=4\arctan\exp\big(\gamma_L(x-vt)/w\big)$, bề rộng $w=1/\sqrt{m}$, $\gamma_L=(1-v^2/c^2)^{-1/2}$. Kink–kink đẩy nhau; kink–antikink hút nhau: ở vận tốc nhỏ ($v=0.4$) chúng triệt tiêu tạo **breather** dao động nội + bức xạ phonon; ở vận tốc lớn chúng xuyên qua nhau.
  - Breather là trạng thái liên kết kink–antikink không bức xạ khi $\eta<\sqrt{m}$.
- **Preset**: `kink_antikink` ($v=0.4$), `breather` ($\eta=\sqrt{m}/2$), `kink_collision` ($v=0.45$), `phonon_packet`, `sine_gordon_chain` (4 kink/phản kink xen kẽ).
- **Điều khiển**: `wave_speed` $c$ (0.2–2.5), `mass_term` $m$ (0.1–3.0), `damping` $\gamma$ (0–0.3), `initial_velocity` (-0.9–0.9), `dt` (0.002–0.03), `time_scale` (0.1–3.0), `seed`. Nhấp/kéo chuột cấy thêm bậc kink.
- **Chỉ số**: `Max Amplitude`, `Soliton Energy`, `Kink Count` (đếm vị trí $\cos u$ cắt ngưỡng $-0.8$), `Speed`, `Steps`; kymograph kèm dải biên dạng $u(x)$ tức thời.

---

## 8. Giao thoa sóng 2D có tắt dần (`wave`)

- **Phương trình**: $\partial_t^2 u + 2\gamma\,\partial_t u = c^2\nabla^2 u + S(x,y,t)$ bằng sai phân hữu hạn bậc 2 với bước con giới hạn Courant ($c\Delta t\le0.45$). Biên hấp thụ dùng lớp xốp (sponge) 10–28 pixel; biên phản xạ dùng điều kiện Neumann.
- **Vật lý**: Khe đôi Young cho cực đại giao thoa khi hiệu quang trình $\Delta r=d\sin\theta=m\lambda$ với $\lambda=c/f$. Ở `sonic_boom` (mặt sóng phẳng), bao hình tạo góc Mach $\sin\theta_M=c/v_s$ (hoặc nón sóng xung kích khi nguồn/bao hình vượt tốc độ truyền).
- **Preset**: `double_slit` ($c=150,\gamma=0.22,f=1.4$, 2 nguồn + rào 2 khe), `ripple_tank` ($c=135$, 1 nguồn, tường phản xạ), `standing_modes` ($c=175$, xung ban đầu hình $\sin^2$), `corner_reflection` ($c=160$, phản xạ góc), `sonic_boom` ($c=230$, nguồn phẳng).
- **Điều khiển**: `wave_speed` (50–260 cell/s), `damping` (0–1.2 1/s), `frequency` (0.4–4.0 Hz), `source_amp` (0.1–2.5), `source_mode` (`double`, `single`, `plane`, `none`), `barrier`, `boundary` (`absorbing`, `reflective`), `time_scale`. Nhấp/kéo chuột tiêm xung; cuộn chuột đổi tần số $\pm0.15$ Hz.
- **Chỉ số**: `Frequency`, `Wavelength` ($c/f$), `Peak |u|`, `Wave Energy`, `Obstacle Cells`, `Steps`.

---

## 9. Sóng điện từ Maxwell 1D FDTD (`em_wave`)

- **Phương trình**: $\partial_t B_z=-\partial_x E_y$, $\partial_t E_y=-\dfrac{1}{\varepsilon}\partial_x B_z$ với $\varepsilon=n^2$ ($c=\mu_0=\varepsilon_0=1$) trên lưới Yee lệch $NX=400$.
- **Phương pháp số**: Yee leapfrog với hệ số Courant `dt` $s\in[0.1,0.9]$; biên hấp thụ Mur bậc 1 ($E_0^{n+1}=E_1^n+\frac{s-1}{s+1}(E_1^{n+1}-E_0^n)$) hoặc tường phản xạ PEC ($E=0$).
- **Vật lý**:
  - Tốc độ ánh sáng trong môi trường $v=c/n$. Tại mặt phân cách phẳng vuông góc, biên độ phản xạ Fresnel $r=(n_1-n_2)/(n_1+n_2)$; một giao diện đơn có năng lượng phản xạ $R=((n-1)/(n+1))^2$ và truyền qua $T=4n/(n+1)^2$.
  - Với bản điện môi hai mặt (`dielectric_slab`, `impedance_mismatch`), phản xạ nhiều lần tạo nhiễu thoa; `fabry_perot` cộng hưởng khi bề dày quang học thỏa $2nd=m\lambda$.
  - Trong chân không sóng phẳng có $E_y$ và $B_z$ cùng pha, $|E|=|B|$; trong khoang phản xạ (`standing_wave`) hình thành bụng/nút sóng dừng.
- **Preset**: `vacuum_pulse` ($n=1$), `dielectric_slab` ($n=2$, rộng 60), `fabry_perot` ($n=2.5$, rộng 90, CW $f=0.035$), `standing_wave` (CW $f=0.02$, tường phản xạ), `impedance_mismatch` ($n=3.5$, rộng 30).
- **Điều khiển**: `source_mode` (`pulse`, `continuous`), `pulse_freq` (0.01–0.15), `pulse_width` (4–40), `n_dielectric` (1–4), `slab_width` (0–200), `damping` (0–0.02), `dt` (CFL 0.1–0.9), `time_scale`, `seed`. Nhấp/kéo chuột tiêm xung Gaussian.
- **Chỉ số**: `E Energy` ($\frac{1}{2}\sum E_y^2$), `B Energy` ($\frac{1}{2}\sum B_z^2$), `Total Energy`, `Reflection`, `Transmission`.

---

## 10. Maxwell 2D FDTD — TMz (`maxwell_2d`)

- **Phương trình TMz**: $\partial_t H_x=-\partial_y E_z$, $\partial_t H_y=\partial_x E_z$, $\partial_t E_z=\frac{1}{\varepsilon}(\partial_x H_y-\partial_y H_x)$ trên lưới $128\times96$ với $C=0.5$ và lớp sponge bậc 2 dày 6 ô.
- **Vật lý**: Chiết suất $n=\sqrt{\varepsilon_r}$; chùm sóng bị khúc xạ theo định luật Snell $n_1\sin\theta_1=n_2\sin\theta_2$, cho phép mô phỏng thấu kính hội tụ điện môi (`lens`), ống dẫn sóng phản xạ toàn phần (`waveguide`), giao thoa khe đôi (`double_slit`), tán xạ nhiều vật (`scattering`) và cộng hưởng khoang (`cavity`).
- **Preset**: `double_slit`, `lens` (đĩa $\varepsilon_{\text{obs}}$), `waveguide` (tường trên/dưới), `scattering` (5 đĩa tròn), `cavity` (hộp kín có khe mở).
- **Điều khiển**: `frequency` (2–40, mặc định 12), `epsilon_bg` (1–4), `epsilon_obs` (1–12), `source_x` (0.1–0.9), `time_scale` (0.1–3.0), `source_mode` (`cw`, `pulse`), `view_mode` (`ez`, `hy`, `energy`), `seed`. Chuột trái tiêm xung $E_z$; chuột phải vẽ vật liệu điện môi 3×3.
- **Chỉ số**: `Field Energy` ($\frac{1}{N}\sum E_z^2$), `Max |Ez|`, `Steps`.

---

## Ghi chú đối chiếu nhanh

| Mô-đun | Miền | Bộ giải | Chỉ số chính |
|---|---|---|---|
| `quantum` | 2D $128^2$ | Split-step FFT2D | Width $\sigma$, Norm, Energy, Transmitted |
| `gpe` | 2D $64^2$ | Split-step FFT2D | Norm, Energy, Peak Density, Vortices |
| `hydrogen` | Mặt cắt 2D | Giải tích Laguerre/YLM | Energy $E_n$, Mean Radius, Nodes |
| `bloch` | 1D $256$ | Split-step FFT1D | Position, Group Velocity, Norm, Energy |
| `spin_wave` | 1D $56$ | LLG + chuẩn hóa | $M_z$, Total energy, Precession, Wall width |
| `soliton` | 1D $256$ | Split-step FFT + RK4 | Max Amplitude, $L^2$, Mass, Peaks |
| `sine_gordon` | 1D $256$ | Velocity–Verlet | Soliton Energy, Kink Count, Speed |
| `wave` | 2D lưới | Sai phân bậc 2 | Wave Energy, Wavelength, Peak $|u|$ |
| `em_wave` | 1D $400$ | Yee FDTD + Mur | E/B/Total Energy, Reflection, Transmission |
| `maxwell_2d` | 2D $128\times96$ | Yee FDTD TMz | Field Energy, Max $|E_z|$ |
