# Giáo án giảng dạy Aether — Hướng dẫn thực hành cho giảng viên

Tài liệu này cung cấp 7 mô-đun bài giảng thực hành (45–60 phút/buổi) sử dụng các mô phỏng trong Aether. Mỗi mô-đun đi kèm mục tiêu học tập, kiến thức tiên quyết, kịch bản mô phỏng/preset cụ thể, câu hỏi dẫn dắt, chỉ số quan sát kỳ vọng, ý tưởng đánh giá và liên kết tới tài liệu hướng dẫn/bài tập.

## Nguyên tắc tổ chức lớp học

- **Chia nhóm 2–3 sinh viên/máy**: Một người điều khiển chuột/bàn phím, một người ghi chép số liệu HUD và vẽ đồ thị nháp, sau đó đổi vai ở thử nghiệm kế tiếp.
- **Chu trình 4 bước (12–15 phút/thử nghiệm)**: (1) Dự đoán hiện tượng trước khi chạy → (2) Mở preset và chạy 10–20 giây → (3) Đọc chỉ số HUD và thay đổi 1 tham số duy nhất → (4) Thảo luận nguyên nhân vật lý và sai số số học.
- **Quy tắc điều khiển chuột**: Nhắc học viên rằng chuột trái thường tác động vật lý (kéo, đẩy, phun hạt, vẽ môi trường), chuột phải thường là công cụ phụ (đẩy lùi trong `boids`/`slime_mold`/`fitzhugh_nagumo`, cắt lò xo trong `cloth`, vẽ điện môi trong `maxwell_2d`), cuộn chuột chỉnh tham số/bán kính cọ nhanh.
- **Ghi lại cấu hình**: Mọi kết luận thí nghiệm cần ghi kèm giá trị tham số (ví dụ `dt`, `ω`, `T`, `F`, `k`) vì một số chỉ số phụ thuộc mạnh vào bước thời gian và điều kiện biên.

---

## Mô-đun 1: Hỗn loạn & Con lắc kép

- **Mục tiêu học tập**: Phân biệt chuyển động tuần hoàn/quasi-tuần hoàn với hỗn loạn xác định; giải thích độ nhạy điều kiện đầu (hiệu ứng cánh bướm) và ước lượng số mũ Lyapunov; nhận biết sai số tích phân RK4.
- **Kiến thức tiên quyết**: Phương trình Lagrange cơ bản, khái niệm không gian pha `(θ, ω)`, năng lượng cơ học `E = T + V`.
- **Mô phỏng & Preset**:
  - Mở `pendulum` (Double Pendulum Chaos) → `near_periodic` (biên độ nhỏ `[0.28, 0.34]`) rồi `classic` (`[2.0, 2.5, 0, 0]`, 1 bóng ma, nhiễu `1e-4`) và `sensitivity` (4 bóng ma, nhiễu `1e-4`).
  - Mở rộng: `lorenz` (`lorenz_classic`: `σ=10, ρ=28, β=8/3`) để so sánh hệ 4D với hấp dẫn lạ 3D.
- **Câu hỏi dẫn dắt**:
  - Ở `near_periodic`, vì sao quỹ đạo gần như lặp lại lúc đầu nhưng rồi lệch dần? Ngưỡng năng lượng nào làm phi tuyến chiếm ưu thế?
  - Với sai lệch ban đầu chỉ `10⁻⁴`, mất bao nhiêu giây để khoảng cách `Max Divergence` đạt `O(1)` m (cỡ chiều dài con lắc)?
  - Trong `lorenz_classic`, vì sao `Divergence` luôn âm trong khi `Lyapunov λ` dương?
