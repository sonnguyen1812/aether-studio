# Hành trình khám phá Aether — 12 trạm dừng đầu tiên

Tài liệu này dẫn bạn qua **12 mô phỏng tiêu biểu** của Aether theo trình tự từ cơ học, hỗn loạn, sinh học, vật lý thống kê, chất lưu, điện từ, lượng tử đến thiên văn. Mỗi trạm chỉ mất 2–5 phút để thao tác nhưng đủ để chạm vào một ý tưởng vật lý cốt lõi.

> **Cách dùng giao diện nhanh:** chọn mô phỏng ở danh sách bên trái (hoặc thanh chọn trên cùng, hoặc phím `1`–`9`), chọn **Cấu hình mẫu** ở cột phải (hoặc phím `[` / `]`), kéo thanh trượt trong mục **Tham số**, xem số liệu ở **Đo lường** và đồ thị lịch sử ở **Lịch sử chỉ số**. Nhấn `Space` để chạy/tạm dừng, `R` để đặt lại, `.` để tiến một khung, `F` để toàn màn hình, `?` để mở bảng phím tắt.

---

## Trạm 1 — Con lắc kép: độ nhạy hỗn loạn
- **Mở:** mô phỏng `double_pendulum` (*Double Pendulum Chaos*) → cấu hình mẫu **Chaotic**.
- **Thao tác:**
  1. Nhấn `Space` chạy vài giây, quan sát vết quỹ đạo đầu con lắc mờ dần trên nền.
  2. Chuyển sang **Small Oscillation** rồi quay lại **Chaotic**; bấm chuột trực tiếp lên khung vẽ để truyền xung lượng góc (chuột phải truyền theo chiều ngược lại).
  3. Kéo **Trail Length** lên khoảng 400 và giảm **Damping** về 0 để giữ năng lượng.
- **Đáng chú ý:** chỉ số **Energy** gần như đứng yên (~1.000) nhờ bộ tích phân RK4 bảo toàn năng lượng, trong khi **Lyapunov Estimate** dao động dương và **Max Angle** tăng vọt khi con lắc lật vòng.
- **Vì sao quan trọng:** minh họa trực quan định nghĩa hỗn loạn xác định — phương trình hoàn toàn tất định nhưng sai lệch cực nhỏ bị khuếch đại theo hàm mũ.
- **Đọc sâu:** [docs/sims-vi/double_pendulum.md](sims-vi/double_pendulum.md) · [docs/chuyen-sau/hon-loan-va-hap-dan-vi.md](chuyen-sau/hon-loan-va-hap-dan-vi.md)

## Trạm 2 — Hút kỳ dị Lorenz: cánh bướm 3D
- **Mở:** mô phỏng `lorenz` (*Strange Attractors*) → cấu hình mẫu **Lorenz Butterfly**.
- **Thao tác:**
  1. Kéo chuột trên khung vẽ để xoay góc nhìn 3D, cuộn chuột để thu phóng; bật/tắt **Auto Rotate**.
  2. Tăng **Trail Length** lên ~3500 để thấy cấu trúc fractal của hai cánh.
  3. Kéo **ρ / c / d** từ 28 xuống khoảng 14 rồi quan sát hệ chuyển từ hỗn loạn sang điểm cố định.
- **Đáng chú ý:** **Lyapunov λ** chuyển từ dương (hỗn loạn) sang âm/không; **Divergence** theo dõi tốc độ co giãn thể tích pha, còn **Position** và **Speed |v|** liên tục chuyển cánh.
- **Vì sao quan trọng:** Lorenz là biểu tượng của hệ động lực phi tuyến và dự báo khí tượng giới hạn; cùng bộ giải RK4 còn tích hợp Rössler, Aizawa và Thomas.
- **Đọc sâu:** [docs/sims-vi/lorenz.md](sims-vi/lorenz.md) · [docs/chuyen-sau/hon-loan-va-hap-dan-vi.md](chuyen-sau/hon-loan-va-hap-dan-vi.md)

