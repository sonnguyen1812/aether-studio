# Công thức vật lý — Tham chiếu nhanh (Aether)

Tài liệu này tóm tắt phương trình chi phối và cách rời rạc hóa thực sự được cài đặt trong
`crates/aether-core/src/sims/` của Aether, nhóm theo miền vật lý. Mọi công thức dưới đây bám sát
mã nguồn (trường `equation` và thân hàm `step`/`substep`); các điểm dùng đơn vị quy chuẩn hoặc
thang đo riêng của mô phỏng được ghi chú rõ.

## Quy ước chung

- Ký hiệu: `∇²` là Laplacian 5 điểm `(u₋+u₊+v₋+v₊ − 4u)/Δx²` (một số sim lưới điểm ảnh bỏ `Δx²`
  và dùng `Δx = 1`); `Δt` là bước thời gian sau khi nhân `time_scale` và chia bước con (`substeps`)
  để thỏa điều kiện CFL ổn định.
- Hầu hết trường lưới dùng `f32`; các hệ tích phân quỹ đạo (Lorenz, con lắc kép, N-body, ba vật,
  cộng hưởng quỹ đạo) giữ trạng thái `f64`.
- Nhiều sim là mô hình không thứ nguyên (scaled/normalized): `ħ = m = 1` (Schrödinger, GPE),
  `c = 1` (sóng, Maxwell), `GM_sun = 1` (cộng hưởng quỹ đạo), đơn vị pixel (SPH), miền chuẩn hóa
  `[-1.5, 1.5]²` (Kelvin–Helmholtz), `[0, 2π]²` (MHD, PIC).
- Thanh trượt `time_scale` chỉ nhân tốc độ thời gian; thanh `dt` là bước cơ sở của sim.

## 1. Hỗn loạn & cơ học cổ điển

### Lorenz & họ attractor (`lorenz.rs`)
- Lorenz: `dx/dt = σ(y − x)`, `dy/dt = x(ρ − z) − y`, `dz/dt = xy − βz`; mặc định `σ = 10`,
  `ρ = 28`, `β = 8/3`, `dt = 0.004`; tích phân RK4, kèm vector tiếp tuyến (Jacobian) để ước lượng
  số mũ Lyapunov.
- Rössler: `ẋ = −y − z`, `ẏ = x + a·y`, `ż = b + z(x − c)` với `a = σ`, `c = ρ`, `b = β`.
- Aizawa: `ẋ = (z − b)x − d·y`, `ẏ = d·x + (z − b)y`, `ż = c + a·z − z³/3 − (x²+y²)(1 + e·z) + f·z·x³`
  (`d = ρ`, `c = 0.6`, `e = 0.25`, `f = 0.1`).
- Thomas: `ẋ = sin y − b·x`, `ẏ = sin z − b·y`, `ż = sin x − b·z` với `b = β`.

### Con lắc đôi (`double_pendulum.rs`)
- Phương trình Lagrange đầy đủ với `d = θ₁ − θ₂`, `D = 2m₁ + m₂ − m₂cos(2d)`:
  `θ₁'' = [−g(2m₁+m₂)sinθ₁ − m₂g·sin(θ₁−2θ₂) − 2sin(d)·m₂(θ₂'²l₂ + θ₁'²l₁cos d)] / (l₁D)`,
  `θ₂'' = [2sin(d)(θ₁'²l₁(m₁+m₂) + g(m₁+m₂)cosθ₁ + θ₂'²l₂m₂cos d)] / (l₂D)`, trừ thêm `−damping·θ'`.
- RK4 với bước con `h ≤ 0.002`; đơn vị SI (`g = 9.81`, `m`, `l`, góc rad); chạy kèm quỹ đạo bóng
  lệch `10⁻⁶` để ước lượng Lyapunov.

