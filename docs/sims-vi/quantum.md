# Gói sóng lượng tử (`quantum`)

- **Mã mô phỏng:** `quantum` · **Tên hiển thị:** Gói sóng lượng tử (`Quantum Wave Packet`)
- **Nhóm:** Lượng tử (`Quantum`) · **Colormap mặc định:** `cyanotype`
- **Phương trình (META):** $i\hbar \dfrac{\partial \psi}{\partial t} = \left[ -\dfrac{\hbar^2}{2m}\nabla^2 + V(x,y) \right]\psi$

---

## 1. Hiện tượng quan sát được trên màn hình

Màn hình hiển thị trường hàm sóng phức 2D $\psi(x,y)$ trên lưới $128 \times 128$ trong miền $[-8, 8]^2$, có thể chuyển giữa ba cách xem:

- **Xác suất $|\psi|^2$ (`magnitude`):** vùng sáng biểu thị mật độ xác suất tìm thấy hạt. Gói sóng tự do vừa trôi theo vận tốc nhóm vừa loang rộng (tán sắc); khi qua khe đơn/đôi/ba khe xuất hiện các vân giao thoa sáng–tối; trước rào thế cao hơn năng lượng vẫn có phần xác suất nhỏ rò sang phía sau (xuyên hầm lượng tử).
- **Pha $\arg\psi$ (`phase`):** màu thể hiện góc pha trong $[-\pi, \pi]$ (lấy mẫu nearest-neighbor), hiện rõ các mặt đầu sóng phẳng trước khi va chạm, vết xoắn pha $\pm 2\pi$ tại tâm các xoáy lượng tử và các điểm kỳ dị pha tại nút sóng.
- **Phần thực $\text{Re}\,\psi$ (`real`):** dao động sáng–tối quanh mức 0, giúp thấy rõ cấu trúc bước sóng và các đợt sóng giao thoa đối pha.

**Tương tác con trỏ:** nhấn (`Down`) hoặc kéo giữ chuột (`Move` có nút) vào vùng bất kỳ trên khung hình sẽ **gieo thêm** một gói sóng Gauss cục bộ có $\sigma = 0.45$ và xung lượng $k_x = 2.0$ (biên độ $0.45$ khi nhấn, $0.08$ khi kéo), làm tổng chuẩn tăng lên.

---

## 2. Cơ chế vật lý và toán học (khớp mã nguồn)

- **Lưới và miền không gian:** `GRID = 128`, `DOMAIN = 8.0` nên $\Delta x = \Delta y = 2\cdot 8 / 128 = 0.125$; tọa độ vật lý $x_i = (i - 64)\Delta x \in [-8, 8)$. Biên tuần hoàn được áp đặt ngầm bởi FFT2D.
- **Không gian động lượng:** $k_m = m\,\Delta k$ với $\Delta k = 2\pi/(N\Delta x) = \pi/8 \approx 0.3927$, trục phổ xếp theo thứ tự FFT chuẩn ($m = 0,\dots,64,-63,\dots,-1$).
- **Khởi tạo gói sóng:**
  - Gói Gauss tổng quát: $\psi_{\text{add}}(x,y) = A\,e^{-\frac{(x-x_0)^2 + (y-y_0)^2}{2\sigma^2}} e^{i(k_x x + k_y y)}$.
  - Xoáy lượng tử (`vortex_pair`): nhân thêm hệ số lưỡng cực $\propto (x-x_0) + i\,q\,(y-y_0)$ với điện tích xoáy $q = \pm 1$, tạo vòng xoắn pha $2\pi q$ quanh tâm.
  - Sau khi ráp gói sóng, `reset()` chuẩn hóa $\sum |\psi|^2 \Delta x^2 = 1$, nhân một pha toàn cục theo `seed` (không đổi $|\psi|^2$) rồi áp dụng **xung pha** $\psi(x,y) \leftarrow e^{i\,\Delta k \cdot x}\,\psi(x,y)$.
