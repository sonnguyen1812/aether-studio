# Nấm nhầy Physarum polycephalum (`slime_mold`)

Mô phỏng plasmodium của nấm nhầy *Physarum polycephalum* với bốn chế độ hành vi: tìm kiếm mạng lưới đa tác nhân (foraging), giải mê cung bằng mạng dẫn truyền thích nghi (Tero–Nakagaki), dòng chảy con thoi nhịp nhàng (shuttle streaming), và trí nhớ/quen kích thích (habituation). Bảng màu mặc định: `copper`. Phương trình tổng quát trong `META`:

$$dD/dt = |Q|^\gamma - \mu D, \quad Q = \frac{D}{L}\Delta p, \quad \frac{\partial \Phi}{\partial t} = D\nabla^2\Phi - \delta\Phi + \text{deposit}, \quad \theta' = \theta \pm \Delta\theta$$

## 1. Hiện tượng quan sát được trên màn hình

- **Chế độ `foraging` / `memory`:** Trên lưới tuần hoàn $160 \times 120$ (bảng màu đồng), hàng nghìn tác nhân điểm tỏa ra từ vùng giữa, để lại vệt sáng (pheromone) rồi tự tổ chức thành các mạch nối liền tới các đốm thức ăn sáng rực. Vùng xua đuổi (repellent) hiển thị tối; vệt hóa chất khuếch tán và mờ dần theo thời gian.
- **Chế độ `maze`:** Trên mê cung lưới $48 \times 32$ có các vòng rẽ nhánh (~35% tường bên trong được mở để tạo lối phụ), mạng mạch sáng dần lên dọc các đường ngắn nhất từ nguồn (góc trên trái) tới đích (góc dưới phải), các nhánh dài/thừa bị teo lại.
- **Chế độ `streaming`:** Trên lưới liên kết $16 \times 12$ (192 nút, 356 cạnh), các sợi mạch phồng–xẹp và sáng–tối theo chu kỳ, dòng chảy đổi chiều qua lại tạo hiệu ứng bơm con thoi.
- **Chế độ `memory`:** Tác nhân bên trái bị ngăn bởi dải chất xua đuổi ở giữa và một đốm thức ăn bên phải. Sau vài chu kỳ sốc khô, mức quen kích thích tăng lên và tác nhân dần vượt qua rào cản để sang phía thức ăn.

## 2. Cơ chế vật lý & toán học (đúng theo mã nguồn)

Mỗi bước thời gian dùng hệ số nhân `scale = clamp(dt × 60, 0.25, 2.0) × time_scale`.

### Chế độ 1: `foraging` — Mạng tìm kiếm (Jones 2010 PTS)
- **Khởi tạo:** 3 đốm thức ăn bán kính 7.0 (`amount = 1.0`) tại `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`. Tác nhân sinh theo đường xoắn quanh tâm `(0.5W, 0.5H)`, bán kính 12.0. Ở preset `chemotaxis`, có thêm dải xua đuổi thẳng đứng `gx ∈ [W/2 − 3, W/2 + 3)`.
- **Cảm biến 3 hướng:** Mỗi tác nhân lấy mẫu vệt tại hướng trước ($\theta$), trái ($\theta - \alpha$) và phải ($\theta + \alpha$) ở khoảng cách `sensor_offset`, với giá trị:
  $$S = \text{trail}\cdot(1 + 2\cdot\text{food}) - 3\cdot\text{repel}\cdot(1 - 0.9h)$$
- **Quy tắc rẽ:** Giữ hướng nếu trước mạnh nhất; nếu cả hai bên đều mạnh hơn trước thì rẽ ngẫu nhiên $\pm \Delta\theta$ (xác suất 50/50); nếu chỉ một bên mạnh hơn thì quay về bên đó một góc $\Delta\theta$.
- **Di chuyển & tiết vệt:** Bước đi `1.0 × scale` trên lưới tuần hoàn (khi phòng vệ: `0.4 × scale` và không tiết vệt). Vệt cộng thêm `(1 + 0.5·food) × scale`, chặn trên 40.0.
- **Khuếch tán & suy giảm:** Làm mờ 5 điểm tuần hoàn `blur = (4T + L + R + U + D)/8`, trộn `T' = (T(1 − diffusion) + blur·diffusion) × (1 − decay·scale)`.

