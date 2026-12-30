# Ôn tập nhanh vật lý Aether — 20 điều cần nhớ

Tờ ôn tập 1 trang: mỗi gạch đầu dòng gồm công thức/khái niệm then chốt, chỉ số cần quan sát và sim để mở trong Aether.

## 1. Hỗn loạn & cơ học cổ điển

- **Lorenz** (`lorenz`): `ẋ = σ(y − x)`, `ẏ = x(ρ − z) − y`, `ż = xy − βz` với `σ = 10, ρ = 28, β = 8/3`; RK4 + vector tiếp tuyến; đo **Lyapunov λ > 0** (hỗn loạn) và `div F < 0`.
- **Rössler** (`rossler_attractor`): `ẋ = −y − z`, `ẏ = x + ay`, `ż = b + z(x − c)`; RK4 12 bước con; `div F = a + x − c`; đo `z` và chuyển tiếp nhân đôi chu kỳ khi tăng `c`.
- **Con lắc đôi** (`pendulum`): phương trình Lagrange đầy đủ, tích phân RK4, chạy kèm bóng lệch `10⁻⁴`–`10⁻⁶`; đo **Max Divergence** (m) và **Lyapunov λ** (s⁻¹).
- **Chuỗi FPU** (`fpu_chain`): `q̈ᵢ = (qᵢ₊₁ − 2qᵢ + qᵢ₋₁) + α[(Δq)²] + β[(Δq)³]`, `N = 128` khối lượng cố định hai đầu; Velocity Verlet; đo **Recurrence** (hồi phục năng lượng).

## 2. Sóng & lượng tử liên tục

- **Sóng 2D tắt dần** (`wave`): `∂²u/∂t² + 2γ∂u/∂t = c²∇²u + S(x,y,t)`; ổn định CFL `cΔt ≤ 0.45` ô; bước sóng `λ = c/f`; đo **Wave Energy** `= 0.5·mean(u²)`.
- **Soliton KdV** (`soliton`): `uₜ + 6·nl·u·uₓ + disp·uₓₓₓ = 0`; split-step Fourier; xung `u = A·sech²(κ(x − x₀))`, `κ = √(nl·A/2)`; kiểm tra bảo toàn dạng khi truyền.
- **Schrödinger 2D** (`quantum`): `iħ ∂ψ/∂t = [−(ħ²/2m)∇² + V]ψ`; Strang split-step Fourier đối xứng, bảo toàn chuẩn `⟨ψ|ψ⟩ = 1`; đo **Norm**, **Energy**, **Centroid**, **Width σ**.
- **Gross–Pitaevskii 2D** (`gpe`): `i ∂ψ/∂t = [−½∇² + g|ψ|² + V(r)]ψ` (`ħ = m = 1`); split-step Fourier; pha phi tuyến `exp(−i(V + g|ψ|²)Δt)` kèm tắt dần `exp(−γΔt)`.

## 3. Thủy động lực học & điện từ

- **Lattice Boltzmann D2Q9** (`fluid`): va chạm BGK `fᵢ* = fᵢ + ω(fᵢᵉᑫ − fᵢ)`, `ν = (1/ω − ½)/3`; nổi `u_y ← u_y − ½·buoyancy·dye`; `Re = 0.1·ny/ν`; đo **Mean Speed**.
- **SPH 2D** (`sph`): `ρᵢ = Σ m·W_poly6(rᵢⱼ,h)`, `Pᵢ = max(0, k·250·(ρᵢ − ρ₀))`, `ρ₀ = 0.6·ρ̄`; lực `∇W_spiky`; hạt nảy biên `e = 0.35`.
- **Rayleigh–Bénard & Rayleigh–Taylor** (`rayleigh_benard`, `rayleigh_taylor`): RB `∂ω/∂t + u·∇ω = ν∇²ω + ∂T/∂x`, đo **Nusselt** từ `∂T/∂y` ở bản nóng; RT có `g_eff = g·A` (số Atwood), đo **Mixing Fraction** (`0.2 < ρ < 0.8`).
- **Maxwell 2D FDTD & Plasma/MHD** (`maxwell_2d`, `plasma`, `mhd`): TMz `∂Hₓ/∂t = −c∂E_z/∂y`, `∂E_z/∂t = (c/ε_r)(curl H) − σE_z − J_z`, Yee leapfrog `cΔt ≤ 0.7/√2`, đo **Field Energy** `= mean(Ez²)`; plasma Boris có `ω_c = |q/m|B`, `r_c = v/ω_c`; MHD `B = α(∂_yA, −∂_xA)`.

## 4. Vật lý thống kê, mẫu hình & sinh học