- **Thuật toán tách bước Fourier (Split-step Fourier bậc 2):** mỗi bước thời gian $\Delta t_{\text{eff}} = \text{dt} \times \text{time\_scale}$ thực hiện:
  1. Nửa bước pha thế năng trong không gian thực: $\psi \leftarrow e^{-i\,V(x,y)\,\Delta t_{\text{eff}}/(2\hbar)}\,\psi$.
  2. Biến đổi Fourier xuôi $\mathcal{F}$ sang không gian $\mathbf{k}$.
  3. Bước pha động năng (và đo động năng phổ): $\psi(\mathbf{k}) \leftarrow e^{-i\,\frac{\hbar^2 k^2}{2m}\frac{\Delta t_{\text{eff}}}{\hbar}}\,\psi(\mathbf{k})$.
  4. Biến đổi Fourier ngược $\mathcal{F}^{-1}$ về không gian thực.
  5. Nửa bước pha thế năng còn lại, rồi cập nhật các đại lượng đo qua `measure_real()`.
  Phương pháp này là **unitary** (bảo toàn chuẩn gần như tuyệt đối) và có độ chính xác bậc 2 theo $\Delta t_{\text{eff}}$.
- **Cấu trúc thế năng $V(x,y)$ (`rebuild_potential`):** đặt $V_0^{\text{eff}} = \text{barrier\_height} \times \text{potential\_strength}$ và nửa bề rộng $w/2 = 0.5 \times \text{barrier\_width}$:
  - `harmonic`: $V = \tfrac{1}{2}\,\text{potential\_strength}\,(x^2+y^2)$ (tần số cổ điển $\omega = \sqrt{\text{potential\_strength}/m}$).
  - `double_slit`: tường tại $|x| < w/2$, hai khe mở ($V=0$) tại $|y \mp 1.0| < 0.45$.
  - `triple_slit`: tường tại $|x| < w/2$, ba khe mở tại $|y| < 0.35$ và $|y \mp 1.2| < 0.35$.
  - `barrier`: tường đơn tại $|x| < w/2$.
  - `resonant_double_barrier`: hai rào song song tại $\big||x| - 0.7\big| < w/2$, giữa là giếng lượng tử hở.
- **Tốc độ hiển thị và biến đổi tham số:** `hbar`/`mass` đổi xong chỉ tính lại chỉ số năng lượng; `potential_strength`/`barrier_height`/`barrier_width` dựng lại thế năng ngay trên trạng thái hiện tại; `packet_width` và `phase_kick` gọi `reset()`.

---

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Tên hiển thị | Miền / Bước | Mặc định (`free_packet`) | Ý nghĩa |
|---|---|---|---|---|
| `hbar` | Planck $\hbar$ | `0.1 – 2.0` / `0.05` | `0.5` | Hằng số Planck rút gọn; nhỏ → bước sóng ngắn, vân giao thoa mịn. |
| `mass` | Mass $m$ | `0.2 – 4.0` / `0.1` | `1.0` | Khối lượng hạt; ảnh hưởng động năng và vận tốc nhóm $v=\hbar k/m$. |
| `potential_strength` | Potential Scale | `0.0 – 5.0` / `0.05` | `0.0` (`CONTROLS`: `1.0`) | Hệ số nhân tổng của thế năng (bẫy điều hòa và rào thế). |
| `barrier_height` | Barrier Height $V_0$ | `0.0 – 12.0` / `0.25` | `4.0` | Chiều cao cơ sở của rào/màn chắn; độ cao thực $= V_0 \cdot \text{potential\_strength}$. |
| `barrier_width` | Barrier Width | `0.1 – 0.8` / `0.05` | `0.5` | Bề rộng rào thế (hoặc độ hở giữa hai rào trong rào đôi). |
| `phase_kick` | Phase Kick $\Delta k$ | `-2.0 – 2.0` / `0.1` | `0.0` | Xung pha dạng $e^{i\Delta k\,x}$, dịch xung lượng theo trục $x$ rồi khởi tạo lại. |
| `packet_width` | Packet Width $\sigma$ | `0.3 – 1.5` / `0.05` | `0.7` | Độ rộng không gian Gauss ban đầu của gói sóng rồi khởi tạo lại. |
| `dt` | Time Step | `0.005 – 0.1` / `0.005` | `0.02` | Bước thời gian gốc mỗi vòng lặp. |
| `time_scale` | Speed | `0.1 – 4.0` / `0.1` | `1.0` | Hệ số tốc độ; $\Delta t_{\text{eff}} = \text{dt} \times \text{time\_scale}$. |
| `color_mode` | Field View | `magnitude` / `phase` / `real` | `magnitude` | Chế độ hiển thị: xác suất $|\psi|^2$, pha $\arg\psi$, hoặc $\text{Re}\,\psi$. |

### Cấu hình mẫu (Preset)

