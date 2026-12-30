# Điện từ học & Plasma: Phân tích chuyên sâu (Aether)

Tài liệu tổng hợp 8 mô phỏng điện từ, plasma, MHD, FDTD Maxwell, sóng từ và con lắc từ trong `crates/aether-core/src/sims/` — kèm phương trình, preset, tham số điều khiển, chỉ số đo lường và ghi chú ổn định số.

---

## 1. Tĩnh điện 2D (`electrostatic.rs`)

- **Mô hình:** Lưới cố định `128×96`, giải phương trình Poisson–Laplace bằng phép lặp Gauss–Seidel có giãn SOR ($\omega = 1.85$):
  $$\nabla^2 \phi = -\rho/\varepsilon_0,\quad \mathbf{E} = -\nabla\phi,\quad U = \frac{1}{2}\int |\mathbf{E}|^2\,dA$$
- **Preset:** `dipole` ($\pm q$ tại $\pm 20$), `capacitor` (2 bản cực dẫn $\pm 0.6\text{ V}$), `quadrupole` (4 điện tích dấu $+- -+$), `faraday_cage` (hộp dẫn nối đất $48\times 44$ bọc $+q$), `point_pair` ($+q,+q$ tại $\pm 16$).
- **Điều khiển:** `charge_strength` $[0.2,5.0]$ (mặc định 1.5), `potential_mode` (`potential`, `field`, `equipotential`), `solver_iterations` $[1,120]$ (20 sweeps/bước), `show_vectors`, `symmetry` (nhân bản gương trục X), `seed`.
- **Chỉ số:** Total Field Energy, Max |Potential|, Charge Count, Solver Residual, Steps.
- **Tương tác & số học:** Chuột trái đặt/kéo điện tích ($\pm q$), chuột phải bật/tắt ô dẫn nối đất $2\times2$. Cân bằng SOR $\phi_{i,j} \leftarrow \phi_{i,j} + \omega(\bar\phi_4 + \rho_{i,j}/4 - \phi_{i,j})$; trường $\mathbf{E}$ sai phân trung tâm bậc 2; đường đồng thế lượng tử hóa 8 dải.

## 2. Chuyển động hạt mang điện trong Plasma (`plasma.rs`)

- **Mô hình:** Hạt điểm 3D đẩy bằng bộ tích phân Boris bảo toàn động năng trong từ trường tĩnh:
  $$\frac{d\mathbf{v}}{dt} = \frac{q}{m}(\mathbf{E} + \mathbf{v}\times\mathbf{B}),\quad \frac{d\mathbf{x}}{dt} = \mathbf{v}$$
- **Preset:** `exb` (trôi $E\times B$, $B=1.0, E=0.6, q=1$), `mirror` (chai từ $B_x=B(1+0.12x^2)$), `penning` (bẫy Penning $B_z$ + thế tứ cực), `dipole` (vòng dòng điện $B_z(r)$), `coulomb` (quỹ đạo Coulomb 2 vật).
- **Điều khiển:** `field_mode`, `b_strength` $[0,3.0]\text{ T}$, `e_strength` $[0,2.0]\text{ V/m}$, `charge` $q/m \in [-2,2]$, `dt` $[0.002,0.04]\text{ s}$, `trail_length` $[0,300]$, `particle_count` $[1,48]$, `time_scale` $[0.1,4.0]$.
- **Chỉ số:** Mode, Particles, Avg Speed, Cyclotron $r_c = v/(|qB|)$, Cyclotron $\omega_c = |qB|$, Mean Kinetic E.
- **Số học:** Boris xoay vận tốc cục bộ (ma trận Householder) bảo toàn $\|v\|$ tới $10^{-9}$; chế độ `exb` cuộn tuần hoàn biên, chế độ khác tái sinh hạt khi $r^2 > 2500$; chuột trái tạo xung đẩy xuyên tâm.

## 3. Particle-in-Cell 1D (`plasma_pic.rs`)

- **Mô hình:** PIC tĩnh điện tuần hoàn 1D, `NCELL=64`, $L=2\pi$, $q/m = 0.015625 = 1/64$, 200–400 hạt:
  $$\frac{\partial E}{\partial x} = \rho - n_0,\quad \frac{dv}{dt} = \frac{q}{m}E,\quad \frac{dx}{dt} = v$$
