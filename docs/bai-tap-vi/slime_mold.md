# Bài tập chuyên sâu: Nấm nhầy *Physarum polycephalum* (`slime_mold`)

> Bộ 12 bài tập kết hợp sinh học, mô hình toán (Jones 2010; Tero–Nakagaki), thao tác giao diện Aether và thiết kế thí nghiệm, bám sát `crates/aether-core/src/sims/slime_mold.rs` và `docs/slime-mold-vi.md`.

---

## Phần A — Sinh học *Physarum polycephalum*

### Bài 1. Cấu trúc plasmodium và kiếm ăn
Trình bày hai dạng cấu trúc của plasmodium trưởng thành (vùng đầu tăng trưởng và mạng mạch anastomosing), giải thích hiện tượng *pruning* (teo mạch), và phân biệt **hóa hướng động dương** với **hóa hướng động âm** kèm ví dụ chất kích thích cụ thể ở *Physarum*.

### Bài 2. Dòng chảy con thoi (shuttle streaming)
Mô tả cơ chế actomyosin tạo dòng chảy con thoi trong mỗi ống mạch, nêu tốc độ đỉnh và chu kỳ đảo chiều điển hình, rồi giải thích vì sao đường kính mạch tự thích nghi theo ứng suất cắt và lưu lượng (quan hệ kiểu Poiseuille $Q \propto a^4\Delta p$).

### Bài 3. Quen (habituation), phục hồi và dự đoán định kỳ
Định nghĩa *habituation* ở nấm nhầy không có hệ thần kinh, trình bày hai bằng chứng kinh điển: **phục hồi tự phát** khi ngừng kích thích và **mất trí nhớ khi phân mảnh mạng** (fragmentation). Giải thích hiện tượng dự đoán chu kỳ theo Saigusa et al. (2008) và Reid et al. (2012).

---

## Phần B — Mô hình Jones 2010 và bộ giải Tero–Nakagaki

### Bài 4. Quy tắc cảm biến và đánh lái trong mô hình Jones (2010)
Trong chế độ `foraging` với mặc định (`agents = 3500`, `sensor_angle_deg = 22.5°`, `sensor_offset = 9`, `turn_angle_deg = 45°`, `decay = 0.04`, `diffusion = 0.35`, `time_scale = 1.0`, `dt = 1/60`):
1. Viết công thức giá trị cảm nhận `sense` và giải thích vai trò của `trail`, `food`, `repel`.
2. Tính `sense` cho ba trường hợp: (a) `trail = 1.2`, `food = 0.8`; (b) `trail = 0.4`, `repel = 1.0`, `hab = 0`; (c) trong chế độ `memory` với `trail = 0.4`, `repel = 1.0`, `hab = 0.5`.
3. Cho biết hướng quay `±45°` hay giữ nguyên/ngẫu nhiên khi bộ ba cảm biến `(trước, trái, phải)` lần lượt là `(3.12, 1.0, 5.2)` và `(-2.6, -1.0, -2.0)`.
4. Tính `trail_next` tại một ô có `trail = 10`, 4 ô kề bằng `0`, với `scale = 1.0`.

### Bài 5. Phương trình Tero–Nakagaki và phân nhánh phi tuyến
1. Viết định luật Poiseuille dưới dạng $Q_{ij} = (D_{ij}/L_{ij})\Delta p_{ij}$, điều kiện Kirchhoff tại nút và phương trình cập nhật $dD_{ij}/dt = |Q_{ij}|^\gamma - \mu D_{ij}$.
2. Giải thích vì sao $\gamma > 1$ tạo ra sự phân nhánh (bifurcation) rõ rệt giữa mạch mạnh và mạch yếu, còn $\gamma \le 1$ giữ mạng đều hơn.
3. Trong `step_maze` với `flow_gamma = 1.8`, `mortality = 0.35`, `d = 1.0`, `scale = 1.0`, hãy tính độ biến thiên $\Delta d$ trong một bước cho ba cạnh có dòng chuẩn hóa $Q_n = |Q_e|/q_{\text{ref}}$ lần lượt bằng $2.0$, $1.0$ và $0.2$.

