# Ghi chú toán học: Bước đi lượng tử rời rạc (`quantum_walk`)

> Tài liệu nghiên cứu kèm theo mô phỏng `quantum_walk` (`crates/aether-core/src/sims/quantum_walk.rs`).
> Trình bày nền tảng toán học của bước đi lượng tử rời rạc 1D: tiến hóa đơn nhất, họ đồng xu Hadamard/Grover, quan hệ tán sắc, khử kết hợp và ứng dụng thuật toán.

---

## 1. Không gian Hilbert và toán tử tiến hóa

Bước đi lượng tử rời rạc (discrete-time quantum walk, DTQW) trên lưới `ℤ` một chiều dùng không gian Hilbert `ℋ = ℋ_x ⊗ ℋ_c`, trong đó `ℋ_x` sinh bởi các vị trí `|x⟩` (`x ∈ ℤ`) và `ℋ_c ≅ ℂ²` sinh bởi trạng thái đồng xu `{|L⟩, |R⟩}`.

Một bước tiến hóa là toán tử đơn nhất:

$$U(\theta) = S \cdot (I \otimes C(\theta)), \qquad |\psi(t)\rangle = U(\theta)^t |\psi(0)\rangle$$

Trong đó `S` là toán tử dịch chuyển có điều kiện theo đồng xu:

$$S = \sum_{x} \Big( |x-1\rangle\langle x| \otimes |L\rangle\langle L| + |x+1\rangle\langle x| \otimes |R\rangle\langle R| \Big)$$

và đồng xu tổng quát trong code là ma trận thực đối xứng:

$$C(\theta) = \begin{pmatrix} \cos\theta & \sin\theta \\ \sin\theta & -\cos\theta \end{pmatrix}$$

Kiểm tra đơn nhất: `C(θ)ᵀ C(θ) = (cos²θ + sin²θ) I = I` và `C(θ)² = I` (đối hợp — involution). Do `S` là hoán vị và `C` đơn nhất, `U(θ)` đơn nhất nên chuẩn `‖ψ(t)‖² = Σ_x (|L_x|² + |R_x|²)` được bảo toàn tuyệt đối trên lưới vô hạn (trên lưới hữu hạn `N = 256` với biên hở, chuẩn giảm khi biên độ rời khỏi khoảng `[0, N-1]`).

**Trạng thái đầu trong mô phỏng:** `|ψ(0)⟩ = (|L⟩ + i|R⟩)/√2 ⊗ Σ_x g(x)|x⟩`, với `g(x) ∝ exp(−(x−c)²/(4σ²))` (hoặc delta tại `c` khi `σ = 0`), `c = 128`.

---

## 2. Đồng xu Hadamard, Grover và phổ tán sắc

### 2.1 Đồng xu Hadamard (`θ = π/4`)

$$H = \frac{1}{\sqrt{2}}\begin{pmatrix} 1 & 1 \\ 1 & -1 \end{pmatrix}$$

Đặt trạng thái trong không gian xung lượng `|k⟩ = Σ_x e^{ikx}|x⟩`, `k ∈ [−π, π]`. Toán tử bước tách khối theo `k`:

$$\tilde{U}_H(k) = \begin{pmatrix} e^{-ik} & 0 \\ 0 & e^{ik} \end{pmatrix} \frac{1}{\sqrt{2}}\begin{pmatrix} 1 & 1 \\ 1 & -1 \end{pmatrix} = \frac{1}{\sqrt{2}}\begin{pmatrix} e^{-ik} & e^{-ik} \\ e^{ik} & -e^{ik} \end{pmatrix}$$

Phương trình đặc trưng cho trị riêng `λ`:

$$\lambda^2 - \lambda\left(\frac{e^{-ik} - e^{ik}}{\sqrt{2}}\right) + 1 = 0 \;\Longrightarrow\; \lambda^2 + i\sqrt{2}\sin k \, \lambda + 1 = 0$$

Hai trị riêng nằm trên vòng tròn đơn vị:

$$\lambda_\pm(k) = -i\frac{\sin k}{\sqrt{2}} \pm \sqrt{1 - \frac{\sin^2 k}{2}} = \exp\!\big(\pm i\,\omega(k)\big), \qquad \cos\omega(k) = -\frac{\sin k}{\sqrt{2}}$$

Quan hệ tán sắc `ω(k) = arccos(−sin k / √2)`. Vận tốc nhóm:

$$v_g(k) = \frac{d\omega}{dk} = \frac{\cos k}{\sqrt{2 - \sin^2 k}}$$

Vì `|v_g(k)| ≤ 1/√2` (đạt cực đại `v_max = 1/√2 ≈ 0.7071` tại `k = 0, π`), gói sóng bị chặn trong nón ánh sáng `|x| ≤ t/√2`. Đây là nguồn gốc của **lan truyền ballistic**: các điểm yên (stationary phase) tại `v_g = x/t` dồn xác suất về hai biên nón, cho phân bố dừng dạng `p(x) ∝ 1/(t (1 − (x/(t/√2))²)^{3/2})` với `σ(t) ∝ t`.