## Trạm 3 — Nấm nhớt Physarum: mạng kiếm ăn, mê cung và dòng thoi
- **Mở:** mô phỏng `slime_mold` (*Slime Mold (Physarum polycephalum)*) → thử lần lượt **Foraging Network**, **Maze Shortest Path**, **Shuttle Streaming**.
- **Thao tác:**
  1. Ở **Foraging Network**, giữ chuột trái để rải thêm thức ăn hoặc chuột phải để đặt vùng kỵ hóa (trong chế độ `foraging`/`memory`).
  2. Đổi sang **Maze Shortest Path**, quan sát mạng ống co lại chỉ còn đường ngắn nhất theo mô hình Tero–Nakagaki.
  3. Đổi sang **Shuttle Streaming**, theo dõi chỉ số **Mean Flow**, **Flow Reversal** và **Sync Order** khi dòng chảy đảo chiều tuần hoàn.
- **Đáng chú ý:** **Trail Mass**, **Food Reached**, **Active Veins** và **Path Length** phản ánh sự cân bằng giữa khuếch tán mồi và độ bền ống (**Tube Mortality μ**, **Flow Nonlinearity γ**).
- **Vì sao quan trọng:** không có bộ não trung tâm, trí tuệ bầy đàn khuếch tán–phản hồi tạo ra tối ưu hóa mạng và tính toán bằng thân thể sinh vật.
- **Đọc sâu:** [docs/sims-vi/slime_mold.md](sims-vi/slime_mold.md) · [docs/slime-mold-lab-vi.md](slime-mold-lab-vi.md)

## Trạm 4 — Mô hình Ising: chuyển pha liên tục tại Tc ≈ 2.269
- **Mở:** mô phỏng `ising` (*Ising Model*) → cấu hình mẫu **Critical Point (Tc=2.269)**.
- **Thao tác:**
  1. Quan sát các đốm spin đỏ/xanh kết tụ ở mọi thang độ dài khi **Temperature** đúng 2.269 J/kB.
  2. Bật/tắt công tắc **Domain Walls** để làm nổi biên miền; kéo **Temperature** lên 3.5 rồi xuống 1.5 để thấy trật tự – hỗn loạn.
  3. Đổi **Dynamics** sang **Wolff Cluster** và thử lại **Critical Point (Tc=2.269)** hoặc **Wolff Critical**.
- **Đáng chú ý:** **|Magnetization|** giảm dần về 0 khi qua điểm tới hạn, trong khi **Specific Heat Cv**, **Susceptibility chi** đạt đỉnh nhọn và **Binder U4** phân biệt pha trật tự với pha mất trật tự. Cuộn chuột trên khung vẽ tinh chỉnh nhanh nhiệt độ.
- **Vì sao quan trọng:** nền tảng của vật lý thống kê và chuyển pha; thuật toán Wolff vượt qua hiện tượng tới hạn chậm (critical slowing down).
- **Đọc sâu:** [docs/sims-vi/ising.md](sims-vi/ising.md) · [docs/chuyen-sau/vat-ly-thong-ke-va-vat-lieu-vi.md](chuyen-sau/vat-ly-thong-ke-va-vat-lieu-vi.md)

## Trạm 5 — Đối lưu Rayleigh–Bénard: từ dẫn nhiệt đến cuộn đối lưu
- **Mở:** mô phỏng `rayleigh_benard` (*Rayleigh–Bénard Convection*) → cấu hình mẫu **Conduction**, sau đó chuyển **Convection Rolls**.
- **Thao tác:**
  1. Ở **Conduction**, kiểm tra **Nusselt Number** ≈ 1.000 (nhiệt chỉ truyền bằng dẫn).
  2. Chuyển **Convection Rolls** hoặc tăng **Rayleigh Number** từ 8000 lên 20000.
  3. Đổi **View Mode** qua **Temperature**, **Vorticity**, **Speed** để thấy dòng xoáy cuộn đối lưu.
