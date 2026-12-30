# Vật lý Thống kê & Vật liệu trong Aether

Aether mô phỏng các mô hình kinh điển của vật lý thống kê và vật liệu bằng Rust biên dịch sang WebAssembly, chạy hoàn toàn trong trình duyệt với bộ giải tuần tự/xác suất và FFT 2D thời gian thực. Tài liệu này đi sâu vào nền tảng lý thuyết, thuật toán và các thực nghiệm có thể tái tạo trực tiếp trong 10 mô phỏng tương ứng.

## 1. Mô hình Ising & Chuyển pha liên tục

### 1.1 Ising 2D (`ising.rs`)
Mạng vuông `96 × 96` với điều kiện biên tuần hoàn, spin `s_i ∈ {-1, +1}`, năng lượng và xác suất chấp nhận:

```
E = -∑_<ij> J_ij s_i s_j - h ∑_i s_i,    P(ΔE) = min(1, exp(-ΔE / k_B T))
```

Khi nhiễu liên kết `disorder = σ > 0`, Aether sinh liên kết ngẫu nhiên `J_ij = J(1 + g)` với `g ~ Uniform(-σ, +σ)`. Khi `σ = 0`, mô hình có chuyển pha trật tự–hỗn loạn liên tục tại nhiệt độ tới hạn giải tích chính xác `T_c = 2 / ln(1 + √2) ≈ 2.2692 J/k_B` (Onsager).

Bốn chế độ động lực học:
- **Metropolis**: chọn ngẫu nhiên một spin, `ΔE = 2 s_i (J_avg h_nn + h)` với `h_nn` là tổng 4 láng giềng gần nhất; lật nếu `ΔE ≤ 0` hoặc `rand < exp(-ΔE/T)`.
- **Checkerboard**: cập nhật xen kẽ hai mạng con chẵn/lẻ theo hai pha, đảm bảo các láng giềng không lật đồng thời trong cùng pha (thích hợp tính song song). Đây là chế độ mặc định.
- **Kawasaki**: hoán đổi spin giữa hai vị trí ngẫu nhiên khác dấu, `ΔE = 2(s_1 - s_2)(J_1 h_1 - J_2 h_2)`, bảo toàn tuyệt đối tổng từ hóa (`∑ s_i = const`), phù hợp mô phỏng tách pha ở hệ số hạt cố định.
- **Wolff Cluster**: chọn spin mầm, mọc cụm liên thông cùng hướng với xác suất `p_add = clamp(1 - exp(-2J/T), 0, 1)` rồi lật cả cụm. Thuật toán phá vỡ hiện tượng chậm tới hạn (critical slowing down) gần `T_c`.

Quan sát nhiệt động tích lũy theo thời gian thực gồm `Cv = Var(e)·N / T²`, `chi = Var(m)·N / T` và tham số Binder:

```
U_4 = 1 - <m⁴> / (3 <m²>²)
```

Ở pha trật tự `U_4 → 2/3`; ở pha hỗn loạn Gauss `U_4 → 0`; giao điểm `U_4(T)` giữa các kích thước cho ước lượng `T_c` (xấp xỉ `0.61` trong giới hạn 2D). Tám preset sẵn có: `ferromagnetic` (`T=1.2`), `critical` (`T=2.269`), `quench` (hạ nhiệt tức thời từ trạng thái ngẫu nhiên xuống `T=0.5`), `domain_wall`, `wolff_critical`, `spin_glass` (`σ=0.7, T=1.2`), `paramagnetic` (`T=4.5`), `nucleation` (giọt tròn `+1` bán kính `n/6` trong nền `-1`, `T=2.0, h=0.35`).

### 1.2 Ising 3D (`ising_3d.rs`)
Mạng lập phương `10 × 10 × 10` (1000 spin, 6 láng giềng, biên tuần hoàn), dựng hình phối cảnh 3D. Bảng tra `exp_tab[2][13]` tính trước theo `s_i ∈ {-1,+1}` và `h_nn ∈ [-6, +6]`. Điểm tới hạn thực nghiệm của mạng lập phương 3D nằm tại `T_c ≈ 4.5115 J/k_B` (preset `critical` đặt `T = 4.5`). Preset `quench` hạ nhiệt trơn theo smoothstep từ `T = 7.0` xuống `1.5` trong 240 frame (`T = 7.0 - 5.5 f²(3 - 2f)`), cho thấy quá trình đông cứng miền từ và tạo vách miền 3D. Các chỉ số: `Magnetization`, `Energy per Spin`, `Susceptibility`, `Heat Capacity`, `Steps`.

