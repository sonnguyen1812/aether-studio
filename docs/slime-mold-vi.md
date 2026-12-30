# Nấm nhầy *Physarum polycephalum* và mô hình mô phỏng trong Aether

> Tài liệu nghiên cứu kèm theo mô phỏng `slime_mold` (`crates/aether-core/src/sims/slime_mold.rs`).
> Gồm cơ sở sinh học, ba mô hình toán học trụ cột (đa tác nhân Jones 2010, mạng dòng Tero–Nakagaki, động lực học shuttle streaming) và ánh xạ vào 4 chế độ hành vi trong Aether.

---

## 1. Sinh học của *Physarum polycephalum*

*Physarum polycephalum* là một loài nấm nhầy (myxomycete) thuộc họ Physaraceae, nổi tiếng trong sinh học tính toán vì khả năng giải bài toán tối ưu mạng lưới mà không có hệ thần kinh.

### 1.1 Cấu trúc tế bào và plasmodium

- Giai đoạn sinh dưỡng là **plasmodium** — một khối **nguyên sinh chất đa nhân không vách ngăn** (coenocytic / syncytium), chứa hàng nghìn đến hàng triệu nhân cùng chung một màng tế bào, không có phân chia tế bào nội bộ.
- Plasmodium lan rộng thành mạng lưới ống (tubular network) có hai dạng cấu trúc:
  - **Vùng đầu tăng trưởng** (growth fronts / fan-shaped sheets) nơi nguyên sinh chất dàn mỏng để thăm dò môi trường.
  - **Mạng mạch anastomosing** — các ống dẫn phân nhánh và nối lại (anastomosis) thành mạng vòng kín, là phần chịu tải vận chuyển chính.
- Mạng mạch liên tục tái cấu trúc: mạch mới hình thành ở nơi hoạt động mạnh, mạch ít dùng teo đi và bị hấp thụ lại (pruning / tube remodelling).

### 1.2 Kiếm ăn bằng hóa hướng động và hóa hướng âm

- **Hóa hướng dương (chemotaxis / positive chemotaxis):** plasmodium bò về phía nguồn dinh dưỡng như đường (glucose), peptone, chiết xuất yến mạch (oatmeal agar) — nguồn thức ăn chuẩn trong thí nghiệm.
- **Hóa hướng âm (negative chemotaxis / chemorepulsion):** plasmodium lảng tránh muối (NaCl), chất độc, và một số bước sóng ánh sáng xanh (blue light) — đặc biệt ánh sáng xanh/UV gây tránh xa và có thể kích hoạt phản ứng phân bào bào tử.
- Plasmodium cũng có tính **hướng quang âm** với ánh sáng xanh lam và **hướng trọng lực** yếu; trong mô phỏng Aether, hiện tượng hóa hướng dương/âm được biểu diễn bằng hai trường `food` và `repel` cộng thêm khối chắn không gian.

### 1.3 Dòng chảy con thoi (shuttle streaming) và tự điều chỉnh đường kính mạch

- Bên trong mỗi ống mạch, nguyên sinh chất chảy qua lại theo chu kỳ — gọi là **shuttle streaming** (dòng chảy con thoi / peristaltic shuttle streaming).
- Tốc độ đỉnh điển hình khoảng **~1 mm/s** (tùy nhiệt độ, độ dày lớp và điều kiện nuôi cấy, có thể dao động trong khoảng ~0.5–1.5 mm/s), với **chu kỳ đảo chiều cỡ ~90 giây** (thường ghi nhận khoảng 1–3 phút tùy mẫu).
- Dòng chảy do **lực co bóp dạng sóng của bộ khung actomyosin** (actin–myosin) ở thành ống, tạo chênh lệch áp suất dọc mạch.
- Các mạch tự điều chỉnh **đường kính** theo **ứng suất cắt (shear stress)** và lưu lượng: mạch dẫn nhiều hơn nở rộng, mạch ít dẫn thu hẹp (tube adaptation / pruning), dẫn tới mạng tối ưu về chi phí vận chuyển.

---

## 2. Mô hình đa tác nhân Jones (2010)

Jones (2010, *Artificial Life*) đề xuất mô hình đa tác nhân sinh học – hiện tượng học mô phỏng mạng *Physarum* bằng các "hạt tác nhân" chuyển động trên lưới và để lại vết hóa chất.

### 2.1 Các thành phần chính

- **Trường vết hóa chất (chemoattractant trail) $\Phi(\mathbf{x}, t)$:** biểu diễn nồng độ chất do tác nhân tiết ra (stigmergy — giao tiếp gián tiếp qua môi trường).
- **3 cảm biến trước – trái – phải:** tại mỗi bước, tác nhân lấy mẫu $\Phi$ tại ba điểm cách vị trí hiện tại một khoảng `sensor_offset` $s$:
  - Trước: $\theta$
  - Trái: $\theta - \alpha$ (`sensor_angle`)
  - Phải: $\theta + \alpha$ (`sensor_angle`)
- **Quy tắc đánh lái rời rạc** với bước quay $\Delta\theta$ (`turn_angle`):
  - Nếu cảm biến trước lớn nhất: giữ nguyên hướng.
  - Nếu cảm biến trái/phải lớn hơn: quay về phía đó $\pm \Delta\theta$.
  - Nếu cả trái và phải đều lớn hơn trước: quay ngẫu nhiên $\pm \Delta\theta$ (xác suất 50/50) để thoát bế tắc.
- **Tiến và lắng đọng:** tác nhân di chuyển theo hướng $\theta$ một bước `step`, rồi cộng thêm lượng chất vào ô đích (trong Aether còn nhân thêm trọng số theo `food`).
- **Khuyếch tán và phân rã:** trường vết được làm mờ (3×3 blur) theo hệ số `diffusion` rồi nhân với hệ số suy giảm $(1 - \text{decay})$ mỗi bước.

