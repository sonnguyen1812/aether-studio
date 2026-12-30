# Cơ học giải tích và dao động: từ phương trình Lagrange đến hỗn loạn và mạng phi tuyến

Tài liệu đi sâu vào nền tảng lý thuyết và cách Aether hiện thực hóa từng mô hình: cơ học Lagrange, dao động nhỏ, con lắc phi tuyến, hỗn loạn, chế độ chuẩn, tích phân symplectic, đàn hồi – vải, vật rắn quay và sự hồi quy của mạng Fermi–Pasta–Ulam–Tsingou (FPU).

---

## 1. Cơ học Lagrange và dao động nhỏ

Với toạ độ suy rộng $q_i$, Lagrangian $L(q,\dot q) = T - V$. Phương trình Euler–Lagrange:

$$\frac{d}{dt}\frac{\partial L}{\partial \dot q_i} - \frac{\partial L}{\partial q_i} = 0 \;\Longrightarrow\; M(q)\,\ddot q + C(q,\dot q) + \nabla V(q) = 0.$$

Ví dụ con lắc đôi (khối lượng $m_1, m_2$, chiều dài $l_1, l_2$, góc $\theta_1, \theta_2$ tính từ phương thẳng đứng):

$$T = \tfrac12(m_1+m_2)l_1^2\dot\theta_1^2 + \tfrac12 m_2 l_2^2\dot\theta_2^2 + m_2 l_1 l_2 \dot\theta_1\dot\theta_2\cos(\theta_1-\theta_2),$$
$$V = -(m_1+m_2)g l_1\cos\theta_1 - m_2 g l_2\cos\theta_2.$$

Ma trận khối lượng $M_{11}=(m_1+m_2)l_1^2$, $M_{12}=m_2l_1l_2\cos(\theta_1-\theta_2)$, $M_{22}=m_2l_2^2$. Aether (`sims/pendulum.rs`) dựng trực tiếp hệ tuyến tính 2×2 này rồi giải định thức $\det M = M_{11}M_{22}-M_{12}^2$ để lấy $\ddot\theta_1, \ddot\theta_2$; `sims/double_pendulum.rs` dùng dạng khai triển tương đương của góc $\theta_1 - 2\theta_2$.

**Tuyến tính hoá quanh cân bằng** $q=0$: $M\ddot q + K q = 0$ với $K_{ij} = \partial^2 V/\partial q_i\partial q_j$. Tìm trị riêng của $K v = \omega^2 M v$ cho tần số riêng $\omega_k$ và chế độ chuẩn $v_k$; nghiệm tổng quát là chồng chập $\sum_k A_k v_k\cos(\omega_k t + \phi_k)$. Con lắc đơn nhỏ có $\omega_0 = \sqrt{g/L}$; chu kỳ chính xác theo tích phân elliptic:

$$T(\theta_0) = 4\sqrt{\frac{L}{g}}\,K\!\left(\sin\frac{\theta_0}{2}\right) \approx T_0\left(1 + \frac{\theta_0^2}{16} + \frac{11\theta_0^4}{3072}+\cdots\right).$$

Năng lượng tới hạn ở **separatrix** $\theta=\pi$: $E_c = 2mgL$ (với mốc thế năng tại đáy). Trên $E_c$ chuyển động quay vòng; dưới là dao động tuần hoàn với chu kỳ tăng vô hạn khi tiến sát separatrix.

---

## 2. Con lắc phi tuyến, con lắc đôi và hỗn loạn

- **Con lắc đơn phi tuyến**: $\ddot\theta + (g/L)\sin\theta = 0$ không còn điều hoà; biên độ lớn làm chu kỳ giãn, cộng hưởng nội tại và tạo bản đồ nhạy cảm quanh separatrix.
- **Con lắc đôi**: hệ Hamilton 4 chiều (2 bậc tự do) bảo toàn năng lượng nhưng không integrable; không gian pha có biển hỗn loạn xen các đảo KAM. Số mũ Lyapunov $\lambda = \lim_{t\to\infty}\tfrac1t\ln\frac{\delta(t)}{\delta(0)}$ dương ở vùng hỗn loạn (thường $\lambda \sim 1\text{–}5\ \mathrm{s^{-1}}$ với $l=1\,\mathrm{m}, g=9.81\,\mathrm{m/s^2}$, phụ thuộc năng lượng). Điểm cố định hypebolic tại $\theta_1=\theta_2=\pi$ là nguồn gốc phân tách mạnh.
- **Magnetic pendulum**: mô hình 2D chịu lực hút phi tuyến của các nam châm đặt trên đế:
  $$\ddot r = -k_{\text{pull}} r - c\dot r + \sum_i \frac{m\,(r_i - r)}{(|r_i - r|^2 + \varepsilon^2)^{3/2}}, \quad \varepsilon^2 = 0.015.$$
  Nhiều điểm cân bằng hút cạnh tranh tạo **bồn hút phân hình (fractal basin boundaries)**: đường biên phân cách giữa các nam châm dày đặc, độ nhạy vi mô khổng lồ; với damping đủ lớn quả lắc dừng gần một nam châm.