### Bài 6. Cấu trúc bộ giải mê cung và các chỉ số
Mô tả các bước của `step_maze` trong `slime_mold.rs`: sinh mê cung `48 × 32` bằng DFS + braid 35%, vị trí nguồn `src = (1, 1)` và hút `sink = (45, 29)`, điều kiện biên áp suất, số vòng SOR ($\omega = 1.5$), độ dẫn $c_e = d_e / \text{len}_e$. Phân biệt ngắn gọn: `Active Veins`, `Path Length` (BFS qua cạnh active $d \ge 0.15\max d$, fallback về đường ngắn nhất toàn mạng) và `Mean Flow` ($q_{\text{ref}} = \max(\sum|Q_e|/E, 10^{-9})$). Vì sao `Path Length` trả về số bước lưới chứ không phải tổng chiều dài $\text{len}_e$?

### Bài 7. Bộ giải Shuttle Streaming và đồng bộ Kuramoto
1. Trình bày các thành phần chính của `step_stream`: lưới `16 × 12` (192 nút, 356 cạnh), nguồn áp $s_i = -0.6\omega_i\cos(\phi_i)(0.4 + 0.6x)$, độ dẫn $c_e = r_e^4$, 20 vòng SOR ($\omega = 1.4$, neo $p_0 = 0$), ứng suất cắt $\tau = |Q_e|/(r^3 + 0.05)$, cập nhật $r_e \leftarrow \text{clamp}(r + 0.02\,\text{scale}(\tau - 0.4r), 0.15, 2.2)$.
2. Với `r = 0.8`, `|Q| = 0.5`, `scale = 1.0`, tính $\tau$ và $\Delta r$ trong một bước. Trong giới hạn $r \in [0.15, 2.2]$, điều gì xảy ra nếu mạch có dòng lớn kéo dài?
3. Viết công thức đồng bộ Kuramoto với $K = 0.8$ và tham số trật tự `Sync Order` $= |\sum_j e^{i\phi_j}|/SN$. Cho biết giá trị `Sync Order` khi mọi pha bằng nhau và khi pha phân bố đều quanh vòng tròn.

---

## Phần C — Tính toán và đọc chỉ số trên giao diện Aether

### Bài 8. Chọn preset và thao tác chuột
1. Liệt kê 5 preset (`foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`) tương ứng với chế độ `behavior_mode` nào và khác biệt chính về cấu trúc ban đầu (vị trí thức ăn, tường `repel`).
2. Trong preset `chemotaxis`, tường `repel` chiếm những cột `gx` nào? Với `sensor_offset = 9` so với chiều rộng 6 cột của tường, tác nhân có gặp khó khăn khi băng qua không? Giải thích bằng cơ chế lấy mẫu `sense`.
3. Chuột trái và chuột phải đóng dấu gì, bán kính/biên độ bao nhiêu, và bị vô hiệu ở chế độ nào?

### Bài 9. Đọc chỉ số ở chế độ `maze` và `streaming`
1. Nêu chỉ số chính (`primary_metric`) của từng chế độ trong 4 chế độ `behavior_mode`.
2. Khi chạy preset `maze` 120 bước và preset `shuttle` 120 bước, nêu xu hướng kỳ vọng của: `Active Veins`, `Path Length`, `Mean Flow` (maze); `Mean Flow`, `Flow Reversal`, `Sync Order`, `Trail Mass` (streaming).
3. Vì sao `Flow Reversal` chạm cả giá trị dương và âm qua các bước trong chế độ `streaming`? `Trail Mass` trong chế độ này đo đại lượng gì?

### Bài 10. Đọc chỉ số ở chế độ `memory` (`habituation`)
Với preset `habituation` (`stimulus_period = 30`, `scale = 1.0`):
1. Xác định các bước `pulse`, `withheld_window` (chu kỳ 4) và khoảng bật/tắt của `strip_on` theo chu kỳ 8 (`(steps/period)%8 < 6`).
2. Trong vùng tiếp xúc $|gx - W/2| \le 14$, tính gần đúng `hab` sau 30 bước liên tục nằm trong dải khi `strip_on = true` (dùng `hab += 0.006·scale·(1 - hab)`). Khi `strip_on = false`, `hab` biến đổi thế nào (phục hồi tự phát)?
3. Giải thích giá trị hiển thị của `Habituation` và `Anticipation` qua ba giai đoạn: `cycle < 3`, `cycle == 3` (4 bước cuối), và sau `cycle > 3`.

