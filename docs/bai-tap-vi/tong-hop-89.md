# Tổng hợp ôn tập 20 bài — 89 mô phỏng Aether

Bộ 20 câu hỏi ôn tập tổng hợp trải đều các lĩnh vực trong Aether (cơ học, hỗn loạn, sóng, lượng tử, chất lưu, điện từ, thiên văn, thống kê, sinh học, toán vật lý), tập trung vào 7 mô phỏng mới nhất: `fpu_chain`, `quantum_walk`, `maxwell_2d`, `orbital_resonance`, `rayleigh_taylor`, `izhikevich_network` và `slime_mold`. Mỗi câu đi kèm gợi ý thao tác trên preset/thanh trượt/chỉ số HUD và đáp án chuẩn ở phần cuối.

## Bảng phân bổ nhanh

| Nhóm | Lĩnh vực | Câu | Mô phỏng chính | Mức độ |
|---|---|---|---|---|
| A | Cơ học & hỗn loạn | 1–4 | `fpu_chain`, `pendulum`, `cloth`, `lorenz`, `fractal` | Khái niệm + Vận dụng |
| A | Sóng & tĩnh điện | 5 | `wave` | Vận dụng |
| B | Lượng tử | 6–8 | `quantum`, `quantum_walk` | Khái niệm + Vận dụng |
| B | Chất lưu | 9–10 | `fluid`, `rayleigh_taylor` | Vận dụng |
| B | Điện từ | 11–12 | `plasma`, `maxwell_2d` | Vận dụng + Tổng hợp |
| C | Thiên văn & thống kê | 13–15 | `nbody`, `orbital_resonance`, `ising`, `sandpile` | Tổng hợp |
| C | Thần kinh & sinh học | 16–18 | `izhikevich_network`, `slime_mold` | Vận dụng + Tổng hợp |
| C | Hệ phức hợp & bảo toàn | 19–20 | `reaction`, `boids`, `slime_mold`, đa mô phỏng | Tổng hợp |

---

## Phần I — Câu hỏi ôn tập

### A. Cơ học, sóng và hỗn loạn

1. **Cơ học / `fpu_chain` (Khái niệm):** Trình bày nghịch lý Fermi–Pasta–Ulam và hiện tượng tái hồi (Fermi recurrence). Trong preset `recurrence` (α = 0.25, β = 0.15), vì sao năng lượng ban đầu tập trung ở một mode nhưng sau đó quay lại gần trạng thái đầu?
   - *Gợi ý:* Theo dõi `Recurrence` (khởi đầu 1.000), `Mode Energy Spread` (trên 32 mode) và `Energy Drift`.

2. **Cơ học / `pendulum`, `cloth` (Tổng hợp):** So sánh bảo toàn năng lượng giữa tích phân symplectic (leapfrog/Verlet) và RK4. Liên hệ với `pendulum` (`classic`, 1 ghost lệch 10⁻⁴) và `cloth` (`stiff_sheet`, `tear_strength = 2.2`).
   - *Gợi ý:* Quan sát `Energy Drift`, `Max Divergence`, `Lyapunov λ` ở `pendulum`; `Springs` và `Kinetic E` khi kéo/rách vải ở `cloth`.

3. **Hỗn loạn / `lorenz` (Vận dụng):** Phân biệt attractor `lorenz_classic` (σ = 10, ρ = 28, β = 8/3) với `rossler_spiral` (a = 0.2, c = 5.7, b = 0.2) và `thomas_cyclone` (b = 0.208186). Vì sao `Divergence` âm ở Lorenz/Thomas nhưng `Lyapunov λ` vẫn dương?
   - *Gợi ý:* Xem `Position`, `Speed |v|`, `Divergence` và `Lyapunov λ` (tích lũy bằng phương trình biến phân).

4. **Fractal / `fractal` (Khái niệm + Vận dụng):** Vì sao tập Mandelbrot đối xứng qua trục thực còn `burning_ship` bất đối xứng trên–dưới? Trong preset `seahorse_valley` (center `(-0.745, 0.11)`, zoom `25`, `max_iter = 280`), khi tăng `max_iter` lên 400 thì `Interior` thay đổi ra sao?
   - *Gợi ý:* Đối chiếu công thức `z² + c` với `(|Re z| + i|Im z|)² + c`; quan sát chỉ số `Interior %` và `Mean Escape`.