### 2.2 Ý nghĩa động lực học

Sự cạnh tranh giữa lắng đọng (dương tính) và phân rã/khuyếch tán (tiêu cực) tạo ra cơ chế **tự tổ chức (self-organization)**: các tác nhân hội tụ thành các dải băng dày (vein-like bands) nối các nguồn thức ăn, đồng thời hình thành các nhánh rẽ nhỏ kết nối vòng.

---

## 3. Bộ giải mê cung Tero–Nakagaki

### 3.1 Thí nghiệm mê cung Nakagaki (2000)

Nakagaki, Yamada & Tóth (2000, *Nature*) đặt plasmodium *Physarum* vào một mê cung có hai lối ra–vào và hai nguồn thức ăn ở đầu mê cung. Ban đầu plasmodium lan tỏa khắp mọi hành lang; sau thời gian ổn định, nó **rút lại các nhánh thừa** và giữ lại **đường đi ngắn nhất** nối hai nguồn thức ăn — minh chứng đầu tiên về "tính toán" không thần kinh trong mạng sinh học.

### 3.2 Mô hình mạng dòng Tero–Nakagaki (2007)

Tero, Kobayashi & Nakagaki (2007, *J. Theor. Biol.*) mô hình hóa mạng mạch như một mạng đồ thị các ống có độ dẫn $D_{ij}$:

- **Định luật Poiseuille:** lưu lượng trong mạch ống bán kính $a$, độ dài $L$:
  $$Q_{ij} = \frac{D_{ij}}{L_{ij}}\Delta p_{ij}, \qquad D_{ij} = \frac{\pi a_{ij}^4}{8\eta}$$
- **Định luật Kirchhoff** tại mỗi nút (bảo toàn khối lượng):
  $$\sum_{j \in N(i)} Q_{ij} = 0 \quad (\text{hoặc } = I_i \text{ tại nguồn/điểm hút})$$
  Giải hệ tuyến tính này cho áp suất $p_i$ và từ đó tính $Q_{ij}$.
- **Cập nhật độ dẫn theo dòng:**
  $$\frac{dD_{ij}}{dt} = |Q_{ij}|^\gamma - \mu D_{ij}$$
  với $\mu$ là tốc độ suy giảm mạch (tube mortality) và $\gamma$ là độ phi tuyến dòng chảy.
- **Bifurcation khi $\gamma > 1$:** với $\gamma > 1$, phản hồi dương phi tuyến khiến một mạch thắng thế hấp thụ lưu lượng và các mạch yếu hơn teo về 0 — tạo nhánh rẽ (bifurcation) rõ rệt giữa đường ngắn nhất và đường tối ưu; khi $\gamma \le 1$, mạng giữ nhiều nhánh đều hơn. Trong Aether tham số này là `flow_gamma` ($\gamma \in [1.0, 2.5]$).

### 3.3 Mạng tàu Tokyo — Tero (2010)

Tero và cộng sự (2010, *Science*) đặt thức ăn tại các vị trí tương ứng 36 ga vùng Tokyo và để plasmodium tự phát triển mạng giữa chúng. Mạng thu được **mô phỏng lại cấu trúc tối ưu của mạng đường sắt Tokyo**: cân bằng giữa chi phí tổng chiều dài mạch (cost), độ tin cậy (fault tolerance) và hiệu quả vận chuyển (transport efficiency), vượt qua các mạng thiết kế truyền thống trên một số chỉ tiêu kết hợp.

---

## 4. Vật lý của shuttle streaming

### 4.1 Cơ chế actomyosin và nguồn áp lực

- Thành ống plasmodium chứa mạng **actin–myosin** hoạt động như cơ bóp dạng sóng (peristaltic contraction wave) lan dọc theo mạch.
- Sóng co bóp tạo ra gradient áp suất trong lòng ống; chênh lệch áp suất đẩy nguyên sinh chất qua các ống nối — lưu lượng tỉ lệ với chênh áp theo quan hệ kiểu Poiseuille $Q \propto a^4 \Delta p / \eta$.
- Do mạng mạch có nhiều nhánh nối vòng, dòng chảy trong các nhánh phải thỏa mãn bảo toàn khối lượng tại nút giao (Kirchhoff).

### 4.2 Đồng bộ pha kiểu Kuramoto

- Mỗi đoạn mạch đóng vai trò một **bộ dao động co bóp** với tần số riêng.
- Tương tác thủy động giữa các đoạn kề nhau (qua chênh áp và biến dạng thành ống) làm chúng **khóa pha** (phase-locking). Mô hình kinh điển là **mô hình Kuramoto**:
  $$\dot{\theta}_i = \omega_i + \frac{K}{N}\sum_{j} \sin(\theta_j - \theta_i)$$
- Khi độ liên kết $K$ vượt ngưỡng tới hạn, các bộ dao động đồng bộ thành **sóng chảy toàn mạng**; tham số trật tự (order parameter) $r \in [0, 1]$ đo mức đồng bộ. Trong Aether, chỉ số `sync_order` dành cho chế độ streaming mô phỏng đại lượng này.

### 4.3 Ứng suất cắt và thay đổi bán kính

- Dòng chảy tạo **ứng suất cắt** lên thành mạch $\tau_w \propto \eta Q / a^3$.
- Phản hồi cơ học–sinh học khiến bán kính mạch tăng khi ứng suất cắt lớn (cơ chế cơ học của Tero et al. 2010 và các mô hình lưu biến sau này), và giảm khi lưu lượng thấp.
- Kết quả là mạch lớn dần ở các "xa lộ" dẫn lưu lượng cao và co lại ở nhánh phụ — cùng nguyên lý với phương trình $dD/dt = |Q|^\gamma - \mu D$ ở mức mạng.

---

## 5. Trí nhớ, quen và dự đoán định kỳ

### 5.1 Quen (habituation) — Boussard / Boisseau