- **Quan sát & chỉ số kỳ vọng**:
  - `Total Energy` (J) và `Energy Drift` (%) gần 0 khi `damping = 0` (RK4 với bước `h ≤ 0.004 s`); đặt `damping = 1.0` và `sensitivity_ghosts = 0` thấy `Energy Drift` âm rõ rệt.
  - `Max Divergence` tăng theo hàm mũ từ `~10⁻⁴ m` lên `~10⁻¹ m`; `Lyapunov λ` đạt giá trị dương điển hình (cỡ vài đơn vị `s⁻¹`, bão hòa dần khi khoảng cách chạm `O(l)`).
  - Ở `lorenz_classic`, `Lyapunov λ ≈ 0.9` và `Divergence ≈ -13.67` (tổng `-(σ+1+β)`), khẳng định hệ co thể tích nhưng giãn theo hướng bất ổn định.
- **Ý tưởng đánh giá**: Yêu cầu học viên vẽ đồ thị `ln(d_max / d_0)` theo thời gian từ bảng ghi số liệu, ước lượng độ dốc `λ`, và so sánh kết quả khi kéo thả bob 2 lên gần `θ₂ ≈ π/2` bằng chuột trái.
- **Tài liệu & bài tập**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#4-double-pendulum-chaos-pendulum).

---

## Mô-đun 2: Sóng & Giao thoa

- **Mục tiêu học tập**: Giải thích hiện tượng giao thoa hai khe Young và ảnh hưởng của bước sóng `λ = c / f`; phân biệt điều kiện biên hấp thụ và phản xạ; hiểu tiêu chuẩn ổn định CFL trong sơ đồ sai phân hữu hạn.
- **Kiến thức tiên quyết**: Phương trình sóng 2D, khái niệm pha, tần số, bước sóng và nguyên lý chồng chập.
- **Mô phỏng & Preset**:
  - Mở `wave` → `double_slit` (`c=150, γ=0.22, f=1.4`, biên hấp thụ, hai nguồn đơn sắc).
  - Thử `ripple_tank` (một nguồn, tường phản xạ) và `standing_modes` (biên phản xạ, suy giảm thấp `γ=0.02`).
  - Mở rộng điện từ: `maxwell_2d` → `double_slit` (`ε` thành chắn cao tại `x = 0.55 W`, hai khe `y = GY/2 ± 8`).
- **Câu hỏi dẫn dắt**:
  - Khi tăng `frequency` từ `1.0` lên `3.0 Hz` bằng cuộn chuột, khoảng vân trên màn hình thay đổi thế nào? Có khớp với `λ = c / f` trên HUD không?
  - Chuyển `boundaries` từ `absorbing` sang `reflective` trong `double_slit`: vì sao ảnh giao thoa sạch bị nhiễu?
  - Với `source_mode = plane` (`sonic_boom`), vì sao mặt sóng phẳng lan truyền mà không tạo các vòng tròn đồng tâm?
- **Quan sát & chỉ số kỳ vọng**:
  - `Frequency` (Hz) và `Wavelength` (ô lưới) tỉ lệ nghịch rõ rệt; `Peak |u|` ổn định sau giai đoạn quá độ khi có nguồn liên tục.
  - Trong `standing_modes`, `Wave Energy` dao động nhẹ (hiện tượng phách/beating) do chồng chập các mode riêng.
  - Với `damping = 0` và nguồn `none`, năng lượng gần như bảo toàn cho tới khi sóng chạm biên.
- **Ý tưởng đánh giá**: Cho học viên chụp/ghi lại vị trí các cực đại bậc 0, ±1 ở hai tần số khác nhau và kiểm chứng tỉ số khoảng vân gần đúng với `f₂ / f₁`.
- **Tài liệu & bài tập**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#3-wave-interference-wave).

---

## Mô-đun 3: Nấm nhầy & Tính toán tự nổi

- **Mục tiêu học tập**: Hiểu cơ chế tự tổ chức của `Physarum polycephalum` qua trường dấu vết hóa học và phản hồi dòng chảy; liên hệ với tính toán không tập trung (giải mê cung bằng mạng ống Tero–Nakagaki) và hành vi đàn (`boids`).
- **Kiến thức tiên quyết**: Quy tắc cục bộ → hành vi toàn cục (emergence), khái niệm entropy hướng, luật dòng chảy Kirchhoff/Poiseuille cơ bản.
- **Mô phỏng & Preset**:
  - Mở `slime_mold` (Slime Mold / Physarum) → `foraging_network` (chế độ `foraging`, 3.500 tác tử) và `maze` (chế độ `maze` — mạng dẫn truyền Tero–Nakagaki tìm đường ngắn nhất).
  - Thử `shuttle` (dòng chảy nhịp nhàng `streaming`) và `habituation` (ghi nhớ & thích nghi).
  - Mở rộng đối chứng: `boids` → `murmuration` và `vortex` (đọc `Order φ`).