### 2.2 Đồng xu Grover và giới hạn `θ → π/2`

Ma trận Grover 2 mức chuẩn (trừ `I` phản xạ qua trạng thái đều) có dạng:

$$G = 2|+\rangle\langle +| - I = \begin{pmatrix} 0 & 1 \\ 1 & 0 \end{pmatrix}$$

trong cơ sở `{|L⟩, |R⟩}`. So sánh với `C(θ)`:

$$C(\theta) = \cos\theta\,\sigma_z + \sin\theta\,\sigma_x \xrightarrow{\theta \to \pi/2} \sigma_x = G$$

Do đó preset `grover_coin` dùng `θ = 0.98·π/2 ≈ 1.5394` (lệch khỏi `π/2` một lượng nhỏ để tránh suy biến `C = σ_x` khiến mỗi bước chỉ là dịch chuyển tất định không giao thoa — khi đó đồng xu `σ_x` giao hoán với `S`, hạt đi thẳng một chiều với vận tốc `1` mà không tách hai nhánh). Gần giới hạn này, vận tốc nhóm cực đại tiến gần `1` và phân bố lệch mạnh về một phía.

### 2.3 Đồng xu gần đồng nhất (`θ → 0`) và hiệu ứng Zeno-like

Khi `θ` nhỏ, `C(θ) ≈ diag(1, −1) = σ_z`. Toán tử `U` gần bằng `S·(I ⊗ σ_z)`, có trị riêng pha `e^{±i k}` tương ứng vận tốc nhóm `v_g ≈ 0`: hạt gần như bị giữ nguyên tại chỗ (chỉ nhích sang `L` rồi sang `R` luân phiên). Preset `localized` dùng `θ = 0.001`, mô phỏng hiệu ứng đóng băng kiểu Zeno: `Spread (σ)` gần như đứng yên. Về mặt cấu trúc, `θ = 0` là điểm kỳ dị tán sắc (`ω(k) = k`, không lan tỏa).

---

## 3. So sánh ballistic với bước đi ngẫu nhiên cổ điển

| Tính chất | Bước đi cổ điển | DTQW Hadamard |
|---|---|---|
| Độ lệch chuẩn `σ(t)` | `∝ √t` | `∝ t` (ballistic) |
| Vận tốc lan biên | `O(1/√t) → 0` | hằng số `v_max = 1/√2` |
| Dạng phân bố dừng | Gauss `(πt)^{-1/2} e^{-x²/t}` | hai đỉnh nhọn ở `x ≈ ±t/√2` + vân giao thoa |
| Thời gian đạt `x` từ `0` | `O(x²)` | `O(x)` |
| Nguồn gốc | không tương quan pha | giao thoa lượng tử giữa các đường đi |

Tốc độ tăng của `Spread (σ)` theo `Steps` là phép kiểm chứng trực tiếp nhất trong mô phỏng: đo `σ` tại hai mốc `t₁, t₂` khi `decoherence = 0` sẽ cho `σ(t₂)/σ(t₁) ≈ t₂/t₁` (sai khác nhỏ do biên hở và hiệu ứng hữu hạn).

---

## 4. Khử kết hợp (decoherence / dephasing)

Trong code, mỗi bước sau pha dịch chuyển, nếu `d = decoherence > 0`, tại mỗi vị trí `x` áp pha ngẫu nhiên:

$$\phi_x \sim \mathcal{U}\big(-2\pi \cdot 2d,\; +2\pi \cdot 2d\big), \qquad (L_x, R_x) \mapsto e^{i\phi_x}(L_x, R_x)$$

với `φ_x = (r − 0.5)·2π·d·4`, `r ∈ [0, 1)` từ RNG xorshift. Đây là một kênh pha cục bộ (random phase channel) theo vị trí. Về mặt ma sát lượng tử, phép lấy trung bình trên nhiều lần thực hiện tương đương kênh khử kết hợp vị trí:

$$\rho(t+1) = \mathbb{E}_\phi \big[ U_\phi \, \rho(t) \, U_\phi^\dagger \big], \qquad \mathbb{E}[e^{i(\phi_x - \phi_y)}] = e^{-\Gamma \delta_{xy}}$$

với `Γ` tỉ lệ với `d²`. Khi `Γ` đủ lớn, các phần tử ngoài đường chéo của ma trận mật độ vị trí suy giảm theo thời gian; sự giao thoa giữa các đường đi bị xóa và động học chuyển từ `σ ∝ t` sang `σ ∝ √(D t)` với hệ số khuếch tán hiệu dụng `D ≈ 1/2`. Trong mô phỏng, `decoherence = 0.12` (preset `decoherent`) đủ để vân giao thoa gần như biến mất trong vài chục bước, `Peak Probability` giảm, `Entropy` và `Inverse IPR` tăng đều.

