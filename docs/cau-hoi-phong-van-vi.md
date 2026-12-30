# 20 Câu hỏi phỏng vấn / vấn đáp (Viva) — Vật lý tính toán với Aether

Bộ câu hỏi và trả lời mẫu dùng cho bảo vệ đồ án, seminar hoặc kiểm tra vấn đáp môn Vật lý tính toán, gắn trực tiếp với các mô phỏng và preset thực tế trong Aether. Mỗi câu hỏi đi kèm câu trả lời trọng tâm, con số/chỉ số cụ thể cần nhớ và góc nhìn phản biện.

---

## A. Khái niệm nền tảng (Câu 1–5)

**1. Hệ hỗn loạn nhạy cảm điều kiện đầu như vậy, vì sao vẫn mô phỏng và rút ra kết luận khoa học được?**
- Trong `double_pendulum` (preset `chaotic`, `θ1 = 120°`) hay `lorenz` (`lorenz_classic`, `σ = 10, ρ = 28, β = 8/3`), sai lệch nhỏ tăng theo hàm mũ `δ(t) ≈ δ0 e^(λt)` với số mũ Lyapunov `λ > 0`.
- Không thể dự đoán chính xác vị trí pha tại thời điểm rất xa, nhưng tập hút, phân bố thống kê và số mũ Lyapunov (`λ ≈ 0.9` cho Lorenz cổ điển) vẫn hội tụ ổn định.
- Kết luận khoa học nằm ở cấu trúc tập hút và thống kê dài hạn, không phải khớp từng điểm quỹ đạo; muốn theo dõi `λ` phải chuẩn hóa lại vectơ tiếp tuyến định kỳ như `lorenz` làm.

**2. Vì sao cơ học Hamilton nên dùng bộ tích phân symplectic thay vì RK4?**
- RK4 bậc 4 chính xác cục bộ rất cao (`O(h⁴)`) nhưng không bảo toàn cấu trúc symplectic, nên năng lượng có thể trôi tuyến tính theo thời gian dài (`double_pendulum` chạy `h ≤ 0,002 s` bảo toàn ngắn hạn nhưng vẫn trôi nếu chạy rất lâu).
- Leapfrog trong `nbody` (`figure_eight` giữ trôi năng lượng `< 2%`) và Velocity Verlet trong `fpu_chain` (`h ≤ 0.015`) dao động năng lượng bị chặn trong dải hẹp quanh `E0` thay vì trôi tích lũy.
- Cái giá là sai số pha tích lũy sau thời gian rất dài và yêu cầu bước `dt` đủ nhỏ để xử lý gần va chạm hoặc lò xo cứng.

**3. Điều kiện CFL là gì và vì sao các mô phỏng trường phải chia bước con?**
- Sơ đồ sai phân hiện (explicit) lan thông tin tối đa `c·dt/dx` ô mỗi bước; vượt ngưỡng ổn định (với sóng 2D là `c·dt/dx < 1/√2 ≈ 0.707`) sẽ nổ số.
- `wave` giới hạn `c·dt_sub ≤ 0.45` rồi chia `ceil(c·total_dt / 0.45)` bước con; `maxwell_2d` FDTD chạy `c = 0.5` với `h` kẹp `≤ 0.4`.
- `rayleigh_benard` dùng giới hạn khuếch tán `h_max = min(0.18·DX²/ν, 0.02)` và tối đa 64 bước con; nếu tăng `time_scale` quá lớn có thể bão hòa bước con gây mất ổn định.

**4. Vì sao phương pháp tách bước Fourier (Strang split-step) phù hợp cho `quantum` và `gpe`?**
- Toán tử tiến hóa tách thành nửa bước động năng (đường chéo trong không gian `k`: `exp(-i ħ k² dt / 2m)`) — thế năng/phi tuyến (tại từng ô) — nửa bước động năng.
- Bước động năng trong miền xung lượng là đơn nhất (`|e^(iφ)| = 1`) nên vô điều kiện ổn định và bảo toàn chuẩn `Norm` tới độ chính xác dấu phẩy động (`< 1e-4` trong `quantum`, gần như cố định trong `gpe` khi `dissipation = 0`).
- Là xấp xỉ bậc 2 theo `dt`, sai số tách bước tăng khi `dt` lớn hoặc tương tác phi tuyến `g` mạnh (aliasing tần số cao).

