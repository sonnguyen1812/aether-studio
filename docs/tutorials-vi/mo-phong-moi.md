# Thực hành: 6 mô phỏng mới nhất trong Aether

> Hướng dẫn từng bước cho `fpu_chain`, `quantum_walk`, `maxwell_2d`, `orbital_resonance`, `rayleigh_taylor` và `izhikevich_network`. Mỗi bài đi từ chọn mô phỏng & preset, thao tác trên giao diện, đến chỉ số cần đọc và cơ chế ngắn gọn phía sau.

## 0. Chuẩn bị nhanh

- Mở Aether (thanh bên trái gõ mã mô phỏng để lọc), chọn **Preset** ở cột phải; nhấn `Space` chạy/tạm dừng, `R` đặt lại, `.` bước từng khung, `[` / `]` chuyển preset.
- Giao diện có nút chuyển **Tiếng Việt / English**; tên điều khiển và chỉ số bên dưới ghi theo nhãn tiếng Anh trong ngoặc (nhãn tiếng Việt tương ứng xuất hiện khi bật tiếng Việt).
- Mẹo chung: ghi lại `Steps` và chỉ số chính ở 3 thời điểm (đầu, giữa, cuối) bằng **Sổ thí nghiệm** hoặc xuất CSV để so sánh.

---

## 1. Chuỗi phi tuyến FPU (`fpu_chain`) — tái diễn Fermi & năng lượng mode

**Chọn:** mô phỏng `fpu_chain` (FPU Nonlinear Chain), bắt đầu với preset `recurrence` (**Hồi phục Fermi**, đặt `alpha = 0.25`, `beta = 0.15`, `q_i = 0.35·sin(πi/127)`).

1. Chạy vài giây với `Time Scale` = `1.0`, `Damping` = `0.0`, `View Mode` = `Displacement` (**Chuyển vị**). Quan sát dải sóng ban đầu tản ra rồi **gần như quay lại hình dạng sin ban đầu**; đọc `Recurrence` giảm sâu rồi tăng lại gần `1.000`.
2. Đổi `View Mode` sang `Energy Density` (**Mật độ năng lượng**) và nhìn **dải phổ 32 mode** phía trên thanh năng lượng: lúc đầu chỉ vài cột sáng ở mode thấp, sau đó nhiều mode được nạp năng lượng; theo dõi `Mode Energy Spread` tăng từ gần `0.000` lên giá trị dương.
3. Bấm preset `alpha_chain` (**Chuỗi Alpha FPU**: `alpha = 1.0`, `beta = 0.0`, biên độ `5.0`) rồi kéo `alpha` xuống `0.05`–`0.25` và `beta` = `0.0`. Quan sát `Total Energy`, `Kinetic Energy`, `Potential Energy` và `Energy Drift` (gần `0%` khi `Damping = 0.0`).
4. Thử preset `beta_chain` (**Chuỗi Beta FPU**: `alpha = 0.0`, `beta = 0.3`, biên độ `0.6`) và `localized_packet` (**Gói sóng khu trú**: Gauss quanh `i = 64`, `g = exp(-(i-64)²/50)`, `q = 0.35g`, `v = 0.6g`). Ở `localized_packet`, gói sóng tách và lan sang phải theo `View Mode` = `Velocity` hoặc `Energy Density`.
5. Nhấn chuột vào **nửa trên** hoặc **nửa dưới** chuỗi để truyền cú hích vận tốc Gauss (biên độ `(0.5 − y/H)·2.4`, bề rộng `exp(-d²/10)`); sau đó tăng `Damping` lên `0.005`–`0.02` để thấy năng lượng tắt dần.

**Quan sát chính:** `Recurrence` (chỉ số chính, độ tương đồng cosin giữa `q` hiện tại và `q₀`), `Mode Energy Spread` (`1 − E_mode lớn nhất / tổng năng lượng 32 mode`), `Total Energy`, `Energy Drift`, `Max Displacement`. Thanh dưới đáy: **cam = động năng, xanh = thế năng**; dải trên là năng lượng 32 mode.

