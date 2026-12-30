# Đề cương ôn tập — Vật lý tính toán với Aether

Tài liệu tóm tắt trọng tâm ôn thi thực hành và lý thuyết cho studio mô phỏng **Aether** (Rust → WebAssembly). Dùng kèm với [Hai đề thi mẫu](de-thi-mau-vi.md), [Bộ bài tập thực hành](bai-tap-vi/README.md) và [Danh mục mô phỏng](simulations.md).

---

## 1. Khái niệm & công thức trọng tâm theo miền

### Cơ học, hỗn loạn & dao động phi tuyến
- **Tích phân symplectic vs RK4:** Leapfrog/Velocity Verlet giữ cấu trúc symplectic nên năng lượng dao động biên độ nhỏ quanh $E_0$, không trôi tuyến tính; RK4 chính xác cục bộ $O(dt^4)$ nhưng không symplectic nên năng lượng có thể trôi khi $dt$ lớn hoặc ma sát nhỏ.
- **N-body có làm mềm (`nbody`, `orbital3d`):** $a_i = \sum_{j \ne i} G m_j (\mathbf{r}_j - \mathbf{r}_i) / (|\mathbf{r}_j - \mathbf{r}_i|^2 + \varepsilon^2)^{3/2}$. `Energy Drift` đo $(E - E_0)/|E_0| \cdot 100\%$.
- **Hỗn loạn & Lyapunov (`lorenz`, `pendulum`):** $\lambda = \lim_{t \to \infty} \frac{1}{t} \ln \frac{\|\delta \mathbf{x}(t)\|}{\|\delta \mathbf{x}(0)\|}$; $\lambda > 0$ báo hiệu hỗn loạn. `lorenz` tích phân biến phân $J(p)v$ bằng RK4 kèm tái chuẩn hóa vector tiếp tuyến (Benettin).
- **Chuỗi FPU (`fpu_chain`):** `Recurrence` là cosine $\langle q, q_0\rangle / (\|q\|\|q_0\|)$; bậc hai $\alpha$ phá đối xứng $q \mapsto -q$, bậc bốn $\beta$ giữ đối xứng $q \mapsto -q$.

### Chất lưu, sóng & đối lưu
- **LBM D2Q9 (`fluid`):** độ nhớt $\nu = (1/\omega - 1/2)/3$; `Reynolds Re` $\approx 0.1\,n_y / \nu$. Ổn định cần $\omega < 2$ ($\nu > 0{,}035$).
- **Đối lưu Rayleigh–Bénard (`rayleigh_benard`):** ngưỡng tới hạn cổ điển $Ra_c \approx 1708$; $Ra_{eff} = \max(Ra \cdot buoyancy, 100)$. Dẫn nhiệt thuần có $Nu \approx 1$, đối lưu cuộn có $Nu > 1$.
- **Sóng & soliton (`wave`, `soliton`, `sine_gordon`):** bước sóng $\lambda = c/f$; sóng 2D hiện rõ cần $c\,\Delta t/\Delta x < 1/\sqrt{2} \approx 0{,}707$ (Aether giới hạn substep ở $0{,}45$).

### Vật lý thống kê & hệ phức hợp
- **Ising 2D (`ising`):** $E = -J \sum_{\langle i,j\rangle} s_i s_j - H \sum_i s_i$; xác suất Metropolis $P = \min(1, e^{-\Delta E/T})$; $T_c = 2J / \ln(1+\sqrt{2}) \approx 2{,}269$ (với $J=1, H=0$). Dưới $T_c$: $|m| \approx 1$; trên $T_c$: $|m| \approx 0$.
- **Tự tổ chức tới hạn (`sandpile`):** đa số avalanche nhỏ, hiếm avalanche lớn, phân bố lũy thừa không cần tinh chỉnh nhiệt độ như chuyển pha cân bằng. Biên mở bảo toàn hạt cát: `grains_added = sum(grid) + lost_grains`.
- **Phản ứng–khuếch tán & Physarum (`reaction`, `physarum`):** Gray–Scott $du/dt = D_u \nabla^2 u - uv^2 + F(1-u)$, $dv/dt = D_v \nabla^2 v + uv^2 - (F+k)v$. Physarum hình thành mạng nhờ phản hồi dương giữa di chuyển, tiết pheromone và cảm nhận 3 điểm (`sensor_offset`).

### Lượng tử, đi bộ lượng tử & thiên văn
- **Phương trình Schrödinger (`quantum`, `gpe`):** split-step Fourier (Strang) tách nửa bước động năng $\exp(-i\hbar k^2 dt/(2m))$ — bước thế năng — nửa bước động năng; toán tử unita bảo toàn chuẩn $\|\psi\|^2 = 1$ khi không tiêu tán. Gói tự do: $v_x = \hbar k_x/m$, $\sigma(t) = \sigma_0\sqrt{1 + (\hbar t/(2m\sigma_0^2))^2}$.
- **Bước đi lượng tử (`quantum_walk`):** không khử kết hợp cho lan ballistic $\sigma \propto t$; khử kết hợp (`decoherence`) phá giao thoa và đưa về khuếch tán $\sigma \propto \sqrt{t}$.
- **Thấu kính hấp dẫn (`blackhole`):** xấp xỉ thấu kính mỏng Schwarzschild với $r_s = 0{,}14 \cdot mass$; $b_{crit} = (3\sqrt{3}/2)R_s \approx 2{,}598 R_s$ (bóng tối $\propto mass$); $r_{ein} = 2\sqrt{R_s}$ (vòng Einstein $\propto \sqrt{mass}$); `Lensing Deflection` $\approx 32{,}1^\circ \times mass$.