- **Thuật toán:** Gán mật độ CIC (trọng số bậc 1) → tích phân tiền tố $E$ → trừ trung bình $\langle E\rangle = 0$ (đảm bảo định luật Gauss tuần hoàn) → bước nhảy vọt (leapfrog) kick–drift–kick tách nửa.
- **Preset:** `landau` (tắt dần Landau, $T=1.0$, $v_{\text{beam}}=1.6$), `two_stream` (bất ổn hai chùm $v=\pm0.9$), `plasma_osc` (dao động plasma $\omega_p = \sqrt{q n / (mL)}$), `bump_on_tail` ($v_b=3.2$, $20\%$ chùm), `ion_sheath` (vỏ ion, $v_b=2.0$, drift 0.5).
- **Điều khiển:** `particle_count`, `temperature`, `drift`, `beam_fraction`, `dt`, `time_scale`, `seed`.
- **Chỉ số:** Field Energy $\frac{1}{2}\Delta x \sum E^2$, Kinetic Energy $\frac{1}{2}\sum v^2$, Total Energy, Momentum $\sum v$, Field Peak, Steps. Che chắn Debye xuất hiện khi gán CIC làm mượt $\rho$ trên thang $\Delta x$; bất ổn số tránh được nhờ $\omega_p \Delta t \ll 2$.

## 4. Thủy động lực từ 2D (`mhd.rs`)

- **Mô hình:** MHD không nén được 2D dạng xoáy–từ thông $(\omega, A)$ trên lưới tuần hoàn $64\times64$, $x\in[0,2\pi)$, giải Poisson bằng FFT 2D và tích phân RK2 trung điểm:
  $$\partial_t\omega + \{\psi,\omega\} = \{A,j\} + \nu\nabla^2\omega,\quad \partial_t A + \{\psi,A\} = \eta\nabla^2 A$$
  với $\mathbf{v}=\nabla\times(\psi\hat z)$, $\omega=-\nabla^2\psi$, $\mathbf{B}=\nabla\times(A\hat z)$, $j=-\nabla^2 A$.
- **Preset:** `orszag_tang` ($\omega=\cos x+\cos y$, $A=\cos y+0.5\cos 2x$), `current_sheet` (lớp dòng $\ln\cosh$), `kelvin_helmholtz` (lớp cắt $\operatorname{sech}^2$), `magnetosonic` (xung từ âm), `taylor_green`.
- **Điều khiển:** `resistivity` $\eta \in [0.0002,0.05]$ (0.002), `viscosity` $\nu$ cùng miền, `alfven_speed` $v_A \in [0.1,3.0]$, `dt`, `time_scale`, `view_mode` (`current`, `vorticity`, `bmag`), `seed`.
- **Chỉ số:** Magnetic Energy $\frac{1}{2}\langle B^2\rangle$, Kinetic Energy $\frac{1}{2}\langle v^2\rangle$, Max Current, `div B residual`, Steps.
- **Số học:** Chế độ lý tưởng $\eta=\nu=0$ (bảo toàn năng lượng & từ thông) vs tiêu tán $\eta>0$ (tái kết nối từ); $\nabla\cdot\mathbf{B}$ gần đúng 0 theo cấu trúc dòng (dưới $10^{-8}$). Bước thời gian thích nghi CFL: $\min(0.2\Delta x/(v_{\max}+v_A+1),\, 0.1\Delta x^2/(\nu+\eta))$, tối đa 8 bước con.

## 5. Maxwell FDTD 2D (`maxwell_2d.rs`)

- **Mô hình:** Sơ đồ Yee TM$_z$ trên lưới `128×96`, $c=0.5$ ô/bước, biên hấp thụ sponge 6 ô:
  $$\partial_t H_x = -\partial_y E_z,\quad \partial_t H_y = \partial_x E_z,\quad \partial_t E_z = \frac{1}{\varepsilon}(\partial_x H_y - \partial_y H_x - \sigma E_z - J_z)$$