- **Đáng chú ý:** khi vượt ngưỡng tới hạn, **Nusselt Number** tăng rõ rệt trên 1, **Kinetic Energy** và **Max Speed** bật lên từ trạng thái đứng yên.
- **Vì sao quan trọng:** giải thích mô hình hoa văn mây, dòng hải lưu và sự chuyển từ dẫn nhiệt thuần túy sang đối lưu tự tổ chức.
- **Đọc sâu:** [docs/sims-vi/rayleigh_benard.md](sims-vi/rayleigh_benard.md) · [docs/chuyen-sau/chat-long-va-bat-on-dinh-vi.md](chuyen-sau/chat-long-va-bat-on-dinh-vi.md)

## Trạm 6 — Maxwell FDTD 2D: giao thoa khe đôi
- **Mở:** mô phỏng `maxwell_2d` (*2D Maxwell FDTD*) → cấu hình mẫu **Double Slit Interference**.
- **Thao tác:**
  1. Để **Source Mode** ở **Continuous Wave**, quan sát các vân sáng–tối lan ra sau hai khe.
  2. Đổi **View Mode** sang **Energy Density** rồi **Magnetic Field Hy** để thấy năng lượng và từ trường vuông góc với **Electric Field Ez**.
  3. Kéo **Source Frequency** từ 12 lên 20 và quan sát khoảng cách vân co lại; thử **Gaussian Pulse** để thấy gói sóng tách khe.
- **Đáng chú ý:** **Field Energy** và **Max |Ez|** ổn định sau giai đoạn quá độ; vị trí vân tỉ lệ nghịch với bước sóng (tần số).
- **Vì sao quan trọng:** cho thấy sóng điện từ tuân theo phương trình Maxwell hiện tượng giao thoa và nhiễu xạ — nền tảng của quang học sóng và viễn thông.
- **Đọc sâu:** [docs/sims-vi/maxwell_2d.md](sims-vi/maxwell_2d.md) · [docs/chuyen-sau/dien-tu-va-plasma-vi.md](chuyen-sau/dien-tu-va-plasma-vi.md)

## Trạm 7 — Bước đi lượng tử rời rạc: lan tỏa đạn đạo
- **Mở:** mô phỏng `quantum_walk` (*Discrete Quantum Walk*) → cấu hình mẫu **Hadamard Ballistic**.
- **Thao tác:**
  1. Quan sát hai đỉnh xác suất tách ra hai phía và chỉ số **Spread (σ)** tăng gần như tuyến tính theo thời gian.
  2. Chuyển sang **Dephased / Classical-like** (hoặc tăng **Decoherence**) để thấy σ chậm lại theo quy luật khuếch tán √t.
  3. Thử **Localized (Zeno-like)** và đổi **View Mode** sang **Phase** để xem cấu trúc pha.
- **Đáng chú ý:** **Spread (σ)** tăng nhanh vượt trội ở chế độ đạn đạo, **Inverse IPR** và **Entropy** phản ánh độ trải rộng; **Norm** luôn giữ ≈ 1.0000.
- **Vì sao quan trọng:** giao thoa lượng tử giúp bước đi lượng tử nhanh hơn bước đi ngẫu nhiên cổ điển về căn bậc hai thời gian, là lõi của nhiều thuật toán lượng tử.
- **Đọc sâu:** [docs/sims-vi/quantum_walk.md](sims-vi/quantum_walk.md) · [docs/quantum-walk-vi.md](quantum-walk-vi.md)