---

## 5. Ứng dụng thuật toán và ý nghĩa vật lý

- **Tăng tốc tìm kiếm (quantum walk search):** trên đồ thị đầy đủ hoặc siêu khối, bước đi lượng tử kết hợp lật pha tại đỉnh đích cho tìm kiếm `O(√N)` (Shenvi–Kempe–Whaley 2003) thay vì `O(N)` cổ điển; trên đồ thị tổng quát cho `O(√N)` tương tự Grover.
- **Thuật toán đồng xu Grover cho đánh dấu nhiều đỉnh:** dùng đồng xu 4×4 Grover trên đồ thị 2D/4-regular để tìm đỉnh đánh dấu hiệu quả hơn; phiên bản 2 mức trong mô phỏng minh họa cơ chế quay trạng thái đồng xu gần `σ_x`.
- **Mô phỏng vận chuyển lượng tử:** DTQW là mô hình mô phỏng năng lượng thấp cho photon trong mạng ống dẫn sóng (waveguide arrays), nguyên tử trong mạng quang học, ion bẫy; quan sát trực tiếp chuyển tiếp ballistic → khuếch tán dưới nhiễu môi trường là chủ đề thí nghiệm tiêu biểu (Schreiber et al. 2006, 2011).
- **Lợi thế lượng tử trong truyền thông:** bước đi lượng tử cho phép truyền trạng thái giữa các nút mạng nhanh `O(d)` thay vì `O(d²)` và làm nền tảng cho các giao thức đồng bộ hóa và tìm đường trên mạng.

---

## 6. Chi tiết rời rạc hóa trong `quantum_walk.rs`

- **Lưới:** `N = 256`, biên hở (`x − 1 < 0` hoặc `x + 1 ≥ N` bị loại khỏi tổng dịch chuyển).
- **Một bước rời rạc:** cập nhật đồng xu tại chỗ (`nl_x = cosθ·l_x + sinθ·r_x`, `nr_x = sinθ·l_x − cosθ·r_x`), xóa mảng cũ, ghi `nl` sang `x−1` và `nr` sang `x+1`, rồi nếu `d > 0` quay pha ngẫu nhiên `φ_x` cho cả `l_x` và `r_x`.
- **Nhịp khung hình:** `n = clamp(round(dt · 60 · time_scale), 1, 8)` bước mỗi lần `step(dt)`.
- **Chỉ số:**
  - `p_x = |l_x|² + |r_x|²`, `Norm = Σ p_x`, `p̂_x = p_x / Norm`.
  - `Mean Position = Σ p̂_x x`, `Spread (σ) = sqrt(Σ p̂_x (x − <x>)²)`.
  - `Peak Probability = max_x p_x` (chưa chuẩn hóa theo `Norm`).
  - `IPR = Σ p̂_x²`, `Inverse IPR = 1 / IPR`.
  - `Entropy = −Σ_{p̂_x > 10⁻¹²} p̂_x ln p̂_x`.
- **Tương tác chuột:** nhấn chuột (`Down`) ánh xạ `nx = round((x/width)·256)`, đặt `center = clamp(nx, 4, 251)`, gọi `reset()` (khởi tạo lại gói Gauss/delta tại tâm mới với trạng thái đồng xu `(|L⟩ + i|R⟩)/√2`).

---

## 7. Tài liệu tham khảo

- **Aharonov, Y., Davidovich, L., & Zagury, N. (1993).** Quantum random walks. *Physical Review A*, 48(2), 1680–1685.
- **Kempe, J. (2003).** Quantum random walks: an introductory overview. *Contemporary Physics*, 44(4), 307–327.
- **Ambainis, A., Bach, E., Nayak, A., Vishwanath, A., & Watrous, J. (2001).** One-dimensional quantum walks. *Proceedings of STOC 2001*, 37–49.
- **Shenvi, N., Kempe, J., & Whaley, K. B. (2003).** Quantum random-walk search algorithm. *Physical Review A*, 67(5), 052307.
- **Schreiber, A., Cassemiro, K. N., Potoček, V., Gábris, A., Mosley, P. J., Andersson, E., Jex, I., & Silberhorn, C. (2010).** Photons walking the line: a quantum walk with adjustable coin operations. *Physical Review Letters*, 104(5), 050502.
- **Schreiber, A., Gábris, A., Rohde, P. P., Laiho, K., Štefaňák, M., Potoček, V., Hamilton, C., Jex, I., & Silberhorn, C. (2011).** A 2D quantum walk simulation of two-particle quantum interference. *Science*, 336(6077), 55–58.
- **Mã nguồn:** `crates/aether-core/src/sims/quantum_walk.rs`; hướng dẫn mô phỏng `docs/sims-vi/quantum_walk.md` và `docs/sims-en/quantum_walk.md`.