- **Boisseau, Vogel & Dussutour (2016, *Proc. R. Soc. B*)** cho thấy plasmodium *Physarum* có thể **quen** với chất kích thích vô hại lặp lại (ví dụ caffeine hoặc muối ở nồng độ không gây hại): sau nhiều lần tiếp xúc, plasmodium băng qua vùng kích thích nhanh hơn thay vì né tránh.
- **Boussard et al. (2019, *Phil. Trans. R. Soc. B*)** phân tích sâu hơn cơ chế quen ở mức mạng: phản ứng quen gắn với sự thay đổi cấu trúc mạng mạch và lưu lượng, chứ không chỉ là phản xạ đơn thuần tại biên.
- **Phục hồi tự phát (spontaneous recovery):** nếu ngừng kích thích một thời gian, phản ứng né tránh ban đầu quay trở lại — đặc trưng của học không liên kết kiểu habituation.
- **Mất trí nhớ khi phá mạng:** khi plasmodium bị **phân mảnh / cắt rời thành các mảnh** (fragmentation), các mảnh tách rời mất thông tin đã học (hoặc chỉ một phần được giữ lại tùy kích thước mảnh và thời gian), cho thấy trí nhớ lưu trữ **phân tán trong cấu trúc mạng và động lực dòng chảy** thay vì trong một cơ quan trung tâm.

### 5.2 Dự đoán định kỳ — Saigusa 2008 / Reid 2012

- **Saigusa et al. (2008, *Phys. Rev. Lett.*)** phát hiện plasmodium có thể **dự đoán** thời điểm xuất hiện nguồn thức ăn nếu nó được cung cấp theo chu kỳ đều đặn: trước giờ cho ăn, plasmodium chủ động hướng về phía nguồn thức ăn.
- **Reid et al. (2012, *Proc. R. Soc. B*)** xác nhận và mở rộng hiện tượng dự đoán chu kỳ ở *Physarum*, kể cả khi chu kỳ bị bỏ qua một vài lần.
- Trong Aether, tham số `stimulus_period` (chu kỳ kích thích) và chỉ số `anticipation` được thiết kế để đo hành vi dự đoán theo chu kỳ; `habituation` đo mức giảm phản ứng né tránh sau các lần lặp.

---

## 6. Ánh xạ vào 4 chế độ trong Aether (`slime_mold`)

Mô phỏng `slime_mold` trong Aether dùng lưới toroidal `160 × 120` ô (`GW = 160`, `GH = 120`, `N_CELLS = 19200`), bảng màu `copper`, với các trường `trail`, `food`, `repel` và danh sách `agents` `(x, y, angle)`.

### 6.1 Bốn chế độ hành vi (`behavior_mode`)

| Chế độ | Mã | Cơ chế sinh học / toán học | Mô tả thực thi hiện tại trong `slime_mold.rs` |
|---|---|---|---|
| **Foraging Network** | `foraging` | Mô hình Jones 2010 (3 cảm biến, stigmergy, khuyếch tán, phân rã) + hóa hướng dương/âm | Đã cài đặt đầy đủ trong `step_pts(scale, false)`: cảm biến $\text{trail}\cdot(1+2\,\text{food}) - 3\,\text{repel}$, lắng đọng $\propto (1+0.5\,\text{food})\cdot\text{scale}$, blur 5 điểm $(4c+l+r+u+d)/8$ pha theo `diffusion`, nhân $(1-\text{decay}\cdot\text{scale})$ |
| **Maze Solver (Tero)** | `maze` | Tero–Nakagaki: Poiseuille, Kirchhoff, $dD/dt = |Q|^\gamma - \mu D$ | Đã cài đặt đầy đủ trong `step_maze`: mê cung DFS `48 × 32` (braid 35%), 30 vòng SOR (`ω = 1.5`), cập nhật độ dẫn `d` kẹp `[1e-4, 200]`, BFS đường đi ngắn nhất & mạch hoạt động |
| **Shuttle Streaming** | `streaming` | Sóng co bóp actomyosin, đồng bộ pha Kuramoto, ứng suất cắt | Đã cài đặt đầy đủ trong `step_stream`: lưới `16 × 12` (356 cạnh), 20 vòng SOR (`ω = 1.4`), Kuramoto $K = 0.8$, thích nghi bán kính `r` theo $\tau = |Q|/(r^3+0.05)$ kẹp `[0.15, 2.2]`, chỉ số `sync_order`, `flow_reversal` |
| **Memory & Habituation** | `memory` | Quen (habituation), phục hồi tự phát, dự đoán chu kỳ | Đã cài đặt đầy đủ trong `step_pts(scale, true)`: lõi PTS trên lưới `160 × 120`, lịch dải đắng `(steps/period)%8 < 6`, khô hạn 3 chu kỳ đầu, cửa sổ `withheld_window` chu kỳ 4, quen từng tác nhân `hab` kẹp `[0, 1]` |

> Tất cả bốn chế độ đều có vòng cập nhật riêng trong `Simulation::step()`, được khởi tạo lại qua `apply_preset` / `behavior_mode` → `reset()`, và có kiểm thử trong khối `#[cfg(test)]`.

### 6.2 Ý nghĩa các tham số (`CONTROLS`)

