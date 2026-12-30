# Chất lỏng & Nhiệt động trên Aether: Bộ 11 câu hỏi & Bài tập

> Tài liệu luyện tập thao tác trực tiếp trên Aether Studio. Mọi tên preset, khoảng tham số và chỉ số đo đều lấy từ mã nguồn `crates/aether-core/src/sims/`.

---

## Phần 1 — Khái niệm (Câu 1–4)

### Câu 1: Phương trình Lattice Boltzmann D2Q9 và độ nhớt động học
- **Gợi ý thao tác:** Mở mô phỏng **Lattice Boltzmann Fluid** (`fluid`), xem chỉ số **Viscosity ν** trong bảng thông số khi kéo thanh trượt **Relaxation ω (1/τ)** từ `1.72` xuống `1.0` rồi lên `1.9`. Quan sát vùng xoáy sau vật cản khi đổi **Field View** sang `Vorticity (Curl)`.
- **Đáp án & cơ chế:** Mô hình D2Q9 dùng phép va chạm BGK: $f_i(\mathbf{x}+\mathbf{c}_i, t+1) = f_i - \omega(f_i - f_i^{\text{eq}})$ với $\nu = \frac{1}{3}\left(\frac{1}{\omega} - \frac{1}{2}\right)$. Tăng $\omega$ làm giảm độ nhớt, tăng số Reynolds $\text{Re} = 0{,}1 \cdot ny / \nu$ (chỉ số **Reynolds Re** hiện trong bảng đo). Khi $\omega \to 2$, $\nu \to 0$ và mô phỏng dễ mất ổn định số; nên giới hạn $\omega \in [0{,}6; 1{,}9]$.

### Câu 2: Nguyên lý SPH (Smoothed Particle Hydrodynamics)
- **Gợi ý thao tác:** Mở **SPH Fluid Particles** (`sph`), chọn preset `Dam Break`, quan sát các chỉ số **Kinetic E**, **Density Min**, **Density Max** và kéo thanh trượt **Smoothing h** (8–40) hoặc **Stiffness** (50–1200).
- **Đáp án & cơ chế:** SPH rời rạc hóa chất lỏng thành hạt, tính mật độ $\rho_i = \sum m W_{\text{poly6}}(r,h)$, áp suất $P_i = \max(0, k \cdot 250(\rho_i - \rho_0))$ và lực gradient áp suất theo $\nabla W_{\text{spiky}}$. Tăng `stiffness` tăng độ cứng nén của chất lỏng, giúp bảo toàn thể tích tốt hơn nhưng đòi hỏi bước thời gian `dt` nhỏ để tránh nổ số.

### Câu 3: Số Rayleigh ($Ra$) và số Nusselt ($Nu$)
- **Gợi ý thao tác:** Mở **Rayleigh–Bénard Convection** (`rayleigh_benard`), đọc chỉ số **Nusselt Number**, **Max Speed**, **Kinetic Energy**. So sánh preset `Conduction` ($Ra = 1000$, Buoyancy $0{,}5$) với `Turbulent Convection` ($Ra = 40000$, Buoyancy $1{,}0$).
- **Đáp án & cơ chế:** $Ra$ đo tỉ lệ giữa lực nổi nhiệt (thermal buoyancy) và khuếch tán nhớt–nhiệt; ngưỡng tới hạn đối lưu trong 2D chiều cao $1$ xấp xỉ $Ra_c \approx 1708$. Dưới ngưỡng, truyền nhiệt thuần dẫn truyền ($Nu \approx 1$). Trên ngưỡng, các cuộn đối lưu xuất hiện và tăng thông lượng nhiệt đáy lên trên ($Nu > 1$).