---

## Phần D — Câu hỏi mở và thiết kế thí nghiệm

### Bài 11. Thí nghiệm tương tác `chemotaxis` và `sensor_offset`
Thiết kế thí nghiệm so sánh preset `foraging_network` với `chemotaxis` (cùng `seed`, `agents`, `decay`, `diffusion`), nêu biến độc lập, biến kiểm soát, biến phụ thuộc (`Food Reached`, `Trail Mass`) và giả thuyết. Sau đó đề xuất một thí nghiệm thay đổi `sensor_offset` (ví dụ `2` so với `9` ô) để kiểm chứng vai trò của việc cảm biến vượt qua tường `repel` 6 cột. Nêu một hạn chế của mô hình so với thực nghiệm sinh học.

### Bài 12. Thiết kế thí nghiệm về quen, phục hồi và dự đoán; phân tích mô hình
1. Nêu cách quan sát **phục hồi tự phát** trong chế độ `memory` (khi tắt dải đắng ở chu kỳ 6–7 của chu kỳ 8) và cách kiểm chứng ảnh hưởng của `stimulus_period` tới `Habituation`/`Anticipation`.
2. Vì sao chỉ số `Anticipation` trong mã nguồn được mô tả là "chỉ báo cửa sổ cố định" chứ chưa phải học pha thực sự? Liên hệ với thí nghiệm Saigusa (2008).
3. Đề xuất một thiết kế thí nghiệm trong chế độ `maze` để minh họa ảnh hưởng ngược nhau của `flow_gamma` ($\gamma = 1.0$ vs $1.8$ vs $2.5$) và `mortality` lên `Active Veins` và `Path Length`.

---

## Đáp án và gợi ý