**Giải thích ngắn:** Chuỗi 128 khối lượng hai đầu cố định, lò xo bậc hai `α` (bất đối xứng) và bậc bốn `β` (đối xứng), tích phân Verlet vận tốc nhiều bước con. Phi tuyến yếu làm năng lượng chảy từ mode cơ bản sang các mode khác rồi quay lại gần trạng thái đầu (tái diễn Fermi); `Damping` tiêu hao năng lượng.

**Câu hỏi:** Vì sao `alpha_chain` với `alpha = 0.05` cho chu kỳ tái diễn dài hơn `alpha = 0.5`, còn `thermal` (nhiễu Gauss `σ = 0.14` theo `seed`) có `Recurrence` gần `0` ngay từ đầu?

---

## 2. Bước đi lượng tử (`quantum_walk`) — lan truyền đạn đạo vs mất kết hợp

**Chọn:** `quantum_walk` (Discrete Quantum Walk), preset `hadamard_ballistic` (**Hadamard đạn đạo**: `coin_angle = π/4 ≈ 0.785`, `decoherence = 0.0`, `initial_width = 0.0`).

1. Chạy với `Time Scale` = `1.0`, `View Mode` = `Probability` (**Xác suất**). Quan sát hai đỉnh nhọn bắn ra hai phía từ tâm `x = 128`; ghi `Spread (σ)` tại `Steps` ≈ `10`, `20`, `40` để thấy `σ` tăng gần tuyến tính (`σ ∝ t`).
2. So sánh với đường **cong Gauss màu cam mảnh** (tham chiếu bước ngẫu nhiên cổ điển `σ_c = √(σ₀² + t)`) đang loe chậm hơn nhiều. Đường trắng mảnh là `Mean Position`.
3. Chuyển preset sang `decoherent` (**Mất kết hợp / Kiểu cổ điển**: `decoherence = 0.15`, `coin_angle = π/4`) hoặc kéo `Decoherence` từ `0.0` lên `0.30` (bước `0.005`). Quan sát vân giao thoa biến mất, phân bố chuyển dần sang dạng Gauss; ghi lại `Spread (σ)`, `Peak Probability`, `Inverse IPR`, `Entropy`.
4. Đổi `View Mode` sang `Phase` (**Pha**) với `hadamard_ballistic` để thấy các dải pha xen kẽ giữa hai biên lan; sau đó thử preset `grover_coin` (`coin_angle = 1.57`), `localized` (`coin_angle = 0.001`, gần như đứng yên kiểu Zeno) và `wide_packet` (`initial_width = 8.0`).
5. Nhấn chuột vào một vị trí trên canvas để đặt lại tâm khởi tạo (`center` bị kẹp trong `4..251`) và reset; đặt gần mép để thấy `Norm` tụt khi biên độ thoát khỏi lưới hở.

**Quan sát chính:** `Spread (σ)` (chỉ số chính), `Mean Position`, `Norm` (bằng `1.0000` khi chưa chạm biên), `Peak Probability`, `Inverse IPR` (số vị trí hiệu dụng), `Entropy`, `Steps`. Cột vẽ theo chiều cao `√(p/p_max)` và có chấm tròn tại các đỉnh `p > 0.30·p_max`.

**Giải thích ngắn:** Mỗi bước gồm đồng xu `C(θ)` rồi dịch chuyển `S`: `|L⟩` sang trái, `|R⟩` sang phải; giao thoa lượng tử triệt tiêu ở giữa và dồn xác suất ra hai biên nên `σ ∝ t`. Khi `Decoherence > 0`, mỗi ô bị xoay pha ngẫu nhiên (biên độ `decoherence·2.5π`) phá giao thoa, đưa về khuếch tán `√t`.

**Câu hỏi:** Tại sao `localized` với `coin_angle = 0.001` giữ `Inverse IPR` gần `1`, còn `decoherent` làm `Entropy` tăng nhanh hơn `hadamard_ballistic`?

---

## 3. Maxwell 2D (`maxwell_2d`) — hai khe & ống dẫn sóng