- **Câu hỏi dẫn dắt**:
  - Trong `slime_mold` chế độ `foraging`, tham số `decay` (phân rã) và `diffusion` (khuếch tán) ảnh hưởng thế nào đến việc mạng ống giữ lại đường tối ưu?
  - Trong `maze`, vì sao độ dẫn `D` tăng phi tuyến theo `|Q|^γ` (`flow_gamma ≈ 1.8`) giúp loại bỏ nhánh thừa nhưng giữ lại đường ngắn nhất?
  - So sánh `slime_mold` (tác tử cục bộ + trường hóa chất) với `boids` (điều hướng Reynolds): điểm tương đồng và khác biệt về chỉ số trật tự là gì?
- **Quan sát & chỉ số kỳ vọng**:
  - Ở `foraging_network`, `Total Trail Mass` tăng nhanh rồi bão hòa khi mạng ống tối ưu hình thành; `Heading Entropy` giảm khi bầy đồng bộ hóa theo hướng nguồn thức ăn.
  - Ở `maze`, `path_length` tiến dần tới `shortest` (đường ngắn nhất) và `active_veins` giảm do cắt tỉa ống thừa.
  - Ở `boids` `murmuration`, `Order φ` tăng cao khi `alignment > 0`; đặt `alignment = 0` làm `Order φ` sụt mạnh.
- **Ý tưởng đánh giá**: Yêu cầu nhóm ghi lại đường cong `active_veins` / `path_length` theo thời gian trong `maze` và giải thích vì sao nấm nhầy không cần bản đồ toàn cục.
- **Tài liệu & bài tập**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#13-boids-flocking-boids), [simulations-extended.md](simulations-extended.md#7-physarum-slime-mold-physarum).

---

## Mô-đun 4: Vật lý thống kê & Mô hình Ising

- **Mục tiêu học tập**: Hiểu chuyển pha trật tự–hỗn loạn bậc hai ở nhiệt độ tới hạn `T_c ≈ 2.269 J/k_B`; nhận biết tường miền (domain walls), hiện tượng coarsening sau làm nguội nhanh (quench) và biến động tới hạn.
- **Kiến thức tiên quyết**: Mô hình Ising 2D trên mạng vuông, phân bố Boltzmann `exp(-ΔE / T)`, thuật toán Metropolis.
- **Mô phỏng & Preset**:
  - Mở `ising` → `ferromagnetic` (`T=1.2, H=0.05`, `|m| ≈ 1`) → `critical` (`T=2.269, H=0`) → `paramagnetic` (`T=4.5, H=0`).
  - Thử `domain_wall` (`T=1.5`, nửa trái `+1`/nửa phải `-1`) và `nucleation` (`T=2.0, H=0.35`).
  - Mở rộng: `ising_3d` (mạng lập phương `10×10×10`) hoặc `sandpile` (`random_rain`) để so sánh thống kê tới hạn/tự tổ chức tới hạn.
- **Câu hỏi dẫn dắt**:
  - Dùng cuộn chuột tăng `temperature` từ `1.2` lên `3.5`: tại vùng nào `|Magnetization|` rơi mạnh nhất và `Domain walls` bùng nổ?
  - Tại `T = 2.269` (preset `critical`), vì sao `|Magnetization|` dao động lớn quanh 0 thay vì ổn định?
  - Trong `nucleation` hoặc khi áp `field > 0`, vì sao biên giới miền trôi theo một chiều?