**5. Vì sao thuật toán lật cụm Wolff hiệu quả hơn Metropolis gần điểm tới hạn trong `ising`?**
- Gần `T_c = 2/ln(1+√2) ≈ 2.269 J/k_B`, hiện tượng chậm tới hạn (critical slowing down) làm thời gian tự tương quan tăng vọt vì Metropolis lật từng spin khó vượt rào vách domain.
- `wolff_critical` mọc cụm spin cùng chiều bằng DFS với `p_add = 1 − exp(−2J/T)` rồi lật cả cụm, phá kẹt trạng thái đối kháng tức thì.
- Đánh đổi: phiên bản `wolff` trong Aether dùng `J` đồng nhất, bỏ qua `disorder` và `field`, nên không dùng được cho `spin_glass` hay `nucleation`.

---

## B. Thiết kế và lựa chọn mô hình (Câu 6–10)

**6. Làm thế nào mô phỏng hệ hấp dẫn nhiều vật thể (`N = 260–600`) trong thời gian thực?**
- Với `N ≤ 32`, `nbody` tính tổng cặp trực tiếp `O(N²)`; với `N > 32` dựng cây tứ phân Barnes-Hut `O(N log N)` với tiêu chí mở `w² < θ² r²` (khuyến nghị `θ ≤ 0.55`).
- Thêm làm mềm `a = G m (r_j − r_i)/(|r|² + ε²)^(3/2)` để tránh kỳ dị `1/r²` khi hai vật thể tiến sát; `galaxy_collision` dùng 260 vật thể, `ε = 0.25`, `dt = 0.008`, tích phân bằng leapfrog kick-drift-kick.
- Tăng `θ` (ví dụ 1.0) làm nhanh nhưng bỏ sót lực từ cụm con lân cận, khiến trôi năng lượng tăng rõ rệt.

**7. Làm sao tái hiện khe Kirkwood và đám mây Trojan mà không cần mô phỏng cả hệ Mặt Trời?**
- Dùng bài toán 3 vật thể hạn chế trong `orbital_resonance`: `GM_sun = 1`, hành tinh khối lượng `GM_p` quay tròn chính xác với `ω = 1/sqrt(R_p³)` (tránh sai số tích phân hành tinh).
- Tối đa 600 tiểu hành tinh không tương tác lẫn nhau, chỉ chịu lực Mặt Trời + lực trực tiếp hành tinh − số hạng gián tiếp `GM_p r_p / R_p³`, tích phân kick-drift `h ≤ 0.02`.
- `kirkwood` (`r ∈ [1.6, 3.6]`) cho dải trống cộng hưởng 2:1, 3:1; `trojan` (`60° ± 0.35`) cho cụm L4 bám hành tinh rõ hơn khi tăng `planet_mass`.

**8. Lattice Boltzmann D2Q9 (`fluid`) khác gì so với giải trực tiếp phương trình Navier-Stokes?**
- LBM mô phỏng hàm phân bố `f_i` trên 9 hướng vận tốc rời rạc, mỗi bước gồm va chạm BGK `f_i ← f_i − ω(f_i − f_i^eq)` và truyền dọc theo `c_i`, với độ nhớt `ν = (1/ω − 1/2)/3`.
- Ưu điểm là xử lý biên phức tạp cục bộ bằng phản xạ half-way bounce-back (`karman` với `ω = 1.72`) và chạy ổn định ở lưới thô trong WASM.
- Điều kiện: `ω < 2` (UI kẹp `1.9`, `ν > 0.035`) và vận tốc kẹp `[-0.3, 0.3]` để giữ số Mach thấp; chỉ chính xác bậc 1 theo thời gian/không gian.