**Chọn:** `maxwell_2d` (2D Maxwell FDTD), preset `double_slit` (**Giao thoa hai khe**), `Source Frequency` = `12.0`, `Source Mode` = `cw` (**Sóng liên tục**), `View Mode` = `ez` (**Điện trường Ez**).

1. Chạy và quan sát nguồn tại `source_x = 0.2` phát sóng phẳng sang phải, gặp vách điện môi tại hai cột `x = 70, 71` có hai khe rộng `7` ô quanh `y = 38` và `y = 58`; phía sau vách xuất hiện các **dải giao thoa sáng/tối**.
2. Kéo `Source Frequency` từ `6.0` lên `24.0` (bước `0.5`): bước sóng ngắn lại, các vân giao thoa dày và hẹp hơn. Theo dõi `Field Energy` (trung bình `Ez²`) và `Max |Ez|` biến động khi sóng dồn về.
3. Đổi `View Mode` lần lượt sang `hy` (**Từ trường Hy**) và `energy` (**Mật độ năng lượng**, hiển thị `Ez² + Hx² + Hy²`): thấy các đường nút của `Ez` và `Hy` xen kẽ, còn `energy` sáng ở nơi trường mạnh.
4. Chuyển sang preset `waveguide` (**Ống dẫn sóng**, thành điện môi dày 14 ô ở `y < 14` và `y ≥ 82`): quan sát sóng bị dẫn trong khe giữa `y = 14..81` với các mode đứng dọc theo chiều cao. Thử tăng `epsilon_obs` (mặc định `4.0`, đổi giá trị sẽ reset) lên `8.0`–`12.0`.
5. Thử preset `lens` (**Thấu kính điện môi**, hình tròn bán kính `0.34H` tại `x ≈ 0.6W`), `scattering` (5 chốt tròn điện môi) và `cavity` (**Khoang cộng hưởng**, hộp chữ nhật có cửa giữa). Giữ chuột phải kéo để **vẽ vật cản** `ε = epsilon_obs` (ô 3×3), nhấn/kéo chuột trái để cộng thêm `Ez = +1.0` trên ô 3×3.

**Quan sát chính:** `Field Energy` (chỉ số chính), `Max |Ez|` (kẹp tối đa `20`), `Steps`. Lưới `128×96`, hiển thị `ez` trên `[-2, 2]`, `hy` trên `[-1, 1]`, `energy` trên `[0, 4]`; 6 ô sát biên là lớp hấp thụ mềm.

**Giải thích ngắn:** Sơ đồ FDTD TMz cập nhật `Hx`, `Hy` từ gradient của `Ez`, rồi `Ez` từ curl của `H` chia cho `ε` (`4` bước con mỗi khung). Nguồn `cw` là `sin(0.04·f·t)·0.8`; nguồn `pulse` là xung Gauss `exp(-((t-20)/8)²)·cos(0.04·f·(t-20))` đặt tại `(source_x, 48)`.

**Câu hỏi:** Ở `waveguide`, vì sao tăng `Source Frequency` làm số bụng sóng ngang trong khe tăng? Khi đổi `Source Mode` sang `pulse` và `View Mode` sang `energy`, năng lượng tập trung ở đâu so với đỉnh `Ez`?

---

## 4. Cộng hưởng quỹ đạo (`orbital_resonance`) — khe Kirkwood & Trojan

**Chọn:** `orbital_resonance` (Orbital Resonances), preset `kirkwood` (**Lỗ hổng Kirkwood**, phân bố `r ∈ [1.6, 3.6]`), đặt `Asteroids` = `600`, `Trail Length` = `80`, `Time Scale` = `3.0`.

