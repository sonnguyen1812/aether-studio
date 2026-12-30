# Sáu tình huống nghiên cứu thực hành với Aether trong giảng dạy và nghiên cứu

> Tài liệu này gom sáu tình huống thực hành (case study) có thể dùng ngay trên lớp học phần vật lý tính toán hoặc làm bài tập nghiên cứu nhỏ. Mỗi tình huống đi theo cùng một khung: **câu hỏi**, **mô phỏng / preset / điều khiển**, **quy trình**, **dữ liệu và chỉ số kỳ vọng**, **diễn giải**, và **mở rộng**. Mọi tên mô phỏng, preset, tham số và chỉ số đều đối chiếu với `docs/simulations.md`, `docs/simulations-extended.md`, `docs/slime-mold-vi.md`, `docs/chuyen-sau/hon-loan-va-hap-dan-vi.md`, `docs/chuyen-sau/chat-long-va-bat-on-dinh-vi.md` và `docs/chuyen-sau/luong-tu-va-song-vi.md`. Các giá trị số nêu là xu hướng lý thuyết hoặc ngưỡng suy ra từ phương trình và mã nguồn; kết quả đo cụ thể phụ thuộc `seed`, `dt` và `time_scale`.

---

## Tình huống 1 — Nấm nhầy *Physarum* giải mê cung và tìm đường ngắn nhất

**Câu hỏi.** Một mạng sinh học không có hệ thần kinh có thể "tính" đường đi ngắn nhất giữa hai nguồn thức ăn như thế nào, và tham số phi tuyến dòng chảy ảnh hưởng ra sao đến việc chọn nhánh?

**Mô phỏng / preset / điều khiển.** `slime_mold` với `behavior_mode = maze`, preset **Maze Shortest Path** (`maze`). Mê cung sinh bằng DFS quay lui trên lưới `48 × 32` (`MN = 1 536`), braid ~35% tường để có vòng thay thế; nguồn `src = (1, 1)`, hút `sink = (45, 29)`; mỗi bước giải áp suất bằng 30 vòng SOR (`ω = 1.5`) và cập nhật độ dẫn `d_e ← clamp(d_e + 0.08·scale·(gain − μ·d_e), 1e-4, 200)`. Điều khiển chính: `flow_gamma` (mặc định 1.8, khoảng 1.0–2.5), `mortality` (mặc định 0.35, 0.05–1.0), `time_scale`, `seed`. Chỉ số: `Active Veins` (chỉ số chính), `Path Length`, `Mean Flow`, `Trail Mass` (trung bình độ dẫn `d_e`).

**Quy trình.**
1. Chạy preset `maze` ít nhất 120–300 bước; ghi `Active Veins`, `Path Length`, `Mean Flow` theo từng mốc 30 bước.
2. Đặt `flow_gamma = 1.0` rồi chạy lại cùng `seed`: so sánh số nhánh hoạt động và độ dài đường dẫn.
3. Tăng `mortality` lên 0.8–1.0 và quan sát tốc độ teo mạch phụ.
4. Đổi `seed` vài lần để kiểm tra kết quả có nhất quán về xu hướng không.

**Dữ liệu và chỉ số kỳ vọng.** `Mean Flow > 0` ngay sau vài bước (dòng từ `src` đến `sink`). Với `γ = 1.8`, `max(d)` tăng vượt `1.1 × min(d)` sau khoảng 120 bước; `Active Veins` giảm dần và tiến gần `Path Length`, tức mạng co về một đường trục kèm vài nhánh rẽ. Với `γ = 1.0`, phản hồi gần tuyến tính nên mạng giữ nhiều nhánh hơn, `Active Veins` cao hơn và `Path Length` có thể vẫn bằng đường BFS toàn mạng khi mất liên thông cục bộ. Tăng `mortality` làm `Trail Mass` giảm và mạng thưa nhanh hơn.

**Diễn giải.** Đây là mô hình Tero–Nakagaki: định luật Poiseuille `Q = (d/L)·Δp`, bảo toàn Kirchhoff tại nút, và `dD/dt = |Q|^γ − μD`. Khi `γ > 1`, phản hồi dương phi tuyến tạo phân nhánh (bifurcation): mạch dẫn nhiều nở rộng và hút lưu lượng, mạch yếu teo về 0. `Path Length` fallback về BFS toàn mạng khi mạch active mất liên thông, nên cần đối chiếu với `Active Veins` để biết mạng còn nối `src`–`sink` hay không.