### Câu 4: Phương trình Euler 1D và luồng HLL trong ống sốc
- **Gợi ý thao tác:** Mở **1D Euler Shock Tube** (`shock_tube`), chọn preset `Sod Shock Tube`, quan sát biểu đồ không gian–thời gian (kymograph) phía trên, đường mật độ phía dưới và các chỉ số **Max Density**, **Max Pressure**, **Shock Speed**, **CFL**.
- **Đáp án & cơ chế:** Hệ bảo toàn $\partial_t U + \partial_x F(U) = 0$ với $U = [\rho, \rho u, E]^T$, $p = (\gamma-1)(E - \rho u^2/2)$. Bộ giải dùng thông lượng HLL (lấy đường đặc trưng nhanh nhất $S_L = \min(u_L-c_L, u_R-c_R)$ và $S_R = \max(u_L+c_L, u_R+c_R)$) kết hợp bước con CFL. Khi trạng thái trái/giữa bị gián đoạn, nghiệm tự hình thành 3 sóng: sóng hiếm (rarefaction) lan sang trái, mặt tiếp xúc (contact) ở giữa và sóng sốc (shock) lan sang phải.

---

## Phần 2 — Vận dụng trên Aether (Câu 5–8)

### Câu 5: Karman Vortex Street và hiệu ứng bẫy xoáy
- **Gợi ý thao tác:** Trong **Lattice Boltzmann Fluid**, chọn preset `Karman Vortex Street`, bật `Obstacle / Barrier` = ON, giữ `omega = 1.72`, `Field View = Vorticity (Curl)`. Bấm Run đủ lâu để dòng chảy phát triển, sau đó thử giảm `omega` xuống `1.2`.
- **Quan sát kỳ vọng:** Dòng chảy từ biên trái (`inflow` vận tốc $0{,}10$ qua khe giữa) đi qua chướng ngại hình tròn, tách dòng và tạo ra hai dải xoáy trái dấu luân phiên nhau trôi về phải. Chỉ số **Reynolds Re** tăng khi $\omega$ gần $2$.
- **Giải thích đáp án:** Độ nhớt càng nhỏ ($\omega$ lớn) thì lớp biên sau trụ càng dễ tách tạo xoáy. Giảm $\omega$ làm tăng $\nu$, giảm $\text{Re}$, dải xoáy bị làm nhớt và ngắn lại/ổn định đi, tốc độ hình thành xoáy chậm hơn.

### Câu 6: Đối lưu nhiệt — từ dẫn truyền sang cuộn đối lưu
- **Gợi ý thao tác:** Trong **Rayleigh–Bénard Convection**, lần lượt thử các preset `Onset of Convection` ($Ra = 1800$), `Convection Rolls` ($Ra = 8000$, $Pr = 1{,}0$), `Thermal Plumes` ($Ra = 15000$). Chuyển **View Mode** giữa `Temperature`, `Vorticity`, `Speed`.
- **Quan sát kỳ vọng:** Ở `Onset`, các cuộn đối lưu yếu xuất hiện với **Nusselt Number** tăng nhẹ so với $1$. Ở `Convection Rolls`, thấy rõ các ô đối lưu đều đặn (vệt sáng/tối xen kẽ trong chế độ `Temperature`), `Nusselt Number` rõ rệt $> 1$ và `Kinetic Energy` dương. Ở `Thermal Plumes`, xuất hiện các măng nóng bốc lên không đều, `Max Speed` và `Nusselt Number` tăng cao hơn nữa.
- **Giải thích đáp án:** Tăng $Ra$ vượt ngưỡng làm mất ổn định tuyến tính của trạng thái dẫn máy; đối lưu vận chuyển nhiệt hiệu quả hơn dẫn truyền nên $Nu$ tăng. Khi $Ra$ đủ lớn ($40000$), dòng chảy chuyển sang rối và các măng nhiệt vỡ nhỏ.