- **Quan sát & chỉ số kỳ vọng**:
  - Pha trật tự (`T < T_c`): `|Magnetization|` cao (`≈ 0.9–1.0`), `Energy / spin` thấp, `Domain walls` rất nhỏ.
  - Điểm tới hạn (`T ≈ 2.269`): cụm thăng giáng mạnh theo luật lũy thừa, `|Magnetization|` dao động mạnh.
  - Pha thuận từ (`T = 4.5`): `|Magnetization| ≈ 0` (`~1/√N`), `Domain walls ≈ 50%`.
- **Ý tưởng đánh giá**: Cho học viên lập bảng 5 điểm `T` (1.0, 1.5, 2.0, 2.27, 3.5, 4.5) với `|Magnetization|` và `Domain walls` trung bình, vẽ đường cong `|m|(T)` và xác định `T_c` thực nghiệm.
- **Tài liệu & bài tập**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#10-ising-model-ising).

---

## Mô-đun 5: Bất ổn định chất lưu

- **Mục tiêu học tập**: Nhận diện các bất ổn định thủy động lực kinh điển: xoáy von Kármán, bất ổn định Kelvin–Helmholtz, Rayleigh–Taylor và Rayleigh–Bénard; liên hệ số Reynolds `Re` với chuyển tiếp dòng chảy và hiện tượng trộn.
- **Kiến thức tiên quyết**: Phương trình Navier–Stokes/Boussinesq, độ nhớt động học `ν`, số Reynolds và lực nổi (buoyancy).
- **Mô phỏng & Preset**:
  - Mở `fluid` (Lattice Boltzmann D2Q9) → `karman` (vật cản tròn, `ω=1.72`, chế độ xem `curl`) → `plume` (cột nhiệt nổi) → `jet` (lớp trượt) → `dam_break`.
  - So sánh bất ổn định chuyên biệt: `kelvin_helmholtz` (xoáy điểm 2D) và `rayleigh_taylor` (`single_mode` vs `multi_mode`).
- **Câu hỏi dẫn dắt**:
  - Trong `karman`, giảm `ω` từ `1.90` xuống `0.60`: ở ngưỡng nào `Re` đủ thấp để dòng chảy chuyển từ tách xoáy sang ổn định?
  - Trong `rayleigh_taylor`, tăng `atwood` từ `0.1` lên `0.95` làm tốc độ tăng `Mixing Fraction` thay đổi thế nào?
  - So sánh `single_mode` và `multi_mode` ở `rayleigh_taylor`: bước sóng nhiễu ban đầu quyết định số ngón tay nổi lên ra sao?
- **Quan sát & chỉ số kỳ vọng**:
  - `fluid`: `Viscosity ν = (1/ω - 0.5)/3` tăng khi `ω` giảm; `Re ≈ 0.1·ny/ν` giảm tương ứng; `Max Speed` giữ thấp nhờ giới hạn Mach.
  - `rayleigh_taylor`: `Mixing Fraction` (tỉ lệ ô `0.2 < ρ < 0.8`) tăng nhanh theo `g·A`, chậm lại khi tăng `viscosity` hoặc `diffusion`.
  - `kelvin_helmholtz`: `Enstrophy` tăng khi các lớp trượt cuộn thành chuỗi xoáy.
- **Ý tưởng đánh giá**: Vẽ đồ thị `Re` theo `ω` trong `fluid` (`karman`) và ghép với ảnh chụp chế độ `curl` tại 3 mức `ω` để giải thích ngưỡng mất ổn định.
- **Tài liệu & bài tập**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#2-lattice-boltzmann-fluid-fluid), [simulations.md](simulations.md#18-rayleightaylor-instability-rayleigh_taylor).

---

## Mô-đun 6: Cơ học quỹ đạo

