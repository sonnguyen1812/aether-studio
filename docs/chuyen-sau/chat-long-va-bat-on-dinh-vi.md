# Chất lỏng và Bất ổn định vị

> Chuyên đề đi sâu về cơ học chất lỏng tính toán trong Aether: dòng chảy không nén được, xoáy và số Reynolds, đối lưu Rayleigh–Bénard, bất ổn định Kelvin–Helmholtz và Rayleigh–Taylor, sóng xung kích theo Rankine–Hugoniot, phương pháp SPH, cùng các thí nghiệm thực hành với preset và chỉ số đo chính xác của từng mô phỏng.

---

## 1. Dòng chảy không nén được và phương trình Navier–Stokes

Với chất lỏng không nén được ($\nabla\cdot\mathbf{u}=0$), chuyển động được mô tả bởi phương trình Navier–Stokes:

$$\frac{\partial \mathbf{u}}{\partial t} + (\mathbf{u}\cdot\nabla)\mathbf{u} = -\frac{1}{\rho}\nabla p + \nu\nabla^2\mathbf{u} + \mathbf{f}$$

Trong đó $\nu=\mu/\rho$ là độ nhớt động học và $\mathbf{f}$ là ngoại lực (trọng lực, nổi nhiệt). Số hạng phi tuyến $(\mathbf{u}\cdot\nabla)\mathbf{u}$ tạo ra xoáy, chuyển tiếp và rối. Trong 2D, đưa vào hàm dòng $\psi$ ($\mathbf{u}=\nabla\times\psi$) và độ xoáy $\omega=\partial_x v-\partial_y u$ cho ta dạng **xoáy – hàm dòng**:

$$\frac{\partial \omega}{\partial t} + \mathbf{u}\cdot\nabla\omega = \nu\nabla^2\omega + \text{(nguồn nổi)}, \qquad \nabla^2\psi = -\omega$$

Dạng này bảo toàn khối lượng tự động và là nền tảng của các solver Rayleigh–Bénard và Rayleigh–Taylor trong Aether.

## 2. Số Reynolds, xoáy và chuyển tiếp

Số Reynolds $\mathrm{Re}=UL/\nu$ so sánh quán tính với nhớt. Khi Re thấp, dòng chảy tầng và bám sát hình học; khi Re vượt ngưỡng, dòng tách lớp và tạo **đường xoáy Kármán** phía sau vật cản, rồi dần chuyển sang rối. Đại lượng chẩn đoán thường dùng:
- **Độ xoáy** $\omega=\nabla\times\mathbf{u}$: cường độ xoáy cục bộ.
- **Enstrophy** $\mathcal{E}=\frac12\int\omega^2\,dA$: tổng năng lượng xoáy, tăng khi rối phát triển.
- **Hoàn lưu** $\Gamma=\oint\mathbf{u}\cdot d\mathbf{l}$: lưu lượng xoáy xuyên qua đường cong kín.

### Thí nghiệm Aether — `fluid` (Lattice Boltzmann D2Q9)
Mô phỏng `fluid` dùng lưới D2Q9 với va chạm BGK:
$$f_i(\mathbf{x}+\mathbf{c}_i,t+1)=f_i-\omega\,(f_i-f_i^{eq}(\rho,\mathbf{u})),\qquad \nu=\frac{1/\omega-1/2}{3}$$
- Preset: `karman` (trụ tròn bán kính $\approx 0.09\,n_y$ tại $x=0.22\,n_x$, dòng vào $(0.10,0)$), `plume` (nổi $0.02$), `dam_break` (nổi $-0.012$), `jet` (dòng vào $0.13$), `swirl` (cặp xoáy Gauss đối quay), `cavity` (nắp trượt $u_x=0.12$), `rayleigh_taylor` (nổi $-0.018$, giao diện dạng sóng $\sin(4\cdot 2\pi x/n_x)$).
- Điều khiển: `omega` $0.6\!-\!1.9$ (mặc định $1.72$), `buoyancy` $-0.02\!-\!0.04$, `force`, `barrier`, `dye`, `view` (`curl`/`speed`/`density`/`dye`/`pressure`), `time_scale`.
- Chỉ số đo: `Viscosity ν`, `Max Speed`, `Mean Speed`, `Reynolds Re` ($\approx 0.1\,n_y/\nu$), `Total Dye`, `Steps`.
- Ghi chú số: biên tường dùng bounce-back đẩy (`f_next[i]=f[OPP[i]]`), biên vào ép `feq(i,1,u_x,u_y)` và sao chép cột ra; thuốc nhuộm advect bán Lagrange nội suy song tuyến với suy giảm $0.999$/bước. Với `omega` gần 1.9, $\nu$ nhỏ nên cần `time_scale` nhỏ để tránh mất ổn định.

