# Thực hành: Chất lỏng & Khí động học trong Aether

> Hướng dẫn thực hành 5 bài cho nhóm mô phỏng **Chất lưu** (Fluid) và các mô phỏng nhiệt liên quan: dòng chảy, bất ổn định, đối lưu, cánh nâng và thí nghiệm khí động. Mọi tên preset/tham số dưới đây khớp trực tiếp với engine trong `crates/aether-core/src/sims/`.

## 1. Giới thiệu & mục tiêu học tập

Nhóm chất lỏng của Aether gom nhiều phương pháp số kinh điển: **Boltzmann mạng D2Q9** (`fluid`), **hạt SPH** (`sph`), **Boussinesq xoáy–hàm dòng** (`rayleigh_benard`, `rayleigh_taylor`), **xoáy điểm Biot–Savart** (`kelvin_helmholtz`), **dòng thế bảo giác Joukowski** (`airfoil`), **dòng Darcy trong môi trường xốp** (`porous_flow`), **Euler 1D có nén với thông lượng HLL** (`shock_tube`), và hai mô phỏng nhiệt – động cơ (`heat_flow`, `heat_engine`).

Sau 5 bài thực hành, bạn sẽ:
- Đọc được **số Reynolds**, **số Rayleigh**, **số Nusselt**, **hệ số lực nâng Cl** và **hiệu suất nhiệt** từ bảng chỉ số.
- Phân biệt dòng tầng – tách xoáy – bất ổn định – rối bằng mắt và bằng số liệu.
- Biết dùng tương tác chuột (kéo, vẽ vật cản, thả cột nóng, bơm xung áp suất) để làm thí nghiệm tương tác.

## 2. Chuẩn bị & giao diện tiếng Việt

1. Mở Aether trên trình duyệt (hoặc `cargo run --release -- serve` rồi mở địa chỉ cục bộ). Ngôn ngữ mặc định là **Tiếng Việt**; nhấn `L` để đổi VI/EN.
2. Cột trái: gõ tên mô phỏng vào **ô tìm kiếm** (phím `/`) hoặc chọn lĩnh vực **Chất lưu** / **Nhiệt động**. Nhóm `fluid`, `sph`, `rayleigh_benard`, `kelvin_helmholtz`, `rayleigh_taylor`, `airfoil`, `porous_flow`, `shock_tube` thuộc **Chất lưu**; `heat_flow`, `heat_engine` thuộc **Nhiệt động**.
3. Cột phải (từ trên xuống):
   - **Cấu hình mẫu** — chọn preset (hoặc phím `[` / `]` để chuyển nhanh).
   - **Tham số** — thanh trượt / hộp chọn / công tắc, cập nhật trực tiếp.
   - **Bảng màu** — đổi bảng màu trường (`P` để chuyển nhanh).
   - **Đo lường** — đồ thị chỉ số chính + **bảng chỉ số** + sao chép CSV.
   - **Xuất & Dữ liệu** — PNG, CSV, Xuất/Nhập trạng thái JSON, **Ghi lại**, sao chép URL.
   - **Sổ thí nghiệm** — lưu ảnh chụp cấu hình để so sánh.
   - **Hiện tượng & Giải thích** — khung giải thích cơ chế vật lý của hiện tượng và chỉ số, tự cập nhật theo mô phỏng đang chọn.
4. Phím tắt: `Space` Chạy/Tạm dừng, `R` Đặt lại, `.` Tiến một khung, `F` Toàn màn hình, `P` đổi bảng màu.
5. Mẹo: trước mỗi bài, bấm `R` để đặt lại rồi mới chỉnh tham số; ghi lại số đo vào **Sổ thí nghiệm** (nút **Lưu ảnh chụp**).

## 3. Các bài hướng dẫn từng bước

### Bài 1 — Dòng chảy & đường xoáy Karman (`fluid`)

**Mục tiêu:** thấy dòng tách sau trụ tròn và mối liên hệ `ω` ↔ độ nhớt `ν` ↔ `Re`.