## 2. Thực nghiệm Monte Carlo: Chậm tới hạn & Cụm Wolff

Trên cùng lưới `96 × 96`, chuyển đổi `Dynamics` tại `T = 2.269`, `h = 0` cho thấy sự khác biệt rõ rệt về thời gian tự tương quan:
- **Metropolis vs Checkerboard**: tỉ lệ chấp nhận giảm dần khi hạ `T` (từ ~50% ở `T=2.27` xuống < 5% ở `T=0.5` vì hầu hết phép lật vi phạm năng lượng); tại `T_c`, thời gian hồi phục từ từ hóa tăng theo lũy thừa kích thước hệ `τ ~ L^z` với `z ≈ 2.17`.
- **Wolff Critical**: mỗi bước chỉ lật một cụm thay vì `N` lần thử spin, nên `Acceptance` luôn báo 100% theo spin trong cụm và vùng từ hóa đạt cân bằng trong vài chục bước thay vì hàng nghìn bước.
- **Kawasaki**: chạy cùng `T = 2.269` nhưng tổng từ hóa bất biến; hạ nhiệt xuống `T = 0.8` sẽ tạo các dải miền xen kẽ (tách pha) thay vì đơn miền chiếm ưu thế.
- **Quench (`T = 0.5`)**: bắt đầu từ trạng thái ngẫu nhiên `m ≈ 0`, hệ nhanh chóng co cụm (coarsening) và năng lượng mỗi spin giảm sâu dưới `-1.0`, trong khi mật độ vách miền giảm theo `t^{-1/2}`.

## 3. Trí nhớ liên tưởng Hopfield (`hopfield.rs`)

Mạng nơ-ron nhị phân `N = k × k` neuron (25–100, mặc định `64` = lưới `8 × 8`), lưu tối đa 10 ký tự mẫu `ξ^μ ∈ {-1, +1}^N` (A, X, T, H, O, C, L, U, Z, E). Trọng số Hebbian không tự nối và hàm năng lượng:

```
w_ij = (1/N) ∑_μ ξ_i^μ ξ_j^μ  (i ≠ j),    w_ii = 0,    E = -½ ∑_ij w_ij s_i s_j
```

Cập nhật bất đồng bộ một neuron ngẫu nhiên theo phân bố Glauber (heat-bath):

```
h_i = ∑_j w_ij s_j,    P(s_i = +1) = 1 / (1 + exp(-2 h_i / T))
```

Ở nhiệt độ thấp (`T → 0.01`), xác suất tiến tới quy tắc tất định `s_i ← sign(h_i)` và năng lượng `E` giảm đơn điệu vào bồn hấp dẫn. Dung lượng lý thuyết cho mẫu ngẫu nhiên trực giao là `α_c = P/N ≈ 0.138`; khi lưu nhiều mẫu hoặc tăng nhiệt độ, nhiễu xuyên âm (crosstalk) giữa các mẫu làm giảm độ trùng khớp.
- Preset `noisy_recall` (`P=3`, `noise=0.35`, `T=0.1`): độ trùng khớp ban đầu thấp (`< 0.6`), sau vài trăm cập nhật hội tụ `Overlap > 0.8`, `Recall Accuracy > 90%`.
- Preset `energy_descent` (`target=2` chữ T, `noise=0.3`, `T=0.01`): năng lượng giảm mạnh qua từng bước.
- Preset `crosstalk` (`P=8`, `noise=0.25`, `T=0.4`): minh họa giới hạn dung lượng và chuyển pha thủy tinh spin trong mạng Hopfield.

## 4. Tới hạn tự tổ chức: Đống cát Abelian (`sandpile.rs`)

Mạng 2D kích thước tự do với biên hở đóng vai trò hố tiêu tán (`lost_grains`). Luật lật cổ điển Bak–Tang–Wiesenfeld (BTW) với ngưỡng `θ` (mặc định 4, điều chỉnh 4–8):