**Mở rộng.** Quét `γ ∈ {1.0, 1.5, 2.0, 2.5}` ở nhiều `seed` và vẽ `Active Veins` theo thời gian; so sánh với `Path Length` của BFS; đối chiếu với thí nghiệm mê cung Nakagaki (2000) và mạng tàu Tokyo Tero (2010); thêm chế độ `streaming` để nối sang đồng bộ Kuramoto và ứng suất cắt.

---

## Tình huống 2 — Hỗn loạn và phân kỳ Lyapunov ở con lắc đôi và Lorenz

**Câu hỏi.** Làm sao định lượng "phụ thuộc nhạy cảm" của một hệ tất định, và số mũ Lyapunov dương biểu hiện thế nào trong quỹ đạo thực tế?

**Mô phỏng / preset / điều khiển.** Hai mô phỏng bổ trợ:
- `lorenz` (Strange Attractors): preset **Lorenz Butterfly** (`lorenz_classic`: `σ = 10, ρ = 28, β = 8/3, dt = 0.004`) và **Lorenz Wide Wing** (`lorenz_wide`: `σ = 16, ρ = 45.92, β = 4`). Điều khiển `rho`, `sigma`, `beta`, `dt`, `trail_length`, `zoom`, `auto_rotate`. Chỉ số `Lyapunov λ`, `Divergence`, `Speed |v|`, `Position`, `Time`.
- `pendulum` (Double Pendulum Chaos): preset **Coupled Pair / Sensitivity** (`sensitivity`, 4 quỹ đạo bóng lệch `1e-4`) và **Classic Chaotic** (`classic`, trạng thái `[2.0, 2.5, 0, 0]`), **Near-Periodic** (`near_periodic`, góc nhỏ `[0.28, 0.34, 0, 0]`). Điều khiển `damping`, `gravity`, `sensitivity_ghosts`, `trail_length`. Chỉ số `Max Divergence`, `Lyapunov λ`, `Energy Drift`, `Total Energy`.

**Quy trình.**
1. Chạy `lorenz_classic`, theo dõi `Divergence` và `Lyapunov λ` sau vài nghìn bước.
2. Hạ `rho` xuống 13–20 rồi dưới 24.74: quan sát `Lyapunov λ` tiến về 0 rồi âm và quỹ đạo xoắn vào điểm bất động thay vì chuyển cánh.
3. Chạy `pendulum` preset `sensitivity` với `damping = 0`: ghi `Max Divergence` và `Lyapunov λ` theo thời gian; xác nhận `Energy Drift` gần 0.
4. Chuyển sang `near_periodic` và so sánh `Lyapunov λ`; nhấp kéo bob 2 lên gần `π/2` để tạo xung mới.

**Dữ liệu và chỉ số kỳ vọng.** Với Lorenz cổ điển, `Divergence = −σ − 1 − β ≈ −13.67` không đổi; `Lyapunov λ` dương, hội tụ quanh `≈ +0.9` (giá trị tham chiếu `(+0.906, 0, −14.57)`). Ở `pendulum` `sensitivity`, khoảng cách quỹ đạo bóng tăng theo `δ(t) ≈ δ(0)·e^{λt}` với `δ(0) ~ 1e-4`, tách rõ sau vài giây; `Lyapunov λ` dương ở vùng hỗn loạn, nhỏ hoặc âm ở `near_periodic`. Lưu ý `Lyapunov λ` của `pendulum` là ước lượng hữu hạn `ln(d_max/d_0)/t`, không tái chuẩn hóa, nên bão hòa khi `d_max ~ O(l)`; `lorenz` dùng vector tiếp tuyến biến phân và tái chuẩn hóa mỗi bước nên hội tụ tốt hơn.

**Diễn giải.** `λ_max > 0` là dấu hiệu hỗn loạn; thời gian Lyapunov `τ_L = 1/λ_max` là chân trời dự báo. Với Lorenz, `∇·f < 0` buộc thể tích pha co lại nên hấp dẫn kỳ lạ có số chiều fractal. Với con lắc đôi không tắt dần, hệ Hamilton bảo toàn năng lượng (`∇·f = 0`), hỗn loạn sống trên tập mức năng lượng 3 chiều: vẫn có hướng giãn và hướng co bù trừ.

**Mở rộng.** So sánh `lorenz_classic` với `rossler` (`c = 4.0` nhân đôi chu kỳ, `c = 14` funnel) và `chaos_map` (logistic, hằng số Feigenbaum); trong `pendulum` đổi `damping = 1.0` để thấy `Energy Drift` âm; quét `dt` của Lorenz để kiểm chứng sai số RK4.