| Tham số | Nhãn | Khoảng (bước) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `behavior_mode` | Behavior Mode | `foraging`, `maze`, `streaming`, `memory` | `foraging` | Chọn chế độ hành vi |
| `agents` | Agents | 500..8000 (500) | 3500 | Số tác nhân plasmodium |
| `sensor_angle_deg` | Sensor Angle | 5..90 (1) | 22.5° | Góc lệch trái/phải của cảm biến $\alpha$ |
| `sensor_offset` | Sensor Offset | 2..30 (0.5) | 9 ô | Khoảng cách cảm biến $s$ (ô lưới) |
| `turn_angle_deg` | Turn Angle | 5..90 (1) | 45° | Bước quay $\Delta\theta$ khi đổi hướng |
| `decay` | Trail Decay | 0.005..0.15 (0.005) | 0.04 | Tốc độ phân rã trường vết |
| `diffusion` | Trail Diffusion | 0..1 (0.05) | 0.35 | Hệ số khuyếch tán làm mờ vết |
| `flow_gamma` | Flow Nonlinearity γ | 1.0..2.5 (0.05) | 1.8 | Số mũ phi tuyến $\gamma$ trong $dD/dt = |Q|^\gamma - \mu D$ |
| `mortality` | Tube Mortality μ | 0.05..1.0 (0.05) | 0.35 | Tốc độ teo mạch $\mu$ |
| `stimulus_period` | Stimulus Period | 10..120 (5) | 30 | Chu kỳ kích thích (bước) cho thí nghiệm quen/dự đoán |
| `time_scale` | Time Scale | 0.1..4.0 (0.1) | 1.0 | Hệ số tốc độ thời gian |
| `seed` | Seed | 1..9999 (1) | 1337 | H���t giống RNG |

### 6.3 Chỉ số đo lường (`metrics`)

- **Mode**: chế độ hành vi hiện hành.
- **Trail Mass**: trung bình `trail` trên `160 × 120` (foraging/memory), trung bình độ dẫn `d_e` (maze) hoặc bán kính `r_e` (streaming). Chỉ số chính (`primary_metric`) của `foraging`.
- **Food Reached**: tỉ lệ ô thức ăn (`food > 0.5`) có vết (`trail > 0.2`) — đo hiệu quả tìm kiếm.
- **Active Veins**: số ô có `trail > 0.15` (foraging/memory) hoặc số cạnh có `d > 0.1*max_d && d > 1e-3` (maze). Chỉ số chính của `maze`.
- **Path Length**: độ dài đường đi ngắn nhất qua mạch active (`d ≥ 0.15*max_d`), fallback về BFS toàn mạng mở khi mất liên thông (maze).
- **Mean Flow**: `q_ref = max(Σ|Q|/E, 1e-9)` (maze) hoặc `Σ|Q_e|/E` (streaming). Chỉ số chính của `streaming`.
- **Flow Reversal**: `clamp(h_net / h_abs, -1.0, 1.0)` trên các cạnh ngang của lưới streaming, `0.0` nếu `h_abs ≤ 1e-12`.
- **Sync Order**: `|Σ e^{iφ_i}| / SN ∈ [0, 1]` (streaming).
- **Habituation**: trung bình mảng `hab` của các tác nhân (memory). Chỉ số chính của `memory`.
- **Anticipation**: `1.0` trong `withheld_window`, `0.0` khi `cycle < 3`, sau đó suy giảm `×0.9` mỗi bước (memory).
- **Steps**: số bước mô phỏng đã thực hiện.

### 6.4 Tương tác chuột

- **Chuột trái / kéo** (`buttons & 1`, khi `buttons & 2` không bật): đóng dấu `food` bán kính 8 ô, biên độ 1.0 (kẹp trường `[0, 2]`).
- **Chuột phải / kéo** (`buttons & 2`): đóng dấu `repel` bán kính 8 ô, biên độ 1.0 (ưu tiên hơn chuột trái nếu cả hai cùng nhấn).
- Chỉ xử lý sự kiện `Down` / `Move`; bị vô hiệu hóa trong `maze` và `streaming`.

### 6.5 Năm preset (`PRESETS`)

| Preset | Tên | Chế độ | Thiết lập đặc trưng |
|---|---|---|---|
| `foraging_network` | Foraging Network | `foraging` | 3 nguồn thức ăn bán kính 7 tại `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`; 3500 tác nhân phóng xoắn ốc (bước vàng `0.6180339`) quanh tâm `(0.5W, 0.5H)` bán kính 12 |
| `chemotaxis` | Chemotaxis & Aversion | `foraging` | Như trên, thêm tường đẩy `repel = 1.0` theo cột `gx ∈ [W/2 − 3, W/2 + 2]` (6 cột, vòng lặp nửa mở `(GW/2 − 3)..(GW/2 + 3)`) chia đôi lưới |
| `maze` | Maze Shortest Path | `maze` | Chuyển sang chế độ giải mê cung Tero–Nakagaki |
| `shuttle` | Shuttle Streaming | `streaming` | Chuyển sang chế độ dòng chảy con thoi |
| `habituation` | Habituation & Memory | `memory` | Chuyển sang chế độ trí nhớ & quen |

### 6.6 Năm thí nghiệm gợi ý để kiểm chứng

1. **Mạng kiếm ăn cơ bản (`foraging_network`):** chạy ổn định với `agents = 3500`, `decay = 0.04`, `diffusion = 0.35`, quan sát `Trail Mass` và `Food Reached` tăng rồi bão hòa khi mạng nối 3 nguồn thức ăn.
2. **Hiệu ứng khuyếch tán – phân rã:** cố định các tham số khác, quét `decay` từ 0.01 đến 0.15 và `diffusion` từ 0.05 đến 0.8; kiểm tra rằng `decay` thấp cho mạng dày, `decay` cao tạo mạch mảnh và `Food Reached` giảm.
3. **Hóa hướng âm (`chemotaxis`):** so sánh với `foraging_network` không có tường `repel`; quan sát tác nhân vòng qua hoặc dừng trước tường đẩy ở `x ≈ W/2` và đánh giá sự đánh đổi trong `Food Reached`.
4. **Thay đổi độ nhạy cảm biến:** cố định `agents` và `turn_angle_deg = 45°`, thay đổi `sensor_angle_deg` (10°, 22.5°, 60°) và `sensor_offset` (3, 9, 20); ghi nhận sự chuyển đổi giữa mạng nhánh mịn và cụm vón cục.
5. **Kích thích theo chu kỳ và quen (`habituation` / thao tác trực tiếp):** dùng chuột trái đặt nguồn thức ăn định kỳ (hoặc chạy preset `habituation` với `stimulus_period = 30`), đặt vật cản `repel` lặp lại; đo sự giảm dần phản ứng né tránh (`habituation`) và sự tăng dự đoán trước kích thích (`anticipation`), đồng thời so sánh sau khi reset để thấy phục hồi.

