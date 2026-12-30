# Bài tập: Các mô phỏng mới

Bộ bài tập cho 6 mô phỏng mới nhất của Aether: **FPU Nonlinear Chain** (`fpu_chain`), **Discrete Quantum Walk** (`quantum_walk`), **2D Maxwell FDTD** (`maxwell_2d`), **Orbital Resonances** (`orbital_resonance`), **Rayleigh–Taylor Instability** (`rayleigh_taylor`) và **Izhikevich Spiking Network** (`izhikevich_network`).

Mỗi bài chia 3 mức: **Cơ bản** (quan sát + đọc chỉ số), **Trung cấp** (so sánh tham số/preset), **Nâng cao** (phân tích định lượng + giải thích cơ chế). Tên preset, thanh trượt và chỉ số đều lấy đúng từ mã nguồn `crates/aether-core/src/sims/*.rs`.

---

## Mức 1 — Cơ bản

### 1.1 FPU: Năng lượng dao động giữa động năng và thế năng
- Chọn preset **Alpha FPU** (`alpha_chain`, α = 1, β = 0). Bật chế độ xem **Velocity** rồi **Energy Density**.
- Quan sát thanh chia Kinetic / Potential ở đáy màn hình và chỉ số **Energy Drift**.
- **Câu hỏi:** Tổng **Total Energy** có gần như hằng số không? Khi **Kinetic Energy** cực đại thì **Potential Energy** ra sao?
- **Gợi ý:** Chọn bước tích phân nhỏ (tăng *Time Scale* từ 1.0 lên 2.0–3.0) để thấy **Energy Drift** nhỏ hơn.
- **Đáp án:** Năng lượng gần như bảo toàn (bài kiểm thử yêu cầu trôi < 2% sau 120 bước); động năng và thế năng dao động ngược pha, đổi chỗ cho nhau.

### 1.2 FPU: Fermi recurrence là gì?
- Chọn preset **Fermi Recurrence** (`recurrence`: α = 0.25, β = 0.15). Xem chỉ số **Recurrence** (chỉ số chính) và phổ **Mode Energy Spread** ở dải dưới.
- **Câu hỏi:** Ban đầu **Recurrence** bằng bao nhiêu? Sau một thời gian nó giảm rồi có tăng trở lại không?
- **Gợi ý:** Dùng nút *Reset* rồi tăng *Time Scale* lên 2–3 để chạy nhanh hơn. Quan sát dải năng lượng mode: ban đầu chỉ một cột cao, sau đó lan ra nhiều cột.
- **Đáp án:** Ban đầu Recurrence = 1.000 và Mode Energy Spread ≈ 0; năng lượng lan sang các mode khác làm Recurrence giảm, rồi với phi tuyến yếu năng lượng quay gần về trạng thái đầu nên Recurrence tăng lại.

### 1.3 Quantum Walk: Lan truyền ballistic và tham chiếu cổ điển
- Chọn preset **Hadamard Ballistic** (`hadamard_ballistic`, θ = π/4). Xem đường cong mờ màu cam (tham chiếu random walk cổ điển σ_c = √(σ₀² + t)) và các cột xác suất.
- **Câu hỏi:** Đọc **Spread (σ)** sau ~20, ~60 bước. Nó có vượt xa đường cong cổ điển màu cam không?
- **Gợi ý:** Đổi **View Mode** sang **Phase** để thấy pha màu của biên độ phức; bấm chuột vào màn hình để dời tâm ban đầu.
- **Đáp án:** Hadamard cho lan truyền ballistic (σ tăng nhanh, > 5 sau 80 bước theo bài kiểm thử) trong khi tham chiếu cổ điển chỉ rộng theo √t; **Norm** vẫn ≈ 1.000.