5. **Sóng / `wave` (Vận dụng):** Ở preset `double_slit` (c = 150, γ = 0.22, f = 1.4), hãy tính bước sóng `λ = c / f` và giải thích tác động khi đổi `boundary` từ `absorbing` sang `reflective`.
   - *Gợi ý:* Quan sát `Wavelength`, `Wave Energy` và `Peak |u|`; nhớ điều kiện con `c·dt_sub ≤ 0.45` (thấp hơn ngưỡng lý thuyết `1/√2 ≈ 0.707`).

### B. Lượng tử, chất lưu và điện từ

6. **Lượng tử / `quantum` (Vận dụng):** Trong preset `free_packet` (ħ = 0.5, m = 1.0, k = (3.0, 0.6)), tính vận tốc nhóm `v_x = ħk_x/m`. Trong `barrier` (V₀ = 3, k_x = 3.2), vì sao vẫn có sóng truyền qua khi `⟨H⟩ < V₀`?
   - *Gợi ý:* Theo dõi `Centroid`, `Width σ`, `Norm ⟨ψ|ψ⟩` và `Energy ⟨H⟩` với bộ giải Strang split-step Fourier.

7. **Bước đi lượng tử / `quantum_walk` (Khái niệm + Vận dụng):** Vì sao `Spread (σ)` lan truyền ballistic (`~t`) thay vì khuếch tán cổ điển (`√t`)? So sánh `hadamard_ballistic` (θ = π/4) với `decoherent` (decoherence = 0.15) và `Localized (Zeno-like)` (θ = 0.001) sau ~80 bước.
   - *Gợi ý:* Quan sát `Spread (σ)`, `Norm`, đường tham chiếu cổ điển `σ_c = √(σ₀² + t)` và `View = Phase`.

8. **Lượng tử / `quantum` (Khái niệm):** Ở preset `vortex_pair` với `Field View = phase`, các dải xoắn ốc màu quanh mỗi lõi thể hiện gì? Vì sao `Norm ⟨ψ|ψ⟩` vượt quá 1.0 khi nhấp chuột vào màn hình?
   - *Gợi ý:* Quan sát số vòng pha `±2π` quanh hai lõi ngược chiều; kiểm tra `Norm ⟨ψ|ψ⟩` sau thao tác chuột trái.

9. **Chất lưu / `fluid` (Vận dụng):** Từ `ω = 1.72` ở preset `karman`, hãy tính độ nhớt `ν = (1/ω − 0.5)/3` và giải thích vì sao giảm `ω` xuống `0.6` làm tắt nhả xoáy Kármán.
   - *Gợi ý:* Đối chiếu `Viscosity ν`, `Reynolds Re = 0.1·ny/ν`, `Mean Speed`; thử tắt `Obstacle / Barrier`.

10. **Chất lưu / `rayleigh_taylor` (Vận dụng):** Trên lưới 96×64, so sánh `single_mode` (A = 0.6, g = 1.0, ν = 0.02, κ = 0.005) với `weak_gravity` (A = 0.2, g = 0.35, ν = 0.03). Tính `g_eff = g·A` cho cả hai và dự đoán tốc độ tăng `Mixing Fraction`.
    - *Gợi ý:* Quan sát `Mixing Fraction` (tỉ lệ ô có `0.2 < ρ < 0.8`) và `View = Vorticity`; thử tăng `atwood` lên 0.95.

11. **Điện từ / `plasma` (Vận dụng):** Trong `exb` (B = 1.0, E = 0.6, q/m = 1.0), tính `ω_c`, `v_d = E/B` và giải thích vì sao đổi dấu `q/m = -1.0` làm đảo chiều quay cyclotron nhưng chiều trôi `E×B` không đổi.
    - *Gợi ý:* Theo dõi `Cyclotron ω_c`, `Cyclotron r_c`, `Avg Speed`, `Mean Kinetic E`; đối chiếu `coulomb` (q/m = -1.0, E = 1.0).