---

## Tình huống 3 — Chuyển pha Ising bằng Monte Carlo Metropolis

**Câu hỏi.** Làm thế nào mô phỏng Monte Carlo tái hiện chuyển pha sắt từ–thuận từ ở nhiệt độ tới hạn `T_c = 2.269 J/k_B`, và làm sao nhận biết nó qua các quan sát vi?

**Mô phỏng / preset / điều khiển.** `ising` — lưới vuông `96 × 96`, điều kiện biên tuần hoàn, cập nhật Metropolis (`P = min(1, e^{−ΔE/T})`). Preset: **Ferromagnetic** (`T = 1.2, H = 0.05`), **Critical (Tc=2.269)** (`T = 2.269, H = 0`), **Paramagnetic** (`T = 4.5, H = 0`), **Domain Wall** (`T = 1.5, H = 0`), **Nucleation** (`T = 2.0, H = 0.35`). Điều khiển `temperature` (0.2–5.0), `field` (−1.0–1.0), `coupling` (0.2–2.0), `sweep_speed` (1–24), `sweep_mode` (`checkerboard`/`random`), `show_domain_walls`. Chỉ số `Magnetization`, `|Magnetization|`, `Energy / spin`, `Domain walls`.

**Quy trình.**
1. Chạy `paramagnetic` (`T = 4.5`) vài giây để xác nhận `|m| ≈ 0`.
2. Dùng con lăn chuột hạ dần `temperature` về 2.269 rồi 1.2: ghi `|Magnetization|` và `Domain walls` tại các mốc `T = 4.5, 3.0, 2.5, 2.269, 2.0, 1.5, 1.2`.
3. Ở `critical` (`T = 2.269`), tăng `sweep_speed = 24`, chạy dài và ghi `|m|` theo thời gian để thấy biên độ dao động lớn.
4. Quench từ `T = 4.5` xuống `T = 0.5` và theo dõi `Domain walls` giảm dần; bật `show_domain_walls` để thấy vách miền.
5. So sánh `sweep_mode = checkerboard` và `random` ở cùng `T`, `seed`.

**Dữ liệu và chỉ số kỳ vọng.** Ở `T = 1.2`, `|m|` gần 1, `Domain walls` thấp. Ở `T = 4.5`, `|m|` dao động quanh 0, `Domain walls` ≈ 50%. Quanh `T_c ≈ 2.269`, `|m|` sụt nhanh và thăng giáng mạnh, cụm spin phân dạng. `Energy / spin` tăng theo `T`. Sau quench, `Domain walls` giảm khi miền thô hóa. Khi `H = 0.35` (`nucleation`), đĩa `+1` lớn dần theo trường ngoài.

**Diễn giải.** Metropolis thỏa cân bằng chi tiết nên mẫu phân bố Boltzmann đúng; cập nhật checkerboard tách hai bước chẵn/lẻ để các spin lân cận không phụ thuộc nhau trong cùng lượt. Trên lưới hữu hạn `96 × 96`, chuyển pha bị làm tròn kích thước hữu hạn; gần `T_c` có "critical slowing down" nên thời gian tự tương quan dài, cần chạy lâu hơn. `Domain walls` là đại lượng cấu trúc, bổ sung cho `|m|` và năng lượng.

**Mở rộng.** Quét `T` từ 0.2 đến 5.0 với bước 0.05 và vẽ đường cong `|m|(T)`, `e(T)`, xác định điểm uốn; lặp ở nhiều `seed` và tính trung bình; thử `ising_3d` (`10 × 10 × 10`, `T_c ≈ 4.51 J`) để so sánh số chiều; thêm trường `H` để vẽ đường trễ từ trễ.

---

## Tình huống 4 — Ngưỡng Rayleigh–Bénard và cuộn đối lưu

**Câu hỏi.** Khi nào lớp chất lỏng bị nung nóng từ dưới bắt đầu đối lưu, và đối lưu làm tăng truyền nhiệt lên bao nhiêu?