### Câu 7: Cánh Joukowski và quan hệ lực nâng
- **Gợi ý thao tác:** Mở **Joukowski Airfoil Flow** (`airfoil`), chọn `Flat Plate` ($\alpha = 6^\circ$, camber $0$, thickness $0{,}02$, boost $1{,}0$), sau đó chuyển sang `Cambered Wing` ($\alpha = 4^\circ$, camber $0{,}08$, thickness $0{,}12$) và `High Circulation` ($\alpha = 8^\circ$, camber $0{,}05$, boost $1{,}8$). Đọc chỉ số **Lift Coefficient Cl**, **Stagnation Angle**, **Min Cp**.
- **Quan sát kỳ vọng:** Ở `Flat Plate` với $\alpha = 6^\circ \approx 0{,}1047\,\text{rad}$, công thức mỏng $C_l \approx 2\pi\alpha \approx 0{,}658$ (bấm thử $\alpha = 4^\circ$ thu được $C_l \approx 0{,}44$). Tăng `boost` lên $1{,}8$ trong `High Circulation` làm $C_l$ tăng tuyến tính gấp gần $1{,}8$ lần so với mức boost chuẩn cùng góc tấn.
- **Giải thích đáp án:** Biến hình bảo giác Joukowski $z = \zeta + a^2/\zeta$ ánh xạ dòng chảy quanh trụ tròn kèm điều kiện Kutta ($\Gamma = 4\pi R U \sin(\alpha+\beta)$) thành dòng quanh cánh; vùng **Min Cp** âm (áp suất thấp) trên mặt trên tạo lực nâng, theo hướng vuông góc với dòng tới.

### Câu 8: Dòng Darcy và độ thấm trong môi trường xốp
- **Gợi ý thao tác:** Mở **Darcy Flow in Porous Media** (`porous_flow`), thử preset `Layered`, `Channel`, `Obstacle`. Đổi **View Mode** sang `Pressure`, `Permeability`, `Dye + Velocity`, `Speed`. Thay đổi `Permeability` từ `1.0` xuống `0.5` rồi `2.0`, và `Viscosity` từ `1.0` lên `2.0`, theo dõi các chỉ số **Flow Rate**, **Pressure Drop**, **Mean Speed**.
- **Quan sát kỳ vọng:** Theo định luật Darcy $\mathbf{v} = -(K/\mu)\nabla p$, khi tăng `Permeability` gấp đôi (giữ `Flow Rate` nguồn cấp áp cố định), **Flow Rate** và **Mean Speed** qua mặt cắt tăng rõ rệt. Tăng `Viscosity` gấp đôi làm giảm vận tốc và lưu lượng qua cùng chênh lệch áp. Ở preset `Channel`, dòng dye tập trung thành đường cao tốc chạy dọc kênh giữa có $K = 3{,}0$.
- **Giải thích đáp án:** Phương trình $\nabla \cdot (K \nabla p) = 0$ kết hợp trung bình điều hòa trên mặt tiếp giáp mỗi ô; vận tốc tỉ lệ thuận với $K$ và nghịch đảo độ nhớt $\mu$.

---

## Phần 3 — Nâng cao & Mở rộng (Câu 9–11)

### Câu 9: Bất ổn định Kelvin–Helmholtz và sự lăn cuộn lớp cắt
- **Gợi ý thao tác:** Mở **Kelvin–Helmholtz Instability** (`kelvin_helmholtz`), so sánh hai preset `Low Noise` (`perturbation = 0.02`, `shear = 1.0`) và `Strong Shear` (`perturbation = 0.12`, `shear = 2.0`, `viscosity = 0.02`). Quan sát chế độ `Vorticity` (mảng lưới điểm xoáy) và `Particles` (vệt tracer), đọc **Enstrophy**, **Circulation**, **Max Vorticity**.
- **Giải thích đáp án:** Bất ổn định Kelvin–Helmholtz phát sinh tại lớp cắt vận tốc giữa hai dòng ngược chiều. Nhiễu nhỏ tần số thấp bị khuếch đại theo thời gian, cuộn lớp xoáy mỏng thành các "billow" tròn rồi gộp xoáy lớn. Tăng `shear` làm bước sóng bất ổn định ngắn lại và tốc độ cuộn nhanh hơn; tăng `perturbation` kích hoạt nhiều mode đồng thời gây trộn rối hơn. `viscosity` trong mô hình điều chỉnh tham số làm mượt lõi xoáy $\epsilon^2 = 0{,}002 + 0{,}02\mu$, không xóa xoáy nhưng giảm độ sắc của lõi.