**9. Thiết kế bước đi lượng tử rời rạc (DTQW) và cách phân biệt lan truyền ballistic với khuếch tán?**
- `quantum_walk` dùng trạng thái 2 thành phần `(L_x, R_x)` trên `N = 256`: mỗi bước áp đồng xu đơn nhất `C(θ)` (`θ = π/4` cho Hadamard), rồi dịch `L` sang `x−1`, `R` sang `x+1`.
- Không khử kết hợp (`hadamard_ballistic`): giao thoa giữa hai nhánh tạo `Spread (σ) ∝ steps` (ballistic), hai đỉnh ngoài nhọn và vân giao thoa bên trong.
- Bật khử kết hợp (`decoherent`, `d = 0.12`): pha ngẫu nhiên phá tương quan pha, `σ` chuyển dần sang `∝ √steps`; `localized` (`θ = 0.001`) gần như đứng yên (tương tự hiệu ứng Zeno).

**10. Làm thế nào mô phỏng tách pha khi tổng từ hóa phải bảo toàn trong `ising`?**
- Chọn `dynamics_mode = kawasaki`: mỗi lượt chọn cặp ô ngẫu nhiên `(a, b)`, nếu khác dấu thì thử đổi chỗ với `ΔE = 2(s1 − s2)(J1 h1 − J2 h2)` theo tiêu chí Metropolis.
- Phép đổi chỗ giữ nguyên `Σ s_i`, nên `Magnetization` không thể tự trôi về `0` hay `±1`; trường ngoài `H` triệt tiêu trong hiệu năng lượng nên không ảnh hưởng `ΔE`.
- Ở nhiệt độ thấp (`T = 0.8–1.0` hoặc trên `spin_glass`), hệ tách thành các miền `+1`/`-1` lớn nhưng giữ đúng tổng từ hóa ban đầu.

---

## C. Đọc và giải thích chỉ số đo lường (Câu 11–15)

**11. Chỉ số `Energy Drift` và `Recurrence` trong `fpu_chain` phản ánh điều gì?**
- `Energy Drift = (E − E0)/E0 × 100%` kiểm tra chất lượng Velocity Verlet; với `damping = 0` phải gần 0, tăng khi `time_scale` lớn hoặc phi tuyến quá mạnh.
- `Recurrence = ⟨q, q0⟩/(‖q‖‖q0‖)` đo độ tương đồng cosine với trạng thái ban đầu: ở preset `recurrence` (`α = 0.25, β = 0.15`), nó giảm gần 0 khi năng lượng phân tán sang nhiều mode rồi tăng lại gần `1.0` — đó là tái diễn Fermi.
- Khi `α = β = 0`, `Recurrence` dao động tuần hoàn quanh 1 vĩnh viễn (chuỗi điều hòa tuyến tính).

**12. Đọc `Nusselt Number`, `Ra_eff` và `Pr` trong `rayleigh_benard` như thế nào?**
- `Nu` là tỷ số thông lượng nhiệt thực qua lớp lên thông lượng dẫn thuần (`1/H`): `conduction` (`Ra_eff = 500`) có `Nu ≈ 1`; `onset` (`Ra_eff = 1800`, sát ngưỡng cổ điển `~1708`) cuộn bắt đầu mọc; `rolls` (`8000`) và `turbulent` (`40000`) có `Nu` và `Kinetic Energy` tăng mạnh.
- `Ra_eff = max(Ra·buoyancy, 100)` chỉ tác động gián tiếp qua `ν = √(Pr_eff/Ra_eff)·max(10·viscosity, 0.1)` và `κ = √(1/(Pr_eff·Ra_eff))·max(10·diffusion, 0.1)`.
- Tỷ số `ν/κ = Pr` khi `viscosity = diffusion`; tăng `Pr` làm quán tính chiếm ưu thế, giảm `Pr` tăng khuếch tán nhiệt tương đối.