**Mô phỏng / preset / điều khiển.** `rayleigh_benard` — lưới `96 × 64`, Boussinesq 2D giữa bản dưới nóng `T = 1` và bản trên lạnh `T = 0`, biên ngang tuần hoàn. Preset: **Conduction** (`Ra = 1000, buoyancy = 0.5`), **Onset of Convection** (`Ra = 1800`), **Convection Rolls** (`Ra = 8000`), **Thermal Plumes** (`Ra = 15000, viscosity = 0.08`), **Turbulent Convection** (`Ra = 40000, viscosity = 0.05, diffusion = 0.08`). Điều khiển `rayleigh` (500–50000), `prandtl` (0.1–20), `buoyancy`, `viscosity`, `diffusion`, `view_mode` (`temp`/`vorticity`/`speed`), `seed`. Chỉ số `Nusselt Number` (chính), `Max Speed`, `Kinetic Energy`, `Steps`.

**Quy trình.**
1. Chạy `conduction` ít nhất vài trăm bước; ghi `Nusselt Number`, `Kinetic Energy`, `Max Speed`.
2. Chuyển `onset` (`Ra = 1800`, ngay trên `Ra_c ≈ 1708`): quan sát cuộn yếu hình thành và `Kinetic Energy` tăng khỏi 0.
3. Chạy `rolls` (`Ra = 8000`): đếm số cuộn đối quay trên `view_mode = temp`, ghi `Nusselt Number`.
4. Chạy `plumes` và `turbulent`; ghi `Nu`, `Max Speed`; quan sát `view_mode = vorticity` để thấy cặp xoáy ngược dấu dưới mỗi cột nhiệt.
5. Thử `Ra = 1000` rồi 8000 với cùng `seed`, sau đó nhấp chuột trái/phải để tiêm điểm nóng/lạnh và xem hệ có tự tổ chức lại cuộn không.

**Dữ liệu và chỉ số kỳ vọng.** Dưới ngưỡng (`Ra = 1000`), `Nu ≈ 1` và `Kinetic Energy ≈ 0`: truyền nhiệt thuần dẫn. Vượt ngưỡng (`Ra = 1800`), cuộn xuất hiện, `Kinetic Energy > 0`, `Nu` nhích trên 1. Ở `rolls` (`Ra = 8000`), `Nu` tăng rõ vượt 1 (test `rolls_enhance_heat_transport`). Với `plumes` (`Ra = 15000`) và `turbulent` (`Ra = 40000`), `Nu` và `Max Speed` cao nhất, trường nhiệt hỗn loạn với cột nhiệt và vòi lạnh. Xu hướng lý thuyết: `Ra_c = 1708` cho hai bản rắn, `Nu ~ Ra^{1/3}` ở `Ra` cao; `Pr = ν/κ`.

**Diễn giải.** `Ra = gαΔT H^3/(νκ)` so sánh lực nổi với khuếch tán. Dưới `Ra_c`, nhiệt dẫn ổn định; trên `Ra_c`, bất ổn định nổi chọn bước sóng tới hạn và hình thành cuộn. `Nu = q/q_cond > 1` là bằng chứng định lượng rằng đối lưu vận chuyển nhiệt hiệu quả hơn dẫn. `Kinetic Energy` là chỉ số chính của mô phỏng theo bảng điều khiển, còn `Nu` là chẩn đoán truyền nhiệt.

**Mở rộng.** Quét `Ra` theo các mốc `{1000, 1500, 1800, 3000, 8000, 15000, 40000}` và vẽ `Nu(Ra)`; thay đổi `prandtl` (0.1 vs 20) để thấy độ nhớt vs khuếch tán nhiệt; so sánh với `fluid` preset `rayleigh_taylor` và `plume` để liên hệ bất ổn định nổi; thảo luận giới hạn mô hình 2D và lưới `96 × 64`.

---

## Tình huống 5 — Bước đi lượng tử: lan truyền ballistic so với khuếch tán

**Câu hỏi.** Vì sao bước đi lượng tử lan nhanh tuyến tính theo thời gian (`σ ~ t`) còn bước đi cổ điển chỉ khuếch tán (`σ ~ √t`), và mất liên kết pha (decoherence) chuyển đổi giữa hai chế độ như thế nào?