1. Chọn mô phỏng **Lattice Boltzmann Fluid** (`fluid`), preset **Karman Vortex Street** (`karman`), chế độ xem **Vorticity (Curl)**.
2. Quan sát dòng vào từ trái (`u_x = 0.10`) chảy vòng qua trụ tròn đặt tại `(0.22·nx, ny/2)` (bật **Obstacle / Barrier**), tách thành hai hàng xoáy đỏ–xanh xen kẽ.
3. Ghi lại **Viscosity ν** và **Reynolds Re** ở `Relaxation ω = 1.72`. Hạ dần `ω` về `1.50`, rồi `1.20` (nhớ `ω` càng nhỏ thì `ν = (1/ω − 1/2)/3` càng lớn, `Re` càng nhỏ). Bấm `R` sau mỗi lần đổi nếu cần dòng ổn định.
4. Thử đổi **Field View** sang `Speed`, `Pressure`, `Dye` để thấy vùng áp suất thấp trong lõi xoáy và dòng thuốc nhuộm (chỉnh **Dye Injection** từ `0.6` lên `1.0`).
5. **Tương tác:** tắt **Obstacle Brush**, kéo chuột trái với **Pointer Force = 0.3** để khuấy dòng; bật **Obstacle Brush (Drag)** rồi kéo chuột trái để vẽ vật cản mới, chuột phải để xóa (cuộn chuột đổi bán kính cọ `2–20`). Thử preset **Lid-Driven Cavity** (`cavity`, xem `Speed`) và **Jet** (`jet`).
6. **Câu hỏi:** Ở giá trị `Re` ước lượng nào đường xoáy Karman bắt đầu xuất hiện rõ? Khi `ω` gần `1.9`, vì sao dòng dễ mất ổn định số?

### Bài 2 — Bất ổn định: Kelvin–Helmholtz & Rayleigh–Taylor

**Mục tiêu:** hiểu bất ổn định giao diện do **cắt (shear)** và do **trọng lực + chênh mật độ**.

1. **Kelvin–Helmholtz (`kelvin_helmholtz`):** chọn preset **Classic Roll-Up** (`classic`, mặc định `shear = 1.0`, `perturbation = 0.08`, `viscosity = 0.02`). Lớp xoáy điểm hai dấu cuộn thành các "cuộn sóng" (billow) rồi nhập thành xoáy lớn. Đổi **View Mode** sang `Particles` để xem vệt hạt tracer.
2. Tăng **Shear Strength** lên `2.0` (hoặc chọn preset **Strong Shear**), rồi thử **Low Noise** (`perturbation = 0.02`) và **Turbulent** (`perturbation = 0.25`). Theo dõi **Enstrophy** và **Max Vorticity**. Nhấp chuột lên canvas để thêm một cặp xoáy ngược chiều (dipole).
3. **Rayleigh–Taylor (`rayleigh_taylor`):** chọn **Single-Mode Mushroom** (`single_mode`, `atwood = 0.6`, `gravity = 1.0`). Chất nặng trên nhẹ bị kéo xuống thành "nấm", chất nhẹ trồi lên thành bọt khí. Đổi **View Mode** sang `vorticity` để thấy xoáy ở hai vai nấm.
4. Giảm **Atwood Number** xuống `0.2`, rồi thử **Weak Gravity** (`gravity` thấp). Quan sát **Mixing Fraction** (tỷ lệ ô có `0.2 < ρ < 0.8`) tăng chậm hơn. Nhấp chuột để đảo mật độ cục bộ và cấy nhiễu.
5. **Câu hỏi:** Tăng `perturbation` ở Kelvin–Helmholtz làm cuộn hình thành sớm hay muộn? Vì sao `atwood → 0` (hai chất gần cùng mật độ) làm bất ổn định Rayleigh–Taylor yếu đi?

### Bài 3 — Đối lưu nhiệt Rayleigh–Bénard (`rayleigh_benard`)

**Mục tiêu:** thấy chuyển tiếp **dẫn nhiệt → cuộn đối lưu** quanh số Rayleigh tới hạn (~1708) và đọc số Nusselt.

1. Chọn **Rayleigh–Bénard Convection**, preset **Conduction** (`conduction`: `Ra = 1000`, `buoyancy = 0.5` → `Ra_eff = 500`). Chế độ xem `Temperature`: nhiệt độ chuyển mượt từ bản nóng dưới (`T = 1`) lên bản lạnh trên (`T = 0`), **Nusselt Number ≈ 1**, **Kinetic Energy ≈ 0**.
2. Chuyển sang **Onset of Convection** (`onset`: `Ra = 1800`) rồi **Convection Rolls** (`rolls`: `Ra = 8000`, khởi tạo `k = 1` — một cặp cuộn ngược chiều). Quan sát `Nusselt Number > 1`, `Max Speed` và `Kinetic Energy` tăng.
3. Chạy **Thermal Plumes** (`plumes`: `Ra = 15000`) và **Turbulent Convection** (`turbulent`: `Ra = 40000`, `amp = 0.15`). Đổi **View Mode** sang `Vorticity` và `Speed`.
4. Chỉnh `Prandtl Number` từ `1.0` lên `10` rồi xuống `0.2`; thử giảm `Viscosity` / `Diffusion` hoặc tăng `Buoyancy` lên `2.0` để xem ngưỡng đối lưu dịch chuyển. Đổi `Seed` để thấy hướng cuộn phụ thuộc nhiễu ban đầu.
5. **Tương tác:** kéo chuột trái để thả cột nóng `T = 1` kèm xoáy `±3`, kéo chuột phải để làm lạnh cục bộ `T = 0`.
6. **Câu hỏi:** Ở `conduction` vì sao `Nu ≈ 1` dù đã có nhiễu sin? Khi `Ra` tăng gấp đôi, `Nu` có tăng gấp đôi không — và vì sao đối lưu giúp tải nhiệt tốt hơn dẫn thuần?