## 3. Đối lưu Rayleigh–Bénard và số Rayleigh

Lớp chất lỏng bị nung nóng từ dưới, lạnh từ trên chịu lực nổi theo xấp xỉ Boussinesq. Số Rayleigh đo tỉ số nổi / khuếch tán:

$$\mathrm{Ra}=\frac{g\alpha\Delta T H^3}{\nu\kappa},\qquad \mathrm{Pr}=\frac{\nu}{\kappa}$$

Khi $\mathrm{Ra}<\mathrm{Ra}_c$ ($1708$ với hai bản rắn; $\approx 657$ với hai bản trượt tự do), nhiệt truyền thuần dẫn, $Nu=1$. Vượt ngưỡng, đối lưu hình thành **cuộn nhiệt** và **cột nhiệt (plume)**; số Nusselt $Nu=q/q_{cond}>1$ tăng theo Ra như $Nu\sim \mathrm{Ra}^{1/3}$ ở Ra cao.

### Thí nghiệm Aether — `rayleigh_benard`
Lưới $64\times 40$, bản trên/dưới trượt tự do ($\psi=0$), tuần hoàn theo $x$, giải SOR cho $\nabla^2\psi=-\omega$, advection upwind:
$$\partial_t\omega+\mathbf{u}\cdot\nabla\omega=\nu\nabla^2\omega+\frac{\partial T}{\partial x},\qquad \partial_t T+\mathbf{u}\cdot\nabla T=\kappa\nabla^2 T$$
- Preset: `conduction` (Ra 1000, nổi 0.5), `onset` (Ra 1800), `rolls` (Ra 8000, mặc định), `plumes` (Ra 15000), `turbulent` (Ra 40000).
- Điều khiển: `rayleigh` $500\!-\!50000$, `prandtl` $0.1\!-\!20$, `buoyancy`, `viscosity`, `diffusion`, `view_mode` (`temp`/`vorticity`/`speed`), `seed`.
- Chỉ số đo: `Nusselt Number` (chính), `Max Speed`, `Kinetic Energy`, `Steps`.
- Thực hành: chạy `conduction` — $Nu\approx 1$; chuyển `rolls` — $Nu$ tăng vượt 1 rõ rệt (test `rolls_enhance_heat_transport`); `turbulent` cho plumes hỗn loạn với $Nu$ cao nhất. Vẽ nhiệt bằng chuột (trái: nóng + xoáy, phải: lạnh) để kích hoạt đối lưu cục bộ.

## 4. Bất ổn định Kelvin–Helmholtz (lớp cắt)

Hai dòng chảy song song ngược chiều tạo **tấm xoáy** (vortex sheet) có độ cắt $\Delta U$. Mọi nhiễu nhỏ với bước sóng $\lambda$ đều bất ổn định; tần số tăng trưởng cực đại khi $kH\sim 0.44$, các xoáy cuộn thành **billow** rồi nhập lại thành xoáy lớn. Hiệu ứng này xuất hiện ở mây, biển, tia plasma và bất ổn định giao diện trong động cơ.