---

## 7. Tài liệu tham khảo

- **Jones, J. (2010).** Characteristics of pattern formation and evolution in approximations of *Physarum* transport networks. *Artificial Life*, 16(2), 127–153.
- **Nakagaki, T., Yamada, H., & Tóth, Á. (2000).** Maze-solving by an amoeboid organism. *Nature*, 407, 470.
- **Tero, A., Kobayashi, R., & Nakagaki, T. (2007).** A mathematical model for adaptive transport network in path finding by true slime mold. *Journal of Theoretical Biology*, 244(4), 553–564.
- **Tero, A., Takagi, S., Saigusa, T., Ito, K., Bebber, D. P., Fricker, M. D., Yumiki, K., Kobayashi, R., & Nakagaki, T. (2010).** Rules for biologically inspired adaptive network design. *Science*, 327(5964), 439–442.
- **Boisseau, R. P., Vogel, D., & Dussutour, A. (2016).** Habituation in non-neural organisms: evidence from slime moulds. *Proceedings of the Royal Society B*, 283(1829), 20160446.
- **Boussard, A., Delescluse, J., Pérez-Escudero, A., & Dussutour, A. (2019).** Memory inception and preservation in slime moulds: the quest for a common mechanism. *Philosophical Transactions of the Royal Society B*, 374(1774), 20180368.
- **Saigusa, T., Tero, A., Nakagaki, T., & Kuramoto, Y. (2008).** Amoebae anticipate periodic events. *Physical Review Letters*, 100(1), 018101.
- **Reid, C. R., Latty, T., Dussutour, A., & Beekman, M. (2012).** Slime mold uses an externalized spatial "memory" to navigate in complex environments. *Proceedings of the Royal Society B*, 279(1748), 4328–4334.
- **Nakagaki, T., Kobayashi, R., Nishimura, Y., & Ueda, T. (1996).** Action spectrum for sporulation and photoavoidance in the plasmodium of *Physarum polycephalum*, as modified by temperature. *Photochemistry and Photobiology*, 64(5), 859–862.
- **Kuramoto, Y. (1984).** *Chemical Oscillations, Waves, and Turbulence*. Springer-Verlag.
- **Kamiya, N. (1950).** Protoplasmic streaming. *Protoplasmatologia*, 8(3a), 1–199.
- **Mã nguồn:** `crates/aether-core/src/sims/slime_mold.rs`; tài liệu mô phỏng `docs/simulations-extended.md`.

---

## 8. Tham chiếu kỹ thuật triển khai số (khớp mã nguồn `slime_mold.rs`)

### 8.1 Bảng tham chiếu 12 tham số điều khiển (`CONTROLS`)

| Khóa | Miền giá trị (bước) | Mặc định | Ý nghĩa vật lý / sinh học |
|---|---|---|---|
| `behavior_mode` | `foraging`, `maze`, `streaming`, `memory` | `foraging` | Chọn chế độ mô phỏng (kiếm ăn Jones, mê cung Tero–Nakagaki, dòng chảy con thoi, trí nhớ/quen) |
| `agents` | `500..8000` (500) | `3500` | Số hạt plasmodium chủ động; mật độ tác nhân quyết định tốc độ lắng đọng vết và độ liên tục của mạng mạch |
| `sensor_angle_deg` | `5..90` (1) | `22.5°` | Góc lệch $\alpha$ của hai cảm biến trái/phải so với hướng tiến; góc rộng giúp phát hiện nguồn ở xa nhưng giảm độ chính xác theo vết |
| `sensor_offset` | `2..30` (0.5) | `9` ô | Khoảng cách cảm biến $s$ (ô lưới) phía trước/trái/phải; tầm nhìn hóa học cục bộ của tác nhân |
| `turn_angle_deg` | `5..90` (1) | `45°` | Bước quay $\Delta\theta$ khi phát hiện gradient vết/thức ăn/repel lệch bên |
| `decay` | `0.005..0.15` (0.005) | `0.04` | Tốc độ phân rã trường vết mỗi đơn vị thời gian; cân bằng giữa ghi nhớ không gian và khả năng thích nghi |
| `diffusion` | `0..1` (0.05) | `0.35` | Tỉ trọng trộn bộ lọc làm mờ 5 điểm; mô phỏng khuyếch tán chất dẫn dụ qua môi trường |
| `flow_gamma` | `1.0..2.5` (0.05) | `1.8` | Số mũ phi tuyến $\gamma$ trong $dD/dt \propto |Q|^\gamma - \mu D$; $\gamma > 1$ tạo phân nhánh chọn lọc mạch (bifurcation) |
| `mortality` | `0.05..1.0` (0.05) | `0.35` | Tốc độ teo mạch $\mu$; cao thì mạch phụ nhanh bị hấp thụ, mạng thưa hơn |
| `stimulus_period` | `10..120` (5) | `30` | Chu kỳ kích thích (bước) trong chế độ `memory`; điều khiển nhịp xung phòng vệ và cửa sổ thiếu kích thích |
| `time_scale` | `0.1..4.0` (0.1) | `1.0` | Hệ số nhân tốc độ tích phân `scale = clamp(dt*60, 0.25, 2.0) * time_scale` |
| `seed` | `1..9999` (1) | `1337` | Hạt giống RNG LCG 64-bit cho sinh mê cung, pha/tần số dao động và góc hướng tác nhân |

### 8.2 Chi tiết cài đặt số theo từng chế độ