---

## 3. Dao động ghép và chế độ chuẩn

Chuỗi $N$ con lắc nối lò xo yếu (`sims/coupled_pendulums.rs`):

$$\ddot\theta_i = -\frac{g}{L}\sin\theta_i + \kappa(\theta_{i-1}-2\theta_i+\theta_{i+1}) - \gamma\dot\theta_i,$$

biên hở (hàng xóm thiếu = chính nó). Tuyến tính hoá $\sin\theta\approx\theta$ cho mạng tinh thể 1D: các chế độ chuẩn $\theta_i^{(k)}\propto\cos\!\big(\frac{k\pi(i+1/2)}{N}\big)$ với $\omega_k^2 = g/L + 4\kappa\sin^2\!\frac{k\pi}{2N}$. Tần số gần nhau; kích thích hai mode lân cận tạo **nhịp (beat)** với tần số bao $\Delta\omega/2$, năng lượng chảy qua lại tuần hoàn. Sóng gói khu trú tản sắc do $\omega_k$ phi tuyến theo $k$; biên độ lớn kích hoạt phi tuyến $\sin\theta$ làm trộn mode và chuyển sang hỗn loạn cục bộ.

---

## 4. Tích phân số: RK4 so với symplectic Verlet

- **RK4** (`pendulum`, `double_pendulum`, `magnetic_pendulum`, `rigid_body`): chính xác $O(h^4)$ trong một bước nhưng **không symplectic**; năng lượng trôi chậm theo thời gian. Aether chia bước nhỏ ($h\le 0.002$ cho con lắc đôi, $\le 0.004$ cho `pendulum`/magnetic, tối đa 64 substep) để giữ trôi năng lượng rất nhỏ, đồng thời báo cáo `Energy drift %`.
- **Velocity Verlet** (`coupled_pendulums`, `three_body`, `fpu_chain`): nửa bước vận tốc → bước vị trí → tính lực mới → nửa bước vận tốc. Symplectic, thời gian đảo ngược, sai số năng lượng **bị chặn** dao động quanh hằng số (không trôi dài hạn), $O(h^2)$. Ví dụ `three_body.rs` dùng 8 substep $h\le 0.002$; `fpu_chain.rs` dùng $h\le 0.015$ với 128 nút.
- **Position Verlet** (`cloth`, `elastic_beam`): $x_{n+1}=2x_n-x_{n-1}+a_n h^2$, lưu `prev` thay vì vận tốc; đơn giản cho ràng buộc vị trí và va chạm.
- **Tái chuẩn hoá Lyapunov** (Benettin): trong `billiards` và `double_pendulum`/`pendulum`, khoảng cách cặp quỹ đạo được theo dõi; khi vượt ngưỡng thì kéo về $\delta_0$ và tích luỹ $\sum\ln(\delta/\delta_0)$ để ước lượng $\lambda$.

---

## 5. Đàn hồi, vải và ràng buộc

- **Mass–spring cloth** (`sims/cloth.rs`): lưới nút với lò xo cấu trúc (kề ngang/dọc), cắt (chéo) và uốn (cách 2 ô); lặp Gauss–Seidel `iterations` lần để chiếu khoảng cách về $L_0$:
  $$\Delta p = \frac{|p_j-p_i|-L_0}{|p_j-p_i|}\cdot\frac{k}{2}\,(p_j-p_i),$$
  có thể xé khi biến dạng vượt `tear_strength`, áp suất phồng theo pháp tuyến xuyên tâm, gió + nhiễu, va chạm sàn/cầu/tự va chạm (spatial hash ô 18 px), và công cụ con trỏ grab/cut/gust/inflate.
- **Thanh đàn hồi rời rạc** (`sims/elastic_beam.rs`): mô hình elastica rời rạc, lực uốn từ sai phân bậc hai $d_i = p_{i-1}-2p_i+p_{i+1}$ với độ cứng $k_b = 45\cdot\text{stiffness}$, trọng lực, ràng buộc không giãn $|p_{i+1}-p_i|=L_0$ (4 vòng lặp mỗi substep), nén hai đầu gây **oằn Euler** (preset `buckling_column`), vòm snap-through (`snap_arch`), kích động gốc (`driven_oscillator`), cầu võng (`bridge_span`). Chỉ số chẩn đoán: độ võng cực đại, độ cong cực đại, số mode, năng lượng.