### Chuỗi Fermi–Pasta–Ulam–Tsingou (`fpu_chain.rs`)
- `q̈ᵢ = (qᵢ₊₁ − 2qᵢ + qᵢ₋₁) + α[(qᵢ₊₁−qᵢ)² − (qᵢ−qᵢ₋₁)²] + β[(qᵢ₊₁−qᵢ)³ − (qᵢ−qᵢ₋₁)³]`
  với `N = 128` khối lượng, hai đầu cố định (`q₀ = q₁₂₇ = 0`), `α` phi tuyến bậc hai, `β` bậc bốn.
- Velocity Verlet (kick–drift–kick) với bước con `h ≤ 0.015`, tắt dần tùy chọn.

## 2. Sóng, soliton & cơ học lượng tử

### Sóng 2D tắt dần (`wave.rs`)
- `∂²u/∂t² + 2γ ∂u/∂t = c²∇²u + S(x, y, t)`; rời rạc hiện:
  `uⁿ⁺¹ = [2uⁿ − (1 − γΔt)uⁿ⁻¹ + c²Δt²∇²uⁿ] / (1 + γΔt)`.
- Đơn vị lưới: `c` (ô/s), `γ` (1/s), tần số nguồn `f` (Hz) với nguồn điều hòa
  `S ∝ sin(2πf·t)`; CFL `cΔt ≤ 0.45` ô; lớp sponge biên nhân `0.94`, biên ngoài Dirichlet (hấp thụ)
  hoặc Neumann (phản xạ).

### Soliton KdV (`soliton.rs`)
- `∂u/∂t + 6·nl·u ∂u/∂x + disp·∂³u/∂x³ = 0` (không thứ nguyên, `L = 64`, `N = 256`).
- Split-step Fourier: nửa bước tuyến tính trong không gian `k` nhân `exp(i·disp·(h/2)·k³)`; bước
  phi tuyến RK4 với `∂u/∂t = −3·nl/(2Δx)(uᵢ₊₁² − uᵢ₋₁²) ≈ −6·nl·u·uₓ`.
- Soliton ban đầu `u = A·sech²(κ(x − x₀))`, `κ = √(nl·A/2)`; tắt dần nhân `exp(−damping·h)`.

### Schrödinger 2D (`quantum.rs`)
- `iħ ∂ψ/∂t = [−(ħ²/2m)∇² + V(x, y)]ψ`; lưới `128²`, miền `[−8, 8)²`, `dx = 2·8/128`.
- Split-step Fourier đối xứng: nửa bước thế `exp(−iVΔt/(2ħ))` → bước động năng trong `k`
  `exp(−i·ħk²Δt/(2m))` → nửa bước thế. `ħ`, `m` không thứ nguyên; `V` gồm thế điều hòa
  `½·strength·(x²+y²)` hoặc rào thế `barrier_height·strength` cho khe đôi/ba khe/hầm lượng tử.

### Gross–Pitaevskii 2D (`gpe.rs`)
- `i ∂ψ/∂t = [−½∇² + g|ψ|² + V(r)]ψ` (đơn vị `ħ = m = 1`), lưới `64²`, `L = 16`.
- Split-step: động năng `exp(−i½k²Δt)`; thế `V(r) = ½·k_trap·(r/R_trap)²` cộng rào Gauss
  `6·exp(−r²/(2·0.7²))`, pha phi tuyến `exp(−i(V + g|ψ|²)Δt)` kèm tắt dần `exp(−γΔt)`.

## 3. Thủy động lực học & liên tục

### Lattice Boltzmann D2Q9 (`fluid.rs`)
- `fᵢ(x + cᵢ, t + 1) = fᵢ + ω(fᵢᵉᑫ − fᵢ)`,
  `fᵢᵉᑫ = wᵢρ[1 + 3(cᵢ·u) + 4.5(cᵢ·u)² − 1.5u²]`; độ nhớt `ν = (1/ω − ½)/3`.
- Nổi: `u_y ← u_y − ½·buoyancy·dye`; va chạm BGK tại chỗ, stream kéo + bounce-back `fᵢ ← f_opp`
  trên vật rắn; thuốc nhuộm advect bán Lagrange và suy giảm `×0.999`/bước.