---

## 2. Mô phỏng, preset & chỉ số bắt buộc nhớ

| Mô phỏng | Preset tiêu biểu | Tham số / thao tác chính | Chỉ số HUD cần theo dõi |
|---|---|---|---|
| `nbody` | `figure_eight` | `dt=0.004`, `softening=0.1` → thử `dt=0.02`, `eps=0.01` | `Energy Drift`, `Kinetic E / Potential E` |
| `pendulum` | `sensitivity` | 4 ghost, nhiễu $10^{-4}$; thử `sensitivity_ghosts=0`, `damping=1.0` | `Max Divergence`, `Lyapunov λ`, `Energy Drift` |
| `lorenz` | `lorenz_classic` | $\sigma=10, \rho=28, \beta=8/3$, `dt=0.004` | `Lyapunov λ`, `Divergence`, `Position` |
| `fpu_chain` | `recurrence` | $\alpha=0.25, \beta=0.15$; thử $\alpha=\beta=0$ | `Recurrence`, `Energy Drift` |
| `fluid` | `karman`, `plume` | `omega` $1.72 \to 0.6$; `buoyancy` $0.005 \to 0.04$ | `Reynolds Re`, `Viscosity ν`, `Max Speed`, `Total Dye` |
| `rayleigh_benard` | `conduction`, `rolls` | $Ra_{eff}=500$ vs $Ra=8000$ | `Nusselt Number`, `Kinetic Energy`, `Max Speed` |
| `ising` | `ferromagnetic`, `critical` | Tăng $T$: $1{,}2 \to 2{,}269 \to 4{,}5$ | `\|Magnetization\|`, `Energy / spin`, `Domain walls` |
| `sandpile` | `random_rain`, `central_point` | Đổi `Pattern Mode` (`topples`) | `Last Avalanche`, `Mean Avalanche` |
| `quantum` | `free_packet`, `barrier` | $\hbar=0.5, k_x=3.0, m=1.0$; $V_0: 3 \to 8$ | `Centroid`, `Width σ`, `Energy ⟨H⟩`, `Norm` |
| `gpe` | `vortex_lattice` | $g=80 \to 160$, `view_mode`: `density` / `phase` | Mật độ lõi xoáy, pha quấn $2\pi$ |
| `quantum_walk` | `hadamard_ballistic`, `decoherent` | `decoherence` $0 \to 0.12$; `localized` | `Spread (σ)`, `Mean Position`, `Peak Probability`, `Inverse IPR` |
| `physarum` | `network`, `maze`, `aggregation` | `diffusion_rate`, `decay_rate`, `sensor_offset=14` | `Total Trail Mass`, `Heading Entropy` |
| `blackhole` | `einstein_ring` | `mass` $1.6 \to 2.2$ | `Lensing Deflection`, `Shadow Radius` |

---

## 3. Các bẫy thường gặp

1. **Nhầm RK4 với symplectic:** RK4 chính xác cao cục bộ nhưng vẫn trôi năng lượng dài hạn; chỉ leapfrog/Velocity Verlet mới bảo toàn cấu trúc symplectic.
2. **Nhầm dấu `omega` trong LBM:** giảm `omega` làm **tăng** độ nhớt $\nu$ và **giảm** $Re$, khiến bất ổn định tắt dần (vortex shedding biến mất).
3. **`Energy Drift` âm khi bật `damping`:** ma sát rút năng lượng chủ động; không phải lỗi tích phân.
4. **Hiểu nhầm `Norm` trong `quantum`/`gpe`:** thêm gói bằng chuột không chuẩn hóa lại nên `Norm` tăng; còn `dissipation > 0` trong `gpe` nhân biên độ $e^{-\gamma dt}$ làm chuẩn giảm dần.
5. **Bảo toàn hạt cát trên lưới mở:** không dùng `sum + 4*topples`; hạt ở biên rơi ra ngoài và `threshold > 4` mất thêm hạt nên phải tính `lost_grains`.
6. **Chuyển pha Ising trên lưới hữu hạn:** lưới $96\times 96$ giới hạn độ dài tương quan $\xi$, làm chuyển pha quanh $T_c$ trơn hơn nhiệt động lực học vô hạn.
7. **Thấu kính mỏng `blackhole`:** `Shadow Radius` tỉ lệ tuyến tính với `mass`, còn vòng Einstein $r_{ein}$ tỉ lệ $\sqrt{mass}$ (vòng Einstein nằm ngoài mép bóng tối khi $R_s$ lớn).