12. **Điện từ / `maxwell_2d` (Vận dụng + Tổng hợp):** Giải thích lưới Yee TMz 128×96 (`c = 0.5`, `h ≤ 0.4`) thỏa điều kiện Courant `c·h ≤ 1/√2 ≈ 0.707`. Vì sao tăng `epsilon_obs` trong `lens` làm sóng chậm pha và hội tụ, còn `cavity` chỉ cộng hưởng mạnh ở một số `frequency`?
    - *Gợi ý:* Quan sát `Field Energy` (trung bình `Ez²`), `Max |Ez|`, `View = Ez/Hy/Energy`; quét tần số 8–30.

### C. Thiên văn, thống kê, mạng và sinh học

13. **Thiên văn / `nbody`, `orbital_resonance` (Tổng hợp):** So sánh chiến lược tính lực giữa `nbody` (`figure_eight`, Barnes–Hut θ = 0.55) và `orbital_resonance` (`kirkwood`, `trojan`, `plutinos`). Vì sao `trojan` tụ quanh L4/L5 (`±60°`) và khi tăng `planet_mass` từ 0.001 lên 0.01 thì `Resonant Fraction` / `Escaped Fraction` thay đổi ra sao?
    - *Gợi ý:* Ở `nbody` thử `theta = 0.1` vs `1.0`; ở `orbital_resonance` theo dõi `Mean Radius`, `Resonant Fraction` với `planet_radius = 2.5`, `asteroids = 300`.

14. **Thống kê / `ising` (Khái niệm + Vận dụng):** Vì sao nhiệt độ tới hạn `T_c = 2J / ln(1 + √2) ≈ 2.269 J/k_B` (với J = 1, H = 0)? Phân biệt cập nhật `checkerboard` và `random`, và dự đoán `|Magnetization|` khi quench từ `paramagnetic` (T = 4.5) xuống T = 0.5.
    - *Gợi ý:* So sánh `ferromagnetic` (T = 1.2), `critical` (T = 2.269) và `paramagnetic` (T = 4.5); theo dõi `Domain walls`.

15. **Tự tổ chức / `sandpile` (Khái niệm):** Vì sao đống cát Abelian được gọi là "abelian" và hệ thức bảo toàn đúng trên biên mở là `grains_added = sum(grid) + lost_grains` (không phải `+ 4·topples`)?
    - *Gợi ý:* Chạy `central_point` và `random_rain` (xem `Last Avalanche`, `Mean Avalanche`); bật `Pattern Mode = topples`.

16. **Mạng thần kinh / `izhikevich_network` (Vận dụng):** So sánh `Sync Index` và `Firing Rate` giữa `synchronized_burst` (coupling 1.5, tỉ lệ kích thích 0.85), `asynchronous` (coupling 0.1, noise 2.5) và `fast_spiking`. Click vào một nơ-ron trong lưới 10×10 làm gì?
    - *Gợi ý:* `Sync Index = var / (mean·(1 − mean))` trên cửa sổ 64 bước; nhấp chuột đặt `v = 30`.

17. **Sinh học / `slime_mold` (Vận dụng):** Nêu 4 chế độ `behavior_mode` và 5 preset chính của `slime_mold`. Tính `sense = trail·(1 + 2·food) − 3·repel·(1 − 0.9·hab)` khi `trail = 1.2, food = 0.8, repel = 0, hab = 0`; vì sao ở `chemotaxis` (`sensor_offset = 9`) tác nhân vượt tường `repel` 6 cột dễ hơn khi giảm `sensor_offset ≤ 6`?
    - *Gợi ý:* Đối chiếu `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`; tường `repel` nằm ở `gx ∈ [77, 82]`.

18. **Mạng nấm nhầy / `slime_mold` (Vận dụng + Tổng hợp):** Trong `maze` (`flow_gamma = 1.8, mortality = 0.35`), giải thích vì sao `γ > 1` tạo *pruning* mạnh làm giảm `Active Veins`. Trong `shuttle` (`streaming`), vì sao `Flow Reversal` đổi dấu qua các bước và `Sync Order` tiến gần 1?
    - *Gợi ý:* Theo dõi `Active Veins`, `Path Length`, `Mean Flow`; ở `shuttle` xem `Flow Reversal = clamp(h_net/h_abs, -1, 1)` và đồng bộ Kuramoto.