**13. Ước lượng `Lyapunov λ` trong `lorenz` khác gì so với `double_pendulum`?**
- `lorenz` tích phân đồng thời `p` và vectơ tiếp tuyến `v` qua phương trình biến phân `dv/dt = J(p)·v` bằng RK4, rồi **chuẩn hóa lại `|v| = 1` mỗi bước** và cộng `ln|v|` → hội tụ tốt (`λ ≈ 0.9` ở `lorenz_classic`, kiểm thử chấp nhận `0.2 < λ < 2.0`).
- `double_pendulum` chỉ dùng một quỹ đạo bóng lệch `1e-6 rad` **không chuẩn hóa lại**, nên khi khoảng cách bão hòa cỡ `O(l)` thì `ln(sep/δ0)/t` giảm dần và dao động mạnh.
- Vì vậy `Lyapunov Estimate` của `double_pendulum` chỉ mang tính định tính, còn `lorenz` cho giá trị bán định lượng đáng tin cậy.

**14. Vì sao `Divergence` (∇·f) của Lorenz luôn âm nhưng hệ vẫn hỗn loạn?**
- Với `lorenz_classic`, `∇·f = −(σ + 1 + β) ≈ −13.67` (Thomas là `−3b ≈ −0.625`): thể tích pha co lại theo thời gian, mọi quỹ đạo bị hút vào tập bất biến có độ đo Lebesgue bằng 0.
- Nghịch lý được giải quyết bởi phổ Lyapunov có ít nhất một số mũ dương (`λ1 > 0`, giãn theo một hướng) bù bởi hai số mũ âm mạnh hơn (nén theo hướng còn lại), tạo cấu trúc fractal "bánh bướm".
- Riêng `rossler` có `∇·f = a + x − c` đổi dấu theo `x`, minh họa co giãn cục bộ biến thiên theo vùng pha.

**15. Các chỉ số chính của `slime_mold` (`Sync Order`, `Flow Reversal`, `Path Length`, `Anticipation`) nên đọc thế nào?**
- `shuttle` (`streaming`, lưới 16×12): `Sync Order` là tham số trật tự Kuramoto `R = |1/N Σ e^(iφ_j)| ∈ [0, 1]`, tăng khi các nút đồng pha; `Flow Reversal` là tỷ số lưu lượng ròng có dấu, đổi dấu theo chu kỳ thể hiện bơm con thoi.
- `maze`: `Path Length` là số bước BFS ngắn nhất từ nguồn tới đích qua các cạnh đang hoạt động (`D_e ≥ 0.15 max D`), giảm về sát đường ngắn nhất khi `flow_gamma` cao và `mortality` vừa phải.
- `habituation` (`memory`): `Habituation` tăng dần khi mức quen `h` giảm cảm nhận chất xua đuổi; `Anticipation` nhảy lên `1.00` đúng cửa sổ bỏ sốc chu kỳ 3 là chỉ báo kịch bản cố định, không phải dự đoán học được.

---

## D. Tư duy phản biện, hạn chế mô hình và kiểm chứng (Câu 16–20)

**16. Vì sao phải cảnh giác khi đọc `Cv`, `χ` và `Binder U4` trong `ising`?**
- Lưới cố định `96 × 96` (`N = 9216`) gây hiệu ứng kích thước hữu hạn: đỉnh `Cv`, `χ` bị nhòe và nhiệt độ chuyển pha hiệu dụng lệch so với giá trị vô hạn `2.269`.
- `Cv`, `χ`, `U4` tích lũy từ lúc `reset()`; kéo `temperature` giữa chừng mà không `reset()` sẽ trộn mẫu ở nhiều nhiệt độ làm sai lệch hoàn toàn các đại lượng nhiệt động.
- Ngoài ra `wolff` thổi phồng `Acceptance` lên `100%` (đếm cả cụm vào cả attempt lẫn accept) và bỏ qua `field`/`disorder`; cần chạy đủ lâu và lấy trung bình nhiều `seed`/kích thước để ngoại suy.