---

## 6. Vật rắn quay tự do

Phương trình Euler trong hệ quán tính chính:

$$I_1\dot\omega_1 = (I_2-I_3)\omega_2\omega_3+\tau_1,\quad \text{(hoán vị vòng quanh)},$$

hướng cập nhật bằng quaternion $\dot q = \tfrac12 q\otimes(0,\boldsymbol\omega)$ (chuẩn hoá lại mỗi bước, tránh gimbal lock). Bảo toàn $E=\tfrac12\sum I_i\omega_i^2$ và $|L|=|\sum I_i\omega_i|$. **Định lý tennis racket / hiệu ứng Dzhanibekov**: quay quanh trục quán tính trung gian $I_2$ không ổn định (nhiễu nhỏ lật ngược vật thể), còn trục $I_1$ (nhỏ nhất) và $I_3$ (lớn nhất) ổn định. `sims/rigid_body.rs` có preset `dzhanibekov` ($I=[1,2.5,3.5],\ \omega=(0.25,3.0,0.05)$), `stable_spin`, `tumbling_box`, `asymmetric_top`, `precessing_gyro` (mô men trọng trường) và chẩn đoán $|\omega|$, năng lượng quay, $L$, sai số chuẩn quaternion.

---

## 7. Mạng phi tuyến FPU và hồi quy Fermi

`sims/fpu_chain.rs` mô phỏng 128 khối lượng hai đầu cố định với lực:

$$\ddot q_i = (q_{i+1}-2q_i+q_{i-1}) + \alpha\big[(q_{i+1}-q_i)^2-(q_i-q_{i-1})^2\big] + \beta\big[(q_{i+1}-q_i)^3-(q_i-q_{i-1})^3\big].$$

Thế năng $V = \sum\big[\tfrac12(\Delta q)^2 + \tfrac{\alpha}{3}(\Delta q)^3 + \tfrac{\beta}{4}(\Delta q)^4\big]$. Tần số chuẩn tuyến tính $\omega_k = 2\sin\frac{k\pi}{2(N-1)}$, $k=1\dots 32$ được chiếu trực tiếp lên $q_i, v_i$ để đo năng lượng từng mode, độ lan toả `mode_spread = 1 - max(E_k)/ΣE_k`, và độ tương đồng hồi quy `recurrence = <q,q0>/(|q||q0|)`. Thí nghiệm nổi tiếng năm 1955: nạp năng lượng vào mode thấp nhất, tưởng hệ sẽ nhiệt hoá đều nhưng với phi tuyến yếu năng lượng lan ra vài mode rồi gần như quay lại cấu hình ban đầu (chu kỳ hồi quy dài). Tăng $\alpha,\beta$ hoặc chạy lâu làm trộn mode mạnh hơn, tiến tới cân bằng thống kê; chuỗi $\beta$ thuần (quartic) bảo toàn đối xứng $q\to -q$.

---

## 8. Thí nghiệm chính xác trong Aether