1. Chạy và quan sát các vành tiểu hành tinh để lại vệt; chú ý **4 vòng cộng hưởng mờ** vẽ sẵn (3:1, 5:2, 7:3, 2:1 tại `r = R_p / k^{2/3}`) và các **dải trống** tương ứng quanh hành tinh cam.
2. Tăng `Planet Mass` từ `0.001` lên `0.005`–`0.01` (bước `0.0005`): lực nhiễu loạn mạnh hơn, các khe mở rộng và nhiều tiểu hành tinh bị tán xạ; theo dõi `Mean Radius`, `Resonant Fraction`, `Escaped Fraction` (tiểu hành tinh văng xa `r > 12` bị đánh dấu và tái sinh tại `r₀`).
3. Chuyển preset sang `trojan` (**Đám mây Trojan**): các tiểu hành tinh tập trung quanh góc `60°` (`π/3`) phía trước hành tinh (`r = R_p(1 + 0.04(u−0.5))`, `θ = π/3 + 0.24(u−0.5)`). Giảm `Planet Mass` xuống `0.0005` rồi tăng lên `0.01` để so sánh độ bám của đám mây L4.
4. Thử preset `plutinos` (**Plutino 3:2**, vành hẹp quanh `r ≈ 3.9`), `inner_belt` (**Vành đai trong**, `r ∈ [1.4, 2.0]`) và `scattered` (**Đĩa tán xạ**, `r ∈ [2.0, 5.5]`). Đổi `Asteroid Spread` (mặc định `0.05`, chỉ áp dụng khi reset) rồi nhấn `R` để thấy độ lệch tâm ban đầu thay đổi.
5. Nhấn (hoặc kéo) chuột lên canvas cách tâm một khoảng: `Planet Orbit Radius` được đặt theo khoảng cách thực từ tâm (hệ tọa độ `±5`, kẹp `1.5–4.0`) và hệ reset. Kéo bán kính hành tinh để dịch các vòng cộng hưởng 2:1, 3:1.

**Quan sát chính:** `Mean Radius` (chỉ số chính, bán kính trung bình của đám tiểu hành tinh), `Resonant Fraction` (tỉ lệ có `k = (R_p/r)^{3/2}` nằm trong `2.0 ± 0.10`, `3.0 ± 0.14` hoặc `1.5 ± 0.10`, tức các cộng hưởng bên trong 2:1, 3:1, 3:2), `Escaped Fraction`, `Steps`.

**Giải thích ngắn:** Bài toán 3 vật thể hạn chế với hành tinh quay tròn đều (`ω = 1/√(R_p³)`) và tiểu hành tinh không khối lượng chịu hấp dẫn Mặt Trời cộng nhiễu loạn trực tiếp/gián tiếp; tích phân leapfrog 4 bước con. Gần cộng hưởng chuyển động trung bình, cú hích lặp lại của hành tinh bơm độ lệch tâm và quét sạch thành khe.

**Câu hỏi:** Khi kéo `Planet Orbit Radius` từ `2.5` lên `3.5`, vòng cộng hưởng 2:1 (`r = R_p/2^{2/3}`) dịch tới bán kính nào? Vì sao `Resonant Fraction` thay đổi khi đổi bán kính hành tinh?

---

## 5. Bất ổn định Rayleigh–Taylor (`rayleigh_taylor`) — bong bóng nấm

**Chọn:** `rayleigh_taylor` (Rayleigh–Taylor Instability), preset `single_mode` (**Bong bóng hình nấm đơn mode**: `atwood = 0.6`, `gravity = 1.0`, `viscosity = 0.02`, `diffusion = 0.005`, `perturbation = 0.05`).

1. Chạy với `View Mode` = `Density` (**Mật độ**): chất nặng màu đỏ (`ρ = 1`) nằm trên, chất nhẹ màu xanh (`ρ = 0`) ở dưới; gợn cosin ban đầu lớn dần thành **ngón nặng rơi xuống** và **bong bóng nhẹ bốc lên**, cuộn thành đầu nấm. Theo dõi `Mixing Fraction` tăng từ `0.000`.
2. Đổi `View Mode` sang `Vorticity` (**Độ xoáy**) để thấy các cặp xoáy đối xứng hai bên ngón và bong bóng; sau đó sang `Speed` (**Tốc độ**) để xem vùng dòng chảy mạnh nhất. Đọc thêm `Interface Thickness` và `Kinetic Energy`.
3. Kéo `Atwood Number` từ `0.1` lên `0.95` (bước `0.05`) rồi nhấn `R`: bất ổn định phát triển nhanh hơn rõ rệt. Tăng `Viscosity` lên `0.2` và `Diffusion` lên `0.05` để thấy chuyển động bị làm mượt và mặt phân cách nhòe nhanh.
4. Chuyển preset `multi_mode` (**Nhiều ngón tay đa mode**, 3 mode cosin), `bubble_spike` (**Bong bóng và Mũi nhọn**, nhiễu Gauss cục bộ), `weak_gravity` (`atwood = 0.2`, `gravity = 0.35`) và `turbulent` (`atwood = 0.75`, `gravity = 1.3`, 8 mode ngẫu nhiên theo `seed`). Ở `turbulent`, đổi `Seed` để có pha nhiễu khác.
5. Đặt `Perturbation = 0.0` (mặt phân cách phẳng) rồi chạy vài bước; nhấn chuột trái hoặc kéo trên canvas để **lật `ρ` và cộng `+4` độ xoáy** trên khối `5×5` (chuột phải cộng `−4`) tại vị trí chọn, quan sát ngón mọc lên đúng chỗ vừa tác động.