**Mô phỏng / preset / điều khiển.** `quantum_walk` — bước đi lượng tử rời rạc 1D trên `N = 256` vị trí, trạng thái coin hai thành phần `(|L⟩, |R⟩)`, `|ψ(t+1)⟩ = S (I ⊗ C(θ)) |ψ(t)⟩` với `C(θ) = [[cos θ, sin θ], [sin θ, −cos θ]]`, `S|x,L⟩ = |x−1,L⟩`, `S|x,R⟩ = |x+1,R⟩`; decoherence cộng pha ngẫu nhiên `U(−4πd, 4πd)` mỗi vị trí mỗi bước. Preset: **Hadamard Ballistic** (`hadamard_ballistic`: `coin_angle = π/4, decoherence = 0`), **Grover Coin** (`grover_coin`: `coin_angle ≈ 0.98·π/2`), **Localized (Zeno-like)** (`localized`: `coin_angle = 0.001`), **Dephased / Classical-like** (`decoherent`: `decoherence = 0.12`), **Wide Gaussian Packet** (`wide_packet`: `initial_width = 8.0`). Điều khiển `coin_angle` (0–1.57), `decoherence` (0–0.3), `initial_width` (0–20), `time_scale`, `view_mode` (`probability`/`phase`), `seed`. Chỉ số `Spread (σ)` (chính), `Mean Position`, `Norm`, `Peak Probability`, `Inverse IPR`, `Entropy`, `Steps`.

**Quy trình.**
1. Chạy `hadamard_ballistic`; ghi `Spread (σ)` tại các mốc `Steps = 20, 40, 80, 120, 160`. Kiểm tra `Norm ≈ 1.0`.
2. Vẽ `σ` theo `Steps` và kiểm tra độ tuyến tính `σ ≈ k·t`.
3. Chuyển sang `decoherent` (`decoherence = 0.12`), lặp lại các mốc; vẽ `σ²` theo `t` để kiểm tra `σ ~ √t`.
4. Chạy `localized` (`coin_angle = 0.001`): xác nhận `Spread (σ)` nhỏ, xác suất gần như bị giam tại gốc.
5. Bật `view_mode = phase` ở `hadamard_ballistic` và `decoherent` để so sánh cấu trúc pha; thử `grover_coin` và `wide_packet`.

**Dữ liệu và chỉ số kỳ vọng.** `hadamard_ballistic`: `Spread (σ)` tăng gần tuyến tính theo `Steps`, hai mặt sóng ngoài cùng lan ra với tốc độ gần `1/√2` vị trí/bước, `Peak Probability` giảm dần, `Norm` giữ `≈ 1.0` (sai lệch `< 0.05`). `decoherent`: `σ` tăng chậm hơn, tuân theo `σ ~ √t`; phổ xác suất mất hai đỉnh sắc ngoài và tiến gần phân bố Gauss. `localized`: `σ` gần như đứng yên. `grover_coin`: hai mặt sóng rõ nhưng phân bố xác suất khác `π/4`; `wide_packet` (`initial_width = 8`) làm gói ban đầu trải rộng nên đường `σ(t)` dịch lên.

**Diễn giải.** Tính unita của coin và shift bảo toàn chuẩn và giữ giao thoa lượng tử giữa các đường đi, cho vận tốc lan cực đại hữu hạn (`σ ∝ t`). Khi thêm pha ngẫu nhiên tại từng vị trí (decoherence), giao thoa bị phá, xác suất trộn theo bước ngẫu nhiên cổ điển (`σ ∝ √t`). `coin_angle → 0` khiến coin gần như không trộn, trạng thái bị giam (hiệu ứng Zeno-like). Biên hấp thụ của lưới 256 vị trí có thể cắt đuôi khi `σ` lớn.

**Mở rộng.** Quét `decoherence` theo `{0, 0.02, 0.05, 0.12, 0.3}` và vẽ số mũ `α` trong `σ ~ t^α`; so sánh `quantum` (gói sóng Schrödinger) và `wave` (sóng cổ điển) để đối chiếu hai nghĩa của "lan truyền lượng tử"; thử đổi `coin_angle` từ 0 đến `π/2` và đo `Peak Probability`/`Entropy`; thảo luận vai trò của số bước ghi nhận và biên lưới.

---

## Tình huống 6 — Giao thoa khe đôi trong điện từ Maxwell 2D FDTD

**Câu hỏi.** Sóng điện từ lan qua hai khe hẹp có tạo vân giao thoa rõ không, và tần số nguồn ảnh hưởng thế nào đến khoảng vân?