| ID | Tên tiếng Việt | Thiết lập chính (khác mặc định nếu có) | Trạng thái đầu & hiện tượng |
|---|---|---|---|
| `free_packet` | Gói sóng tự do | `strength=0`, `dt=0.02` | Gói Gauss tại $(-3.0, 0)$, $\mathbf{k}=(3.0, 0.6)$; trôi chéo và tán sắc. |
| `harmonic` | Bẫy điều hòa | `strength=1.0`, `dt=0.02` | $V=\tfrac{1}{2}(x^2+y^2)$, gói tại $(2.2, 0.8)$, $\mathbf{k}=0$; dao động & co giãn quanh tâm. |
| `double_slit` | Khe đôi | `strength=1.0`, `V0=8.0`, `w=0.5`, `dt=0.015` | Gói tại $(-3.2, 0)$, $1.1\sigma$, $k_x=5.0$; tạo vân giao thoa hai khe. |
| `barrier` | Xuyên hầm rào thế | `strength=1.0`, `V0=3.0`, `w=0.5`, `dt=0.015` | Gói tại $(-3.2, 0)$, $k_x=3.2$; rào đơn cao hơn năng lượng gói (~1.5 < 3.0). |
| `resonant_double_barrier` | Rào đôi cộng hưởng | `strength=1.0`, `V0=6.0`, `w=0.5`, `dt=0.015` | Hai rào tại $x=\pm 0.7$; truyền cộng hưởng qua giếng kép. |
| `triple_slit` | Ba khe | `strength=1.0`, `V0=8.0`, `w=0.5`, `dt=0.015` | Gói như `double_slit`; giao thoa ba khe tạo búp chính/phụ đối xứng. |
| `vortex_pair` | Cặp xoáy lượng tử | `strength=0`, `dt=0.02`, `color=phase` | Hai xoáy $+1$ tại $(-1.8, 0)$ và $-1$ tại $(+1.8, 0)$, $1.2\sigma$. |

---

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Công thức / Ý nghĩa | Cách đọc |
|---|---|---|
| `Norm ⟨ψ\|ψ⟩` | $\sum |\psi|^2 \Delta x^2$ | Bằng $1.000000$ nếu không gieo thêm bằng chuột; trôi nhỏ do FFT là bình thường. |
| `Energy ⟨H⟩` | $E_{\text{kin}} + E_{\text{pot}}$ | Năng lượng kỳ vọng; cần gần như không đổi khi không đổi tham số. |
| `Kinetic E` | $\dfrac{\hbar^2}{2m}\dfrac{\Delta x^2}{N^2}\sum_{\mathbf{k}} k^2 |\tilde{\psi}(\mathbf{k})|^2$ | Đo trực tiếp từ phổ Fourier ở giữa mỗi bước. |
| `Potential E` | $\sum V(x,y)\,|\psi|^2 \Delta x^2$ | Bằng 0 với gói tự do; tăng khi sóng đi vào vùng thế năng cao. |
| `Centroid` | $(\langle x\rangle, \langle y\rangle) = \sum (x,y)\,|\psi|^2 \Delta x^2 / \text{Norm}$ | Vị trí trọng tâm gói sóng; theo dõi vận tốc nhóm hoặc quỹ đạo trong bẫy. |
| `Width σ` | $\sqrt{\sum |\mathbf{r}-\langle\mathbf{r}\rangle|^2 |\psi|^2 \Delta x^2 / \text{Norm}}$ | Độ rộng RMS (chỉ số chính `primary_metric`): tăng = tán sắc, giảm = nén. |
| `Transmitted` | $\lambda_{\text{right}} / \text{Norm}$, với $\lambda_{\text{right}}$ là xác suất có $x > x_0$ | Ngưỡng $x_0 = w/2 + 0.1$ (rào đơn) hoặc $x_0 = 0.8 + w/2$ (rào đôi, sau rào phải). Đo tỉ lệ xuyên qua rào. |

*Lưu ý:* Với `free_packet`, `harmonic`, `vortex_pair`, `Transmitted` vẫn tính vùng $x > 0.5w + 0.1$ nên chỉ tương ứng lượng xác suất nằm nửa phải chứ không phải tỉ lệ xuyên hầm.

---

## 5. Gợi ý thí nghiệm