- **Preset:** `double_slit` (khe kép $\Delta y = \pm 10$), `lens` (thấu kính điện môi), `waveguide` (vách dẫn $\varepsilon_r$), `scattering` (5 trụ tán xạ), `cavity` (hốc cộng hưởng có khe mở).
- **Điều khiển:** `frequency` $[2,40]$, `epsilon_bg` $[1,4]$, `epsilon_obs` $[1,12]$, `source_x` $[0.1,0.9]$, `time_scale`, `source_mode` (`cw`, `pulse`), `view_mode` (`ez`, `hy`, `energy`), `seed`.
- **Chỉ số:** Field Energy $\langle E_z^2\rangle$, Max $|E_z|$, Steps.
- **CFL & số học:** Giới hạn Courant 2D $h_{\max} = 0.7/(\sqrt{2}\,c) \approx 0.99$; $h = \min(8\Delta t\cdot\text{time\_scale}, 0.99, h_{\max})$, 4 bước con/khung, kẹp $E_z \in [-20,20]$. Lớp đệm sponge giảm biên độ theo $(1-0.28t^2)$ trong 6 ô biên.

## 6. Sóng điện từ Maxwell 1D (`em_wave.rs`)

- **Mô hình:** Lưới Yee 1D ($E_y, B_z$), `NX=400`, nguồn tại `SRC_X=24`, biên hấp thụ Mur bậc 1 (hoặc phản xạ PEC $E_y=0$):
  $$\partial_t B_z = -\partial_x E_y,\quad \partial_t E_y = -\frac{1}{\varepsilon}\partial_x B_z,\quad \varepsilon = n^2$$
- **Preset:** `vacuum_pulse`, `dielectric_slab` ($n=2$, rộng 60), `fabry_perot` ($n=2.5$, rộng 90, sóng liên tục), `standing_wave` (biên phản xạ, không tắt dần), `impedance_mismatch` ($n=3.5$, rộng 30).
- **Điều khiển:** `source_mode` (`pulse`, `continuous`), `pulse_freq`, `pulse_width`, `n_dielectric` $[1,4]$, `slab_width` $[0,200]$, `damping`, `dt` (CFL $[0.1,0.9]$, mặc định 0.5), `time_scale`, `seed`.
- **Chỉ số:** E Energy, B Energy, Total Energy, Reflection, Transmission, Steps.
- **Số học:** Biên Mur $E_0^{n+1} = E_1^n + \frac{s-1}{s+1}(E_1^{n+1} - E_0^n)$ với $s=\text{CFL}<1$; bất biến khi $n^2$ tăng giữ $s \le 0.9$ (kiểm chứng bảo toàn năng lượng hữu hạn). Hiển thị đồ thị không–thời gian 160 dòng lịch sử + dạng sóng $E_y + 0.5 B_z$.

## 7. Sóng từ & Magnon (`spin_wave.rs`)

- **Mô hình:** Chuỗi Heisenberg 1D `N=56` spin đơn vị, phương trình Landau–Lifshitz–Gilbert (LLG):
  $$\frac{d\mathbf{s}_i}{dt} = -\mathbf{s}_i\times\mathbf{H}_{\text{eff}} - \alpha\,\mathbf{s}_i\times(\mathbf{s}_i\times\mathbf{H}_{\text{eff}})$$
  $$\mathbf{H}_{\text{eff}} = J(\mathbf{s}_{i-1}+\mathbf{s}_{i+1}) + B\hat z + K(\mathbf{s}_i\cdot\mathbf{e})\mathbf{e} + h_{\text{drive}}$$
- **Preset:** `packet` (gói sóng spin), `domain_wall` (vách miền $\theta = 2\arctan(12(u-0.5))$), `ferromagnetic_resonance` (FMR có kích thích), `antiferromagnetic` (phản sắt từ $J=-1$), `spin_glass` (liên kết ngẫu nhiên $\pm J$).
- **Điều khiển:** `exchange_j` $J\in[0,2]$, `field_b` $[0,2]$, `anisotropy` $K\in[0,1.5]$, `damping` $\alpha\in[0,0.3]$, `twist_angle`, `drive_freq`, `drive_amp`, `time_scale`, `seed`.
- **Chỉ số:** Mz magnetization, Total energy $-\frac{1}{2}\sum\mathbf{s}_i\cdot\mathbf{H}_i$, Precession amplitude $\langle|\mathbf{s}\times\mathbf{H}|\rangle$, Domain wall width, $|s|$ norm error, Steps.
- **Số học:** Euler hiện tường minh kèm chuẩn hóa $\hat{\mathbf{s}}$, bước con $\le 0.008$ (tối đa 16); tần số Larmor tiến động đều $\omega = B$ kiểm chứng sai số $<20\%$; sai số chuẩn $<10^{-6}$.