### Bài 4 — Cánh nâng Joukowski (`airfoil`) & dòng Darcy (`porous_flow`)

**Mục tiêu:** kiểm chứng lý thuyết cánh mỏng `Cl ≈ 2π·sin α`, và dòng chảy trong môi trường xốp.

1. **Cánh nâng:** chọn **Joukowski Airfoil Flow**, preset **Flat Plate** (`flat_plate`: `α = 6°`, `camber = 0`, `thickness = 0.02`, `boost = 1.0`), chế độ xem **Pressure Cp**.
2. Lần lượt đặt **Angle of Attack** `-6°`, `0°`, `4°`, `6°`, `10°` và ghi **Lift Coefficient Cl**. So với `2π·sin α`: ở `6°` lý thuyết `≈ 0.66`, mô phỏng cho `≈ 0.67`. Quan sát vùng `Cp < 0` (hút) trên mặt trên cánh rộng dần. Đổi chế độ xem sang **Speed |V|/U** và **Streamfunction ψ**.
3. Chọn **Cambered Wing** (`cambered_wing`: `camber = 0.08`, `α = 4°`): kéo `angle_of_attack` về `0°` — vẫn có `Cl > 0` (cánh cong sinh lực nâng ở `α = 0`). Chọn **High Circulation** (`boost = 1.8`): `Cl` tăng tuyến tính nhưng xuất hiện kỳ dị vận tốc ở mép sau do phá điều kiện Kutta. Kéo chuột theo chiều dọc để đổi góc tấn (0.15°/pixel). Lưu ý: đây là dòng thế lý tưởng nên **không có hiện tượng stall**.
4. **Dòng Darcy:** chọn **Darcy Flow in Porous Media**, preset **Layered** (`layered`) và **Channel** (`channel`), xem `dye`/`pressure`. Thử tăng **Permeability** từ `1.0` lên `2.5` và quan sát **Flow Rate** tăng theo định luật Darcy `v = −(K/μ)∇p`. Chuột phải vẽ rào chắn độ thấm thấp, chuột trái nhỏ thuốc nhuộm. Đổi preset sang **Obstacle**, **Random Field**, **Injection**.
5. **Câu hỏi:** Vì sao `Cl` gần như tuyến tính theo `α` với góc nhỏ? Tăng `Permeability` gấp đôi làm **Flow Rate** tăng bao nhiêu lần — có đúng tỷ lệ thuận không?

### Bài 5 — Sóng xung kích & nhiệt động (`shock_tube`, `heat_flow`, `heat_engine`)

**Mục tiêu:** đọc cấu trúc sóng xung kích 1D và liên hệ công – nhiệt – hiệu suất.