### Chế độ 2: `maze` — Mạng thích nghi Tero–Nakagaki
- **Cấu trúc:** Mê cung $48 \times 32$ sinh bằng DFS quay lui (lõi $23 \times 15$), mở ngẫu nhiên 35% tường nội để tạo vòng. Mỗi cạnh có chiều dài $L_e \in [1.0, 1.15]$, độ dẫn ban đầu $D_e = 1.0$. Nguồn `src = (1,1)`, đích `sink = (45,29)` với `p[sink] = 0`, `b = 1` tại nguồn.
- **Áp suất & lưu lượng:** 30 vòng lặp nới lỏng ($\omega = 1.5$) giải Kirchhoff/Poiseuille:
  $$p_u \leftarrow p_u + 1.5\left(\frac{b + \sum c_e p_v}{\sum c_e} - p_u\right), \quad c_e = \frac{D_e}{L_e}, \quad Q_e = c_e(p_u - p_v)$$
- **Tiến hóa độ dẫn:** Với $q_{\text{ref}} = \overline{|Q_e|}$ và $q_n = |Q_e|/q_{\text{ref}}$, cập nhật
  $$D_e \leftarrow \text{clamp}\big(D_e + 0.08\cdot\text{scale}\cdot(\min(q_n^\gamma, 50) - \mu D_e),\, 10^{-4},\, 200\big)$$
  Cạnh mang dòng lớn được gia cố, cạnh ít dòng bị teo theo tỷ lệ `mortality` $\mu$. Độ dẫn cao hơn còn kéo dòng về cạnh đó nhờ phản hồi dương lũy thừa $\gamma$.

### Chế độ 3: `streaming` — Dòng chảy con thoi
- **Mạng:** Lưới $16 \times 12$ (192 nút, 356 cạnh), bán kính ban đầu $r_e = 0.8$. Pha $\phi_i$ có gradient nhẹ theo $x$ (`0.12x`); tần số tự nhiên $\omega_i \approx 2\pi/60$ (chu kỳ ~60 bước).
- **Nguồn co bóp nhu động:** $s_i = -0.6\,\omega_i \cos(\phi_i)\,(0.4 + 0.6 x_{\text{norm}})$.
- **Thủy lực:** Độ dẫn Poiseuille $c_e = r_e^4$; 20 vòng lặp nới lỏng (hệ số 1.4) giải áp suất với `p[0] = 0`, dòng $Q_e = c_e(p_u - p_v)$.
- **Ứng suất cắt & bán kính:** $\tau_e = |Q_e|/(r_e^3 + 0.05)$, $r_e \leftarrow \text{clamp}(r_e + 0.02\cdot\text{scale}\cdot(\tau_e - 0.4 r_e),\, 0.15,\, 2.2)$.
- **Ghép pha Kuramoto:** $d\phi_u/dt = \omega_u + (0.8/\deg(u))\sum_{v}\sin(\phi_v - \phi_u)$, cập nhật Euler mô-đun $2\pi$.

### Chế độ 4: `memory` — Trí nhớ & quen kích thích
- **Bố cục:** 1 đốm thức ăn bán kính 8.0 tại `(0.85W, 0.5H)`; dải xua đuổi thẳng đứng rộng 9 cột (`gx ∈ [W/2 − 4, W/2 + 4]`); tác nhân sinh quanh `(0.34W, 0.5H)` bán kính 8.0.
- **Lịch kích thích (chu kỳ $P = \text{round}(\text{stimulus\_period})$ bước):**
  - **Sốc khô (`pulse`):** 4 bước đầu của chu kỳ 0, 1, 2 → tác nhân phòng vệ (tốc độ 0.4, không tiết vệt).
  - **Cửa sổ bỏ qua (`withheld_window`):** 4 bước cuối của chu kỳ 3 → vẫn phòng vệ; chỉ số `anticipation` bằng 1.0 trong cửa sổ này, bằng 0 ở 3 chu kỳ đầu và suy giảm ×0.9 mỗi bước sau đó.
  - **Quen & hồi phục:** Dải quen bật khi `(chu_kỳ % 8) < 6` và tắt 2 chu kỳ để hồi phục. Tác nhân trong `|gx − W/2| ≤ 14` tăng $h \leftarrow h + 0.006\cdot\text{scale}\cdot(1-h)$ khi bật, hoặc giảm $h \leftarrow h - 0.002\cdot\text{scale}\cdot h$ khi tắt. Cảm nhận chất xua đuổi giảm còn $1 - 0.9h$ (tối đa 90%).