- **Mục tiêu học tập**: Kiểm chứng định luật Kepler và bảo toàn năng lượng trong tích phân symplectic; hiểu bài toán 3 vật thể (quỹ đạo hình số 8, bài toán Burrau 3-4-5); nắm bắt cộng hưởng quỹ đạo và khe Kirkwood / điểm Lagrange `L4–L5`.
- **Kiến thức tiên quyết**: Định luật vạn vật hấp dẫn, năng lượng cơ học của hệ N vật, khái niệm cộng hưởng tỉ số tần số.
- **Mô phỏng & Preset**:
  - Mở `nbody` → `figure_eight` (quỹ đạo Chenciner–Montgomery) và `solar_system`; thử thay đổi `gravity` hoặc `theta`.
  - Mở `three_body` → `burrau` (bài toán Pytago `3-4-5` khối lượng đứng yên) để thấy tán xạ hỗn loạn và văng vật thể.
  - Mở `orbital_resonance` → `kirkwood` (khe cộng hưởng) và `trojan` (đám mây Trojan quanh `L4`).
- **Câu hỏi dẫn dắt**:
  - Trong `nbody` `figure_eight`, nếu tăng `dt` lên `0.02` hoặc giảm `softening` xuống `0.01`, `Energy Drift` và quỹ đạo biến dạng thế nào? Vì sao?
  - Trong `solar_system`, giảm `Gravity G` từ `1.0` xuống `0.9` làm các hành tinh (khởi tạo cho `G=1.0`) chuyển sang quỹ đạo lệch tâm hay thoát ra vô cực?
  - Trong `orbital_resonance` `kirkwood`, tăng `planet_mass` từ `0.0005` lên `0.01` làm độ rộng khe cộng hưởng thay đổi thế nào?
- **Quan sát & chỉ số kỳ vọng**:
  - `nbody`: bước nhảy leapfrog giữ `Energy Drift` nhỏ (`< 2%` trên `figure_eight` khi `dt` đủ mịn); khi `theta` tăng lên `1.0`, sai số xấp xỉ Barnes–Hut làm `Energy Drift` lớn hơn.
  - `three_body`: chỉ số `Energy = E / |E_0|` duy trì ổn định quanh `1.0` kể cả lúc một vật bị văng ra ngoài.
  - `orbital_resonance`: `Resonant Fraction` phản ánh tỉ lệ tiểu hành tinh nằm gần cộng hưởng 2:1, 3:1, 3:2; `Mean Radius` biến đổi khi khe cộng hưởng mở rộng.
- **Ý tưởng đánh giá**: Yêu cầu học viên đo `Energy Drift` tại 3 cặp `(dt, softening)` trên `figure_eight`, và giải thích bằng văn bản sự đánh đổi giữa độ chính xác năng lượng và tốc độ mô phỏng.
- **Tài liệu & bài tập**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#1-n-body-gravity-nbody), [simulations.md](simulations.md#20-orbital-resonances-orbital_resonance).

---

## Mô-đun 7: Bước sóng lượng tử & Chuỗi FPU

- **Mục tiêu học tập**: Phân biệt lan truyền ballistic (`σ ∝ t`) của bước lượng tử rời rạc với khuếch tán cổ điển (`σ ∝ √t`) và vai trò của mất kết hợp (decoherence); hiểu nghịch lý Fermi–Pasta–Ulam–Tsingou (FPU) về sự lan truyền mode và tái hiện (recurrence).
- **Kiến thức tiên quyết**: Vector trạng thái lượng tử 2 thành phần (coin–shift), chuỗi lò xo phi tuyến bậc hai/bậc bốn, phổ Fourier mode chuẩn.
- **Mô phỏng & Preset**:
  - Mở `quantum_walk` → `hadamard_ballistic` (`coin_angle = π/4`, `decoherence = 0`) → `decoherent` (`decoherence > 0`) và `grover_coin`.
  - Mở `fpu_chain` → `recurrence` (chuỗi 128 khối lượng, `α/β` nhỏ) → `beta_chain` và `localized_packet`.
  - Mở rộng sóng lượng tử liên tục: `quantum` → `double_slit` và `barrier` (hiệu ứng xuyên hầm).