### 1.4 Maxwell 2D: Hai khe giao thoa
- Chọn preset **Double Slit Interference** (`double_slit`), nguồn mặc định **Continuous Wave** (`cw`), tần số 12.
- Đổi **View Mode** lần lượt **Electric Field Ez**, **Magnetic Field Hy**, **Energy Density**.
- **Câu hỏi:** Phía sau bức tường có hai khe, bạn thấy các vân giao thoa sáng/tối xen kẽ chứ? **Max |Ez|** và **Field Energy** ổn định ở mức nào?
- **Gợi ý:** Thử **Source Mode** = **Gaussian Pulse** để thấy xung lan ra hai phía rồi tách thành hai sóng qua khe.
- **Đáp án:** Sóng CW tạo vân giao thoa rõ rệt với các dải cực đại/cực tiểu xen kẽ; **Field Energy** là trung bình Ez² trên toàn lưới (128×96), **Max |Ez|** bị kẹp trong [-20, 20].

---

## Mức 2 — Trung cấp

### 2.1 FPU: So sánh α-chain, β-chain và localized packet
- Lần lượt chạy **Alpha FPU**, **Beta FPU** (`beta_chain`: α = 0, β = 0.3), **Localized Wavepacket** (`localized_packet`: α = 0.25, β = 0.05) và **Thermalized Bath** (`thermal`).
- **Câu hỏi:** Preset nào có **Mode Energy Spread** ban đầu lớn nhất? Preset nào có **Max Displacement** lớn nhất?
- **Gợi ý:** Ghi lại Mode Energy Spread ngay sau *Reset* (trước khi chạy) cho từng preset. Nhớ rằng chỉ số là 1 − (năng lượng mode lớn nhất / tổng năng lượng 32 mode).
- **Đáp án:** **Localized Wavepacket** có spread ban đầu rất lớn (> 0.2 trong bài kiểm thử) vì gói Gauss hẹp chứa nhiều mode; **Alpha FPU** có biên độ 5.0 nên Max Displacement lớn nhất. Các preset đơn mode (α, β, recurrence) khởi đầu gần như một mode duy nhất nên spread ≈ 0.

### 2.2 FPU: Tắt dao động bằng Damping
- Chọn **Alpha FPU**, tăng **Damping** từ 0 lên 0.02 rồi 0.05.
- **Câu hỏi:** **Total Energy** và **Recurrence** thay đổi thế nào khi có damping? **Energy Drift** âm hay dương?
- **Gợi ý:** Damping được áp mỗi bước con dạng nhân (1 − damping·h), nên tiêu tán năng lượng dần.
- **Đáp án:** Damping làm tổng năng lượng giảm dần nên Energy Drift âm và biên độ (Max Displacement) co lại; Recurrence không còn trở về 1 vì hệ mất năng lượng trước khi tái hồi.

### 2.3 Quantum Walk: Decoherence phá vỡ ballistic
- Chạy **Hadamard Ballistic** và **Dephased / Classical-like** (`decoherent`: θ = π/4, decoherence = 0.15), cùng số bước.
- **Câu hỏi:** **Spread (σ)** của preset decoherent nhỏ hơn bao nhiêu lần so với ballistic? Đổi **View Mode** sang **Phase** để xem pha bị trộn.
- **Gợi ý:** Bài kiểm thử yêu cầu spread của decoherent < 75% spread của ballistic sau 80 bước. Thử đặt **Decoherence** = 0.05 / 0.15 / 0.3 để thấy xu hướng.
- **Đáp án:** Decoherence (đá pha ngẫu nhiên mỗi vị trí, cường độ ∝ 2.5π·decoherence) làm mất tương canh nên lan truyền chuyển dần từ ballistic sang khuếch tán; spread giảm rõ rệt (dưới 0.75 lần).

### 2.4 Orbital Resonances: Vành đai, lỗ Kirkwood và Trojan
- Chạy lần lượt **Kirkwood Gaps** (`kirkwood`), **Trojan Clouds** (`trojan`), **Plutinos (3:2)** (`plutinos`).
- **Câu hỏi:** Preset nào có **Resonant Fraction** cao nhất? Ở **Trojan Clouds**, đám tiểu hành tinh tụ quanh góc nào (so với hành tinh)?
- **Gợi ý:** Trojan khởi tạo quanh góc π/3 (điểm L4) với bán kính ≈ planet_radius. Chỉ số **Resonant Fraction** đếm các tiểu hành tinh có (R_p/r)^1.5 gần 2, 3 hoặc 1.5 (cộng hưởng 2:1, 3:1, 3:2).
- **Đáp án:** **Trojan Clouds** tụ tại L4 (π/3 ≈ 60° trước hành tinh) và có Resonant Fraction cao; **Plutinos (3:2)** đặt r ≈ 3.9 nên nằm gần cộng hưởng 3:2. Các vòng cộng hưởng 3:1, 5:2, 7:3, 2:1 được vẽ sẵn trên màn hình.