**17. Những hạn chế nào của `gpe` ảnh hưởng đến kết quả mô phỏng mạng xoáy lượng tử?**
- Lưới thô `64 × 64` trên hộp tuần hoàn `16 × 16` (`dx = 0.25`) giới hạn độ phân giải lõi xoáy (`ξ = 0.55` khi cấy) và các mode ngắn bước sóng.
- Hàm `imprint_vortex` dùng `tanh(r/ξ)·e^(icθ)` áp đặt nên không phải nghiệm cân bằng của GPE, gây bức xạ phonon ban đầu; `quantum_turbulence` cố định 6 cặp xoáy dù `vortex_count` thay đổi.
- `dissipation` chỉ nhân `exp(−γ dt)` toàn cục làm giảm cả `Norm` thay vì mô hình nhiệt độ hữu hạn; `dt` cố định dễ aliasing khi `g` cao.

**18. `rayleigh_benard` và `maxwell_2d` có những sai số số học và biên nào cần nêu rõ khi bảo vệ?**
- `rayleigh_benard`: advection upwind bậc 1 gây khuếch tán số đáng kể trên lưới `64 × 40`; `∇²ψ = −ω` chỉ chạy 10 vòng SOR (`ω_SOR = 1.7`) mỗi bước con nên chưa hội tụ chính xác; các trường bị kẹp cứng (`ω ∈ [-200, 200]`, `T ∈ [-0.2, 1.2]`, `Nu ∈ [0, 50]`).
- `maxwell_2d`: biên hấp thụ chỉ là lớp nhân `0.985` (không phải PML) nên vẫn phản xạ biên và gây nhiễu số; preset `lens` và `scattering` chưa dựng sẵn vật thể (phải vẽ bằng chuột phải); `epsilon_bg` chỉ áp dụng khi `reset()`.

**19. Làm thế nào kiểm chứng một mô phỏng vật lý tính toán trước khi tin vào hình ảnh?**
- Kiểm tra định luật bảo toàn: `Energy Drift < 2%` trên `nbody` `figure_eight`, `Energy Drift ≈ 0` trên `fpu_chain`, `Norm ≈ 1` trên `quantum`/`gpe` khi không tiêu tán.
- So sánh với nghiệm giải tích/chuẩn: `periodic_small` gần điều hòa trong `double_pendulum`, `T_c = 2.269` trong `ising`, `σ ∝ t` (ballistic) vs `∝ √t` (khuếch tán) trong `quantum_walk`, `v = ħk/m` cho `free_packet`.
- Kiểm tra hội tụ theo `dt`/lưới (`lorenz` `dt = 0.004` so với tham chiếu 200× substep sai số `< 1e-6`) và tỉnh táo với chỉ số đánh lừa (ví dụ `primary_metric()` của `orbital_resonance` trả `0.0` do lỗi gán biến, phải đọc `Resonant Fraction` trong danh sách `metrics()`).

**20. Khi nào mô hình hiện tượng luận (như `slime_mold` hay `orbital_resonance`) chỉ nên dùng để xây trực giác mà không dùng để suy luận định lượng?**
- `slime_mold` mô hình hóa plasmodium bằng PTS rời rạc trên lưới `160 × 120` (`foraging`), đồ thị lưới tổng hợp `48 × 32` (`maze`), hay biến quen `h` và lịch 8 chu kỳ cố định (`memory`): không mô tả sinh hóa canxi/actin hay hình dạng nội bào thực, và `Anticipation` là theo kịch bản.
- `orbital_resonance` giả định hành tinh quay tròn cố định, bỏ qua tương tác/va chạm giữa tiểu hành tinh, tham số `eccentricity` lưu nhưng không dùng trong tích phân, và `h ≤ 0.02` tích lũy sai số dài hạn.
- Nguyên tắc chung: dùng các mô hình này để trực quan hóa cơ chế (tối ưu mạng, bẫy cộng hưởng, đảo chiều con thoi), còn kết luận định lượng cần mô hình cơ chế vi mô đầy đủ, kiểm định lưới/bước thời gian và đối chiếu dữ liệu thực nghiệm.