- **Lưới chung:** toroidal `160 × 120` ô (`N_CELLS = 19 200`), chỉ số vòng qua `rem_euclid`. Mỗi bước tính `scale = clamp(dt * 60, 0.25, 2.0) * time_scale`.
- **Chế độ `foraging` (Jones 2010):**
  - 3 cảm biến tại khoảng cách `sensor_offset` theo hướng $\theta$, $\theta-\alpha$, $\theta+\alpha$; giá trị cảm nhận: `trail*(1 + 2*food) - 3*repel*(1 - 0.9*hab)`.
  - Đánh lái: trước lớn nhất → giữ hướng; cả hai bên lớn hơn trước → quay ngẫu nhiên $\pm\Delta\theta$ (50/50); còn lại quay về phía lớn hơn $\mp\Delta\theta$.
  - Lắng đọng: tác nhân tiến `step = scale` (hoặc `0.4*scale` khi phòng vệ), cộng `(1 + 0.5*food) * scale` vào `trail` (kẹp tối đa `40.0`); không lắng đọng khi phòng vệ.
  - Khuyếch tán – phân rã: trộn 5 điểm `blur = (4c + l + r + u + d)/8`, sau đó `trail_next = (trail*(1 - diffusion) + blur*diffusion) * clamp(1 - decay*scale, 0, 1)`.
- **Chế độ `maze` (Tero–Nakagaki):**
  - Lưới mê cung `48 × 32` (`MN = 1 536`), ô logic `23 × 15`; sinh bằng DFS quay lui (backtracker) ngẫu nhiên, sau đó **braid** phá ~35% tường nội bộ (`rand < 0.35` cho tường dọc và ngang) để tạo vòng và đường thay thế.
  - Cạnh 4-hướng giữa các ô mở, khởi tạo `d = 1.0`, độ dài cạnh ngẫu nhiên `len_e = 1.0 + 0.15·rand` (khoảng `[1.0, 1.15)`); nguồn `src = (1, 1)` (chỉ số 49), điểm hút `sink = (45, 29)` (chỉ số 1437); `shortest` tính bằng BFS toàn mạng mở (`max(1.0)`).
  - Mỗi bước: 30 vòng SOR với `omega = 1.5` (bỏ qua ô tường và `u == sink`; `b = 1.0` tại `src`, `0.0` ở các nút khác → Dirichlet `p[src] → 1.0`, `p[sink] = 0`), độ dẫn cạnh `c = d[e] / len[e]`, `target = (b + Σ c·p_v) / Σ c`; sau đó `Q_e = (d_e / len_e) · (p_u - p_v)`.
  - Chuẩn hóa dòng: `q_ref = max(Σ|Q| / E, 1e-9)`; `Q_n = |Q_e| / q_ref`; `gain = min(Q_n^γ, 50.0)`; cập nhật `d_e ← clamp(d_e + 0.08*scale*(gain - μ*d_e), 1e-4, 200.0)` (với `γ ∈ [1.0, 3.0]`, `μ ∈ [0.01, 2.0]` sau khi kẹp nội bộ).
  - Chỉ số: `Active Veins` = số cạnh có `d > 0.1*max_d` và `d > 1e-3`; `Path Length` = BFS chỉ qua cạnh active (`d ≥ 0.15*max_d`), fallback về `shortest` nếu mất liên thông; `Mean Flow = q_ref`; `Trail Mass = trung bình d_e`.
- **Chế độ `streaming` (Shuttle Streaming):**
  - Mạng lưới `16 × 12` (`SN = 192` nút, `356` cạnh 4-hướng), bán kính ban đầu `r_e = 0.8`, pha `φ_i = 0.12·x + 0.1·(rand - 0.5)`, tần số riêng `ω_i = (2π/60)·(1 + 0.05·(rand - 0.5))` với `x = (i % 16) / 15 ∈ [0, 1]`.
  - Nguồn áp dao động kiểu Kirchhoff: `src_i = -V0 · ω_i · cos(φ_i) · (0.4 + 0.6·x)` với `V0 = 0.6`; độ dẫn Poiseuille `c_e = r_e^4`.
  - 20 vòng SOR với hệ số giãn cố định `1.4` (chỉ lặp `u = 1..192`, neo `p[0] = 0.0`), cập nhật `p_u ← p_u + 1.4·(target - p_u)` với `target = (src_u + Σ c·p_v) / Σ c`; lưu lượng `Q_e = c_e·(p_u - p_v)`.
  - Thích nghi bán kính theo ứng suất cắt: `τ = |Q_e| / (r^3 + 0.05)`, `r_e ← clamp(r + 0.02·scale·(τ - 0.4·r), 0.15, 2.2)`.
  - Đồng bộ Kuramoto: `dφ_i = ω_i + 0.8 · (Σ sin(φ_j - φ_i)) / deg(i)` (hằng số liên kết `K = 0.8`), cập nhật `φ_i ← (φ_i + scale·dφ_i) mod 2π` (tính đồng bộ song song vào mảng tạm).
  - Chỉ số: `Sync Order = |Σ e^{iφ_i}| / SN ∈ [0, 1]`; `Mean Flow = Σ|Q_e| / E`; `Flow Reversal = clamp(h_net / h_abs, -1.0, 1.0)` trên các cạnh ngang (`v == u + 1` và `u % 16 + 1 < 16`), với `h_net = Σ q_e`, `h_abs = Σ |q_e|` (`0.0` nếu `h_abs ≤ 1e-12`); `Trail Mass = trung bình r_e`.