### Thí nghiệm Aether — `kelvin_helmholtz`
Mô phỏng bằng **xoáy điểm rời rạc** với tương tác Biot–Savart, tích phân RK2, nhân làm mịn $\epsilon^2$ và hạt tracer:
$$\dot{x}_i=-\frac{1}{2\pi}\sum_{j\ne i}\Gamma_j\frac{y_i-y_j}{r_{ij}^2},\qquad \dot{y}_i=\frac{1}{2\pi}\sum_{j\ne i}\Gamma_j\frac{x_i-x_j}{r_{ij}^2}$$
- Preset: `classic`, `double_shear` (hai tấm xoáy đối chiều), `strong_shear` (shear 2.0), `low_noise` (nhiễu 0.02), `turbulent` (shear 1.2, nhiễu 0.25).
- Điều khiển: `vortex_count` $64\!-\!600$, `shear` $0.2\!-\!3.0$, `perturbation` $0\!-\!0.5$, `viscosity` $0\!-\!0.2$, `view_mode` (`vorticity`/`particles`), `time_scale`, `seed`.
- Chỉ số đo: `Enstrophy` ($\sum\Gamma^2$, chính), `Circulation` ($\sum|\Gamma|$), `Max Vorticity`, `Vortex Count`, `Steps`.
- Ghi chú số: $\epsilon^2=0.002+0.02\,\nu$ đóng vai trò lõi xoáy hữu hạn; bước dịch chuyển bị kẹp $\pm 0.15$ mỗi bước. Tăng `perturbation` để cuộn xảy ra nhanh và sớm; `low_noise` cho thấy thời gian ủ bất ổn định lâu hơn.

## 5. Bất ổn định Rayleigh–Taylor (nổi – mật độ)

Chất lỏng nặng nằm trên chất nhẹ dưới trọng lực là cấu hình bất ổn định: giao diện bị nhiễu sẽ đẩy **bong bóng nhẹ nổi lên** và **gai nặng rơi xuống**, tạo cấu trúc nấm rồi trộn. Mức tương phản mật độ đo bằng **số Atwood**:

$$A=\frac{\rho_2-\rho_1}{\rho_2+\rho_1}\in(0,1),\qquad \omega^2=gAk\quad\text{(tốc độ tăng trưởng tuyến tính)}$$

Trong giai đoạn phi tuyến, vận tốc bong bóng tiến tới $\sqrt{2gA/(1+A)}$; giai đoạn sau hỗn loạn và trộn.

### Thí nghiệm Aether — `rayleigh_taylor`
Lưới $96\times 64$, dạng xoáy – mật độ:
$$\partial_t\omega+\mathbf{u}\cdot\nabla\omega=\nu\nabla^2\omega-gA\,\partial_x\rho,\qquad \partial_t\rho+\mathbf{u}\cdot\nabla\rho=\kappa\nabla^2\rho,\qquad \nabla^2\psi=-\omega$$
- Preset: `single_mode` (mặc định), `multi_mode`, `bubble_spike`, `weak_gravity`, `turbulent`.
- Điều khiển: `atwood` $0.1\!-\!0.95$ (mặc định $0.6$), `gravity` $0.1\!-\!3.0$, `viscosity`, `diffusion`, `perturbation` (biên độ giao diện $\cos(2\pi x)$, $0\!-\!0.3$), `view_mode` (`density`/`vorticity`/`speed`), `seed`.
- Chỉ số đo: `Mixing Fraction` (tỉ lệ ô có $0.2<\rho<0.8$, chính), `Steps`.
- Ghi chú số: trong mã hiện tại, bước thời gian chỉ cập nhật khuếch tán xoáy và lực nổi $-gA\,\partial_x\rho$ cùng khuếch tán $\rho$ (chưa có số hạng advection vận tốc), và các preset chỉ đổi tên mà chưa gán tham số riêng; nên điều chỉnh trực tiếp `atwood`, `gravity`, `perturbation` để so sánh tốc độ trộn. Preset `fluid` cùng tên cho một phiên bản LBM đầy đủ hơn của Rayleigh–Taylor.

## 6. Sóng xung kích và quan hệ Rankine–Hugoniot

Trong chất khí nén được, gián đoạn lan truyền phải thỏa **nhảy Rankine–Hugoniot** bảo toàn khối lượng, động lượng và năng lượng qua mặt sóng:

$$[\rho(u-D)]=0,\quad [\rho u(u-D)+p]=0,\quad \left[(E+p)(u-D)\right]=0$$

Với khí lý tưởng $p=(\gamma-1)(E-\tfrac12\rho u^2)$, sóng xung kích nén khí: tỉ số mật độ tối đa $(\gamma+1)/(\gamma-1)=6$ với $\gamma=1.4$, trong khi áp suất và nhiệt độ tăng không giới hạn theo số Mach. Bài toán ống sốc Sod ($\rho_L=1,p_L=1$; $\rho_R=0.125,p_R=0.1$) tạo ra ba đặc trưng: **sóng hiếm (rarefaction)** sang trái, **mặt tiếp xúc** ở giữa và **sóng xung kích** sang phải.