19. **Hệ phức hợp / `reaction`, `boids`, `slime_mold` (Tổng hợp):** So sánh cơ chế tự tổ chức của ba hệ: Gray–Scott (`coral`/`maze`/`spots`), Boids (`murmuration`, `Order φ`) và vết kiếm ăn `slime_mold` (`foraging_network`). Vai trò của khuếch tán, tầm nhìn và phản hồi vết là gì?
    - *Gợi ý:* Ở `reaction` thử đổi nhẹ `Kill k` từ `spots` (0.062) sang `maze` (0.057); ở `boids` đặt `alignment = 0` và so sánh `wrap` bật/tắt.

20. **Tổng hợp — Bảo toàn năng lượng & đơn vị trong bộ giải (Synthesis):** Đối chiếu sai số bảo toàn giữa `nbody` (leapfrog), `fpu_chain` (velocity-Verlet, bước con ≤ 0.015), `quantum` (Strang split-step, Norm lệch < 10⁻⁴), `maxwell_2d` (Yee FDTD) và `plasma` (Boris). Phân biệt khi nào năng lượng giảm có chủ đích so với khi nào là sai số rời rạc hóa.
    - *Gợi ý:* So sánh `Energy Drift` khi tăng `dt` hoặc `Time Scale` ở `nbody`/`fpu_chain` với khi bật `damping > 0` ở `fpu_chain`/`pendulum`.

---

## Phần II — Đáp án và gợi ý chấm

### Nhóm A (Câu 1–5)

**Câu 1 — FPU & recurrence:** Nghịch lý FPU cho thấy hệ phi tuyến yếu không nhiệt hóa đều ngay mà năng lượng dao động giữa các mode rồi tái hồi. Ở `recurrence`, ban đầu `Recurrence = 1.000`, `Mode Energy Spread ≈ 0`; tương tác α/β phi tuyến yếu lan năng lượng sang các mode khác làm spread tăng và `Recurrence` giảm, rồi trạng thái gần như tuần hoàn khiến năng lượng quay lại mode đầu (`Recurrence` tăng lại). Velocity-Verlet giữ `Energy Drift` nhỏ (< 2%).

**Câu 2 — Symplectic vs RK4:** Bộ tích phân symplectic (leapfrog/Verlet) bảo toàn cấu trúc Hamilton nên sai số năng lượng dao động biên độ giới hạn, không trôi lũy tích; RK4 chính xác cao cục bộ nhưng không symplectic nên năng lượng có thể trôi chậm theo thời gian. `pendulum` (`classic`, 1 ghost lệch 10⁻⁴) dùng RK4 bước con ≤ 0.004 s để giữ trôi nhỏ nhưng vẫn cho thấy `Max Divergence` tăng theo hàm mũ (`Lyapunov λ > 0`). `cloth` dùng Verlet + Gauss–Seidel (bước con ≤ 0.006 s); ở `stiff_sheet` (`tear_strength = 2.2`, 10 vòng lặp), kéo mạnh hoặc chuột phải làm đứt các lò xo nên số `Springs` active giảm và `Kinetic E` tán xạ.

**Câu 3 — Strange attractors:** Hệ Lorenz và Thomas có `Divergence = div(F) < 0` (thể tích pha co lại, hệ tiêu tán) nhưng vẫn hỗn loạn vì co theo hướng ngang và giãn theo hướng dọc (tạo mặt gấp 2D). `lorenz_classic` có hai cánh đối xứng, `rossler_spiral` một cuộn xoắn với gai z, `thomas_cyclone` đối xứng tuần hoàn sin. `Lyapunov λ > 0` đo tốc độ giãn ly theo thời gian của vector tiếp tuyến tái chuẩn hóa mỗi bước.

**Câu 4 — Fractal:** `z² + c` có hệ số thực nên bất biến dưới liên hợp phức `z → z̄` (đối xứng qua trục thực), còn `burning_ship` lấy `|Re|, |Im|` phá vỡ tính giải tích nên mất đối xứng trên–dưới. Ở `seahorse_valley` (zoom 25, `max_iter = 280`), tăng `max_iter` lên 400 khiến nhiều pixel gần biên có đủ thời gian thoát nên `Interior %` giảm và `Mean Escape` tăng.