### SPH 2D (`sph.rs`)
- Mật độ `ρᵢ = Σⱼ m·W_poly6(rᵢⱼ, h)`, `W_poly6 = 4/(πh⁸)·(h² − r²)³` với `m = 1`.
- Áp suất `Pᵢ = max(0, k·250·(ρᵢ − ρ₀))`, `ρ₀ = 0.6·ρ̄` (mật độ trung bình).
- Gia tốc `aᵢ = −Σⱼ m(Pᵢ/ρᵢ² + Pⱼ/ρⱼ²)∇W_spiky + μΣⱼ m(vⱼ−vᵢ)·visc`,
  `|∇W_spiky| = 30/(πh⁵)·(h − r)²/r`; đơn vị pixel, hạt va biên với hệ số nảy `0.35`.

### Rayleigh–Bénard (`rayleigh_benard.rs`)
- `∂ω/∂t + u·∇ω = ν∇²ω + ∂T/∂x`, `∂T/∂t + u·∇T = κ∇²T`, `u = ∂ψ/∂y`, `v = −∂ψ/∂x`,
  `∇²ψ = −ω` (SOR `ω_SOR = 1.7`, 10 vòng, `ψ = 0` tại hai bản, tuần hoàn theo `x`).
- Lưới `64×40`, `Δx = 1/40`. Số Rayleigh và Prandtl được gập vào khuếch tán:
  `Ra_eff = Ra·buoyancy`, `ν = √(Pr/Ra_eff)·mult_ν`, `κ = 1/√(Pr·Ra_eff)·mult_κ`; số hạng nổi có
  hệ số 1. Advection upwind; `T ∈ [0, 1]`; Nusselt tính từ `∂T/∂y` tại bản nóng.

### Rayleigh–Taylor (`rayleigh_taylor.rs`)
- `∂ω/∂t + u·∇ω = ν∇²ω + g_eff·∂ρ/∂x` với `g_eff = g·A` (`A` = số Atwood),
  `∂ρ/∂t + u·∇ρ = κ∇²ρ`, `∇²ψ = −ω` (SOR `1.75`, 12 vòng, lưới `96×64`, `Δx = 1`).
- Advection upwind, `ρ ∈ [0, 1]`; vách bên trượt tự do `ω = 0`, vách trên/dưới không trượt theo
  công thức Thom `ω = −2ψ_adj`.

### Kelvin–Helmholtz (`kelvin_helmholtz.rs`)
- Lá xoáy điểm theo Biot–Savart:
  `dxᵢ/dt = −(1/2π)Σⱼ Γⱼ(yᵢ−yⱼ)/(rᵢⱼ² + ε²)`, `dyᵢ/dt = (1/2π)Σⱼ Γⱼ(xᵢ−xⱼ)/(rᵢⱼ² + ε²)`.
- Làm mềm `ε² = 0.002 + 0.02·viscosity`; RK2 midpoint (clamp dịch chuyển `±0.15`/bước); hạt tracer
  advect bởi cùng trường vận tốc; miền chuẩn hóa `[-1.5, 1.5]²`.

## 4. Điện từ & plasma

### Maxwell 2D FDTD TMz (`maxwell_2d.rs`)
- `∂Hₓ/∂t = −c ∂E_z/∂y`, `∂H_y/∂t = c ∂E_z/∂x`,
  `∂E_z/∂t = (c/ε_r)(∂H_y/∂x − ∂Hₓ/∂y) − σE_z − J_z`; lưới `128×96`, `c = C = 0.5` (đơn vị ô/bước).
- FDTD xen kẽ thời gian (leapfrog), `Δt ≤ 0.7/(√2·C)`; `ε_r` tương đối (`ε_bg`, `ε_obs`); sponge
  hấp thụ 6 ô; nguồn CW `sin(0.04·f·t)` hoặc xung Gauss.