1. **Xuyên hầm đơn rào và cộng hưởng rào đôi**
   - Chọn `barrier`, bấm chạy tới khi gói chạm rào và ghi lại `Transmitted`. Sau đó tăng `barrier_height` dần (`3.0 → 6.0 → 9.0`) hoặc tăng `barrier_width` (`0.1 → 0.8`, nhấn chạy lại): quan sát `Transmitted` giảm rất nhanh (nhưng không về 0 hoàn toàn).
   - Chuyển sang `resonant_double_barrier` ($V_0 = 6.0$): quan sát `Transmitted` có thể lớn hơn kỳ vọng nhờ giếng lượng tử ở giữa. Tinh chỉnh `barrier_width` hoặc `phase_kick` (đổi động lượng tới $k_x = 3.2 + \Delta k$) để tìm đỉnh cộng hưởng và so sánh với rào đơn.
   - *Câu hỏi:* Vì sao rào đôi cao gấp đôi rào đơn vẫn truyền qua tốt hơn ở một số năng lượng? Có thể chứng minh năng lượng tới dịch chuyển thế nào khi đổi `phase_kick`?

2. **Giao thoa khe đôi / ba khe và bước sóng de Broglie**
   - Chọn `double_slit`, tăng `time_scale` lên `2.0` để thấy vân giao thoa sau màn chắn; lần lượt đổi `color_mode` giữa `magnitude`, `phase` và `real`.
   - Giảm `hbar` từ `0.5` xuống `0.2` (rồi `0.1`) và chạy lại: quan sát khoảng cách vân giao thoa thu hẹp; tăng `hbar` lên `1.5`: vân thô, ít dải hơn.
   - So sánh `double_slit` với `triple_slit` ở cùng tham số và kiểm tra xem búp trung tâm có sắc, nhọn hơn không.
   - *Câu hỏi:* Khoảng cách vân giao thoa tỉ lệ thuận với $\hbar$ và bề rộng gói ban đầu theo hệ thức nào?

3. **Tán sắc tự do, dao động bẫy điều hòa và cặp xoáy lượng tử**
   - Chọn `free_packet`: theo dõi `Centroid` trôi theo vận tốc nhóm $v = (\hbar k_x/m, \hbar k_y/m) = (1.5, 0.3)$ và `Width σ` tăng đều. Thử giảm `packet_width` về `0.3` (gói hẹp hơn → tán sắc nhanh hơn) rồi tăng `mass` lên `4.0` để thấy tán sắc chậm lại.
   - Chọn `harmonic`: quan sát `Centroid` dao động tuần hoàn và `Width σ` phình–co theo nhịp; tăng `potential_strength` từ `1.0` lên `3.0` để tăng tần số $\omega$ và nén biên độ.
   - Chọn `vortex_pair` ở chế độ `phase`: theo dõi hai tâm xoáy $+1/-1$ trôi và biến dạng thành cặp lưỡng cực xoáy; chuyển sang `magnitude` để thấy hai lõi tối $|\psi|^2 \approx 0$.
   - *Câu hỏi:* Tại sao `Energy ⟨H⟩` trong `free_packet` vẫn giữ nguyên dù gói loang rộng gấp đôi? Vết tối ở tâm xoáy biểu hiện điều kiện gì của $\psi$?

---

## 6. Hạn chế mô hình

- **Một hạt, phi tuyến tính, không spin/đo lường:** chỉ mô tả tiến hóa unitary của một hàm sóng đơn hạt; không có tương tác nhiều hạt, nhiệt độ hay sụp đổ khi đo.
- **Biên tuần hoàn và lưới cố định $128\times 128$:** sóng chạm mép $x,y = \pm 8$ sẽ quấn sang biên đối diện; bước sóng ngắn hơn $\sim 2\Delta x = 0.25$ bị giới hạn bởi phổ Nyquist ($k_{\max} = 8\pi \approx 25.13$).
- **Thế năng hạn chế theo preset:** chỉ có bẫy điều hòa, khe/rào đứng và rào đôi cố định; chuột chỉ gieo thêm gói sóng, không vẽ được thế năng tùy biến.
- **Sai số phân tách khi `dt` lớn:** `dt = 0.1` kết hợp thế năng cao, bậc thang hoặc `time_scale` lớn có thể tích lũy sai số pha/năng lượng; nên giảm `dt` khi cần độ chính xác cao.
- **Tương tác tham số không đối xứng:** đổi `hbar`/`mass` chỉ cập nhật chỉ số năng lượng cho trạng thái hiện tại (không chạy lại lịch sử), còn gieo bằng chuột làm `Norm` khác 1.