## 8. Con lắc từ hỗn loạn (`magnetic_pendulum.rs`)

- **Mô hình:** Con lắc từ phẳng với 2 hoặc 3 nam châm đặt trên vòng bán kính $r_m$, tích phân RK4 (bước con $\le 0.004$):
  $$\mathbf{a} = -k_{\text{pull}}\mathbf{r} - c\mathbf{v} + \sum_i \frac{m_s(\mathbf{m}_i - \mathbf{r})}{(|\mathbf{m}_i-\mathbf{r}|^2 + \varepsilon^2)^{3/2}}$$
  với $\varepsilon^2 = 0.015$ (tránh kỳ dị tại tâm nam châm).
- **Preset:** `three_magnets`, `fractal_basins` (bản đồ lòng chảo $24\times18 = 432$ ô, 90 bước Euler $\Delta t=0.02$), `two_magnets` (2 nam châm trục Y), `driven_swirl` (thêm mô-men xoay $0.9\sin(1.8t)$), `chaotic_swarm`.
- **Điều khiển:** `magnet_strength` $[0.5,12]$, `magnet_radius` $[0.2,1.2]$, `damping` $[0,1]$, `gravity_pull` $[0,2]$, `initial_x/y` $[-1.2,1.2]$, `trail_length` $[50,1000]$, `time_scale`, `show_basins`, `seed`.
- **Chỉ số:** Speed, Energy (động năng + thế đàn hồi − thế nam châm), Nearest Magnet, Distance, Trail, Steps.
- **Số học:** Biên tập lòng chảo rất nhạy với điều kiện đầu (phân kỳ theo Lyapunov); cơ năng giảm dần khi $c>0$ và tiến tới trạng thái cân bằng gần nam châm gần nhất.

---

## Ghi chú so sánh & thực hành

| Mô phỏng | Miền không gian | Bộ giải thời gian / lặp | Ràng buộc ổn định chính |
|---|---|---|---|
| Electrostatic | $128\times96$ Dirichlet | SOR $\omega=1.85$ | Số sweeps/bước, $\omega<2$ |
| Plasma | 3D hạt điểm | Boris leapfrog | $\omega_c \Delta t \ll 2$, hồi sinh $r^2>2500$ |
| Plasma PIC | 64 ô, $L=2\pi$ | Leapfrog + CIC | $\omega_p \Delta t \ll 2$, $\langle E\rangle=0$ |
| MHD | $64^2$, $2\pi$ tuần hoàn | RK2 + FFT Poisson | $\min(0.2\Delta x/u_{\max},\, 0.1\Delta x^2/(\nu+\eta))$ |
| Maxwell 2D | $128\times96$ TM$_z$ | FDTD Yee + sponge | $h \le 0.7/(\sqrt2 c)$ |
| EM Wave 1D | 400 ô Yee | FDTD + Mur / PEC | $\text{CFL} \in (0, 0.95]$ |
| Spin Wave | 56 spin 1D | Euler + chuẩn hóa | Bước con $\le 0.008$ |
| Magnetic Pendulum | 2D liên tục | RK4 | Bước con $\le 0.004$, làm mượt $\varepsilon^2=0.015$ |

- **Từ trường & dòng điện:** `electrostatic`, `maxwell_2d`, `em_wave` và `mhd` đều dùng lưới sai phân hoặc phổ để đảm bảo điều kiện không phân kỳ ($\nabla\cdot\mathbf{B}\approx 0$ trong MHD nhờ $A$; điện tích bảo toàn Gauss trong PIC nhờ trừ trung bình $E$).
- **Khả năng tái lập:** Mọi mô phỏng dùng `seed` xác định (LCG/xorshift) cho khởi tạo ngẫu nhiên; đầu vào `dt` ngoài được chia bước con theo từng mô phỏng để giữ ổn định khi tăng `time_scale`.