### MHD 2D không nén được (`mhd.rs`)
- `∂ω/∂t + {ψ, ω} = α{A, j} + ν∇²ω`, `∂A/∂t + {ψ, A} = η∇²A`,
  với móc Poisson `{f, g} = ∂ₓf·∂_yg − ∂_yf·∂ₓg`, `α = alfven_speed`.
- Miền tuần hoàn `[0, 2π]²`, `N = 64`; `ψ = (−∇²)⁻¹ω` và `j = (−∇²)⁻¹A` giải bằng FFT; trường
  `B = α(∂_yA, −∂ₓA)`; tích phân RK2 với bước CFL (visc + Alfvén).

### PIC tĩnh điện 1D (`plasma_pic.rs`)
- `dE/dx = ρ − n₀`, `dv/dt = (q/m)E`, `dx/dt = v`; `L = 2π`, `N_cell = 64`, `q/m = QM = 1/64`.
- Gán mật độ CIC, `E` tích phân theo trục `x` rồi trừ trung bình; đẩy hạt leapfrog
  kick–drift–kick; biên tuần hoàn.

## 5. Vật lý thống kê & mẫu hình

### Ising 2D (`ising.rs`)
- `E = −Σ⟨ᵢⱼ⟩ Jᵢⱼ sᵢ sⱼ − H Σᵢ sᵢ`, `ΔE = 2sᵢ(J_avg Σ_nn sⱼ + H)`, `P = min(1, exp(−ΔE/T))`.
- Lưới `96²` tuần hoàn; liên kết `Jᵢⱼ = J(1 + σ·noise)` (disorder); bốn động lực: Metropolis,
  checkerboard, Kawasaki, Wolff; nhiệt độ tới hạn mặc định `T_c = 2.269 J/k_B`; đo `Cv`, `χ`, Binder.

### Cahn–Hilliard (`cahn_hilliard.rs`)
- `∂c/∂t = M∇²μ`, `μ = c³ − c − κ∇²c`; lưới `64²` tuần hoàn.
- Lược đồ Fourier bán ẩn: `ĉⁿ⁺¹ = (ĉⁿ − Δt·M·k²·N̂) / [1 + Δt·M·k²(1 + κk²)]`,
  với `N = c³ − 2c` (tách phần tuyến tính `−c` vào mẫu số để ổn định).

### Turing / Gierer–Meinhardt (`turing.rs`)
- `∂a/∂t = D_a∇²a + ρ·a²/h/(1 + s·a²) − μ_a·a`, `∂h/∂t = D_h∇²h + ρ·a² − μ_h·h`.
- Lưới `128²` tuần hoàn; thang hóa: `ρ = 30·feed_rate`, `μ_a = 30·decay_rate`,
  `μ_h = 36·decay_rate`, `s = saturation`; Euler hiện với Laplacian 5 điểm, kẹp `a ∈ [0, 20]`,
  `h ∈ [0.05, 40]`.

### Phản ứng Belousov–Zhabotinsky / Oregonator (`bz_reaction.rs`)
- `∂u/∂t = D_u∇²u + (1/ε)[u − u² − f·v·(u − q)/(u + q)]`, `∂v/∂t = D_v∇²v + u − v`.
- Lưới `128²` tuần hoàn; Euler hiện 4 bước con (`h ≤ 0.08`), kẹp `[0, 4]`; `f = feed_rate`,
  `ε = epsilon`, `q = q_param`.

### Nấm nhầy Physarum (`slime_mold.rs`)
- Kiếm ăn (PTS): cảm biến `S = Φ(1 + 2F) − 3R(1 − 0.9h)` tại trước/trái/phải; rẽ `±Δθ`;
  trường vết `∂Φ/∂t = D∇²Φ − δΦ + deposit` (làm mờ `(4Φ + Σ_nn)/8`, suy giảm `δ`).
- Giải mê cung (Tero–Nakagaki): `Qₑ = (Dₑ/Lₑ)Δpₑ`, cân bằng áp suất Kirchhoff,
  `dDₑ/dt = |Qₑ|^γ − μDₑ` (mã chuẩn hóa `|Qₑ|/q_ref`, `γ = flow_gamma`, `μ = mortality`).