```
z(x, y) ≥ θ  ⇒  z(x, y) -= θ,  z(láng giềng) += 1
```

Aether dùng hàng đợi BFS và gộp bội `k = z / θ` (`z %= θ`) để giải tỏa khối lượng lớn trong một lần duyệt; khi `θ > 4`, phần dư `(θ - 4)k` bị hút khỏi biên để giữ cân bằng hạt. Không cần tinh chỉnh tham số, hệ tự tổ chức về trạng thái tới hạn với độ dốc trung bình `~θ - 1`, tạo phân bố kích thước sạt lở dạng lũy thừa `P(s) ~ s^{-τ}` (`τ ≈ 1.0–1.3` theo số ô lật trong 2D BTW).

Bốn nguồn cấp hạt: `center` (Central Point), `random` (Random Rain), `two` (Two Sources), `inverted` (Inverted Ring). Hai chế độ hiển thị: `height` (độ cao cuối `0..θ-1`) và `topples` (log số lần lật cộng dồn, phơi bày cấu trúc fractal tự đồng dạng). Preset `avalanche` khởi tạo ngẫu nhiên 68% ô ở `θ-1` và 32% ở `θ-2` rồi thả 32 hạt/frame để quan sát chuỗi sạt lở lớn; `two_sources` và `inverted_hole` cho thấy giao thoa giữa các vùng tới hạn và biên tản nhiệt.

## 5. Thấm (Percolation) & Ngưỡng tới hạn hình học (`percolation.rs`)

Mạng vuông `96 × 96` (9216 nút), gán nhãn cụm liên thông bằng cấu trúc Union-Find nén đường dẫn, phát hiện cụm trải dài (chạm cả biên trái–phải hoặc trên–dưới). Tham số trật tự `P_∞ = S_max / N`.

- **Site percolation** (mỗi nút chiếm với xác suất `p`): ngưỡng chính xác `p_c = 0.59274621...` (`PC = 0.5927` trong mã nguồn). Tại `p = p_c`, cụm lớn nhất có chiều phân dạng `d_f = 91/48 ≈ 1.8958` và phân bố cụm `n_s ~ s^{-τ}` với `τ = 187/91 ≈ 2.0549`.
- **Bond percolation** (mỗi cạnh mở với xác suất `p`): ngưỡng đối ngẫu trên mạng vuông là `p_c = 0.5` chính xác.
- **Invasion percolation**: luôn mọc cụm vào ô biên có trọng số ngẫu nhiên nhỏ nhất; tạo cụm tới hạn trải dài mà không cần đặt trước `p_c`.
- **Sweep**: tự quét `p` tăng/giảm ±0.02 qua lại hai phía `p_c`.

Năm preset: `random_site` và `threshold` (`p=0.5927`, site), `spanning` (`p=0.68`), `invasion` (`p=0.55`, mọc trước 80 bước), `lattice` (`p=0.5`, bond). Khi `p < p_c`, `Cluster Count` lớn và `Order Parameter ≈ 0`; vượt `p_c`, một cụm khổng lồ nuốt chửng các cụm nhỏ và `Spanning = 1`.

## 6. Phân tách pha Cahn-Hilliard & Đồng thô hóa (`cahn_hilliard.rs`)

Mô hình trường pha cho hỗn hợp nhị phân trên lưới tuần hoàn `64 × 64`, năng lượng tự do Ginzburg–Landau:

```
F[c] = ∑ [ ¼ (c² - 1)² + (κ/2) |∇c|² ],    μ = c³ - c - κ ∇²c,    ∂c/∂t = M ∇² μ
```

Trong vùng spinodal `f''(c) = 3c² - 1 < 0` (`|c| < 1/√3 ≈ 0.577`), nhiễu nhỏ ở bước sóng dài hơn độ dài tới hạn `λ_c = 2π√κ` tăng theo hàm mũ (`ω(k) = -M k²(3c² - 1 + κk²)`), tạo cấu trúc song liên tục rồi đồng thô hóa theo quy luật Lifshitz–Slyozov `L(t) ~ t^{1/3}` (do bảo toàn `c̄`).

Aether giải bằng lược đồ bán ẩn trong miền Fourier (`fft2d`): tách `c³ - c = (c³ - 2c) - c`, xử lý tuyến tính `-c + κ∇²c` ẩn hoàn toàn:

```
ĉ^{n+1}(k) = [ ĉ^n(k) - a · FFT(c³ - 2c) ] / [ 1 + a(1 + κ k²) ],    a = Δt · M · k²
```

Nhờ đó bảo toàn trung bình `c̄` tới sai số máy và cho phép bước thời gian `dt = 0.1–0.2` ổn định. Năm preset: `spinodal` (`c̄=0, κ=1.0, noise=0.2`), `droplets` (`c̄=-0.35`, 7 giọt tròn `c=+0.8` trong nền `-0.8`), `bicontinuous` (`κ=1.5`), `coarsening` (`κ=2.0, time_scale=2.0`), `wetting` (`c̄=-0.5`, màng ướt `c=+0.8` ở hai biên trên/dưới). Chỉ số `Free Energy` giảm đơn điệu, `Interface Length` tăng khi phân tách pha rồi giảm khi đồng thô hóa, `Domain Count` giảm dần.

## 7. Bán tinh thể (Quasicrystal) & Nhiễu xạ FFT (`quasicrystal.rs`)

Chồng chập sóng phẳng `n` hướng (tương đương cắt không gian chiều cao bằng giả tinh thể de Bruijn / Penrose):

```
ψ(r) = (1/n) ∑_{i=0}^{n-1} cos( k (cos θ_i u + sin θ_i v) + φ_i ) · env,    θ_i = 2πi/n + rot,  φ_i = phason · (1 + φ^{-1} i)
```

trong đó `k = wave_number · π`, tỉ lệ vàng `φ^{-1} = 0.6180339887...` tạo phân bố pha bất hợp lí (incommensurate), và `env` điều biến biên độ theo `amplitude_mod`. Chế độ `diffraction` tính cường độ nhiễu xạ:

```
I(q) = log(1 + |FFT(ψ)|²)
```

với dải tần số được dịch về giữa. Hiện tượng đặc trưng: cấu trúc có trật tự tầm xa nhưng không tuần hoàn tịnh tiến, tạo các đỉnh Bragg sắc nét mang đối xứng quay bậc 5, 7, 8, 10 — các bậc cấm trong tinh thể tuần hoàn theo định lý giới hạn tinh thể học (như hợp kim Al–Mn của Shechtman, Nobel Hóa học 2011). Dịch chuyển `phason` tương ứng biến dạng trong không gian nội tại, thay đổi cường độ đỉnh và vị trí các ô lật (tile flips) mà không phá vỡ đối xứng quay. Năm preset: `five_fold`, `seven_fold`, `eight_fold`, `ten_fold`, `diffraction`. Chỉ số: `Rotational Order` (`n-fold`), `Peak Count`, `Contrast`, `Entropy` (entropy chuẩn hóa 32 bin).

## 8. Cầu nối: Khí cứng, Lennard-Jones & Tăng trưởng nhánh