- **Ising 2D** (`ising`): `E = −Σ⟨ᵢⱼ⟩ Jᵢⱼ sᵢ sⱼ − HΣ sᵢ`, Metropolis `P = min(1, exp(−ΔE/T))`; nhiệt độ tới hạn `T_c ≈ 2.269 J/k_B`; đo **|Magnetization|**, `Cv`, `χ`, Binder.
- **Cahn–Hilliard** (`cahn_hilliard`): `∂c/∂t = M∇²μ`, `μ = c³ − c − κ∇²c`; lược đồ Fourier bán ẩn giữ ổn định và bảo toàn khối lượng.
- **Turing / Gierer–Meinhardt** (`turing`): `∂a/∂t = D_a∇²a + ρa²/h/(1 + sa²) − μ_a a`, `∂h/∂t = D_h∇²h + ρa² − μ_h h`; đo **Pattern Contrast**.
- **BZ Oregonator & Physarum** (`bz_reaction`, `slime_mold`): BZ `∂u/∂t = D_u∇²u + (1/ε)[u − u² − fv(u−q)/(u+q)]`, `∂v/∂t = D_v∇²v + u − v`, đo **Excited Fraction**; Physarum Tero–Nakagaki `Qₑ = (Dₑ/Lₑ)Δpₑ`, `dDₑ/dt = |Qₑ|^γ − μDₑ`, đo **Trail Mass**.

## 5. Lượng tử rời rạc, thần kinh & hấp dẫn

- **Quantum walk 1D** (`quantum_walk`): `|ψ(t+1)⟩ = S(I ⊗ C(θ))|ψ(t)⟩`, đồng xu Hadamard `θ = π/4`, `N = 256`; lan truyền tuyến tính theo `t` (nhanh hơn `√t` cổ điển); đo **Spread σ**.
- **Mạng Izhikevich** (`izhikevich_network`): `v' = 0.04v² + 5v + 140 − u + I`, `u' = a(bv − u)`; khi `v ≥ 30 mV` thì `v ← c, u ← u + d`; bước con `0.5 ms`, `I_syn × ≈0.9048`/bước; đo **Firing Rate**.
- **Kuramoto & FitzHugh–Nagumo** (`kuramoto`, `fitzhugh_nagumo`): Kuramoto `dθᵢ/dt = ωᵢ + (K/degᵢ)Σ sin(θⱼ − θᵢ)`, đo tham số trật tự `r`; FHN `∂v/∂t = v − v³/3 − w + D∇²v + I`, `∂w/∂t = ε(v + β − γw)`, đo **Excited Fraction**.
- **Hấp dẫn** (`nbody`, `three_body`, `orbital_resonance`): `aᵢ = Σ Gmⱼ(rⱼ − rᵢ)/(|rⱼ − rᵢ|² + ε²)^{3/2}`; Barnes–Hut `O(N log N)` (`θ ≤ 0.55`) + leapfrog, đo **Energy Drift %**; quỹ đạo hành tinh `ω = R_p^{−3/2}`, đo **Resonant Fraction**.

## Bảng tra nhanh sim → chỉ số chính

| Sim | Chỉ số đo chính | Tham số/ổn định nhớ nhanh |
|---|---|---|
| `lorenz` | Lyapunov λ | RK4, `dt = 0.004`, `σ=10, ρ=28, β=8/3` |
| `wave` | Wave Energy | CFL `cΔt ≤ 0.45`, `λ = c/f` |
| `quantum` | Width σ | Split-step Fourier đối xứng, `⟨ψ|ψ⟩ = 1` |
| `fluid` | Mean Speed | BGK `ω < 1.9`, `ν = (1/ω − ½)/3` |
| `ising` | Magnetization | `T_c ≈ 2.269`, Metropolis/checkerboard/Kawasaki/Wolff |
| `nbody` | Energy Drift % | Barnes–Hut `θ ≤ 0.55`, leapfrog kick–drift–kick |

## 5 mẹo tránh lỗi số học

- **CFL là bắt buộc**: sóng (`wave`) `cΔt ≤ 0.45` ô; Maxwell (`maxwell_2d`) `cΔt ≤ 0.7/√2`; nếu vỡ, giảm `dt` hoặc `time_scale`.
- **Đơn vị quy chuẩn**: nhiều sim dùng `ħ = m = 1` (`quantum`, `gpe`), `c = 0.5` (`maxwell_2d`), `GM_sun = 1` (`orbital_resonance`); `time_scale` chỉ đổi tốc độ thời gian, `dt` là bước cơ sở.
- **Làm mềm lực hấp dẫn (`ε`)**: `ε` quá nhỏ gây bùng nổ năng lượng khi va chạm gần (`nbody`, `three_body`); theo dõi `Energy Drift` để chọn `ε` và `dt` hợp lý.
- **Độ chính xác split-step**: với `quantum`, `dt = 0.02` giữ năng lượng ~1%; giảm `dt` khi tăng `barrier_height` hoặc `potential_strength`.
- **Giới hạn mô hình**: `quantum` dùng hộp tuần hoàn (gói nhanh vòng mép); nhấp chuột bơm biên độ làm `Norm` tăng > 1 đến khi reset; `lorenz`/`rossler` có chốt chống bùng nổ tự reset.