### 2.5 Maxwell 2D: Thấu kính điện môi và tần số nguồn
- Chọn **Dielectric Lens** (`lens`), đổi **Obstacle εr** từ 4 lên 12, rồi giảm **Source Frequency** từ 12 xuống 6.
- **Câu hỏi:** Thấu kính hội tụ sóng hay phân kỳ? Khi tăng εr, bước sóng trong thấu kính ngắn đi thế nào (quan sát mật độ vân)?
- **Gợi ý:** Chỉ số **Field Energy** là trung bình Ez²; nguồn đặt tại y = GY/2 và x = source_x·GX (mặc định 0.2). Thử vẽ thêm vật liệu bằng chuột phải.
- **Đáp án:** Vùng εr cao làm chậm pha → bước sóng ngắn hơn (mật độ vân dày hơn); hình tròn điện môi hoạt động như thấu kính hội tụ khi chiết suất lớn hơn nền. Hạ tần số làm bước sóng dài, vân thưa.

---

## Mức 3 — Nâng cao

### 3.1 FPU: Đo độ trôi năng lượng theo bước thời gian
- Trên **Fermi Recurrence**, ghi **Total Energy** lúc đầu rồi sau ~200 bước với *Time Scale* = 1.0 và = 3.0.
- **Câu hỏi:** Công thức **Energy Drift** trong mã là gì? Vì sao *Time Scale* lớn hơn có thể làm trôi năng lượng nhiều hơn?
- **Gợi ý:** Bước tổng h = dt·time_scale·60, được chia thành các bước con ≤ 0.015 (tối đa 220 bước con), tích phân kiểu velocity-Verlet.
- **Đáp án:** Energy Drift = (E − E₀)/E₀ × 100%, với E₀ chụp ở bước đo đầu tiên. Time Scale lớn → h lớn → sai số tích phân tăng nên biên độ trôi tăng, dù vẫn nhỏ nhờ bước con và bộ tích phân đối xứng.

### 3.2 Quantum Walk: Đo độ rộng theo thời gian
- Với **Hadamard Ballistic**, ghi **Spread (σ)** tại các mốc 10, 20, 40, 80 bước (dùng *Time Scale* = 4 để chạy nhanh; mỗi khung hình thực hiện tối đa 8 bước rời rạc).
- **Câu hỏi:** σ có tỉ lệ gần tuyến tính với số bước t không (khác với √t của cổ điển)? **Inverse IPR** và **Entropy** thay đổi ra sao?
- **Gợi ý:** Thử **Grover Coin** (θ = 1.57) và **Localized (Zeno-like)** (θ = 0.001) để thấy coin gần như không đổi hướng thì gói gần như đứng yên.
- **Đáp án:** Với Hadamard σ tăng ~tuyến tính (ballistic) ở thời gian ngắn–trung bình; Inverse IPR (1/Σp²) tăng khi xác suất loang ra nhiều vị trí; Entropy tăng. Localized giữ σ nhỏ và Peak Probability cao.

### 3.3 Orbital Resonances: Ảnh hưởng của khối lượng hành tinh và độ lệch tâm
- Chọn **Kirkwood Gaps**, tăng **Planet Mass** từ 0.001 lên 0.01; sau đó tăng **Asteroid Spread** (eccentricity) từ 0.05 lên 0.25.
- **Câu hỏi:** **Escaped Fraction** thay đổi thế nào? Khi planet_mass lớn, các lỗ cộng hưởng có rộng ra không?
- **Gợi ý:** Tiểu hành tinh có r > 12 bị đánh dấu thoát và tái sinh tại r₀. Bán kính hành tinh có thể kéo bằng chuột (1.5–4.0) để xem các vòng cộng hưởng dịch chuyển.
- **Đáp án:** Tăng planet_mass làm nhiễu loạn mạnh hơn → Escaped Fraction tăng và vùng cộng hưởng mở rộng (lỗ Kirkwood rộng hơn). Eccentricity lớn làm quỹ đạo tiểu hành tinh cắt qua hành tinh nhiều hơn, cũng tăng thoát.

