# Danh mục mô phỏng vật lý Aether (Tiếng Việt)

Tài liệu liệt kê đầy đủ **89 mô phỏng** hiện có trong lõi `aether-core`, được phân nhóm theo lĩnh vực vật lý. Mọi mã định danh (`id`), tên gọi tiếng Việt và phương trình chi phối được đối chiếu trực tiếp từ `META` trong `crates/aether-core/src/sims/*.rs` và tệp dịch `web/i18n_sims_*.js`.

## Mục lục theo nhóm lĩnh vực

1. [Trọng lực, Thiên văn & Thuyết tương đối](#1-trọng-lực-thiên-văn--thuyết-tương-đối) — 9 mô phỏng
2. [Cơ học cổ điển & Vật rắn biến dạng](#2-cơ-học-cổ-điển--vật-rắn-biến-dạng) — 7 mô phỏng
3. [Chất lưu & Thủy động lực](#3-chất-lưu--thủy-động-lực) — 10 mô phỏng
4. [Sóng, Âm học & Soliton](#4-sóng-âm-học--soliton) — 4 mô phỏng
5. [Quang học](#5-quang-học) — 2 mô phỏng
6. [Điện từ, Plasma & Từ học](#6-điện-từ-plasma--từ-học) — 7 mô phỏng
7. [Vật lý lượng tử & Nguyên tử](#7-vật-lý-lượng-tử--nguyên-tử) — 5 mô phỏng
8. [Nhiệt động lực học & Truyền nhiệt](#8-nhiệt-động-lực-học--truyền-nhiệt) — 2 mô phỏng
9. [Vật lý thống kê & Động lực phân tử](#9-vật-lý-thống-kê--động-lực-phân-tử) — 10 mô phỏng
10. [Hỗn loạn & Động lực phi tuyến](#10-hỗn-loạn--động-lực-phi-tuyến) — 6 mô phỏng
11. [Hóa học, Hoa văn & Phát sinh hình thái](#11-hóa-học-hoa-văn--phát-sinh-hình-thái) — 7 mô phỏng
12. [Tăng trưởng, Sinh học & Tập thể](#12-tăng-trưởng-sinh-học--tập-thể) — 7 mô phỏng
13. [Hệ phức hợp & Địa vật lý](#13-hệ-phức-hợp--địa-vật-lý) — 8 mô phỏng
14. [Fractal & Hình học phân dạng](#14-fractal--hình-học-phân-dạng) — 3 mô phỏng

---

## 1. Trọng lực, Thiên văn & Thuyết tương đối

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `nbody` | Trọng lực N vật thể | `a_i = Σ_j G m_j (r_j - r_i) / (\|r_j - r_i\|² + ε²)^{3/2}` | Hệ N thiên thể tương tác hấp dẫn bằng cây tứ phân Barnes-Hut và bước leapfrog symplectic: va chạm thiên hà, hệ mặt trời, ba vật hình số 8. |
| `orbital3d` | Cơ học quỹ đạo 3D | `a_i = Σ_j G m_j (r_j - r_i) / (\|r_j - r_i\|² + ε²)^{3/2}` | Hộp cát quỹ đạo 3D có camera phối cảnh, tích phân leapfrog và vệt quỹ đạo chiếu 3D. |
| `three_body` | Bài toán ba vật thể | `r_i'' = G Σ_{j≠i} m_j (r_j − r_i) / (\|r_j − r_i\|² + ε²)^{3/2}` | Ba khối lượng điểm hấp dẫn lẫn nhau: quỹ đạo tuần hoàn hình số 8, quỹ đạo tam giác Lagrange và va chạm gần hỗn loạn. |
| `spiral_galaxy` | Sóng mật độ thiên hà xoắn ốc | `Phi = v_c^2 ln(r) + A cos(m(theta - Omega_p t) - k ln r)` | Mô hình sóng mật độ Lin-Shu 2D trong thế năng lôgarit tạo các nhánh xoắn ốc quay. |
| `precession` | Tiến động quỹ đạo | `a = -GM r/r³ - g·GM·h² r/r⁵` | Tiến động điểm cận nhật theo hiệu chỉnh tương đối tính 1/r⁴ dưới dạng quỹ đạo hoa hồng (Sao Thủy / sao S2). |
| `blackhole` | Thấu kính hấp dẫn lỗ đen | `alpha = 4GM/(c^2 b), b_crit = (3*sqrt(3)/2) Rs, theta_E = sqrt(4 Rs / D)` | Bẻ cong tia sáng Schwarzschild từng điểm ảnh: bóng đen, vòng photon, vòng Einstein, thấu kính nền sao và đĩa bồi tụ Doppler. |
| `grav_wave` | Sóng hấp dẫn Chirp | `f_orb = sqrt(GM/a^3), h ~ (M/a)/D, da/dt = -(64/5) m1 m2 M / a^3` | Hệ sao đôi gọn xoắn vào nhau phát sóng hấp dẫn tứ cực với tần số chirp tăng dần. |
| `relativity` | Hiệu ứng Doppler tương đối | `D = 1 / (γ (1 − β cos θ)), γ = 1 / √(1 − β²)` | Mặt sóng ánh sáng từ nguồn chuyển động tương đối tính: co Lorentz, dịch Doppler, quang sai và đồng hồ giãn thời gian. |
| `orbital_resonance` | Cộng hưởng quỹ đạo (3 vật thể hạn chế) | `r'' = -GM_sun r / \|r\|^3 + GM_p [(r_p - r)/\|r_p - r\|^3 - r_p/R_p^3]` | Vành đai tiểu hành tinh dưới Mặt Trời và hành tinh kiểu Sao Mộc: khe Kirkwood, bẫy Trojan L4/L5, cộng hưởng 3:2 Plutinos. |

## 2. Cơ học cổ điển & Vật rắn biến dạng

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `cloth` | Vải lò xo - khối lượng | `x_{t+1} = 2x_t - x_{t-1} + a·Δt²; F = -k(\|p_j - p_i\| - L₀) + P·n̂` | Vải mô phỏng Verlet với lò xo kết cấu, cắt, uốn, gió nhiễu, bơm áp suất, xé rách và va chạm sàn/cầu/tự thân. |
| `coupled_pendulums` | Chuỗi con lắc liên kết | `θ_i'' = −(g/L) sin θ_i + κ(θ_{i+1} − 2θ_i + θ_{i−1}) − γ θ_i'` | Chuỗi con lắc nối bằng lò xo yếu: mode chuẩn, truyền năng lượng phách và gói sóng tán sắc dọc mạng. |
| `double_pendulum` | Con lắc kép hỗn loạn | `θ1'' = (−g(2m1+m2)sinθ1 − m2 g sin(θ1−2θ2) − 2sin(θ1−θ2)m2(θ2'^2 l2 + θ1'^2 l1 cos(θ1−θ2))) / (l1(2m1+m2−m2cos2(θ1−θ2)))` | Hai thanh cứng và hai quả nặng theo phương trình Lagrange chính xác: nhạy cảm điều kiện đầu, lật vòng và vệt không gian pha. |
| `elastic_beam` | Oằn dầm đàn hồi | `ρ A ü = ∂/∂x(EI ∂²u/∂x²) + ρ A g, \|p_{i+1} - p_i\| = L0` | Thanh đàn hồi rời rạc biến dạng lớn (elastica): võng công-xôn, oằn Euler, võng cầu và vòm bật vượt (snap-through). |
| `rigid_body` | Động lực học vật rắn | `I₁ω̇₁ = (I₂−I₃)ω₂ω₃ + τ₁, q̇ = ½ q ⊗ (0, ω)` | Phương trình Euler 3D không mô-men với định hướng quaternion, hiệu ứng lật Dzhanibekov, trục quán tính chính và chẩn đoán năng lượng. |
| `magnetic_pendulum` | Hỗn loạn con lắc từ | `a = -k*pull*r - c*v + sum s*(m_i - r)/(\|m_i - r\|^2 + eps^2)^(3/2)` | Quả lắc từ 2D với vệt chuyển động và bản đồ lưu vực hút phân dạng. |
| `fpu_chain` | Chuỗi phi tuyến FPU | `q̈ᵢ = (qᵢ₊₁ − 2qᵢ + qᵢ₋₁) + α[(qᵢ₊₁−qᵢ)² − (qᵢ−qᵢ₋₁)²] + β[(qᵢ₊₁−qᵢ)³ − (qᵢ−qᵢ₋₁)³]` | Mạng Fermi–Pasta–Ulam–Tsingou 128 khối lượng với lò xo bậc hai/bậc bốn: lan truyền năng lượng và tái hiện Fermi. |

## 3. Chất lưu & Thủy động lực

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `fluid` | Chất lưu Boltzmann mạng | `f_i(x+c_i,t+1) = f_i - ω(f_i - f_i^eq(ρ,u)), ν = (1/ω - 1/2)/3` | Chất lưu D2Q9 va chạm BGK, vật cản phản xạ ngược, vận chuyển thuốc nhuộm, lực nổi nhiệt và kéo chuột tương tác. |
| `sph` | Hạt lỏng SPH | `ρ_i = Σ m W_poly6(r,h), a_i = -Σ m (P_i/ρ_i² + P_j/ρ_j²) ∇W_spiky + μ Σ m (v_j-v_i)/ρ_j ∇²W` | Thủy động lực hạt trơn 2D dùng hạt nhân Poly6/Spiky và bảng băm không gian để tính mật độ, áp suất, nhớt. |
| `vortex` | Động lực học xoáy điểm | `dx_i/dt = Σ_j Γ_j (y_i−y_j)/r², dy_i/dt = −Σ_j Γ_j (x_i−x_j)/r², H = −Σ_{i<j} Γ_i Γ_j ln r_ij` | Xoáy điểm lý tưởng 2D Hamiltonian có lõi làm mềm, lưu số tô màu theo dấu, cấu hình lưỡng cực và đường xoáy Karman. |
| `kelvin_helmholtz` | Bất ổn định Kelvin–Helmholtz | `dx_i/dt = −(1/2π) Σ_{j≠i} Γ_j (y_i−y_j)/r²_{ij}, dy_i/dt = (1/2π) Σ_{j≠i} Γ_j (x_i−x_j)/r²_{ij}` | Lớp cắt 2D của các xoáy điểm rời rạc: bất ổn định cuộn lớp xoáy thành các cuộn sóng và nhập xoáy. |
| `rayleigh_benard` | Đối lưu Rayleigh–Bénard | `∂ω/∂t + u·∇ω = ν∇²ω + Ra·∂T/∂x, ∂T/∂t + u·∇T = κ∇²T, u = ∇×ψ, ∇²ψ = −ω` | Đối lưu nhiệt Boussinesq 2D giữa bản nóng dưới và bản lạnh trên: dẫn nhiệt chuyển sang cột nhiệt và cuộn đối lưu trên ngưỡng Ra tới hạn. |
| `airfoil` | Dòng chảy cánh Joukowski | `z = ζ + a²/ζ, Γ = 4πRU sin(α+β), Cp = 1 - \|V\|²/U²` | Dòng thế lý tưởng 2D quanh cánh Joukowski qua ánh xạ bảo giác; kéo dọc để đổi góc tấn. |
| `shock_tube` | Ống sốc Euler 1D | `∂U/∂t + ∂F(U)/∂x = 0, U = [ρ, ρu, E], F = [ρu, ρu² + p, u(E + p)], p = (γ-1)(E - ρu²/2)` | Phương trình Euler nén được 1D với thông lượng HLL và CFL: sóng sốc, mặt tiếp xúc và sóng hiếm hiện trên đồ thị không-thời gian. |
| `porous_flow` | Dòng Darcy trong môi trường xốp | `div(K grad p) = 0, v = -(K/mu) grad p` | Dòng Darcy 2D qua môi trường xốp không đồng nhất kèm vận chuyển thuốc nhuộm thụ động. |
| `ocean_wave` | Sóng biển phi tuyến | `omega^2 = g*k + sigma*k^3` | Phổ sóng biển Stokes/Gerstner có phân tán trọng lực - mao dẫn, nổi phao theo quỹ đạo và nhiễu xung. |
| `rayleigh_taylor` | Bất ổn định Rayleigh–Taylor | `∂ω/∂t + u·∇ω = ν∇²ω − g A ∂ρ/∂x, ∂ρ/∂t + u·∇ρ = κ∇²ρ, ∇²ψ = −ω` | Bản cài đặt đầy đủ Wave 35: chất lưu nặng trên chất lưu nhẹ cuộn thành bong bóng nấm và ngón tay, theo dõi phân số trộn. |

## 4. Sóng, Âm học & Soliton

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `wave` | Giao thoa sóng | `∂²u/∂t² + 2γ ∂u/∂t = c² ∇²u + S(x, y, t)` | Phương trình sóng tắt dần 2D bằng sai phân hữu hạn: giao thoa hai khe Young, nguồn điểm, mode dừng và nón Mach. |
| `soliton` | Soliton KdV | `∂u/∂t + 6·nl·u ∂u/∂x + disp·∂³u/∂x³ = 0, u = (2κ²/nl) sech²(κ(x - 2·disp·nl·A·t))` | Phương trình Korteweg-de Vries 1D giải bằng split-step Fourier + RK4: soliton va chạm đàn hồi giữ nguyên hình dạng trên đồ thị không-thời gian. |
| `sine_gordon` | Soliton Sine-Gordon | `∂²u/∂t² = c² ∂²u/∂x² - m·sin(u) - γ ∂u/∂t` | Phương trình sine-Gordon 1D trên vòng tuần hoàn bằng leapfrog: kink, antikink, breather và gói phonon. |
| `chladni` | Hình Chladni trên bản rung | `∇⁴u = k⁴u, ψ = sin(mπx)sin(nπy) or J_m(kr)cos(mθ)` | Mode riêng bản rung 2D hình chữ nhật và tròn, chồng chập mode và hạt cát lắng trên đường nút bằng hạ gradient. |

## 5. Quang học

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `rayoptics` | Phòng thí nghiệm quang hình học | `n1 sin(theta1) = n2 sin(theta2), 1/f = 1/do + 1/di` | Truy vết tia hình học 2D: gương, thấu kính mỏng, khúc xạ Snell và tán sắc lăng kính. |
| `fourier_optics` | Quang học Fourier & Nhiễu xạ | `I = \|FFT(aperture)\|^2, Fresnel = \|IFFT(FFT(a) * exp(-i pi lambda z (fx^2+fy^2)))\|^2` | Nhiễu xạ vô hướng 2D qua FFT trên lưới 64×64: hình ảnh Fraunhofer và Fresnel từ các khẩu độ. |

## 6. Điện từ, Plasma & Từ học

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `electrostatic` | Tĩnh điện 2D | `∇²φ = -ρ/ε₀, E = -∇φ, U = ½∫\|E\|² dA` | Bộ giải Poisson/Laplace 2D bằng SOR: đặt/kéo điện tích, vẽ vật dẫn nối đất để quan sát lưỡng cực, tụ điện, tứ cực và lồng Faraday. |
| `em_wave` | Sóng điện từ Maxwell 1D | `∂B_z/∂t = -∂E_y/∂x, ∂E_y/∂t = -(1/ε) ∂B_z/∂x, ε = n²` | Bộ giải Maxwell FDTD 1D (lưới Yee cho E_y, B_z) biên hấp thụ Mur: phản xạ/truyền qua phiến điện môi, hốc Fabry-Perot và sóng đứng. |
| `plasma` | Plasma hạt tích điện | `m dv/dt = q (E + v x B), dx/dt = v` | Hạt tích điện đẩy bởi thuật toán Boris trong điện/từ trường: trôi ExB, gương từ, bẫy Penning, quỹ đạo lưỡng cực và Coulomb. |
| `plasma_pic` | Plasma PIC (1D) | `dE/dx = rho - n0, dv/dt = E, dx/dt = v` | Mô phỏng particle-in-cell tĩnh điện 1D tuần hoàn với phân bổ CIC, trường E từ Poisson và bước leapfrog. |
| `mhd` | Thủy động lực học từ (MHD) | `ω_t + {ψ,ω} = {A,j} + ν∇²ω, A_t + {ψ,A} = η∇²A` | MHD không nén được 2D dạng độ xoáy - thông lượng từ (ω, A) với bộ giải Poisson phổ. |
| `spin_wave` | Sóng spin & magnon | `ds_i/dt = -s_i × H_eff - α s_i × (s_i × H_eff), H_eff = J(s_{i-1}+s_{i+1}) + B ẑ + K(s_i·e)e + h_drive` | Chuỗi spin Heisenberg cổ điển 1D tiến hóa theo Landau-Lifshitz-Gilbert dưới trao đổi, trường Zeeman, dị hướng, tắt dần và kích từ dao động. |
| `maxwell_2d` | Maxwell FDTD 2D | `∂Hx/∂t = -∂Ez/∂y, ∂Hy/∂t = ∂Ez/∂x, ∂Ez/∂t = (1/ε)(∂Hy/∂x - ∂Hx/∂y - Jz)` | FDTD TMz lưới Yee 2D: giao thoa hai khe, thấu kính điện môi, ống dẫn sóng, khoang cộng hưởng và tán xạ. |

## 7. Vật lý lượng tử & Nguyên tử

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `quantum` | Gói sóng lượng tử | `iℏ ∂ψ/∂t = [-(ℏ²/2m)∇² + V(x,y)] ψ` | Tiến hóa Schrödinger 2D bằng split-step Fourier: gói Gauss qua hai khe, xuyên hầm rào, dao động trong bẫy điều hòa hoặc vẽ gói sóng mới. |
| `hydrogen` | Quỹ đạo nguyên tử Hydro | `ψ_nlm(r,θ,φ) = R_nl(r) Y_lm(θ,φ), E_n = -13.6 / n² eV` | Mặt cắt 2D hàm sóng hydro \|ψ_nlm\|² với cầu điều hòa thực, đa thức Laguerre xuyên tâm, pha theo màu và đường đồng mức nút. |
| `gpe` | Ngưng tụ Bose–Einstein | `i ∂ψ/∂t = [-1/2 ∇² + g\|ψ\|² + V(r)] ψ` | Phương trình Gross-Pitaevskii 2D giải bằng split-step Fourier: khắc xoáy lượng tử, soliton tối, mode thở, dao động lưỡng cực và rối lượng tử. |
| `bloch` | Dao động Bloch | `i ∂ψ/∂t = [-1/2 ∂²/∂x² + V₀ cos(2πx/a) - F x] ψ` | Gói sóng lượng tử 1D trên vòng tuần hoàn dưới mạng cosin và lực hằng, giải bằng split-step Fourier. |
| `quantum_walk` | Bước đi lượng tử rời rạc | `\|ψ(t+1)⟩ = S · (I ⊗ C(θ)) \|ψ(t)⟩, C(θ)=[[cosθ, sinθ],[sinθ, −cosθ]], S\|x,L⟩=\|x−1,L⟩, S\|x,R⟩=\|x+1,R⟩` | Bước đi lượng tử 1D với toán tử coin điều chỉnh được: lan truyền ballistic σ ∝ t và chuyển sang khuếch tán khi khử kết hợp. |

## 8. Nhiệt động lực học & Truyền nhiệt

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `heat_flow` | Truyền nhiệt | `dT/dt = div(k(x,y) grad T) + S(x,y)` | Khuếch tán nhiệt 2D trong môi trường không đồng nhất có nguồn, điểm thu nhiệt và cọ vẽ. |
| `heat_engine` | Động cơ nhiệt | `W = Q_in - Q_out, eta = W / Q_in` | Động cơ piston khí lý tưởng với giản đồ PV, hai hồ chứa nhiệt độ và tính hiệu suất chu trình. |

## 9. Vật lý thống kê & Động lực phân tử

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `ising` | Mô hình Ising | `E = -sum J_ij s_i s_j - H sum s_i, P = min(1, exp(-dE/T))` | Ising Monte Carlo 2D với Metropolis, bàn cờ, Kawasaki, cụm Wolff, liên kết rối loạn và quan sát Cv/chi/Binder trực tiếp. |
| `ising_3d` | Mô hình Ising 3D | `H = −J Σ_<ij> s_i s_j − h Σ_i s_i, P(ΔE) = exp(−ΔE / k_B T), ΔE = 2 s_i (J Σ_nn s_j + h)` | Ising lập phương 3D bằng Metropolis: từ hóa tự phát, vách miền và chuyển pha sắt từ gần Tc ≈ 4.51 J. |
| `sandpile` | Đống cát Abel | `z(x,y) ≥ 4 ⇒ z(x,y) −= 4, z(neighbors) += 1` | Đống cát Abel 2D ngưỡng lật 4 với hiệu chỉnh nền, theo dõi lở tuyết và tự tổ chức tới hạn. |
| `hard_disks` | Động lực học phân tử đĩa cứng | `m v' = m v + 2(v·n)n (elastic), T = ⟨v²⟩/2, f(v) = (v/T) e^{−v²/2T}` | Khí đĩa cứng 2D va chạm đàn hồi đĩa-đĩa và tường, điều nhiệt co vận tốc và biểu đồ vận tốc so với phân bố Maxwell-Boltzmann 2D. |
| `molecular_dynamics` | Động lực học phân tử Lennard-Jones | `U(r)=4*eps*((sigma/r)^12-(sigma/r)^6), F=24*eps*(2*(sigma/r)^12-(sigma/r)^6)/r^2*dr` | Chất lưu Lennard-Jones 2D tích phân velocity Verlet, điều nhiệt và hàm phân bố xuyên tâm g(r). |
| `brownian` | Chuyển động Brown & Langevin | `dx = (v_drift - (k/γ)x + v_active) dt + √(2kT/γ) dW ; MSD(t) = 4Dt, D = kT/γ` | Hạt Langevin quá tắt 2D có ma sát, nhiễu nhiệt, bẫy quang, dòng trôi và tự đẩy; vệt chuyển động kèm đồ thị MSD(t) so với 4Dt. |
| `galton` | Bàn Galton & Monte Carlo | `B(k) = C(n,k) p^k (1-p)^(n-k), N(x) ~ exp(-(x-np)^2 / 2np(1-p))` | Bi rơi qua lưới chốt tam giác lệch trái/phải thành cột phân bố nhị thức kèm đường chuẩn; có thêm chế độ Monte Carlo tính Pi và bước ngẫu nhiên 2D. |
| `percolation` | Thấm & cụm liên kết | `p_c(site, square) = 0.592746; P_inf = S_max / N` | Thấm site/bond 2D trên mạng với union-find gán nhãn cụm, phát hiện cụm xuyên thấu và ngưỡng p_c ≈ 0.5927. |
| `phonon_lattice` | Mạng Phonon 2D | `m u'' = k sum_nn (u_j - u_i), omega(k) = 2 sqrt(k/m) \|sin(k a / 2)\|` | Mạng vuông 2D gồm khối lượng và lò xo: mode chuẩn, phân tán phonon và dao động nhiệt. |
| `stochastic_resonance` | Cộng hưởng ngẫu nhiên | `V(x) = barrier*(x^2 - x0^2)^2/x0^4 - drive_amp*x*cos(2*pi*drive_freq*t)` | Hạt trong thế lưỡng ổn được kích tuần hoàn kèm tắt dần và nhiễu Gauss: nhiễu tối ưu giúp nhảy ổ đồng bộ với tín hiệu yếu. |

## 10. Hỗn loạn & Động lực phi tuyến

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `lorenz` | Hấp dẫn lạ | `Lorenz: dx/dt = σ(y − x), dy/dt = x(ρ − z) − y, dz/dt = xy − βz` | Bốn hệ hấp dẫn lạ 3D cổ điển tích phân RK4: kéo chuột xoay góc chiếu, cuộn để thu phóng, xem quỹ đạo giãn và gấp theo cánh bướm. |
| `pendulum` | Con lắc kép hỗn loạn | `(m₁+m₂)l₁²θ̈₁ + m₂l₁l₂ cos(θ₁−θ₂)θ̈₂ = −m₂l₁l₂θ̇₂² sin(θ₁−θ₂) − (m₁+m₂)g l₁ sin θ₁` | Con lắc kép RK4 với vệt phát sáng, tập hợp bóng ma tách khỏi nhau từ sai lệch đầu cực nhỏ và theo dõi bảo toàn năng lượng. |
| `chaos_map` | Ánh xạ hỗn loạn & phân nhánh | `x_{n+1} = r x_n (1 − x_n); Hénon: x' = 1 − a x² + y, y' = 0.3x; Standard: p' = p + K sin θ` | Các ánh xạ hỗn loạn rời rạc: phân nhánh logistic, đường Lyapunov, quỹ đạo mạng nhện, ánh xạ Hénon, chuẩn và lều. |
| `billiards` | Bi-a hỗn loạn | `p(t+dt) = p + v dt, v' = v − 2(v·n)n (\|v\| conserved)` | Bi-a hỗn loạn 2D trên bàn Sinai vuông, sân vận động Bunimovich, tròn, nấm và tam giác Sinai: phản xạ đàn hồi bảo toàn tốc độ trong khi quỹ đạo lân cận tách theo hàm mũ. |
| `chua_circuit` | Mạch Chua | `x' = α(y − x − f(x)), y' = x − y + z, z' = −βy, f(x) = m1 x + ½(m0 − m1)(\|x+1\| − \|x−1\|)` | Mạch hỗn loạn tự trị với diode Chua tuyến tính từng khúc tạo hấp dẫn hai cuộn (double-scroll) trong không gian pha 3D. |
| `rossler_attractor` | Hấp dẫn Rössler | `dx/dt = −y − z, dy/dt = x + a y, dz/dt = b + z(x − c)` | Hấp dẫn hỗn loạn một cuộn với đỉnh z nhọn, nhân đôi chu kỳ và chế độ phễu. |

## 11. Hóa học, Hoa văn & Phát sinh hình thái

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `reaction` | Phản ứng - Khuếch tán | `GS: u_t=Du*lap(u)-u*v^2+F(1-u), v_t=Dv*lap(v)+u*v^2-(F+k)v \| FHN/Barkley: excitable spiral waves` | Môi trường Gray-Scott, FitzHugh-Nagumo, Brusselator và Barkley tạo hoa san hô, phân bào, mê cung, soliton và sóng xoắn. |
| `bz_reaction` | Phản ứng Belousov–Zhabotinsky | `∂u/∂t = D_u∇²u + (1/ε)(u − u² − f v (u−q)/(u+q)), ∂v/∂t = D_v∇²v + u − v` | Môi trường Oregonator kích hoạt: sóng hoạt chất tự xúc tác, đuôi trơ và sóng xoắn quay trong phản ứng Belousov–Zhabotinsky. |
| `cahn_hilliard` | Phân tách pha Cahn-Hilliard | `dc/dt = M*lap(mu), mu = c^3 - c - kappa*lap(c)` | Phân tách spinodal và thô hóa hỗn hợp hai pha trên lưới tuần hoàn 64×64; kéo trái thêm pha, kéo phải bớt pha. |
| `turing` | Hoa văn Turing (Phát sinh hình thái) | `∂a/∂t = D_a∇²a + ρ(a²/h − μ_a a), ∂h/∂t = D_h∇²h + ρ(a² − μ_h h)` | Phản ứng-khuếch tán chất hoạt hóa và ức chế Gierer–Meinhardt: hoạt hóa tầm ngắn, ức chế tầm xa tạo đốm, sọc và hoa văn mê cung. |
| `lenia` | Tự động thể liên tục Lenia | `A(t+1) = clamp(A + dt * (2*exp(-((K*A - mu)/sigma)^2) - 1), 0, 1)` | Tự động ô bào liên tục 2D: hạt nhân vòng bán kính chuẩn hóa chập trên trường sống, hàm tăng trưởng Gauss tạo mẫu tự tổ chức mượt. |
| `crystal_growth` | Mọc tinh thể nhánh cây | `dT/dt = D * nabla^2 T, P_attach ~ p * (1 + A cos(n theta)) * (T_supercool / T_ambient)` | Mọc tinh thể nhánh cây giới hạn khuếch tán dị hướng, cạn quá lạnh, dị hướng sức căng bề mặt với đối xứng 6, 4 hoặc đẳng hướng. |
| `quasicrystal` | Quasicrystal & Nhiễu xạ | `psi(r) = sum_i cos(k_i . r + phi_i), k_i at 2 pi i / n; I(q) = log(1 + \|FFT(psi)\|^2)` | Mẫu sóng phẳng bán tuần hoàn n tia và ảnh nhiễu xạ FFT của nó hiển thị đối xứng quasicrystal. |
| `phyllotaxis` | Sắp xếp lá góc vàng | `r_n = sqrt(n / N), θ_n = n · α` | Mầm lá phân bố theo góc phân kỳ kèm lực kéo xoắn ốc tạo chuỗi Fibonacci và các mẫu xoắn ốc tự nhiên. |

## 12. Tăng trưởng, Sinh học & Tập thể

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `dla` | Kết tụ giới hạn khuếch tán (DLA) | `N(R) ~ R^Df, walker sticks with probability p on 4-neighbor contact` | Hạt đi bộ ngẫu nhiên bám dính khi chạm cụm tạo kết tụ phân dạng: DLA xuyên tâm, cây, Eden, thấm site và DLA có hướng. |
| `boids` | Đàn chim Boids (Flocking) | `v' = w_s S + w_a A + w_c C, φ = \|Σ v̂_i\| / N` | Mô hình đàn chim Reynolds với tách biệt, căn chỉnh, gắn kết cùng điểm hút/đẩy tương tác. |
| `kuramoto` | Đồng bộ hóa Kuramoto | `dθ_i/dt = ω_i + (K/N) Σ_j sin(θ_j - θ_i)` | Các dao động pha liên kết trên vòng tròn: đồng bộ tự phát và động lực tham số trật tự. |
| `physarum` | Nấm nhầy Physarum | `∂Φ/∂t = D∇²Φ − δΦ + Σ q·δ(x−x_i), θ' = θ + Δθ·sign(Φ_R − Φ_L)` | Hàng nghìn tác nhân nấm nhầy cảm nhận hóa chất ở ba góc, bám mạnh nhất, tiết pheromone và khuếch tán trên lưới tuần hoàn. |
| `slime_mold` | Nấm nhầy (Physarum polycephalum) | `dD/dt = \|Q\|^γ − μD, Q = (D/L)Δp, ∂Φ/∂t = D∇²Φ − δΦ + deposit, θ' = θ ± Δθ` | Thể biến dạng Physarum polycephalum: tập thể săn hóa hướng hóa tăng cường mạch, mạng dòng chảy thích nghi Tero–Nakagaki giải mê cung và bộ nhớ tập nhiễm. |
| `fitzhugh_nagumo` | Môi trường kích hoạt FitzHugh–Nagumo | `∂v/∂t = v − v³/3 − w + D∇²v + I, ∂w/∂t = ε(v + β − γw)` | Mô hình dây thần kinh hai biến FitzHugh–Nagumo trên mô 2D: xung điện thế hoạt động lan truyền, đuôi trơ và sóng xoắn quay. |
| `izhikevich_network` | Mạng Nơ-ron Tăng Vọt Izhikevich | `v' = 0.04v² + 5v + 140 − u + I(t), u' = a(bv − u); if v ≥ 30 mV: v ← c, u ← u + d` | Bản cài đặt đầy đủ Wave 35: mạng 100 nơ-ron tăng vọt Izhikevich với synapse kích thích/ức chế, điện thế màng và nhịp quần thể nổi lên. |
| `hopfield` | Trí Nhớ Mạng Hopfield | `w_ij = (1/N) Σ_μ ξ_i^μ ξ_j^μ (i≠j), E = −½ Σ w_ij s_i s_j, s_i ← sign(Σ_j w_ij s_j)` | Bộ nhớ liên tưởng Hopfield: trọng số Hebb lưu mẫu điểm ảnh, cập nhật bất đồng bộ hạ độ dốc năng lượng để khôi phục mẫu nhiễu. |

## 13. Hệ phức hợp & Địa vật lý

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `celauto` | Vườn tự động ô bào | `s(t+1) = F(N(s(t), r), s(t))` | Vườn tự động ô bào trên mặt xuyến: Conway Life, HighLife, Brian's Brain, Rule 110, Wireworld và Kiến Langton kèm cọ vẽ và chỉ số trực tiếp. |
| `traffic` | Giao thông ô tô (CA Nagel–Schreckenberg) | `v ← min(v + 1, v_max, gap); p_brake ⇒ v − 1; x ← x + v (mod L)` | Tự động ô bào giao thông đa làn trên đường vòng Nagel-Schreckenberg với xe tự hành, chuyển làn và tắc nghẽn ma. |
| `epidemic` | Mô phỏng dịch bệnh SIR không gian | `dS/dt=-beta*S*I/N-v, dI/dt=beta*S*I/N-gamma*I, dR/dt=gamma*I, Reff=R0*S/N` | Dịch bệnh tự động ô bào SIR/SEIR không gian (S/I/R/V); kéo trái lây nhiễm, kéo phải cách ly (hồi phục). |
| `falling_sand` | Cát rơi tự động ô bào | `x(t+1) = F(x(t), neighbors); sand/water/oil settle downward, fire/steam rise` | Hộp cát bột và chất lỏng tự động ô bào: cát dồn, nước chảy, lửa cháy, bốc hơi, hơi nước ngưng tụ và cây mọc. |
| `wildfire` | Lan truyền cháy rừng tự động ô bào | `P(burn) = p0 * fuel * (1 - moisture) * (1 + w·u) * exp(k * dh)` | Cháy rừng tự động ô bào trên bản đồ độ cao nhiễu: nhiên liệu, lửa, tàn bay theo gió, tro và dải nước chắn lửa. |
| `lotka_volterra` | Mô Hình Săn Mồi–Con Mồi Lotka–Volterra | `dx/dt = αx − βxy, dy/dt = δxy − γy` | Động lực quần thể săn mồi–con mồi liên kết với quỹ đạo đóng trong không gian pha và dao động lệch pha theo thời gian. |
| `erosion` | Xói mòn địa hình thủy lực | `capacity = max(-Δh · v · w, c_min); erode = min((capacity − s)·k_e, −Δh)` | Bản đồ độ cao phân dạng thủ tục bị hàng nghìn giọt nước chảy xuống dốc bào mòn, lắng trầm tích ở thung lũng rồi bốc hơi. |
| `seismic` | Sóng đàn hồi địa chấn 2D | `ρ ∂v/∂t = ∇·σ, ∂σ/∂t = λ(∇·v)I + μ(∇v + ∇vᵀ)` | Truyền sóng đàn hồi P-SV 2D bằng FDTD lưới so le vận tốc-ứng suất với mặt tự do, vỏ phân lớp, khuếch đại bồn trũng, đứt gãy và bài toán Lamb. |

## 14. Fractal & Hình học phân dạng

| ID | Tên tiếng Việt | Phương trình chi phối | Hiện tượng |
|---|---|---|---|
| `fractal` | Khám phá Fractal | `z_{n+1} = z_n^2 + c` | Khám phá tương tác các tập Mandelbrot, Julia, Burning Ship, Newton, Tricorn, Celtic, Phoenix và Multibrot với tô màu thời gian thoát mượt. |
| `raymarch3d` | Fractal 3D dò tia hình cầu | `p_{k+1} = p_k^n + c; d(p) ≈ 0.5 ln(r) r / dr` | Phòng thu SDF 3D dò tia hình cầu với Mandelbulb, Mandelbox, bọt biển Menger, Gyroid và nút thắt Torus, bóng mềm và tối môi trường. |
| `mandelbulb` | Fractal Mandelbulb | `z_{n+1} = z_n^p + c (p = 8, spherical coordinates), DE = ½ \|z\| ln\|z\| / \|dz\|` | Mandelbulb 3D dò tia: lặp theo tọa độ cầu z ← z^p + c với ước lượng khoảng cách, đổ bóng và tô màu bẫy quỹ đạo. |

---

## Ghi chú kỹ thuật

- Tổng số mô phỏng trong `all_meta()` (`crates/aether-core/src/sims/mod.rs`): **89**.
- Tên tiếng Việt ưu tiên khớp với `web/i18n_sims_*.js`; bốn mô phỏng chưa có trong tệp dịch (`three_body`, `fitzhugh_nagumo`, `mandelbulb`, `slime_mold`) được dịch tự nhiên theo tên và mô tả trong `META`.
- Cột **Phương trình chi phối** sao nguyên văn trường `equation` từ `SimMeta` trong từng tệp `crates/aether-core/src/sims/<id>.rs` (chỉ thoát ký tự `|` để hiển thị đúng trong bảng Markdown).