**Quan sát chính:** `Mixing Fraction` (chỉ số chính, tỉ lệ ô có `0.2 < ρ < 0.8` trên `96×64`), `Interface Thickness` (số ô trộn trung bình mỗi hàng), `Kinetic Energy` (trung bình `½(u²+v²)` từ hàm dòng `ψ`), `Steps`.

**Giải thích ngắn:** Mô hình Boussinesq hàm dòng–độ xoáy trên lưới `96×64`: giải `∇²ψ = −ω` bằng SOR (12 vòng lặp mỗi bước con), cập nhật `ω` với bình lưu, nhớt `ν` và lực nổi `g·A·∂ρ/∂x`, cập nhật `ρ` với bình lưu ngược dòng và khuếch tán `κ`. Thành bên trượt tự do (`ω = 0`), thành trên/dưới không trượt.

**Câu hỏi:** Vì sao tăng `Atwood Number` hoặc `Gravity` làm `Mixing Fraction` tăng nhanh hơn, còn tăng `Viscosity` lên `0.2` làm chậm tốc độ trộn?

---

## 6. Mạng nơ-ron Izhikevich (`izhikevich_network`) — đều, bùng nổ & đồng bộ

**Chọn:** `izhikevich_network` (Izhikevich Spiking Network), preset `tonic_spiking` (**Phát xung đều**: tỉ lệ hưng phấn `0.8`, dòng vào `6.5`, nhiễu `2.2`, liên kết `0.25`; nơ-ron hưng phấn kiểu RS, ức chế kiểu LTS).

1. Chạy và quan sát lưới `10×10` (cam đồng = hưng phấn, xanh lam = ức chế, lóe vàng khi phát xung) cùng **dải raster 64 cột** bên dưới. Đọc `Firing Rate`, `Sync Index`, `Mean Voltage`.
2. Chuyển preset `synchronized_burst` (**Bùng nổ đồng bộ**: `ratio = 0.85`, `input = 5.0`, `noise = 0.3`, `coupling = 1.5`, kết nối dày `0.5`): cả lưới lóe vàng theo từng đợt, raster hiện các dải dọc đồng loạt, `Sync Index` tăng cao và `Firing Rate` nhảy bậc rõ rệt.
3. Chuyển sang `asynchronous` (**Bất đồng bộ**: `input = 8.0`, `noise = 2.5`, `coupling = 0.1`): phát xung rải rác, raster lấm chấm, `Sync Index` thấp. So sánh thêm `chattering` (**Ríu rít**, kiểu CH `c = −50`, `d = 2`) và `fast_spiking` (**Phát xung nhanh**, kiểu FS `a = 0.1`).
4. Kéo `Synaptic Coupling` từ `0.0` lên `2.0` và `Noise` từ `0.0` lên `5.0` (chạy trên `tonic_spiking`): tăng liên kết + giảm nhiễu đẩy mạng về đồng bộ; tăng nhiễu hoặc bỏ liên kết làm hoạt động bất đồng bộ. Hạ `Input Current` về `0.0` để thấy `Firing Rate` về `0.000`.
5. Nhấn chuột vào một ô nơ-ron trong lưới `10×10` để đặt `v[i] = 30 mV`: ô đó lóe vàng ở bước kế tiếp và xuất hiện trên raster; nếu là nơ-ron hưng phấn, xung truyền kích thích qua các synapse đã kết nối.