1. **Ống sốc (`shock_tube`):** chọn preset **Sod Shock Tube** (`sod`: `left_rho = 1`, `left_p = 1`, `right_rho = 0.125`, `right_p = 0.1`, `γ = 1.4`). Màn hình là đồ thị thời gian–không gian (kymograph) mật độ kèm dạng sóng mật độ ở đáy. Quan sát 3 đặc trưng: **sóng giãn (rarefaction)** lan sang trái, **điểm gián đoạn tiếp xúc**, và **sóng xung kích** lan sang phải.
2. Đổi preset sang **Strong Shock** (`left_rho = 4`, `left_p = 100`, `right_p = 0.01`) rồi so **Shock Speed** với Sod (mạnh hơn rõ rệt); thử **Blast Wave**, **Shu-Osher**, **Contact Discontinuity**. Đổi `γ` từ `1.4` lên `1.67` (khí đơn nguyên tử) và theo dõi **CFL**. Nhấp/kéo chuột để bơm xung áp suất cục bộ.
3. **Truyền nhiệt (`heat_flow`):** chọn **Uniform Rod** (`uniform_rod`), xem `Temperature` và `Heat Flux`; **Gradient Energy** giảm khi thanh nguội đều. Thử **Composite Wall** (3 lớp dẫn nhiệt khác nhau: `0.25 / 2.5 / 0.7`), **Heat Sink**, **Moving Source**, **Cold Spot**; chỉnh `Conductivity`, `Diffusivity`, `Source Strength`, `Sink Temp`; kéo chuột trái làm nóng (+8), chuột phải làm lạnh (−8).
4. **Động cơ nhiệt (`heat_engine`):** chọn **Carnot** (`t_hot = 600 K`, `t_cold = 300 K`): theo dõi đồ thị PV bên phải và **Efficiency** đạt `≈ 50%` (đúng `1 − T_c/T_h`). So với **Otto** (`compression_ratio = 8`, `t_hot = 900 K`), **Diesel** (`10`), **Stirling**, **Rankine**. Kéo chuột trên canvas để tua pha chu trình; tăng `Compression` hoặc `Load` để thấy hiệu suất và tốc độ vòng đổi thay đổi.
5. **Câu hỏi:** Vì sao sóng xung kích lan nhanh hơn khi `left_p` tăng? Trong `heat_engine`, vì sao chu trình Carnot luôn có hiệu suất cao nhất với cùng `T_hot`, `T_cold`?

## 4. Mẹo & lỗi thường gặp

- **Thấy màn hình "đứng yên":** `airfoil` là nghiệm giải tích dừng (chỉ cần kéo tham số, không chạy theo thời gian); `heat_flow` / `heat_engine` đổi rất chậm nếu `time_scale` thấp — tăng **Time Scale**.
- **`fluid` mất ổn định / loang lổ:** `ω` gần `1.9` làm `ν` rất nhỏ; hạ `ω` về `1.5–1.7` hoặc giảm `time_scale`.
- **`sph` văng hạt / nổ:** giảm `dt` (ví dụ `0.0015`), giảm `stiffness` hoặc `gravity`, tăng `damping`; nhớ đổi `particle_count` sẽ **đặt lại** hệ hạt.
- **`rayleigh_benard` đổi preset mà Prandtl giữ nguyên:** `apply_preset` chỉ đặt `rayleigh`, `buoyancy`, `viscosity`, `diffusion`; hãy tự chỉnh `prandtl` nếu cần.
- **`shock_tube` đổi `left_rho`, `left_p`, `right_rho`, `right_p`, `gamma` sẽ tự đặt lại** về trạng thái ban đầu — hãy chỉnh lần lượt và chờ chạy trước khi ghi số.
- **`kelvin_helmholtz` / `rayleigh_taylor` / `rayleigh_benard`:** đổi `seed` hoặc `vortex_count` / `perturbation` sẽ reset; nếu muốn giữ kết quả, lưu vào **Sổ thí nghiệm** trước.
- **`airfoil`:** `flow_speed`, `time_scale`, `seed` không làm đổi trường chuẩn hóa hay `Cl`; muốn thấy kỳ dị mép sau hãy đặt `circulation_boost ≠ 1.0`.
- **`porous_flow`:** nút chuột trái = thêm thuốc nhuộm, chuột phải = vẽ rào chắn (toggle độ thấm) — đừng nhầm với `fluid` (trái kéo dòng, phải xóa vật cản).
- **`heat_flow`:** đổi `resolution` (64×64 / 96×96) sẽ dựng lại preset hiện tại.

## 5. Liên kết tài liệu liên quan

- Tài liệu từng mô phỏng (tiếng Việt): [`docs/sims-vi/fluid.md`](../sims-vi/fluid.md), [`sph.md`](../sims-vi/sph.md), [`rayleigh_benard.md`](../sims-vi/rayleigh_benard.md), [`kelvin_helmholtz.md`](../sims-vi/kelvin_helmholtz.md), [`rayleigh_taylor.md`](../sims-vi/rayleigh_taylor.md), [`airfoil.md`](../sims-vi/airfoil.md), [`porous_flow.md`](../sims-vi/porous_flow.md), [`shock_tube.md`](../sims-vi/shock_tube.md), [`heat_flow.md`](../sims-vi/heat_flow.md), [`heat_engine.md`](../sims-vi/heat_engine.md).
- [Hướng dẫn sử dụng Aether (VI)](../huong-dan-vi.md) · [Thiết kế thí nghiệm & Sổ thí nghiệm (VI)](../experiments-vi.md) · [Thuật ngữ vật lý – tính toán (VI)](../thuat-ngu-vi.md).
- [Danh mục vật lý (VI)](../danh-muc-vat-ly-vi.md) · [Câu hỏi thường gặp (VI)](../faq-vi.md).