### Câu 10: Bất ổn định Rayleigh–Taylor và tỉ số Atwood
- **Gợi ý thao tác:** Mở **Rayleigh–Taylor Instability** (`rayleigh_taylor`), chọn `Single-Mode Mushroom`, quan sát `density` và `vorticity`. Tăng `Atwood Number` từ `0.6` lên `0.9`, `Gravity` từ `1.0` lên `2.5`, và quan sát chỉ số **Mixing Fraction** (tỉ lệ ô có $0{,}2 < \rho < 0{,}8$). Thử preset `Multi-Mode Fingers` và `Turbulent Mixing`.
- **Giải thích đáp án:** Khi chất lỏng nặng nằm trên chất lỏng nhẹ, giao diện bị kích thích nhỏ sẽ mất ổn định: khối nặng đâm xuống dạng "ngón" (spike), khối nhẹ nổi lên dạng "bọt" (bubble). Lực nổi hiệu dụng tỉ lệ với $g \cdot A$, trong đó $A = (\rho_2-\rho_1)/(\rho_2+\rho_1)$ là số Atwood. Tăng $A$ và $g$ đẩy nhanh sự phát triển bong bóng/mũ và vòi xoáy, làm **Mixing Fraction** tăng nhanh hơn. Bấm chuột trái trên canvas sẽ tạo nhiễu diện tích cục bộ (đảo ngược $\rho$ trong ô 5×5).

### Câu 11: Chu trình nhiệt động lực học trên Heat Engine
- **Gợi ý thao tác:** Mở **Heat Engine** (`heat_engine`), lần lượt thử `Carnot` ($T_{\text{hot}} = 600\,\text{K}$, $T_{\text{cold}} = 300\,\text{K}$, tỉ số nén $r = 6$), `Stirling` ($700/300\,\text{K}, r=4$), `Otto` ($900/300\,\text{K}, r=8$), `Diesel` ($1000/300\,\text{K}, r=10$). Đọc **Efficiency**, **Work Output**, **Heat In**, **Heat Out** và biểu đồ $p$–$V$ bên phải.
- **Quan sát kỳ vọng & đáp án:** Với `Carnot` ($600/300\,\text{K}$), hiệu suất lý thuyết $\eta_C = 1 - T_c/T_h = 0{,}50$ (50%), và trên màn hình chỉ số **Efficiency** tiến sát 50% sau vài vòng. Nếu kéo $T_{\text{hot}}$ lên $1200\,\text{K}$ (giữ $T_{\text{cold}} = 300\,\text{K}$), $\eta_C$ tăng lên $75\%$. Với `Otto` ($r=8, \gamma=1{,}4$), nhiệt lượng nhận vào theo $Q_{\text{in}} = c_v(T_3 - T_2)$ và công có ích nhỏ hơn Carnot cùng dải nhiệt độ vì quá trình nạp nhiệt đẳng tích không thuận nghịch ở nhiệt độ không đồng đều. Chuyển giữa các chu trình thấy độ lệch giữa $W_{\text{out}} = Q_{\text{in}} - Q_{\text{out}}$ và hiệu suất giảm dần từ Carnot → Stirling → Otto/Diesel tùy tỉ số nén.

---

## Phần bổ sung thực hành nhanh (Heat Flow & Shock Tube)

### Bài tập mở rộng không bắt buộc: Composite Wall & Strong Shock
1. **Heat Flow (`heat_flow`):** Chọn preset `Composite Wall` (ba lớp vật liệu $k = 0{,}25;\ 2{,}5;\ 0{,}7$), chuyển **View Mode** sang `Heat Flux`. Quan sát trường dòng nhiệt: flux lớn nhất ở lớp giữa dẫn nhiệt tốt ($k = 2{,}5$) và sụt mạnh tại biên các lớp $k$ thấp; tổng gradient trên thành phần liên tục theo định luật Fourier $\mathbf{q} = -k \nabla T$.
2. **Shock Tube (`shock_tube`):** So sánh `Sod` ($p_L = 1{,}0$, $p_R = 0{,}1$) với `Strong Shock` ($p_L = 100{,}0$, $p_R = 0{,}01$). Vì tốc độ sóng xấp xỉ $\sqrt{\gamma p/\rho}$, `Strong Shock` cho **Shock Speed** và **Max Density** lớn hơn hẳn `Sod`; thanh trượt `dt` cần nhỏ hơn (ví dụ $0{,}0005$) để giữ **CFL** thấp và tránh sai số.