## 3. Bảng điều khiển & Cấu hình mẫu

| Khóa | Nhãn | Miền giá trị (bước) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `behavior_mode` | Behavior Mode | `foraging`, `maze`, `streaming`, `memory` | `foraging` | Chọn chế độ mô phỏng (đổi chế độ sẽ reset) |
| `agents` | Agents | 500 – 8000 (500) | 3500 | Số tác nhân (dùng cho `foraging`/`memory`; đổi sẽ reset) |
| `sensor_angle_deg` | Sensor Angle | 5 – 90° (1) | 22.5 | Nửa góc lệch của cảm biến trái/phải |
| `sensor_offset` | Sensor Offset | 2 – 30 cells (0.5) | 9.0 | Khoảng cách tầm nhìn phía trước của cảm biến |
| `turn_angle_deg` | Turn Angle | 5 – 90° (1) | 45.0 | Góc quay mỗi lần rẽ |
| `decay` | Trail Decay | 0.005 – 0.15 (0.005) | 0.04 | Tốc độ suy giảm vệt hóa chất $\delta$ |
| `diffusion` | Trail Diffusion | 0.0 – 1.0 (0.05) | 0.35 | Hệ số trộn khuếch tán vệt $D$ |
| `flow_gamma` | Flow Nonlinearity γ | 1.0 – 2.5 (0.05) | 1.8 | Số mũ phi tuyến gia cố cạnh trong chế độ `maze` |
| `mortality` | Tube Mortality μ | 0.05 – 1.0 (0.05) | 0.35 | Tốc độ teo mạch trong chế độ `maze` |
| `stimulus_period` | Stimulus Period | 10 – 120 (5) | 30.0 | Chu kỳ kích thích sốc khô trong chế độ `memory` (bước) |
| `time_scale` | Time Scale | 0.1 – 4.0 (0.1) | 1.0 | Hệ số nhân tốc độ mô phỏng |
| `seed` | Seed | 1 – 9999 (1) | 1337 | Hạt giống ngẫu nhiên (đổi sẽ reset) |

**Tương tác chuột** (chỉ có hiệu lực ở `foraging` và `memory`): giữ chuột trái rải thức ăn (`food`, bán kính 8.0), giữ chuột phải rải chất xua đuổi (`repel`, bán kính 8.0).

**Cấu hình mẫu (`apply_preset`):**

| Preset ID | Tên | Chế độ & bố cục |
|---|---|---|
| `foraging_network` | Foraging Network | `foraging`, 3 đốm thức ăn, không rào cản |
| `chemotaxis` | Chemotaxis & Aversion | `foraging`, 3 đốm thức ăn + dải xua đuổi dọc ở giữa |
| `maze` | Maze Shortest Path | `maze`, mê cung có vòng ngẫu nhiên theo `seed` |
| `shuttle` | Shuttle Streaming | `streaming`, lưới dao động Kuramoto 16×12 |
| `habituation` | Habituation & Memory | `memory`, thức ăn bên phải, dải xua đuổi giữa, sốc định kỳ |

## 4. Chỉ số đo lường (Metrics) & cách đọc

- **Mode:** Tên chế độ đang chạy.
- **Trail Mass:** Chỉ số chính của `foraging`. Ở `foraging`/`memory` là mật độ vệt trung bình trên 19 200 ô; ở `maze` là độ dẫn trung bình trên các cạnh; ở `streaming` là bán kính mạch trung bình.
- **Food Reached:** Tỷ lệ ô thức ăn (`food > 0.5`) đã có vệt phủ (`trail > 0.2`), trong $[0, 1]$.
- **Active Veins:** Chỉ số chính của `maze`. Ở `maze`: số cạnh có $D_e > 0.1\max D$ và $> 10^{-3}$; ở `foraging`/`memory`: số ô có `trail > 0.15`.
- **Path Length:** Số bước BFS ngắn nhất từ nguồn tới đích qua các cạnh đang hoạt động ($D_e \ge 0.15\max D$); nếu mạch đứt thì lấy độ dài đường ngắn nhất toàn mê cung. Dùng để đánh giá mức tối ưu đường đi.
- **Mean Flow:** Chỉ số chính của `streaming`. Lưu lượng trung bình $|Q|$ trên các cạnh (ở `maze` là $q_{\text{ref}}$).
- **Flow Reversal:** Trong `streaming`, tỷ số có dấu giữa tổng lưu lượng ròng và tổng trị tuyệt đối theo phương ngang, nằm trong $[-1, 1]$; dao động đổi dấu thể hiện sự đảo chiều con thoi.
- **Sync Order:** Tham số trật tự Kuramoto $R = \left|\frac{1}{N}\sum e^{i\phi_j}\right| \in [0, 1]$; $R \to 1$ nghĩa là 192 bộ dao động đồng pha.
- **Habituation:** Chỉ số chính của `memory`. Mức quen trung bình $h \in [0, 1]$ của tác nhân; càng cao thì phản ứng né chất xua đuổi càng yếu.
- **Anticipation:** Trong `memory`, bằng `1.00` trong cửa sổ bỏ sốc của chu kỳ 3, bằng `0` ở 3 chu kỳ đầu, sau đó tắt dần ×0.9 mỗi bước.
- **Steps:** Tổng số bước mô phỏng kể từ lần reset gần nhất.