---

## 4. 5 câu hỏi tự kiểm tra nhanh

1. **Vì sao `Energy Drift` của `nbody` preset `figure_eight` bị vỡ khi tăng `dt = 0.02` và giảm `softening = 0.01`?**
   *Đáp án:* Bước tích phân lớn làm leapfrog không đủ phân giải va chạm gần; `softening` nhỏ làm lực $1/r^2$ dốc hơn, gây sai số lớn và văng quỹ đạo.
2. **Trong `fluid`, giảm `omega` từ `1.72` xuống `0.6` ảnh hưởng thế nào tới $\nu$ và `Reynolds Re`?**
   *Đáp án:* $\nu = (1/\omega - 1/2)/3$ tăng mạnh, $Re = 0.1 n_y/\nu$ giảm, dòng chảy sau trụ trở nên ổn định và mất hiện tượng tách xoáy.
3. **Tại sao $Nu \approx 1$ ở preset `conduction` và $Nu > 1$ ở preset `rolls`?**
   *Đáp án:* `conduction` có $Ra_{eff}=500 < 1708$ nên truyền nhiệt thuần dẫn ($Nu \approx 1$, động năng gần 0); `rolls` có $Ra=8000 > Ra_c$ sinh cuộn đối lưu, tăng tải nhiệt ($Nu > 1$, `Max Speed` và `Kinetic Energy` tăng).
4. **Vì sao split-step Fourier bảo toàn chuẩn $\|\psi\|^2 = 1$ trong `quantum`, còn `gpe` với `dissipation > 0` thì không?**
   *Đáp án:* Các bước động năng (Fourier) và thế năng đều là toán tử unita; `dissipation` trong `gpe` nhân thêm $e^{-\gamma dt}$ làm biên độ suy giảm.
5. **Trong `quantum_walk`, vì sao `Spread (σ)` chuyển từ $\propto t$ sang $\propto \sqrt{t}$ khi tăng `decoherence`?**
   *Đáp án:* Khi `decoherence = 0`, giao thoa lượng tử tạo hai front lan vận tốc gần hằng số ($\sigma \propto t$); pha ngẫu nhiên phá tương quan pha, tái lập lan khuếch tán cổ điển ($\sigma \propto \sqrt{t}$).

---

## 5. Kế hoạch ôn tập 3 ngày

### Ngày 1 — Cơ học, hỗn loạn, chất lưu & thống kê (tương ứng Đề A)
- Đọc lại [Cơ học](bai-tap-vi/co_hoc.md), [Hỗn loạn](bai-tap-vi/hon_loan.md), [Chất lưu](bai-tap-vi/chat_long.md) và [Thống kê](bai-tap-vi/thong_ke.md) (ưu tiên Mức 1–2).
- Chạy tay trên Aether: `nbody` (`figure_eight`), `pendulum` (`sensitivity`), `fluid` (`karman`), `rayleigh_benard` (`conduction`/`rolls`), `ising`, `sandpile`, `fpu_chain` (`recurrence`).
- Làm Đề A trong [Hai đề thi mẫu](de-thi-mau-vi.md) (câu 1–10), tự chấm theo đáp án.

### Ngày 2 — Lượng tử, sinh học, thiên văn & mô phỏng mở rộng (tương ứng Đề B)
- Đọc lại [Lượng tử](bai-tap-vi/luong_tu.md), [Sinh học](bai-tap-vi/sinh_hoc.md), [Thiên văn](bai-tap-vi/thien_van.md), [Chuyên đề FPU](fpu-chain-vi.md), [Chuyên đề bước đi lượng tử](quantum-walk-vi.md) và [Chuyên đề Physarum](slime-mold-vi.md).
- Chạy tay: `quantum` (`free_packet`, `barrier`), `gpe` (`vortex_lattice`), `quantum_walk` (`hadamard_ballistic`, `decoherent`, `localized`), `physarum` (`network`, `maze`), `blackhole` (`einstein_ring`), `orbital3d`.
- Làm Đề B trong [Hai đề thi mẫu](de-thi-mau-vi.md), đối chiếu bảng công thức ở Mục 1–2.

### Ngày 3 — Ôn bổ sung & tổng duyệt
- Lướt [Sóng](bai-tap-vi/song.md), [Điện từ](bai-tap-vi/dien_tu.md), [Toán vật lý](bai-tap-vi/toan_vat_ly.md) và [Sáu mô phỏng mới](bai-tap-vi/mo-phong-moi.md) (`maxwell_2d`, `orbital_resonance`, `rayleigh_taylor`, `izhikevich_network`).
- Ôn lại Mục 3 (bẫy thường gặp) và tự làm 5 câu tự kiểm tra ở Mục 4 không nhìn đáp án.
- Chạy thử 1 đề ngẫu nhiên theo đồng hồ 90–120 phút, kiểm tra thao tác xuất CSV/PNG và Sổ thí nghiệm theo [Hướng dẫn sử dụng](huong-dan-vi.md).