**Câu 5 — Sóng 2D:** `λ = c / f = 150 / 1.4 ≈ 107.1` ô lưới (đơn vị mô phỏng). Bước con `c·dt_sub ≤ 0.45` đảm bảo ổn định chặt hơn ngưỡng CFL lý thuyết `1/√2 ≈ 0.707`. Đổi `absorbing` sang `reflective` thay lớp hấp thụ xốp (`u *= 0.94`) bằng biên Neumann phản xạ, nên sóng dội ngược giao thoa với nguồn chính làm vân nhiễu loạn và `Wave Energy` dao động mạnh hơn.

### Nhóm B (Câu 6–12)

**Câu 6 — Quantum:** `v_x = ħk_x/m = 0.5 × 3.0 / 1.0 = 1.5` đơn vị mô phỏng (khớp tốc độ dịch `Centroid`), đồng thời `Width σ` loang dần do tán sắc. Ở `barrier`, xuyên hầm lượng tử xảy ra vì hàm sóng là gói phổ rộng năng lượng (không phải trạng thái năng lượng đơn trị) nên phần phổ trên `V₀` truyền qua rào, cộng thêm đuôi hàm sóng suy giảm theo hàm mũ trong vùng cấm; Strang split-step giữ `Norm ≈ 1` với sai lệch < 10⁻⁴.

**Câu 7 — Quantum walk:** Đồng tiền lượng tử tạo chồng chập pha có tương canh giữa các đường đi, dẫn tới giao thoa xây dựng ở rìa sóng và lan truyền ballistic (`Spread σ` tăng tuyến tính theo số bước, > 5 sau 80 bước với Hadamard θ = π/4) so với `√t` của random walk cổ điển. `decoherent` (0.15) phá pha mỗi vị trí (góc ngẫu nhiên ∝ 2.5π·decoherence) nên kéo spread xuống dưới 75% ballistic; `Localized` (θ = 0.001) gần như giữ nguyên đồng tiền nên σ rất nhỏ và `Peak Probability` cao.

**Câu 8 — Vortex & Norm:** Mỗi lõi xoáy là điểm kỳ dị pha với số vòng pha `±2π` (một chiều thuận, một chiều nghịch), nên `Field View = phase` hiện xoáy màu ngược nhau và cặp dipole quay rồi triệt tiêu. Click chuột cộng thêm gói Gauss (`σ = 0.45, k_x = 2.0`) vào `ψ` mà không chuẩn hóa lại nên `Norm ⟨ψ|ψ⟩` tăng trên 1.0 cho đến khi Reset.

**Câu 9 — LBM:** Với `ω = 1.72`: `ν = (1/1.72 − 0.5)/3 ≈ (0.5814 − 0.5)/3 ≈ 0.0271`; `Re = 0.1·ny/ν` tăng cao nên hình thành đường trượt xoáy Kármán. Giảm `ω` xuống `0.6` làm `ν = (1/0.6 − 0.5)/3 ≈ 0.389`, `Re` giảm mạnh, độ nhớt khuếch tán xung lượng nên dòng chảy trở nên ổn định (tắt nhả xoáy); tắt `barrier` loại bỏ vật cản nên không còn wake.

**Câu 10 — Rayleigh–Taylor:** `single_mode`: `g_eff = 1.0 × 0.6 = 0.6`; `weak_gravity`: `g_eff = 0.35 × 0.2 = 0.07` (nhỏ hơn ~8.6 lần). Lực nổi tỉ lệ với `g·A` trong phương trình xoáy nên `single_mode` phát triển nấm và ngón tay nhanh, `Mixing Fraction` tăng vượt trội; `weak_gravity` phát triển chậm và trộn ít. Tăng `atwood` lên 0.95 khuếch đại `g_eff` và làm ngón tay sắc hơn.

**Câu 11 — Plasma:** `ω_c = |q/m|·B = 1.0 rad/s`; `v_d = E/B = 0.6` theo phương `+y` (với `E` theo `+x`, `B` theo `+z`), độc lập với dấu `q/m` vì lực điện và lực từ đổi vai trò khi đảo dấu điện tích. Đổi `q/m = -1.0` chỉ đảo chiều quay cyclotron (`r_c = v/(|q/m|B)`), không đổi chiều trôi `E×B`; bộ đẩy Boris giữ động năng gần như chính xác khi `E = 0`.