### Thí nghiệm Aether — `shock_tube`
1D Euler, $N=256$ ô, $L=1$, thông lượng **HLL** (tốc độ sóng $S_L=\min(u_L-c_L,u_R-c_R)$, $S_R=\max(u_L+c_L,u_R+c_R)$), chia bước CFL $\le 0.4$, hiển thị ảnh kymograph mật độ và biểu đồ đường mật độ:
$$\partial_t U+\partial_x F(U)=0,\quad U=[\rho,\rho u,E],\quad F=[\rho u,\rho u^2+p,u(E+p)]$$
- Preset: `sod`, `blast_wave` ($p_L=50$), `shu_osher` ($\rho_L=3.857143,p_L=10.33333$), `strong_shock` ($\rho_L=4,p_L=100,p_R=0.01$), `contact_discontinuity` ($\rho_L=5,\rho_R=1,p=1$).
- Điều khiển: `left_rho/left_p/right_rho/right_p`, `gamma` $1.1\!-\!1.67$, `dt` $0.0002\!-\!0.005$, `time_scale`, `seed`.
- Chỉ số đo: `Max Density` (chính), `Max Pressure`, `Shock Speed` (dò bước nhảy mật độ lớn nhất nửa phải), `CFL`, `Steps`.
- Ghi chú số: sau mỗi bước áp đặt $\rho\ge 10^{-8}$ và $E\ge \tfrac12 m^2/\rho+10^{-8}$ để giữ tính dương; test xác nhận `strong_shock` nhanh hơn Sod ít nhất $1.5\times$ và mặt tiếp xúc, sóng hiếm xuất hiện đúng vị trí.

## 7. Phương pháp SPH (Smoothed Particle Hydrodynamics)

SPH rời rạc hóa chất lỏng thành các hạt mang khối lượng, làm trơn trường bằng hạt nhân $W(r,h)$ trên lưới băm không gian. Mật độ và áp suất nội suy:

$$\rho_i=\sum_j m_j W_{poly6}(r_{ij},h),\qquad P_i=\max\!\big(0,\;k(\rho_i-\rho_0)\big)$$

Gia tốc gồm áp suất (hạt nhân Spiky) và nhớt:

$$\mathbf{a}_i=-\sum_j m_j\left(\frac{P_i}{\rho_i^2}+\frac{P_j}{\rho_j^2}\right)\nabla W_{spiky}+\mu\sum_j m_j\frac{\mathbf{v}_j-\mathbf{v}_i}{\rho_j}\nabla^2 W$$

SPH không cần lưới nên mô tả tốt mặt tự do, văng bắn và giọt lỏng, đổi lại cần bước thời gian nhỏ và kiểm soát ổn định áp suất.

### Thí nghiệm Aether — `sph`
- Preset: `dam_break` (mặc định), `droplet_impact` (giọt rơi $v_y=180$ vào vũng nước), `fountain` (phun lên $v_y=-220$), `wave_pool` (sóng chạy $v_x=80$), `two_cluster` (hai cụm đâm nhau $v_x=\pm 140$).
- Điều khiển: `particle_count` $80\!-\!1400$, `smoothing_radius` $h$ $8\!-\!40$, `stiffness` $50\!-\!1200$, `viscosity` $0\!-\!60$, `gravity` $0\!-\!900$, `dt` $0.0005\!-\!0.008$, `damping`, `time_scale`.
- Chỉ số đo: `Particles`, `Kinetic E` (chính, trung bình $\tfrac12 v^2$/hạt), `Mean Speed`, `Density Min`, `Density Max`, `Steps`.
- Ghi chú số: mật độ nghỉ $\rho_0=0.6\,\bar\rho$; áp suất chỉ đẩy khi nén ($P\ge 0$); hạt bị kẹp vận tốc tối đa $900$ và phản xạ thành biên với hệ số $0.35$; lực khuấy con trỏ áp dụng trong bán kính $3h$. Lưới băm ô $h$ chỉ duyệt $3\times 3$ ô lân cận nên chi phí gần tuyến tính theo số hạt.