## Trạm 8 — Chuỗi phi tuyến FPU: sự hồi phục của Fermi
- **Mở:** mô phỏng `fpu_chain` (*FPU Nonlinear Chain*) → cấu hình mẫu **Fermi Recurrence**.
- **Thao tác:**
  1. Chạy mô phỏng và theo dõi chỉ số **Recurrence** cùng **Mode Energy Spread**.
  2. Đổi **View Mode** sang **Energy Density** để thấy năng lượng lan từ mode kích thích ban đầu rồi hội tụ trở lại.
  3. Thử **Alpha FPU** (bậc hai) và **Beta FPU** (bậc bốn), điều chỉnh **Quartic Nonlinearity** β; theo dõi **Energy Drift** gần 0%.
- **Đáng chú ý:** thay vì nhiệt hóa hoàn toàn như dự đoán ban đầu của Fermi–Pasta–Ulam, chuỗi gần như tất định gần như tuần hoàn (**Recurrence** quay về gần 1).
- **Vì sao quan trọng:** bước ngoặt lịch sử dẫn đến khái niệm soliton và trạng thái gần tuần hoàn trong hệ nhiều bậc tự do phi tuyến.
- **Đọc sâu:** [docs/sims-vi/fpu_chain.md](sims-vi/fpu_chain.md) · [docs/fpu-chain-vi.md](fpu-chain-vi.md)

## Trạm 9 — Cộng hưởng quỹ đạo: các khoảng trống Kirkwood
- **Mở:** mô phỏng `orbital_resonance` (*Orbital Resonances (Restricted 3-Body)*) → cấu hình mẫu **Kirkwood Gaps**.
- **Thao tác:**
  1. Chạy ở tốc độ **Time Scale** ~1.0–2.0 và quan sát các khe trống hình thành trong vành đai tiểu hành tinh.
  2. Tăng **Planet Mass** hoặc thử **Scattered Disk** / **Trojan Clouds** / **Plutinos (3:2)** để thấy bẫy cộng hưởng ở L4/L5 và quỹ đạo 3:2.
  3. Giảm **Asteroid Spread** để các cộng hưởng hiện rõ hơn.
- **Đáng chú ý:** **Mean Radius** cho thấy vành đai mở rộng dần, **Resonant Fraction** tăng theo thời gian còn **Escaped Fraction** tăng khi sao Mộc hút quét các tiểu hành tinh khỏi khe cộng hưởng.
- **Vì sao quan trọng:** giải thích cấu trúc quan sát được của vành đai tiểu hành tinh và hiện tượng bẫy cộng hưởng trọng trường trong hệ Mặt Trời.
- **Đọc sâu:** [docs/sims-vi/orbital_resonance.md](sims-vi/orbital_resonance.md) · [docs/chuyen-sau/thien-van-va-trong-luc-vi.md](chuyen-sau/thien-van-va-trong-luc-vi.md)

## Trạm 10 — Ngưng tụ Bose–Einstein (GPE): soliton đen và mạng xoáy
- **Mở:** mô phỏng `gpe` (*Bose-Einstein Condensate*) → thử **Dark Soliton** rồi **Vortex Lattice**.
- **Thao tác:**
  1. Ở **Dark Soliton**, quan sát vạch tối chạy qua đám mây ngưng tụ; kéo chuột trái để đặt rào thế và chuột phải để cấy cặp xoáy–phản xoáy.
  2. Chuyển **View Mode** sang **Phase** để thấy bước nhảy pha π tại lõi xoáy/soliton.
  3. Chuyển sang **Vortex Lattice** hoặc **Quantum Turbulence**, theo dõi số lượng **Vortices** và **Peak Density**.
- **Đáng chú ý:** **Norm (particles)** bảo toàn rất chặt; khi bật **Dissipation γ** > 0, các xoáy tiêu tán dần và **Energy** giảm đơn điệu.
- **Vì sao quan trọng:** mô phỏng bằng split-step Fourier cho thấy hành vi phi tuyến vĩ mô của chất lỏng lượng tử, xoáy lượng tử và soliton tối.
- **Đọc sâu:** [docs/sims-vi/gpe.md](sims-vi/gpe.md) · [docs/chuyen-sau/luong-tu-va-song-vi.md](chuyen-sau/luong-tu-va-song-vi.md)