## 5. Thí nghiệm gợi ý

1. **Mạng tối ưu tìm thức ăn (`foraging_network`):**
   - *Thiết lập:* Giữ `agents = 3500`, `sensor_angle_deg = 22.5`, `sensor_offset = 9.0`, `turn_angle_deg = 45.0`; sau đó tăng `decay` từ 0.04 lên 0.12 hoặc giảm `diffusion` xuống 0.05.
   - *Quan sát:* Theo dõi `Trail Mass`, `Food Reached` và `Active Veins` sau vài trăm bước.
   - *Câu hỏi:* Tăng `decay` quá mức có làm mạch đứt gãy trước khi kịp nối tới đốm thức ăn xa không? Vai trò của `diffusion` đối với độ mượt của mạng là gì?

2. **Cân bằng đường ngắn nhất trong mê cung (`maze`):**
   - *Thiết lập:* Chọn preset `maze`, cố định `seed = 42`; so sánh cặp `(flow_gamma = 1.2, mortality = 0.2)` với `(flow_gamma = 2.3, mortality = 0.6)`.
   - *Quan sát:* Đối chiếu `Path Length` với `Active Veins` và `Mean Flow`.
   - *Câu hỏi:* $\gamma$ cao kết hợp $\mu$ lớn có giúp loại bỏ nhanh các nhánh vòng và ép `Path Length` tiến sát đường ngắn nhất không? Nếu $\mu$ quá lớn thì mạch có bị đứt không?

3. **Đồng bộ hóa và đảo chiều con thoi (`shuttle`):**
   - *Thiết lập:* Chọn preset `shuttle`, chạy ở `time_scale = 1.0`, quan sát `Flow Reversal` và `Sync Order` theo thời gian; thử tăng `time_scale = 3.0`.
   - *Quan sát:* Ghi lại chu kỳ đổi dấu của `Flow Reversal` và độ lớn của `Sync Order` khi các bộ dao động ghép pha với nhau.
   - *Câu hỏi:* Vì sao ban đầu `Sync Order` thấp rồi tăng lên, và sự đồng bộ pha có làm dòng chảy con thoi rõ nét hơn không?

*(Gợi ý bổ sung cho chế độ `memory`: chọn `habituation`, giảm `stimulus_period` xuống 15 để thấy `Habituation` tăng nhanh và tác nhân sớm vượt dải xua đuổi; đối chiếu `Anticipation` nhảy lên 1.00 đúng cửa sổ cuối chu kỳ 3.)*

## 6. Hạn chế của mô hình

- Chế độ `foraging`/`memory` rời rạc hóa trên lưới tuần hoàn $160 \times 120$ với xấp xỉ làm mờ 5 điểm, không mô phỏng hình dạng/độ nhớt nội bào thực của plasmodium.
- Chế độ `maze` chỉ là đồ thị lưới $48 \times 32$ tổng hợp (mở 35% tường), nguồn/đích cố định và 30 vòng lặp nới lỏng mỗi bước.
- Chế độ `streaming` dùng lưới cố định $16 \times 12$, công thức Poiseuille $r^4$ và ứng suất cắt đơn giản hóa; không mô tả chi tiết sinh hóa canxi/actin.
- Chế độ `memory` dùng biến hiện tượng luận $h$ cho từng tác nhân và lịch kích thích cố định 8 chu kỳ (bật 6, tắt 2); `Anticipation` là chỉ báo cửa sổ thời gian theo kịch bản chứ không phải dự đoán học được. Bước Euler với `time_scale` lớn có thể làm giảm ổn định số học.