- Dòng chảy nhu động: `τ = |Q|/(r³ + 0.05)`, `r' = rate(τ − 0.4r)`;
  `φ' = ω + (0.8/deg)Σ sin(φⱼ − φ)`; nguồn áp `∝ −v₀ωcosφ`.

## 6. Lượng tử rời rạc, thần kinh & dao động

### Quantum walk 1D (`quantum_walk.rs`)
- `|ψ(t+1)⟩ = S·(I ⊗ C(θ))|ψ(t)⟩`, `C(θ) = [[cosθ, sinθ], [sinθ, −cosθ]]`,
  `S|x, L⟩ = |x−1, L⟩`, `S|x, R⟩ = |x+1, R⟩`; `N = 256` điểm, biên hấp thụ (0).
- Đồng xu Hadamard `θ = π/4`; khử kết hợp: pha ngẫu nhiên theo vị trí trong `±2.5π·decoherence`.

### Mạng Izhikevich (`izhikevich_network.rs`)
- `v' = 0.04v² + 5v + 140 − u + I(t) + I_syn`, `u' = a(bv − u)`; khi `v ≥ 30 mV`:
  `v ← c`, `u ← u + d`; `N = 100` nơ-ron, bước con `0.5 ms`.
- Dòng synapse suy giảm `I_syn × exp(−0.5/5) ≈ 0.9048` mỗi bước con; độ lợi liên kết
  `SYN_GAIN = 0.5`; năm kiểu nơ-ron RS/IB/CH/FS/LTS.

### Kuramoto (`kuramoto.rs`)
- `dθᵢ/dt = ωᵢ + (K/degᵢ)Σ_{j∈N(i)} sin(θⱼ − θᵢ)`; `ωᵢ` phân bố đều trong `[−spread, spread]`.
- Euler hiện với `h = dt`; đồ thị hoàn toàn/đường tròn/ngẫu nhiên; đo tham số trật tự `r`.

### FitzHugh–Nagumo (`fitzhugh_nagumo.rs`)
- `∂v/∂t = v − v³/3 − w + D∇²v + I`, `∂w/∂t = ε(v + β − γw)`; lưới `96²` tuần hoàn.
- Euler hiện với bước con `h ≤ 0.1`; kẹp `v ∈ [−3, 3]`, `w ∈ [−2, 3]`.

## 7. Hấp dẫn & quỹ đạo

### N-body Barnes–Hut (`nbody.rs`)
- `aᵢ = Σⱼ G·mⱼ(rⱼ − rᵢ)/(|rⱼ − rᵢ|² + ε²)^{3/2}`; cây tứ phân với góc mở `θ`; đơn vị quy
  chuẩn `G = 1` (thanh trượt 0.1–5).
- Leapfrog kick–drift–kick; tắt dần mềm `ε` tránh kỳ dị; chẩn đoán năng lượng mỗi 6 bước.

### Ba vật (`three_body.rs`)
- `rᵢ'' = G Σ_{j≠i} mⱼ(rⱼ − rᵢ)/(|rⱼ − rᵢ|² + ε²)^{3/2}`; velocity Verlet 8 bước con
  `h ≤ 0.002`; preset figure-eight, Lagrange, hỗn loạn, Burrau (`m = [3, 4, 5]`).

### Cộng hưởng quỹ đạo / bài toán 3 vật hạn chế (`orbital_resonance.rs`)
- `r'' = −r/r³ + GM_p[(r_p − r)/|r_p − r|³ − r_p/R_p³]` với `GM_sun = 1` (quy chuẩn), `GM_p = planet_mass`.
- Hành tinh chuyển động tròn đều chính xác `ω = R_p^{−3/2}`; tiểu hành tinh khối lượng 0 tích phân
  leapfrog kick–drift–kick, `h ≤ 0.015`; thiên thạch bay khỏi `r > 12` được tái sinh.