**Mô phỏng / preset / điều khiển.** `maxwell_2d` — FDTD Yee 2D phân cực TMz (`Ez, Hx, Hy`) trên lưới `128 × 96`, `c = 0.5`, 4 bước con mỗi khung với `h = min(dt·time_scale·8, 0.4)`, biên hấp thụ sponge 4 ô (`Ez *= 0.985` mỗi bước con), rào chắn cách điện cao `ε = 20` dày 2 ô tại `x = 0.55·GX`. Preset **Double Slit Interference** (`double_slit`): hai khe tại `y = GY/2 ± 8`. Điều khiển `frequency` (2–40, mặc định 12), `epsilon_bg` (1–4), `epsilon_obs` (1–12), `source_x` (0.1–0.9, mặc định 0.2), `source_mode` (`cw`/`pulse`), `view_mode` (`ez`/`hy`/`energy`), `time_scale`, `seed`. Chỉ số `Field Energy` (trung bình `Ez²`, chính), `Max |Ez|`, `Steps`.

**Quy trình.**
1. Chạy preset `double_slit` với `frequency = 12`, `source_mode = cw` đến khi trường ổn định.
2. Quan sát `view_mode = ez` phía sau rào (`x > 0.55·GX`): đánh dấu các dải cực đại/cực tiểu giao thoa; đổi sang `view_mode = energy` để thấy rõ các bó sáng.
3. Quét `frequency` theo `{6, 12, 20, 30}` và ghi khoảng cách góc giữa hai cực đại liên tiếp.
4. Chuyển `source_mode = pulse` để thấy gói sóng tới, tách qua hai khe rồi giao thoa theo thời gian.
5. Kiểm tra `Field Energy` và `Max |Ez|` theo thời gian; thử tăng `epsilon_obs` hoặc dùng chuột phải vẽ thêm vật liệu để thấy tán xạ/khúc xạ.

**Dữ liệu và chỉ số kỳ vọng.** Với `cw`, sau giai đoạn quá độ, `Field Energy` dao động quanh mức ổn định (trừ khi cộng hưởng), `Max |Ez|` bão hòa do kẹp `[-20, 20]`. Trên miền sau rào xuất hiện các dải cực đại và cực tiểu đối xứng qua trục giữa, tương ứng điều kiện hiệu quang trình `d·sin θ = m·λ` với bước sóng lưới `λ ~ 2π / (0.25·frequency)` (theo nguồn `Jz = sin(0.25·frequency·t)`). Tăng `frequency` làm `λ` giảm nên khoảng vân hẹp lại, số dải tăng; giảm `frequency` làm vân thưa và rộng. Với `pulse`, thấy rõ hai mặt sóng con lan ra từ hai khe rồi chồng chập.

**Diễn giải.** Mỗi khe hoạt động như nguồn thứ cấp kết hợp theo nguyên lý Huygens; hiệu pha giữa hai đường đi tới cùng điểm tạo cực đại khi hiệu quang trình bằng bội số nguyên của `λ`. FDTD Yee giải trực tiếp `∂H/∂t = −∇×E`, `∂E/∂t = (∇×H)/ε` nên giao thoa xuất hiện tự nhiên không cần giả thiết. Rào `ε = 20` phản xạ mạnh và làm chậm pha cục bộ (`v = c/√ε`), hai khe `GY/2 ± 8` quyết định khoảng cách nguồn ảo `d`. `Field Energy = mean(Ez²)` là proxy năng lượng trường điện.

**Mở rộng.** So sánh với `wave` preset `double_slit` (phương trình sóng vô hướng) để đối chiếu giao thoa điện từ với giao thoa âm/cơ; thử `lens` (vẽ thấu kính điện môi `epsilon_obs = 6`) và `waveguide`/`cavity` để kiểm chứng khúc xạ Snell và cộng hưởng khoang; chuyển `view_mode = hy` để thấy trường từ vuông góc; quét `epsilon_obs` và vị trí `source_x` để nghiên cứu ảnh hưởng của môi trường và hình học khe.

---

## Ghi chú sử dụng chung

- Sáu tình huống có thể ghép thành chuỗi bài thực hành 3–6 buổi: hỗn loạn (2) và bước đi lượng tử (5) phù hợp phần động lực học và cơ học lượng tử; Ising (3) và Rayleigh–Bénard (4) cho phần nhiệt – thống kê; Physarum (1) và Maxwell khe đôi (6) cho phần mô hình sinh học/tối ưu và sóng điện từ.
- Khi báo cáo, nên ghi rõ `seed`, `dt`, `time_scale` và số bước cùng bảng chỉ số; tránh so sánh trực tiếp các giá trị tuyệt đối giữa các `seed` khác nhau.
- Các giới hạn mô hình đã biết (lưới hữu hạn, rời rạc hóa đơn giản, 2D thay vì 3D, SOR số vòng cố định) nên được nêu trong phần thảo luận để phân biệt sai số số học với vật lý thực.