Ba mô phỏng bổ trợ nối cơ học thống kê vi mô với vật liệu liên tục:
- **Hard-Disk MD (`hard_disks.rs`)**: khí đĩa cứng 2D với va chạm đàn hồi `v' = v + 2(v·n)n`, nhiệt độ `T = <v²>/2`, 4 bước con/frame, điều nhiệt co giãn vận tốc. Biểu đồ 24 bin so sánh trực tiếp với phân bố vận tốc Maxwell–Boltzmann 2D `f(v) = (v/T) exp(-v²/2T)`. Năm preset: `gas_equilibrium`, `heating` (`T=2.8`), `cooling` (`T=0.35`), `piston` (pit-tông dao động biên phải), `lorentz` (10 hạt tán xạ trên mạng 20 tâm cố định). Chỉ số: `Temperature`, `Kinetic Energy`, `Pressure`, `Collisions`, `Mean Speed`.
- **Lennard-Jones MD (`molecular_dynamics.rs`)**: thế `U(r) = 4ε[(σ/r)^12 - (σ/r)^6]` với lực `F = 24ε(2(σ/r)^12 - (σ/r)^6)/r² · r̂`, cắt ở `r_c = 2.5σ`, hộp tuần hoàn `L = √(N/ρ)`, tích phân Velocity Verlet (`dt = 0.004`, tối đa 12 bước con/frame). Ba bộ điều nhiệt: `berendsen` (`λ = sqrt(max(0.05, 1 + (h/0.18)(T/T_inst - 1)))`), `langevin` (quá trình Ornstein–Uhlenbeck), `none` (vi chính tắc). Hàm phân bố xuyên tâm `g(r)` 48 bin hiển thị trực tiếp cấu trúc tinh thể/lỏng. Năm preset: `gas` (`ρ=0.08, T=1.8`), `liquid` (`ρ=0.72, T=0.9`), `crystal` (`ρ=0.85, T=0.15`, mạng tam giác), `coexistence` (`ρ=0.45, T=0.75`, nửa hộp đặc/nửa khí), `cluster_collapse` (`ρ=0.12, T=0.25`, góc vàng).
- **Dendritic Crystal Growth (`crystal_growth.rs`)**: lưới `140 × 140`, trường siêu lạnh khuếch tán `∂T/∂t = D ∇²T` (biên môi trường `1.0`, nhiệt rắn `0.05`), xác suất bám dính dị hướng `P = p_attach · [(1 - A) + A cos³(nθ)] · supercooling · T_cell`. Ba chế độ đối xứng `6`, `4`, `none`; năm preset `snowflake`, `dendrite`, `hoarfrost`, `sea_ice`, `coral`. Chỉ số: `Crystal Fraction`, `Radius`, `Branches / Tips`, `Mean Symmetry`, `Steps`.

## 9. Bảng thực nghiệm tổng hợp

| Mô phỏng | Preset gợi ý | Tham số chính | Hiện tượng quan sát | Chỉ số then chốt |
|---|---|---|---|---|
| Ising 2D | `critical` / `wolff_critical` | `T=2.269`, `h=0`, `σ=0` | Đỉnh `Cv`, `chi`, giao điểm Binder `U_4` | `Cv`, `chi`, `Binder U4`, `Domain walls` |
| Ising 2D | `spin_glass` / `kawasaki` | `T=1.2`, `σ=0.7` hoặc `T=2.269` | Miền đông cứng cục bộ; bảo toàn từ hóa | `|Magnetization|`, `Acceptance` |
| Ising 3D | `quench` | `J=1`, hạ `T: 7.0 → 1.5` | Đông cứng vách miền 3D | `Magnetization`, `Heat Capacity` |
| Hopfield | `noisy_recall` / `crosstalk` | `P=3, noise=0.35` / `P=8, T=0.4` | Hội tụ bồn hấp dẫn vs nhiễu xuyên âm | `Overlap`, `Recall Accuracy`, `Energy` |
| Sandpile | `avalanche` / `two_sources` | `θ=4`, `add_rate=32` | Sạt lở lũy thừa, bản đồ lật fractal | `Last Avalanche`, `Mean Avalanche` |
| Percolation | `threshold` / `invasion` | `p=0.5927` (site) / `p=0.5` (bond) | Cụm trải dài xuất hiện vượt `p_c` | `Largest Cluster`, `Spanning`, `Order Parameter` |
| Cahn-Hilliard | `spinodal` / `droplets` | `κ=1.0`, `dt=0.1`, `c̄=0` | Tách pha song liên tục & đồng thô hóa | `Free Energy`, `Interface Length`, `Domain Count` |
| Quasicrystal | `five_fold` / `diffraction` | `n=5`, `k=6`, `phason=0` | Đỉnh Bragg bậc 5 cấm trong tinh thể tuần hoàn | `Rotational Order`, `Peak Count`, `Entropy` |
| Hard Disks | `piston` / `lorentz` | `N=100`, `piston_amp=0.2` | Nén đoạn nhiệt, phân bố MB 2D | `Temperature`, `Pressure`, `Collisions` |
| Lennard-Jones | `coexistence` / `crystal` | `ρ=0.45, T=0.75` / `ρ=0.85, T=0.15` | Ranh giới lỏng–hơi; đỉnh `g(r)` tinh thể | `Pressure`, `Total Energy`, `g(r)` |
| Crystal Growth | `snowflake` / `dendrite` | `A=0.7, n=6` / `A=0.9, n=4` | Nhánh đuôi gai do bất ổn Mullins–Sekerka | `Crystal Fraction`, `Branches / Tips` |