- **Bài 1:** Plasmodium là khối nguyên sinh chất đa nhân không vách ngăn (coenocytic/syncytium). Hai dạng: vùng đầu tăng trưởng hình quạt nơi chất dàn mỏng để thăm dò môi trường, và mạng mạch anastomosing nối vòng kín chịu tải vận chuyển. *Pruning*: mạch ít dùng teo và bị hấp thụ lại, mạch hoạt động mạnh được củng cố. Hóa hướng dương: bò về đường (glucose), peptone, yến mạch (oatmeal agar). Hóa hướng âm: né NaCl, chất độc và ánh sáng xanh/UV.
- **Bài 2:** Thành ống chứa mạng actin–myosin tạo sóng co bóp dạng nhu động (peristaltic), gây chênh lệch áp suất dọc mạch. Tốc độ đỉnh ~1 mm/s (khoảng 0.5–1.5 mm/s), chu kỳ đảo chiều ~90 s (thường 1–3 phút). Theo Poiseuille $Q \propto a^4\Delta p/\eta$ nên thay đổi bán kính $a$ ảnh hưởng rất mạnh đến lưu lượng; ứng suất cắt thành mạch $\tau_w \propto \eta Q/a^3$ cao làm mạch nở, thấp làm mạch co — dẫn tới mạng tối ưu chi phí vận chuyển.
- **Bài 3:** *Habituation*: sau nhiều lần tiếp xúc lặp lại với kích thích vô hại (caffeine/muối nồng độ thấp — Boisseau et al. 2016; Boussard et al. 2019), plasmodium giảm phản ứng né tránh và băng qua nhanh hơn. *Phục hồi tự phát*: ngừng kích thích một thời gian thì phản ứng né tránh ban đầu quay lại. *Phân mảnh* plasmodium thành các mảnh làm mất trí nhớ đã học → trí nhớ lưu trữ phân tán trong cấu trúc mạng và động lực dòng chảy, không nằm ở cơ quan trung tâm. *Dự đoán định kỳ*: Saigusa et al. (2008), Reid et al. (2012) — nếu thức ăn xuất hiện theo chu kỳ đều, plasmodium chủ động hướng về phía nguồn trước giờ cho ăn, kể cả khi bỏ lỡ vài chu kỳ.
- **Bài 4:** (1) `sense = trail*(1 + 2*food) - 3*repel*(1 - 0.9*hab)`. Trong `foraging` mặc định `hab = 0`. Với `scale = clamp(60·dt, 0.25, 2.0)·time_scale = 1.0`. (2a) $1.2 \times (1 + 1.6) = 3.12$; (2b) $0.4 - 3 = -2.6$; (2c) $0.4 - 3(1 - 0.45) = 0.4 - 1.65 = -1.25$. (3) `(3.12, 1.0, 5.2)`: `r > l` và `f` không lớn nhất → `angle += 45°`. `(-2.6, -1.0, -2.0)`: `f < l` và `f < r` → quay ngẫu nhiên `±45°` (xác suất 50/50 theo RNG). (4) `blur = (4·10 + 0 + 0 + 0 + 0)/8 = 5.0`; `trail_next = (10·(1 - 0.35) + 5·0.35) · (1 - 0.04) = (6.5 + 1.75) · 0.96 = 8.25 · 0.96 = 7.92`.
- **Bài 5:** (1) $Q_{ij} = (D_{ij}/L_{ij})(p_i - p_j)$, với $D_{ij} = \pi a_{ij}^4/(8\eta)$; tại mỗi nút $\sum_j Q_{ij} = 0$ (hoặc $= I_i$ tại nguồn/hút); cập nhật $dD_{ij}/dt = |Q_{ij}|^\gamma - \mu D_{ij}$. (2) Khi $\gamma > 1$, phản hồi dương phi tuyến: mạch có |Q| lớn tăng D nhanh hơn, tiếp tục hút dòng và thắng thế; mạch yếu có $|Q|^\gamma < \mu D$ nên teo về 0 → chọn lọc mạnh mạch chính. Khi $\gamma \le 1$, lợi ích quy mô yếu hơn, nhiều nhánh cùng tồn tại. Trong `step_maze`, `rate = 0.08·scale`, `gain = min(Q_n^γ, 50)`, $\Delta d = 0.08\,(\text{gain} - \mu d)$. (3) $Q_n = 2$: $2^{1.8} \approx 3.482$, $\Delta d = 0.08(3.482 - 0.35) \approx +0.251$ (d → 1.251). $Q_n = 1$: $1 - 0.35 = 0.65$, $\Delta d = +0.052$ (d → 1.052). $Q_n = 0.2$: $0.2^{1.8} \approx 0.055$, $\Delta d = 0.08(0.055 - 0.35) \approx -0.024$ (d → 0.976, teo dần).
- **Bài 6:** Mê cung `48 × 32` (`MN = 1536`), ô logic `23 × 15`; DFS quay lui tạo cây khung, rồi braid phá ~35% tường nội bộ (`rand < 0.35`) tạo vòng. `src = 49` tại `(1, 1)`, `sink = 1437` tại `(45, 29)`; `d` khởi tạo `1.0`, `len_e ∈ [1.0, 1.15)`. Mỗi bước: 30 vòng SOR $\omega = 1.5$, bỏ qua ô tường và `sink`; `b = 1.0` tại `src`, `0` ở nơi khác; $c_e = d_e/\text{len}_e$; $p_u \leftarrow p_u + 1.5(\text{target} - p_u)$; tính $Q_e = c_e(p_u - p_v)$, $q_{\text{ref}} = \max(\sum|Q_e|/E, 10^{-9})$. Metrics: `Active Veins` = số cạnh có $d > 0.1\max d$ và $d > 10^{-3}$; `Path Length` = BFS chỉ qua cạnh active ($d \ge 0.15\max d$), fallback `shortest` BFS toàn mạng mở; `Mean Flow` = $q_{\text{ref}}$. `Path Length` đếm số cạnh (hops) vì `maze_bfs` cộng `dist[u] + 1` mỗi bước duyệt, không cộng trọng số `len_e`.
- **Bài 7:** (1) 192 nút (`16 × 12`), 356 cạnh vô hướng (180 ngang + 176 dọc); $x = (i \bmod 16)/15$, $\phi_i = 0.12x + 0.1(\text{rand} - 0.5)$, $\omega_i = (2\pi/60)(1 + 0.05(\text{rand} - 0.5))$; SOR 20 vòng với `p[0] = 0`, $c_e = r_e^4$; $\tau = |Q_e|/(r^3 + 0.05)$; ghép Kuramoto $d\phi_i/dt = \omega_i + 0.8\cdot\frac{1}{\text{deg}(i)}\sum \sin(\phi_j - \phi_i)$. (2) $r = 0.8$: $r^3 + 0.05 = 0.562$, $\tau = 0.5/0.562 \approx 0.890$; $0.4r = 0.32$; $\Delta r = 0.02 \times (0.890 - 0.32) \approx +0.0114$. Dòng lớn kéo dài làm $r$ tăng đến trạng thái cân bằng $\tau \approx 0.4r$ (hoặc kẹp trên $2.2$), còn mạch yếu $\tau < 0.4r$ co dần về $0.15$. (3) `Sync Order` $= |\sum e^{i\phi_j}|/SN \in [0, 1]$: bằng $1$ khi mọi pha trùng nhau, gần $0$ khi pha phân bố đều. Trong mã `Sync Order` được kẹp `[0, 1]`.
- **Bài 8:** (1) `foraging_network` → `foraging` (3 nguồn thức ăn bán kính 7 tại `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`, đàn 3500 tác nhân xoắn ốc quanh tâm); `chemotaxis` → `foraging` + tường `repel = 1.0` 6 cột `gx ∈ [77, 82]`; `maze` → `maze`; `shuttle` → `streaming`; `habituation` → `memory` (1 nguồn thức ăn bán kính 8 tại `(0.85W, 0.5H)`, dải `repel` 9 cột `gx ∈ [76, 84]`, đàn spawn tại `(0.34W, 0.5H)`). (2) `gx` từ `GW/2 - 3 = 77` đến `GW/2 + 2 = 82` (6 cột, chạy suốt trục `y` nhưng lưới toroidal nên phải vượt qua theo phương ngang). Do `sense` chỉ lấy mẫu tại điểm cảm biến cách `sensor_offset` ô, với mặc định 9 ô > 6 cột, tác nhân ngoài tường có thể "nhìn xuyên" sang vết/ thức ăn phía bên kia tường rồi đánh lái băng qua tương đối dễ dàng; nếu giảm `sensor_offset ≤ 6`, cảm biến rơi vào trong tường sẽ nhận `-3` và né mạnh hơn. (3) Chuột trái/kéo: dấu `food` bán kính 8, biên độ 1.0 (chuột phải ưu tiên nếu đồng thời nhấn); chuột phải/kéo: dấu `repel` bán kính 8, biên độ 1.0; trường kẹp `[0, 2]`; vô hiệu trong `maze` và `streaming`.
- **Bài 9:** (1) `primary_metric`: `foraging` → `Trail Mass`; `maze` → `Active Veins`; `streaming` → `Mean Flow`; `memory` → `Habituation`. (2) `maze` 120 bước: `Mean Flow > 0` (dòng từ src tới sink), phản hồi $|Q|^{1.8}$ làm củng cố mạch chính (`max(d)` tăng vượt `1.1 × min(d)`/giá trị ban đầu), `Active Veins` giảm dần và hội tụ gần độ dài đường đi tối ưu, `Path Length` ổn định $\ge 1$; `shuttle` 120 bước: `Mean Flow > 0`, `Flow Reversal` đổi dấu dương/âm (dao động con thoi), `Sync Order` tăng lên mức đồng bộ cao trong `[0, 1]`, `Trail Mass` (trung bình bán kính `r`) ổn định quanh `0.4–1.5`. (3) `Flow Reversal = clamp(h_net / h_abs, -1, 1)` trên các cạnh ngang, với `h_net = Σ q_e` và `h_abs = Σ |q_e|`; nguồn áp `src_i ∝ -ω_i cos(φ_i)` đổi dấu theo pha, nên tổng dòng ngang đảo chiều qua các bước. Trong `streaming`, `Trail Mass` = trung bình bán kính cạnh `r_e` (không phải trường vết).
- **Bài 10:** (1) Với `period = 30`: `pulse` ở `cycle < 3` và `pos < 4` → các bước `0..3`, `30..33`, `60..63` (4 bước đầu mỗi chu kỳ 0–2); `withheld_window` ở `cycle == 3` và `pos >= 26` → các bước `116..119`; `strip_on` bật cho `(steps/30) % 8 ∈ {0..5}` (chu kỳ 0–5, 8–13, …) và tắt cho `{6, 7}` (bước `180..239`). (2) `hab_t ≈ 1 - (1 - 0.006)^t`; sau 30 bước: `1 - 0.994^30 ≈ 1 - 0.835 = 0.165`. Khi `strip_on = false`, `hab ← hab - 0.002·scale·hab = hab·(1 - 0.002)` mỗi bước (phục hồi tự phát, sau 60 bước giảm còn ~`0.998^60 ≈ 0.887` lần). (3) `cycle < 3`: `Anticipation = 0.0`, `Habituation` tăng từ `0` khi tác nhân vào dải; `cycle == 3` (4 bước cuối): `Anticipation = 1.0` (trong `withheld_window`), đồng thời pha phòng vệ giảm tốc độ còn `0.4` và ngắt lắng đọng; sau đó `Anticipation` suy giảm `×0.9` mỗi bước cho đến lần bật cửa sổ tiếp theo; `Habituation` là trung bình `hab` trên toàn bộ đàn tác nhân.
- **Bài 11:** Biến độc lập: có/không có tường `repel` (`foraging_network` vs `chemotaxis`). Biến kiểm soát: `seed`, `agents = 3500`, `sensor_angle_deg = 22.5°`, `sensor_offset = 9`, `turn_angle_deg = 45°`, `decay = 0.04`, `diffusion = 0.35`, `time_scale = 1.0`, số bước cố định (ví dụ 300–600). Biến phụ thuộc: `Food Reached`, `Trail Mass`, thời điểm đầu tiên vết chạm nguồn thức ăn bên phải `(0.78W, 0.30H)`. Giả thuyết: tường `repel` làm chậm/giảm `Food Reached` nửa phải ban đầu hoặc tăng `Trail Mass` dọc tường do vòng tránh. Thí nghiệm `sensor_offset`: so sánh `sensor_offset = 2` (cảm biến nằm trong tường 6 cột, nhận `-3`, khó vượt) với `sensor_offset = 9` (vượt tường, băng qua dễ hơn) cùng `seed` và chuỗi bước. Hạn chế: lưới cố định `160 × 120` toroidal, trường vết blur 5 điểm thay vì Laplacian đầy đủ, không có mô phỏng chính xác tế bào/sinh hóa thực.
- **Bài 12:** (1) Phục hồi tự phát: theo dõi `Habituation` trong pha `strip_on = false` (chu kỳ 6–7 của chu kỳ 8, tức khoảng bước `180..239` khi `stimulus_period = 30`): `hab` giảm theo `0.002·scale·hab` mỗi bước, nên `Habituation` giảm rõ rệt rồi tăng lại khi dải bật ở chu kỳ 8. Quét `stimulus_period` (10, 30, 60, 120): chu kỳ ngắn hơn làm cửa sổ `pulse`/`withheld_window` dày hơn trên cùng độ dài chạy, kiểm tra mức bão hòa và tốc độ phục hồi. (2) Trong mã, `anticipation` không học pha từ chuỗi kích thích thực tế mà chỉ bằng `1.0` khi đang ở `withheld_window` (`cycle == 3 && pos >= period - 4`), `0.0` khi `cycle < 3`, còn lại nhân `0.9` mỗi bước — nên nó phản ánh cửa sổ thời gian lập trình sẵn hơn là dự đoán nội sinh như Saigusa (2008), nơi plasmodium thực sự học pha và chủ động hướng tới nguồn trước giờ cho ăn. (3) Giữ `seed` và số bước (120–300 bước): chạy `flow_gamma = 1.0` với `mortality = 0.05` (mạng đều, nhiều cạnh hoạt động, `Active Veins` cao), `flow_gamma = 1.8, mortality = 0.35` (mặc định, cân bằng), `flow_gamma = 2.5` với `mortality = 0.8` (mạch chính thắng rất mạnh, `Active Veins` giảm mạnh, mạng thưa, `Path Length` có thể ngắn/tối ưu hơn hoặc mất liên thông tạm thời fallback về `shortest`). Ghi lại `Active Veins`, `Path Length`, `Mean Flow` sau mỗi 30 bước để so sánh.