- **Chế độ `memory` (Habituation & Anticipation):**
  - Dùng lõi PTS như `foraging` trên lưới `160 × 120`, một nguồn thức ăn bán kính 8 tại `(0.85W, 0.5H)` và dải `repel = 1.0` tại `gx ∈ [W/2 − 4, W/2 + 4]` (9 cột); tác nhân xuất phát tại `(0.34W, 0.5H)` bán kính 8.
  - Chia thời gian theo `period = max(round(stimulus_period), 5)`, `cycle = steps / period`, `pos = steps % period`:
    - `pulse`: 3 chu kỳ đầu, 4 bước đầu mỗi chu kỳ (`cycle < 3 && pos < 4`).
    - `withheld_window`: 4 bước cuối của chu kỳ thứ 4 (`cycle == 3 && pos >= period.saturating_sub(4)`).
    - `strip_on`: 6 chu kỳ bật, 2 chu kỳ tắt theo chu kỳ 8 (`(steps / period) % 8 < 6`).
  - Phản ứng phòng vệ `defensive = pulse || withheld_window` → giảm tốc độ còn `0.4` và không lắng đọng vết.
  - Vùng tiếp xúc dải đắng: `gx = (a.x as i32)`, `in_strip = |gx - W/2| ≤ 14` (tức `x ∈ [W/2 − 14, W/2 + 14]`).
  - Quen từng tác nhân: khi `in_strip && strip_on`: `hab ← clamp(hab + 0.006·scale·(1 - hab), 0, 1)`; khi `!strip_on` (giai đoạn nghỉ): `hab ← clamp(hab - 0.002·scale·hab, 0, 1)` (phục hồi tự phát). `hab` giảm trọng số repel hiệu dụng xuống còn `1 - 0.9·hab`.
- **Định nghĩa chỉ số tổng hợp (`metrics`):**
  - `Trail Mass`: trung bình `trail` trên `19 200` ô (foraging/memory) hoặc trung bình độ dẫn `d` (maze) / bán kính `r` (streaming).
  - `Food Reached`: tỉ lệ ô có `food > 0.5` đồng thời `trail > 0.2` (foraging/memory).
  - `Active Veins`: số ô `trail > 0.15` (foraging/memory) hoặc số cạnh `d > 0.1*max_d && d > 1e-3` (maze).
  - `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation` (trung bình `hab`), `Anticipation` (`1.0` trong `withheld_window`, `0.0` khi `cycle < 3`, sau đó suy giảm `×0.9` mỗi bước).
  - Chỉ số chính theo chế độ: `foraging → Trail Mass`, `maze → Active Veins`, `streaming → Mean Flow`, `memory → Habituation`.

---

## 9. Thí nghiệm kiểm chứng và xu hướng kỳ vọng

Các thí nghiệm dưới đây bám theo 4 kịch bản trong khối `#[cfg(test)]` và 5 preset của mô phỏng. Giá trị nêu là ngưỡng/chế độ kỳ vọng suy ra trực tiếp từ các phương trình rời rạc và hằng số trong mã (chưa ghi nhận số đo cố định vì phụ thuộc `seed`, `dt` và `time_scale`):

| Thí nghiệm | Chỉ số quan sát | Xu hướng / giá trị kỳ vọng |
|---|---|---|
| **1. Foraging (`foraging_network`, 25–300 bước)** | `Active Veins`, `Trail Mass`, `Food Reached` | Sau ~25 bước, `Trail Mass > 0` và `Active Veins > 0`; khi tác nhân hội tụ về 3 nguồn thức ăn, `Food Reached` tăng dần về phía `1.0`, `Active Veins` bão hòa ở dải mạng nối nguồn thay vì phủ kín lưới |
| **2. Quét `decay` / `diffusion`** | `Trail Mass`, `Active Veins`, `Food Reached` | `decay` tăng (0.01 → 0.15) làm giảm `Trail Mass` và thu hẹp `Active Veins`; `diffusion` cao làm nhòe vết, giảm độ sắc nét mạch và có thể giảm `Food Reached` |
| **3. Maze (`maze`, 120+ bước)** | `Active Veins`, `Path Length`, `Mean Flow` | 30 vòng SOR tạo dòng từ `src` đến `sink` (`Mean Flow > 0`); phản hồi `|Q|^γ` với `γ = 1.8` làm `max(d)` tăng vượt `1.1 × min(d)` (hoặc `1.1 × max(d_0)`) sau 120 bước, các cạnh dẫn nhiều được củng cố; `Active Veins` giảm dần về xấp xỉ độ dài đường đi tối ưu (gần `Path Length`), mạng active vẫn nối `src`–`sink` |
| **4. Streaming (`shuttle`, 60–120 bước)** | `Mean Flow`, `Flow Reversal`, `Sync Order`, `Trail Mass` (bán kính trung bình) | `Mean Flow > 0` do nguồn `-0.6·ω·cos(φ)·(0.4 + 0.6·x)`; `Flow Reversal` đổi dấu dương/âm qua các bước (dao động con thoi); với `K = 0.8` và `ω` gần đồng nhất quanh `2π/60`, `Sync Order` tăng từ thấp lên mức đồng bộ cao (`[0, 1]`); ứng suất cắt `τ` điều chỉnh `r` trong `[0.15, 2.2]` nên `Trail Mass` ổn định quanh `r ≈ 0.4–1.5` tùy biên độ dòng |
| **5. Memory (`habituation`)** | `Habituation`, `Anticipation`, `Food Reached` | Trong 3 chu kỳ đầu, `Anticipation = 0.0`, `Habituation` tăng đơn điệu từ `0.0` (tiệm cận `1 - e^{-0.006·scale·t}` khi nằm trong vùng `|x - W/2| ≤ 14` của dải repel); tại 4 bước cuối chu kỳ 4 (`cycle == 3`), `Anticipation = 1.0` rồi suy giảm `×0.9`; sang 2 chu kỳ nghỉ (`!strip_on`), `Habituation` giảm theo `0.002·scale` (phục hồi tự phát) |

---

## 10. Hạn chế và đơn giản hóa của mô hình