## Trạm 11 — Hoa văn Turing: hình thái học từ khuếch tán lệch pha
- **Mở:** mô phỏng `turing` (*Turing Patterns (Morphogenesis)*) → cấu hình mẫu **Spots**.
- **Thao tác:**
  1. Chạy vài giây cho nhiễu ban đầu tự tổ chức thành các đốm đều; theo dõi **Pattern Contrast** tăng dần.
  2. Chuyển lần lượt **Stripes**, **Labyrinth**, **Inverted Holes**, **Self-Replication**; thử vẽ trực tiếp trên khung vẽ (chuột phải gieo chất ức chế).
  3. Đổi **View Mode** qua **Activator a**, **Inhibitor h**, **Both Fields** và quan sát **Dominant Wavelength**.
- **Đáng chú ý:** dù cả hai trường khuếch tán, chỉ khi **Inhibitor diffusion** lớn hơn hẳn **Activator diffusion** thì mới xuất hiện bất ổn định Turing và bước sóng trội ổn định.
- **Vì sao quan trọng:** lý giải cách tương tác hoạt hóa–ức chế ngắn tầm/dài tầm tạo hoa văn trên da báo, vân vỏ ốc và cấu trúc mô sống.
- **Đọc sâu:** [docs/sims-vi/turing.md](sims-vi/turing.md) · [docs/chuyen-sau/sinh-hoc-va-he-phuc-hop-vi.md](chuyen-sau/sinh-hoc-va-he-phuc-hop-vi.md)

## Trạm 12 — Bất ổn định Rayleigh–Taylor: nấm chất lưu đảo mật độ
- **Mở:** mô phỏng `rayleigh_taylor` (*Rayleigh–Taylor Instability*) → cấu hình mẫu **Single-Mode Mushroom**.
- **Thao tác:**
  1. Nhấn `Space` và quan sát giao diện phẳng nhiễu nhẹ uốn cong thành bong bóng nhẹ nổi lên và gai nặng rơi xuống.
  2. Đổi **View Mode** sang **Vorticity** rồi **Speed** để thấy hai xoáy đối xứng ở hai bên mũ nấm.
  3. Tăng **Atwood Number** từ 0.6 lên ~0.85, hoặc thử **Multi-Mode Fingers**, **Bubble & Spike**, **Turbulent Mixing**.
- **Đáng chú ý:** **Mixing Fraction** tăng từ 0 khi hai chất lỏng hòa trộn, **Interface Thickness** phình rộng, còn **Kinetic Energy** đạt đỉnh khi mũ nấm phát triển rồi giảm do nhớt (**Viscosity**).
- **Vì sao quan trọng:** xuất hiện trong siêu tân tinh, nổ sao, hồ cá ngược và nhiên liệu quán tính; minh họa mất ổn định giao diện mật độ cổ điển.
- **Đọc sâu:** [docs/sims-vi/rayleigh_taylor.md](sims-vi/rayleigh_taylor.md) · [docs/chuyen-sau/chat-long-va-bat-on-dinh-vi.md](chuyen-sau/chat-long-va-bat-on-dinh-vi.md)

---

## Tiếp theo nên đi đâu?
- Muốn học có lộ trình bài bản: [docs/lo-trinh-hoc-tap-vi.md](lo-trinh-hoc-tap-vi.md) và [docs/curriculum.md](curriculum.md).
- Muốn tra toàn bộ danh mục mô phỏng: [docs/danh-muc-vat-ly-vi.md](danh-muc-vat-ly-vi.md).
- Muốn hiểu kiến trúc WASM và cách tự viết mô phỏng mới: [docs/code-tour-vi.md](code-tour-vi.md) và [docs/wasm-internals-vi.md](wasm-internals-vi.md).
- Muốn làm bài tập/thí nghiệm: [docs/experiments-vi.md](experiments-vi.md) và [docs/bai-tap-vi/](bai-tap-vi/).