**Câu 12 — Maxwell 2D:** FDTD Yee cần `c·h ≤ 1/√2 ≈ 0.707` để ổn định; với `c = 0.5`, `h = min(dt·time_scale·8, 0.4)` cho `c·h ≤ 0.2`, an toàn và có biên xốp 4 ô (`Ez *= 0.985`). Trong `lens`, `v_pha = c/√ε` giảm khi `ε` tăng nên phần sóng đi qua vật liệu chậm hơn phần đi trong nền `ε_bg = 1`, tạo độ lệch pha hội tụ. Trong `cavity`, sóng dừng chỉ cộng hưởng khi bước sóng khớp điều kiện biên hình học và `ε`, làm `Field Energy` (trung bình `Ez²`) và `Max |Ez|` vọt lên.

### Nhóm C (Câu 13–20)

**Câu 13 — N-body & resonance:** `nbody` dùng cộng trực tiếp `O(N²)` cho `N ≤ 32` (đủ cho `figure_eight`) và Barnes–Hut `O(N log N)` với `θ = 0.55` cho `N > 32`; tăng `θ = 1.0` làm giảm độ chính xác lực và tăng `Energy Drift`. `orbital_resonance` giải bài toán 3 vật thể hạn chế tròn với 4 bước con symplectic; `trojan` tụ quanh điểm Lagrange L4/L5 (`±60°`) là điểm cân bằng ổn định của hệ quay đồng bộ. Tăng `planet_mass` từ 0.001 lên 0.01 làm nhiễu loạn mạnh hơn: mở rộng các khe cộng hưởng ở `kirkwood` (giảm dần `Resonant Fraction` ở vùng cộng hưởng do bị quét khỏi khe) và tăng `Escaped Fraction`.

**Câu 14 — Ising:** `T_c = 2/ln(1 + √2) ≈ 2.269` là nghiệm chính xác của mô hình Ising 2D vuông tại `J = 1, H = 0`. Cập nhật `checkerboard` chia ô đỏ/đen độc lập nên tránh thiên lệch cập nhật và nhanh hơn `random`, dù cả hai đều thỏa cân bằng chi tiết. Quench từ `paramagnetic` (T = 4.5, `|m| ≈ 0`) xuống T = 0.5 làm các miền `+1/-1` hình thành và thô hóa (Ostwald ripening), `Domain walls` giảm và `|Magnetization|` tiến tới ~1 (có thể kẹt trong miền đơn dấu tùy seed).

**Câu 15 — Sandpile:** Gọi là Abelian vì trạng thái ổn định cuối cùng độc lập với thứ tự sụp đổ (định lý cơ bản của đống cát). Mỗi lần sụp ở `th = 4` chuyển 4 hạt sang 4 ô kề; nếu một ô nằm sát biên, các hạt rơi ra ngoài lưới được cộng vào `lost_grains`, nên tổng hạt bảo toàn chính xác là `grains_added = sum(grid) + lost_grains`. `random_rain` cho thấy tự tổ chức tới hạn (SOC) với phân bố kích thước tuyết lở dạng lũy thừa.

**Câu 16 — Izhikevich:** `synchronized_burst` (coupling 1.5) có `Sync Index > 0.4` do các nơ-ron bắn theo cụm đồng bộ; `asynchronous` (coupling 0.1, noise 2.5) có `Sync Index < 0.2`; `fast_spiking` đạt `Firing Rate` cao nhất (> 0.5) nhờ ngưỡng/phục hồi nhanh. Click chuột đặt `v = 30` cho nơ-ron đó, kích hoạt xung lan truyền qua kết nối toàn cục và có thể khởi phát đồng bộ.

**Câu 17 — Slime mold (cơ bản):** 4 chế độ: `foraging` (chỉ số chính `Trail Mass`), `maze` (`Active Veins`), `streaming` (`Mean Flow`), `memory` (`Habituation`); 5 preset: `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`. `sense = 1.2·(1 + 1.6) = 3.12`. Ở `chemotaxis`, tường `repel = 1.0` chiếm 6 cột `gx ∈ [77, 82]`; với `sensor_offset = 9 > 6`, cảm biến nhảy qua tường thấy thức ăn/vết phía bên kia nên băng qua dễ hơn, còn khi giảm `≤ 6` cảm biến rơi vào tường nhận `-3` và bị đẩy né.