**Quan sát chính:** `Firing Rate` (chỉ số chính, tỉ lệ nơ-ron phát xung trong khung hiện tại, 3 chữ số thập phân), `Sync Index` (phương sai của 64 khung `Firing Rate` gần nhất chia `mean·(1−mean)`, kẹp `[0, 1]`), `Mean Voltage` (mV), `Steps`. `Time Scale` nhân số mili-giây mô phỏng mỗi khung (`~16 ms/khung` ở `1.0`); đổi `Excitatory Ratio` hoặc `Seed` sẽ reset và tạo lại mạng.

**Giải thích ngắn:** 100 nơ-ron Izhikevich `v' = 0.04v² + 5v + 140 − u + I(t)`, `u' = a(bv − u)`, phát xung khi `v ≥ 30 mV` thì `v ← c`, `u ← u + d`. Synapse có trọng số ngẫu nhiên theo xác suất kết nối của preset, dòng synapse suy giảm `exp(-0.5/5) ≈ 0.905` mỗi bước con và cộng `coupling × 0.5 × w` khi có xung.

**Câu hỏi:** Vì sao `Sync Index` gần `1` khi cả mạng cùng phát xung theo đợt nhưng gần `0` ở `asynchronous`? Khi hạ `Excitatory Ratio` xuống `0.5` rồi đổi `Seed`, `Mean Voltage` và `Firing Rate` thay đổi thế nào?

---

## 7. Mẹo & lỗi thường gặp

- **`fpu_chain` trông như đứng yên:** kiểm tra `Time Scale` và `Damping`; `localized_packet` dùng `alpha = 0.25`, `beta = 0.05` nên gói sóng lan chậm hơn khi giảm `beta`.
- **`quantum_walk` mất `Norm`:** lưới có biên hở; đặt lại tâm gần giữa bằng cách nhấn chuột vào giữa canvas hoặc nhấn `R`. `Seed` chỉ ảnh hưởng khi `Decoherence > 0`.
- **`maxwell_2d` reset khi đổi `epsilon_obs` / `epsilon_bg`:** đây là hành vi có chủ đích vì lưới `ε` được dựng lại; các tham số còn lại như `frequency`, `source_x` áp dụng trực tiếp.
- **`orbital_resonance` đổi `Asteroid Spread` không thấy tác dụng ngay:** nhấn `R` hoặc chọn lại preset. Nhấn chuột lên canvas cũng reset và đặt lại `Planet Orbit Radius` theo khoảng cách tới tâm.
- **`rayleigh_taylor` cần reset sau `Perturbation`:** thanh trượt này tự gọi reset; các tham số `atwood`, `gravity`, `viscosity`, `diffusion` cập nhật trực tiếp.
- **`izhikevich_network` đổi preset giữ nguyên `Seed` và `Time Scale`:** nếu muốn mạng mới hoàn toàn, đổi `Seed` sau khi chọn preset; click chuột chỉ có tác dụng khi nằm trong lưới `10×10`.

## 8. Tài liệu liên quan

- Chi tiết từng mô phỏng: [fpu_chain](../sims-vi/fpu_chain.md) · [quantum_walk](../sims-vi/quantum_walk.md) · [maxwell_2d](../sims-vi/maxwell_2d.md) · [orbital_resonance](../sims-vi/orbital_resonance.md) · [rayleigh_taylor](../sims-vi/rayleigh_taylor.md) · [izhikevich_network](../sims-vi/izhikevich_network.md)
- Chuyên đề & bài tập: [Chuỗi FPU](../fpu-chain-vi.md) · [Bước đi lượng tử](../quantum-walk-vi.md) · [Bài tập mô phỏng mới](../bai-tap-vi/mo-phong-moi.md)
- Hướng dẫn chung: [Hướng dẫn sử dụng Aether](../huong-dan-vi.md) · [Danh mục vật lý](../danh-muc-vat-ly-vi.md)