- **Lưới cố định và biên tuần hoàn:** `foraging`/`memory` dùng lưới toroidal `160 × 120` nên plasmodium có thể vòng qua biên; `maze` cố định `48 × 32` và `streaming` cố định `16 × 12`, không tái cấu trúc đồ thị theo kích thước cửa sổ.
- **Rời rạc hóa đơn giản:** trường vết dùng bộ lọc 5 điểm `(4c+l+r+u+d)/8` thay vì Laplacian đầy đủ; cập nhật áp suất dùng SOR số vòng cố định (30 vòng `ω = 1.5` cho mê cung, 20 vòng hệ số giãn `1.4` cho streaming) chứ không giải chính xác đến hội tụ.
- **Mô hình Tero–Nakagaki rút gọn:** độ dẫn `d` chuẩn hóa theo `q_ref` trung bình từng bước, chiều dài cạnh `len_e ∈ [1.0, 1.15)` ngẫu nhiên và kẹp `[1e-4, 200]` để giữ ổn định số; mê cung chỉ có một cặp nguồn–hút cố định `(1,1) → (45,29)` và braid 35% tường, không hỗ trợ nhiều nguồn hay vật cản tùy ý.
- **Shuttle streaming hiện tượng học:** chỉ mô phỏng 192 nút / 356 cạnh với nguồn áp hình sin `-0.6·ω·cos(φ)·(0.4 + 0.6·x)`, độ dẫn `r^4`, ứng suất cắt `|Q|/(r^3+0.05)` và ghép Kuramoto hằng số `0.8`; chưa có sóng co bóp lan truyền không gian hay đàn hồi thành ống. Hiển thị `streaming` nội suy 9 điểm/cạnh (`k = 0..=8`) lên lưới `160 × 120`.
- **Trí nhớ đơn giản hóa:** `habituation` lưu theo từng tác nhân trong mảng `hab`, tăng tuyến tính bão hòa `0.006·scale·(1-hab)` và phục hồi `0.002·scale·hab`, chỉ kích hoạt trong vùng tiếp xúc `|x - W/2| ≤ 14`; `anticipation` là chỉ báo cửa sổ cố định (`cycle == 3`, 4 bước cuối) chứ chưa học pha từ chuỗi kích thích thực tế. Cơ chế lắng đọng bị ngắt trong pha phòng vệ (`pulse`/`withheld_window`).
- **Tương tác chuột:** bị vô hiệu hóa trong chế độ `maze` và `streaming`; ở các chế độ còn lại chỉ đóng dấu `food`/`repel` bán kính 8 ô, không thêm/xóa cạnh mạng trực tiếp.

---

## Ghi chú cài đặt cuối

Bảng tổng hợp giá trị chính xác đã đối chiếu trực tiếp với `crates/aether-core/src/sims/slime_mold.rs`:

- **Lưới chung:** `GW = 160`, `GH = 120`, `N_CELLS = 19 200`, toroidal (`rem_euclid`); `scale = clamp(dt * 60, 0.25, 2.0) * time_scale`.
- **Foraging (`foraging`):** cảm biến `trail*(1 + 2*food) - 3*repel*(1 - 0.9*hab)`; lắng đọng `(1 + 0.5*food)*scale` kẹp `40.0`; blur `(4c + l + r + u + d)/8`; suy giảm `(1 - decay*scale)`.
- **Maze (`maze`):** `48 × 32` (`MN = 1 536`), ô logic `23 × 15`, braid `rand < 0.35`; `src = (1, 1)`, `sink = (45, 29)`; độ dài cạnh `len_e ∈ [1.0, 1.15)`; 30 vòng SOR `ω = 1.5`; `c_e = d_e / len_e`; `Q_e = c_e·(p_u - p_v)`; `q_ref = max(Σ|Q|/E, 1e-9)`; `gain = min(Q_n^γ, 50.0)`; `d_e ← clamp(d_e + 0.08*scale*(gain - μ*d_e), 1e-4, 200.0)`.
- **Streaming (`streaming`):** `16 × 12` (`SN = 192`, 356 cạnh); `r_e = 0.8`; `φ_i = 0.12·x + 0.1·(rand - 0.5)`; `ω_i = (2π/60)·(1 + 0.05·(rand - 0.5))`; nguồn `src_i = -0.6·ω_i·cos(φ_i)·(0.4 + 0.6·x)` với `x = (i % 16) / 15`; `c_e = r_e^4`; 20 vòng SOR giãn cố định `1.4`, `p[0] = 0.0`; `τ = |Q_e| / (r^3 + 0.05)`; `r_e ← clamp(r + 0.02*scale*(τ - 0.4*r), 0.15, 2.2)`; Kuramoto `K = 0.8`; `Flow Reversal = clamp(h_net / h_abs, -1.0, 1.0)` trên các cạnh ngang.
- **Memory (`memory`):** lưới `160 × 120`; thức ăn bán kính 8 tại `(0.85W, 0.5H)`; dải `repel = 1.0` trên `gx ∈ [W/2 − 4, W/2 + 4]`; spawn tại `(0.34W, 0.5H)` bán kính 8; `period = max(round(stimulus_period), 5)`; `pulse`: `cycle < 3 && pos < 4`; `withheld_window`: `cycle == 3 && pos >= period - 4`; `strip_on`: `(steps/period) % 8 < 6`; vùng tiếp xúc `|gx - W/2| ≤ 14`; `hab += 0.006·scale·(1 - hab)` khi trong dải và `strip_on`, `hab -= 0.002·scale·hab` khi `!strip_on`, kẹp `[0, 1]`; trọng số repel hiệu dụng `1 - 0.9·hab`; `Anticipation`: `1.0` trong `withheld_window`, `0.0` khi `cycle < 3`, còn lại `×0.9` mỗi bước.
- **Tương tác chuột:** `food`/`repel` bán kính 8, biên độ 1.0 (kẹp `[0, 2]`), tắt ở `maze` và `streaming`.