**Câu 18 — Slime mold (Tero–Nakagaki & streaming):** `step_maze` cập nhật `dD/dt = |Q|^γ − μD` với `γ = 1.8 > 1` tạo phản hồi dương phi tuyến: cạnh nhiều dòng tăng độ dẫn nhanh, cạnh yếu bị teo (`pruning`), nên `Active Veins` giảm và mạng hội tụ về đường ngắn tối ưu (`Path Length` ổn định). Ở `shuttle` (`16×12`, 356 cạnh), nguồn áp `∝ −ω_i cos(φ_i)` đảo dấu theo pha nên tổng dòng ngang đổi chiều làm `Flow Reversal` dao động giữa dương và âm; ghép Kuramoto (`K = 0.8`) kéo pha các nút lại gần nhau nên `Sync Order` tiến gần 1.

**Câu 19 — So sánh tự tổ chức:** Cả ba đều là hệ nhiều tác nhân với quy tắc cục bộ tạo trật tự vĩ mô không cần điều khiển trung tâm. Gray–Scott cân bằng khuếch tán (`Du = 0.16, Dv = 0.08`) với phản ứng `u v²` (feed/kill): đổi `k` rất nhỏ từ `0.062` (`spots`) sang `0.057` (`maze`) đổi hình thái từ đảo tròn sang dải mê cung. Boids cân bằng phân tách–căn chỉnh–liên kết (`Order φ` phụ thuộc `alignment` và `vision_radius`); `alignment = 0` làm `φ → 0`, còn biên toroidal (`wrap = true`) tránh tích tụ ở mép. `slime_mold` dùng vết hóa chất khuếch tán/giảm dần + cảm biến 3 điểm tạo mạng anastomosing tối ưu; cả ba đều nhạy với tham số phi tuyến then chốt.

**Câu 20 — Bảo toàn & đơn vị:** `nbody` (leapfrog) và `fpu_chain` (velocity-Verlet, bước con ≤ 0.015) là symplectic nên sai số năng lượng dao động giới hạn khi `dt`/`Time Scale` nhỏ; tăng `dt`/`Time Scale` làm biên độ trôi tăng. `quantum` dùng split-step Fourier unitary nên bảo toàn `Norm < 10⁻⁴` chính xác về mặt toán học, còn năng lượng lệch ~1% do sai số tách toán tử (giảm khi giảm `dt`). `maxwell_2d` (Yee FDTD) bảo toàn năng lượng trường khi không có nguồn/xốp, nhưng nguồn CW bơm năng lượng liên tục và biên xốp hấp thụ có chủ đích. `plasma` (Boris) bảo toàn động năng tới độ chính xác máy khi `E = 0` và ổn định nếu `|q/m|·B·dt < 2`. Năng lượng giảm *có chủ đích* xuất hiện khi bật `damping > 0` (ở `fpu_chain`, `pendulum`, `cloth`), `gamma > 0` (`wave`), `decay > 0` (`slime_mold`) hoặc biên xốp (`maxwell_2d`), phân biệt với trôi số học do `dt` quá lớn hay `theta` quá thô (`nbody`).

---

## Gợi ý tự kiểm tra nhanh

- **Thang điểm gợi ý (100 điểm):** Nhóm A (25 điểm, câu 1–5), Nhóm B (35 điểm, câu 6–12), Nhóm C (40 điểm, câu 13–20).
- **Tiêu chí đạt:** Nêu đúng phương trình/quy luật vật lý (40%), chỉ đúng preset/tham số/chỉ số HUD trên Aether (35%), giải thích liên hệ nguyên nhân–kết quả và trường hợp biên (25%).
- **Thực hành kiểm chứng:** Với các câu định lượng (5, 6, 9, 10, 11, 17), nên mở Aether, lưu CSV/ảnh chụp vào Sổ thí nghiệm rồi đối chiếu giá trị đo với công thức trước khi chấm.