## 8. Dòng thế quanh cánh Joukowski

Với chất lỏng lý tưởng không nhớt, ánh xạ bảo giác $z=\zeta+a^2/\zeta$ biến hình trụ tròn thành cánh máy bay; điều kiện Kutta (điểm dừng ở mép sau) ấn định hoàn lưu $\Gamma=4\pi R U\sin(\alpha+\beta)$ và lực nâng theo Kutta–Joukowski $L'=\rho U\Gamma$. Hệ số áp suất $C_p=1-|V|^2/U^2$ cho thấy vùng hút trên cánh.

### Thí nghiệm Aether — `airfoil`
- Preset: `symmetric_airfoil` (mặc định), `cambered_wing` (camber 0.08), `high_aoa` ($\alpha=15^\circ$), `high_circulation` (boost 1.8), `flat_plate` (dày 0.02).
- Điều khiển: `angle_of_attack` $-20^\circ\!-\!20^\circ$, `camber` $0\!-\!0.2$, `thickness` $0.02\!-\!0.25$, `circulation_boost` $0\!-\!2$, `flow_speed` $0.5\!-\!3$, `view_mode` (`pressure`/`speed`/`streamfunction`), `resolution`, `time_scale`.
- Chỉ số đo: `Lift Coefficient Cl` (chính; xấp xỉ $2\pi\alpha$ cho bản mỏng, test kiểm chứng sai số $<0.08$), `Stagnation Angle`, `Max Speed`, `Min Cp`, `Steps`.
- Kéo chuột theo phương đứng để đổi góc tới trực tiếp và quan sát $C_p$ cùng điểm dừng dịch chuyển.

## 9. Bảng tổng hợp thí nghiệm

| Mô phỏng | Phương pháp | Tham số then chốt | Chỉ số chính | Hiện tượng |
|---|---|---|---|---|
| `fluid` | LBM D2Q9 BGK | `omega`, `buoyancy` | Mean Speed, Re | Đường xoáy Kármán, cuộn xoáy |
| `rayleigh_benard` | Xoáy – hàm dòng Boussinesq | `rayleigh`, `prandtl` | Nusselt | Chuyển tiếp dẫn → cuộn đối lưu |
| `kelvin_helmholtz` | Xoáy điểm Biot–Savart RK2 | `shear`, `perturbation` | Enstrophy | Cuộn tấm xoáy |
| `rayleigh_taylor` | Xoáy – mật độ | `atwood`, `gravity` | Mixing Fraction | Bong bóng & gai, trộn |
| `shock_tube` | Euler 1D, thông lượng HLL | `left/right_p`, `gamma` | Max Density | Sóng xung kích, tiếp xúc, hiếm |
| `sph` | Hạt SPH Poly6/Spiky | `stiffness`, `viscosity`, `h` | Kinetic E | Vỡ đập, va giọt, mặt tự do |
| `airfoil` | Dòng thế Joukowski | `angle_of_attack`, `camber` | Cl | Lực nâng, Kutta |

## 10. Ghi chú thực hành và giới hạn

- **Độ ổn định:** `fluid` ổn định khi $\omega<2$ và $|\mathbf{u}|<0.3$; `shock_tube` cần CFL $\le 0.4$; `sph` cần `dt` nhỏ ($\le 0.003$) khi tăng `stiffness`.
- **Đơn vị:** các mô phỏng dùng đơn vị không thứ nguyên ($\rho_0=1$, $L=1$ cho shock tube), phù hợp để so sánh xu hướng định tính và kiểm chứng luật tỉ lệ.
- **Tính chất bảo toàn:** LBM bảo toàn khối lượng với tường kín (test `mass_is_conserved_with_closed_walls`); HLL giữ tính dương của $\rho,p$; SPH bảo toàn động lượng từng cặp lực.
- **Điểm yếu đã biết:** `rayleigh_taylor` và một số preset chưa có advection đầy đủ hoặc gán tham số riêng; `kelvin_helmholtz` dùng xoáy điểm nên cần làm mịn $\epsilon^2$; `airfoil` là dòng thế không nhớt nên không dự đoán tách lớp hay cản ma sát.