| Mô phỏng (`id`) | Tham số/preset tiêu biểu | Quan sát & chỉ số |
|---|---|---|
| `pendulum` (RK4, $h\le 0.004$) | `classic` ($\theta_1=2.0, \theta_2=2.5$ rad), `near_periodic`, `high_energy`, `sensitivity` (1–7 ghost, $\varepsilon=10^{-4}$), `swarm` (5 bản sao) | Ghost tách khỏi quỹ đạo chính; đo `Energy drift %`, Lyapunov, khoảng cách cực đại |
| `double_pendulum` (RK4, $h\le 0.002$) | $\theta_1=120^\circ, \theta_2=0^\circ$; preset `periodic_small` ($\theta_1=0.25, \theta_2=-0.1$), `flip` ($2.8, 0.2$), `near_separatrix` | Quỹ đạo đuôi (trail), inset pha $(\theta_2,\dot\theta_2)$; Lyapunov từ bóng $\theta_1+10^{-6}$ |
| `coupled_pendulums` (Verlet, $N=24$, $\kappa=0.2$, 4 substep) | `fundamental`, `second`, `beat` (nửa trái lệch), `localized` (gói Gauss), `random`; nhấp chuột đẩy $\dot\theta_i$ | Năng lượng toàn phần bảo toàn; băng góc/tốc độ; chuyển năng lượng nhịp và lan sóng gói |
| `magnetic_pendulum` (RK4, $h\le 0.004$) | `fractal_basins` ($m=5.0, c=0.02, \text{pull}=0.3$, bật bản đồ 24×18), `two_magnets`, `driven_swirl` (kích động $\sin 1.8t$), `chaotic_swarm` | Lưới 432 điểm bồn hút; kiểm chứng độ nhạy: khởi đầu $x=0.01$ và $0.015$ phân kỳ |
| `cloth` (Position Verlet, $h\le 0.006$, 5 vòng lặp) | `hanging_curtain`, `flag_in_wind`, `flag_in_storm`, `balloon_inflate`, `curtain_drop`, `net_catch`, `torn_strip`, `pinned_grid`, `stiff_sheet`, `low_gravity` | Biến dạng, xé dây, va chạm sàn/cầu/tự va chạm, năng lượng và tốc độ cực đại |
| `elastic_beam` (Verlet, 4 substep, 36 nút) | `cantilever_sag`, `buckling_column` (tăng `compression` 0→0.6), `bridge_span`, `driven_oscillator` (`drive_amp`, `drive_freq`), `snap_arch` | Oằn Euler, nhảy vòm; độ võng, độ cong, số mode |
| `rigid_body` (RK4, 4 substep) | `dzhanibekov` ($I=[1,2.5,3.5]$, $\omega=(0.25,3,0.05)$), `stable_spin`, `tumbling_box`, `asymmetric_top`, `precessing_gyro` | Lật trục giữa, tiến động; $|\omega|$, $E$, $|L|$, sai số chuẩn quaternion |
| `billiards` (16 substep, cặp Lyapunov $\delta_0=10^{-5}$) | `sinai` (vuông + đĩa), `stadium`, `circular` (integrable), `mushroom`, `lyapunov_pair` | Tia phản xạ đàn hồi $v'=v-2(v\cdot n)n$; mặt cắt Poincaré $(s, v_t/|v|)$; $\lambda\approx 0$ ở bàn tròn, dương ở Sinai/Stadium |
| `three_body` (Velocity Verlet, $h\le 0.002$, softening 0.05) | `figure_eight` (Chenciner–Montgomery), `lagrange`, `chaotic`, `hierarchical`, `burrau` ($m=[3,4,5]$) | Tỉ lệ năng lượng $E/E_0$, động lượng, khoảng cách nhỏ nhất |
| `fpu_chain` (Verlet, $N=128$, 32 mode) | `alpha_chain` ($\alpha=1, q_0=5\sin$), `beta_chain` ($\beta=0.3$), `localized_packet`, `thermal`, `recurrence` ($\alpha=0.25, \beta=0.15, q_0=0.35\sin$) | Phổ năng lượng mode, `mode_spread`, tương quan hồi quy `recurrence`; chế độ xem vị trí/vận tốc/mật độ năng lượng |
| `galton` (xác suất – mở rộng) | `fair`, `biased` (lệch phải $p\ne 0.5$), `wide`, `gaussian`, `monte_carlo_pi` | Phân bố nhị thức $B(k)=\binom{n}{k}p^k(1-p)^{n-k}$ chồng đường Gauss; $\chi^2/\text{df}$; ước lượng $\pi$ |

---

## 9. Ghi chú thực hành

- Với con lắc đôi, so sánh `periodic_small` (gần điều hoà, quỹ đạo khép kín, Lyapunov ~0) với `chaotic`/`flip` (Lyapunov dương, quỹ đạo chuyển màu hỗn loạn, năng lượng bảo toàn tới sai số nhỏ).
- Trong `coupled_pendulums`, tăng $\kappa$ làm tách tần số mode rộng hơn (nhịp nhanh hơn); giảm damping về 0 để thấy năng lượng trao đổi gần như tuần hoàn; tăng biên độ lên 45–60° để lộ phi tuyến $\sin\theta$ và trộn mode.
- Trong `billiards`, bật `show_pair` và `show_section`: bàn `circular` cho caustic bất biến và Lyapunov xấp xỉ 0; `mushroom` cho pha trộn (vùng mũ integrable, chân hỗn loạn); `sinai`/`stadium` cho biển hỗn loạn và phân kỳ cặp theo hàm mũ.
- Trong `fpu_chain`, preset `recurrence` là thí nghiệm gọn nhất để quan sát hồi quy Fermi: theo dõi `recurrence` tăng lại gần 1 và năng lượng mode 1 hút lại sau khi lan ra; tăng $\alpha$ lên 0.6–1.0 hoặc $\beta$ lên 0.3 sẽ phá vỡ hồi quy rõ rệt.
- Với `rigid_body`, thay đổi `inertia2` gần `inertia1` hoặc `inertia3` làm mất ổn định trục giữa yếu đi; bật `gravity_torque` để thấy tiến động của con quay.