### 3.4 Rayleigh–Taylor: Atwood, độ nhớt và sự trộn
- Chạy **Single-Mode Mushroom** (`single_mode`: A = 0.6, g = 1.0, ν = 0.02, κ = 0.005) và **Weak Gravity** (`weak_gravity`: A = 0.2, g = 0.35, ν = 0.03). So sánh **Mixing Fraction** sau 300 bước.
- **Câu hỏi:** **Mixing Fraction** được định nghĩa thế nào? Tăng **Atwood Number** và giảm **Viscosity** tác động gì đến **Interface Thickness** và **Kinetic Energy**?
- **Gợi ý:** Mixing Fraction = tỉ lệ ô lưới có 0.2 < ρ < 0.8. Buoyancy tỉ lệ với g·A trong phương trình xoáy. Thử **View Mode** = **Vorticity** để thấy các xoáy đối xứng hai bên "nấm".
- **Đáp án:** Mixing Fraction là phần diện tích đã trộn (ρ trong khoảng 0.2–0.8); Interface Thickness = số ô trộn / GX (96). A và g lớn hơn → phát triển nhanh hơn, kinetic energy lớn hơn, trộn nhiều hơn; độ nhớt cao làm chậm lại. Weak Gravity trộn ít và chậm.

### 3.5 Izhikevich: Đồng bộ và tần số bắn
- Chạy lần lượt **Tonic Spiking**, **Synchronized Burst** (`synchronized_burst`: tỉ lệ kích thích 0.85, coupling 1.5), **Asynchronous** (`asynchronous`: coupling 0.1, noise 2.5), **Fast Spiking** (`fast_spiking`).
- **Câu hỏi:** Xếp hạng các preset theo **Sync Index** và **Firing Rate**. Preset nào có Sync Index cao nhất, preset nào thấp nhất?
- **Gợi ý:** Sync Index = var / (mean·(1 − mean)) của lịch sử Firing Rate trong cửa sổ 64 bước, nên đo mức đồng bộ quần thể (0 = bất đồng bộ, 1 = đồng bộ hoàn toàn). Nhấp chuột vào một nơ-ron trong lưới 10×10 để kích thích nó (v đặt = 30).
- **Đáp án:** Synchronized Burst có Sync Index cao nhất (> 0.4), Asynchronous thấp nhất (< 0.2); Chattering nằm giữa. Fast Spiking có Firing Rate cao nhất (> 0.5, cao hơn Tonic ít nhất 0.1); Asynchronous bắn nhiều hơn Tonic dù đồng bộ thấp.

### 3.6 Maxwell 2D: Khoang cộng hưởng và dò tần số
- Chọn **Resonant Cavity** (`cavity`: hộp có khe mở ở thành trái, y = GY/2 ± 4). Quét **Source Frequency** qua các giá trị 8, 12, 16, 20, 24, 30 (dùng nguồn CW).
- **Câu hỏi:** Ở tần số nào biên độ sóng dừng trong khoang lớn nhất (**Max |Ez|**, **Field Energy** cao)? Thử **View Mode** = **Energy Density** để thấy các bụng sóng dừng.
- **Gợi ý:** Nguồn đặt ở x = 0.2·GX, ngoài khoang; khe mở cho sóng vào khoang. Có thể dùng chuột trái thêm xung Ez tại chỗ để kích thích khoang.
- **Đáp án:** Khi tần số khớp một mode riêng của khoang (phụ thuộc kích thước hộp 0.45–0.85 GX × 0.22–0.78 GY và εr vật liệu), năng lượng tích tụ trong khoang tăng mạnh và xuất hiện các bụng sóng dừng; lệch tần số thì biên độ nhỏ và tắt nhanh.