- **Câu hỏi dẫn dắt**:
  - Trong `quantum_walk`, vì sao độ rộng `Spread (σ)` của `hadamard_ballistic` tăng tuyến tính theo số bước trong khi `decoherent` tăng chậm hơn theo `√t`?
  - Trong `fpu_chain` `recurrence`, vì sao năng lượng ban đầu dồn vào một mode lại lan ra nhiều mode rồi quay lại gần trạng thái đầu sau một chu kỳ hữu hạn?
  - Trong `quantum` `barrier`, khi `⟨H⟩ < V₀`, vì sao một phần xác suất vẫn truyền qua được bức rào?
- **Quan sát & chỉ số kỳ vọng**:
  - `quantum_walk`: `Spread (σ)` tăng gần tuyến tính ở `hadamard_ballistic`; tăng `decoherence` làm đường bao hai đỉnh biên mờ đi và tiến về phân bố Gauss khuếch tán.
  - `fpu_chain`: chỉ số `Recurrence` tăng trở lại gần `1.0` sau chu kỳ hồi phục ở `recurrence`/`alpha_chain`; tăng `beta` lớn làm năng lượng phân tán mạnh hơn (nhiệt hóa).
  - `quantum`: `Norm ⟨ψ|ψ⟩` bảo toàn `≈ 1.0` (trừ khi dùng chuột tiêm gói); ở `barrier`, có cả gói phản xạ và gói truyền qua.
- **Ý tưởng đánh giá**: So sánh đồ thị `σ(t)` (hoặc đỉnh phân bố) giữa `hadamard_ballistic` và `decoherent`; với `fpu_chain`, ghi lại thời điểm `Recurrence` đạt cực đại đầu tiên và đối chiếu khi thay đổi `α`.
- **Tài liệu & bài tập**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#9-quantum-wave-packet-quantum), [simulations.md](simulations.md#quick-comparison-table).

---

## Bảng tổng hợp thời lượng & thang đánh giá

| Mô-đun | Chủ đề chính | Mô phỏng trọng tâm | Thời lượng gợi ý | Chỉ số đánh giá chính |
|---|---|---|---|---|
| 1 | Hỗn loạn & Con lắc kép | `pendulum`, `lorenz` | 45–60 phút | `Max Divergence`, `Lyapunov λ` |
| 2 | Sóng & Giao thoa | `wave`, `maxwell_2d` | 45 phút | `Wavelength`, `Wave Energy` |
| 3 | Nấm nhầy & Tự nổi | `slime_mold`, `boids` | 45–60 phút | `active_veins`, `Order φ` |
| 4 | Vật lý thống kê & Ising | `ising`, `ising_3d` | 45–60 phút | `|Magnetization|`, `Domain walls` |
| 5 | Bất ổn định chất lưu | `fluid`, `rayleigh_taylor`, `kelvin_helmholtz` | 60 phút | `Re`, `Mixing Fraction` |
| 6 | Cơ học quỹ đạo | `nbody`, `three_body`, `orbital_resonance` | 60 phút | `Energy Drift`, `Resonant Fraction` |
| 7 | Lượng tử & Chuỗi FPU | `quantum_walk`, `fpu_chain`, `quantum` | 60 phút | `Spread (σ)`, `Recurrence` |

**Gợi ý rubric đánh giá (4 mức)**: (1) *Đạt*: mở đúng preset, đọc đúng các chỉ số HUD; (2) *Khá*: thay đổi 1 tham số và mô tả đúng xu hướng định tính; (3) *Tốt*: liên hệ xu hướng với phương trình/định luật và ghi số liệu nhất quán; (4) *Xuất sắc*: thiết kế thử nghiệm đối chứng để kiểm tra giả thuyết và phân tích cả nguồn sai số số học (bước `dt`, lưới, điều kiện biên).

## Liên kết tài liệu liên quan

- Hướng dẫn thao tác & bài thực hành từng bước: [tutorials-vi.md](tutorials-vi.md)
- Bộ bài tập củng cố và mở rộng: [bai-tap-vi.md](bai-tap-vi.md)
- Tham chiếu phương trình, tham số và preset đầy đủ: [simulations.md](simulations.md) và [simulations-extended.md](simulations-extended.md)
