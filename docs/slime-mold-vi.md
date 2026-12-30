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
| **Foraging Network** | `foraging` | Mô hình Jones 2010 (3 cảm biến, stigmergy, khuyếch tán, phân rã) + hóa hướng dương/âm | Đã cài đặt đầy đủ trong `step_foraging`: cảm biến $\text{trail}\cdot(1+2\,\text{food}) - 3\,\text{repel}$, lắng đọng $\propto (1+0.5\,\text{food})\cdot\text{step}$, blur 5 điểm $(4c+l+r+u+d)/8$ pha theo `diffusion`, nhân $(1-\text{decay}\cdot\text{scale})$ |
| **Maze Solver (Tero)** | `maze` | Tero–Nakagaki: Poiseuille, Kirchhoff, $dD/dt = |Q|^\gamma - \mu D$ | Khung dữ liệu và tham số (`flow_gamma`, `mortality`, chỉ số `path_length`, `active_veins`) đã có trong struct; lõi giải mạng hiện là stub cần hoàn thiện |
| **Shuttle Streaming** | `streaming` | Sóng co bóp actomyosin, đồng bộ pha Kuramoto, ứng suất cắt | Trường chỉ số `mean_flow`, `sync_order` đã khai báo; bước cập nhật dao động dòng chảy là stub cần hoàn thiện |
| **Memory & Habituation** | `memory` | Quen (habituation), phục hồi tự phát, dự đoán chu kỳ | Tham số `stimulus_period` và chỉ số `habituation`, `anticipation` đã khai báo; bước cập nhật trí nhớ là stub cần hoàn thiện |

> Lưu ý hiện trạng mã nguồn: `step()` hiện chỉ gọi `step_foraging(scale)` khi `behavior_mode == "foraging"`; ba chế độ còn lại đã có preset, tham số và ô chỉ số nhưng chưa có vòng cập nhật riêng trong tệp hiện tại.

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
| `seed` | Seed | 1..9999 (1) | 1337 | Hạt giống RNG |

### 6.3 Chỉ số đo lường (`metrics`)

- **Mode**: chế độ hành vi hiện hành.
- **Trail Mass**: trung bình tổng `trail` trên toàn lưới (chỉ số chính `primary_metric`).
- **Food Reached**: tỉ lệ ô thức ăn (`food > 0.5`) có vết (`trail > 0.2`) — đo hiệu quả tìm kiếm.
- **Active Veins**: số ô có `trail > 0.15` — ước lượng độ phủ mạng mạch.
- **Steps**: số bước mô phỏng đã thực hiện.

### 6.4 Tương tác chuột

- **Chuột trái / kéo** (`buttons & 1`): đóng dấu `food` bán kính 8 ô, biên độ 1.0.
- **Chuột phải / kéo** (`buttons & 2`): đóng dấu `repel` bán kính 8 ô, biên độ 1.0.

### 6.5 Năm preset (`PRESETS`)

| Preset | Tên | Chế độ | Thiết lập đặc trưng |
|---|---|---|---|
| `foraging_network` | Foraging Network | `foraging` | 3 nguồn thức ăn bán kính 7 tại `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`; tác nhân phóng xoắn ốc quanh tâm |
| `chemotaxis` | Chemotaxis & Aversion | `foraging` | Như trên, thêm tường đẩy `repel = 1.0` dọc `x ∈ [W/2−3, W/2+3]` chia đôi lưới |
| `maze` | Maze Shortest Path | `maze` | Chuyển sang chế độ giải mê cung Tero–Nakagaki |
| `shuttle` | Shuttle Streaming | `streaming` | Chuyển sang chế độ dòng chảy con thoi |
| `habituation` | Habituation & Memory | `memory` | Chuyển sang chế độ trí nhớ & quen |

### 6.6 Năm thí nghiệm gợi ý để kiểm chứng

1. **Mạng kiếm ăn cơ bản (`foraging_network`):** chạy ổn định với `agents = 3500`, `decay = 0.04`, `diffusion = 0.35`, quan sát `Trail Mass` và `Food Reached` tăng rồi bão hòa khi mạng nối 3 nguồn thức ăn.
2. **Hiệu ứng khuyếch tán – phân rã:** cố định các tham số khác, quét `decay` từ 0.01 đến 0.15 và `diffusion` từ 0.05 đến 0.8; kiểm tra rằng `decay` thấp cho mạng dày, `decay` cao tạo mạch mảnh và `Food Reached` giảm.
3. **Hóa hướng âm (`chemotaxis`):** so sánh với `foraging_network` không có tường `repel`; quan sát tác nhân vòng qua hoặc dừng trước tường đẩy ở `x ≈ W/2` và đánh giá sự đánh đổi trong `Food Reached`.
4. **Thay đổi độ nhạy cảm biến:** cố định `agents` và `turn_angle_deg = 45°`, thay đổi `sensor_angle_deg` (10°, 22.5°, 60°) và `sensor_offset` (3, 9, 20); ghi nhận sự chuyển đổi giữa mạng nhánh mịn và cụm vón cục.
5. **Kích thích theo chu kỳ và quen (`habituation` / thao tác trực tiếp):** dùng chuột trái đặt nguồn thức ăn định kỳ (hoặc cài `stimulus_period = 30` khi hoàn thiện chế độ `memory`), đặt vật cản `repel` lặp lại; đo sự giảm dần phản ứng né tránh (`habituation`) và sự tăng dự đoán trước kích thích (`anticipation`), đồng thời so sánh sau khi reset để thấy phục hồi.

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
