# Đánh giá khoa học mô hình nấm nhầy *Physarum polycephalum* trong Aether

> Phê bình kỹ thuật cho `crates/aether-core/src/sims/slime_mold.rs` (lưới toroidal `160 × 120`, `GW=160`, `GH=120`).
> Đối chiếu 4 chế độ `foraging`, `maze`, `streaming`, `memory` với thí nghiệm đã công bố (Nakagaki 2000, Tero 2007/2010, Saigusa 2008, Reid 2012, Boisseau 2016, Boussard 2019) và sinh học syncytium thật.

---

## 1. Tổng quan bốn chế độ và mức độ trung thành

| Chế độ | Mô hình lý thuyết | Mức trung thành | Cốt lõi trung thành | Khoảng cách lớn nhất |
|---|---|---|---|---|
| `foraging` | Jones (2010) PTS đa tác nhân | Hiện tượng học trung bình | 3 cảm biến, stigmergy, khuyếch tán/phân rã | Không có khối lượng nguyên sinh chất, không nối mạch |
| `maze` | Tero–Nakagaki (2007) | Trung thành toán học cao | Poiseuille, Kirchhoff, $dD/dt=|Q|^\gamma-\mu D$ | Chuẩn hóa `q_ref`, SOR cố định 30 vòng, chỉ 1 cặp nguồn–hút |
| `streaming` | Peristalsis + Kirchhoff + Kuramoto | Hiện tượng học thấp–trung bình | $c=r^4$, ứng suất cắt $|Q|/r^3$, Kuramoto $K=0.8$ | Nguồn áp $\cos(\phi)$ giả định sẵn; không có sóng lan truyền thật |
| `memory` | Habituation + dự đoán chu kỳ | Hiện tượng học thấp | Quen giảm dần + phục hồi tự phát | Lịch cố định cứng, `anticipation` chỉ là cờ sự kiện |

Điểm chung: mọi chế độ là **rời rạc, tất định theo seed LCG 64-bit**, chỉ dùng chung hệ số thời gian `scale = clamp(dt·60, 0.25, 2.0) · time_scale`; bốn chế độ hoàn toàn tách biệt, không có trạng thái nào nối chúng (trường `trail`/`food`/`repel` bị xóa khi chuyển chế độ trong `init_layout`).

---

## 2. Chế độ `foraging`: Jones (2010) PTS

### 2.1 Những gì trung thành
- Quy tắc cảm biến 3 điểm (trước, trái $\theta-\alpha$, phải $\theta+\alpha$) tại khoảng `sensor_offset` $s$, quay $\pm\Delta\theta$ với bước quay `turn_angle_deg`; khi cả hai bên lớn hơn trước thì tung đồng xu 50/50 — đúng tinh thần Jones (2010).
- Mặc định `SA = 22.5°`, `RA = 45°`, $s = 9$ ô, `decay = 0.04`, `diffusion = 0.35` nằm trong vùng tạo mạng của Jones (2010).
- Trường vết tiến hóa bằng một bước Jacobi tường minh `blur = (4c+l+r+u+d)/8`, trộn theo `diffusion` rồi nhân `clamp(1 − decay·scale, 0, 1)` — tương đương rời rạc của $\partial\Phi/\partial t = D\nabla^2\Phi - \delta\Phi + \text{deposit}$.

### 2.2 Những gì là bổ sung riêng của Aether (không có trong Jones 2010)
- Hàm cảm nhận tổng hợp `trail·(1 + 2·food) − 3·repel·(1 − 0.9·hab)`: hóa hướng dương/âm nhân trọng số lên tín hiệu vết thay vì mô hình gradient hóa chất thật.
- Lắng đọng tăng theo thức ăn `(1 + 0.5·food)·scale` (kẹp `40.0`) — đây là quy ước tăng cường mạch tại nguồn dinh dưỡng, không phải sinh học tế bào.
- Không có ngưỡng ăn mòn thức ăn: `food` và `repel` tĩnh, kẹp `[0, 2]`, không tiêu thụ, không suy giảm theo thời gian.

### 2.3 Đánh giá khoa học
Mô hình PTS là **xấp xỉ hạt điểm** của một syncytium khổng lồ: không có nội chất, không có tiết diện ống, không có sự dung hợp (anastomosis) giữa các tác nhân, không có tương tác cơ học giữa các tác nhân. Nó tái tạo **hình thái mạng** (dải băng, nhánh nối) ở mức định tính, không tái tạo động lực học dòng chảy hay áp suất của plasmodium thật. Về mặt thực nghiệm, nó gần với quan sát hình thái của Nakagaki–Kobayashi–Ueda hơn là định lượng lưu lượng.

---

## 3. Chế độ `maze`: mạng dòng thích nghi Tero–Nakagaki

### 3.1 Đối chiếu phương trình
- Poiseuille: $Q_e = (D_e/L_e)(p_u - p_v)$ với $L_e = 1.0 + 0.15\cdot\text{rand} \in [1, 1.15)$ — **trung thành**, chỉ khác ở chỗ độ dài cạnh ngẫu nhiên hóa thay vì đơn vị hình học.
- Kirchhoff: giải hệ Laplacian có trọng số $(\sum c_e)p_u - \sum c_e p_v = b_u$, $b_{\text{src}}=1$, $p_{\text{sink}}=0$ bằng 30 vòng Gauss–Seidel giãn `ω = 1.5` trên lưới raster `0..MN`. **Đây là điểm yếu số học**: 30 vòng không hội tụ đến máy, đặc biệt khi `d` kẹp tới `200` tạo độ dẫn tương phản lớn; `Q_e` đầu bước có thể xấp xỉ chưa đủ, và không có kiểm tra residual.
- Cập nhật độ dẫn: $d_e \leftarrow \text{clamp}(d_e + 0.08\cdot\text{scale}\cdot(\min((|Q_e|/q_{\text{ref}})^\gamma, 50) - \mu d_e), 10^{-4}, 200)$. **Sai khác chính so với Tero (2007/2010)**: Tero dùng $|Q_{ij}|^\gamma$ thô với lưu lượng thực tế; Aether chuẩn hóa theo `q_ref = max(Σ|Q|/E, 1e-9)` mỗi bước. Việc chuẩn hóa làm mất thang tuyệt đối và biến $\mu$ thành tốc độ suy giảm tương đối thay vì hằng số thời gian vật lý.

### 3.2 Bifurcation và tính chọn lọc
- Với $\gamma > 1$ (mặc định 1.8), hồi tiếp siêu tuyến $d(|Q|^\gamma)/d|Q| = \gamma|Q|^{\gamma-1}$ làm bất ổn trạng thái đều; các cạnh dưới trung bình bị $-\mu d$ kéo về sàn $10^{-4}$, mạng co thành cây — đúng hiện tượng bifurcation của Tero et al. (2007).
- **Nhưng**: nhiễu phá vỡ đối xứng duy nhất là $L_e$ ngẫu nhiên; khi hai đường có cùng số bước và cùng độ dài gần bằng, kết quả phụ thuộc seed. Đây là trung thực ở mức "nhiễu sinh học", nhưng khiến so sánh định lượng với Tero (2010) khó tái lập.

### 3.3 Đối chiếu thí nghiệm
- **Nakagaki et al. (2000, *Nature*) — mê cung:** Mô hình giải đúng bài toán dẫn đường ngắn nhất giữa `src=(1,1)` và `sink=(45,29)` trên mê cung braid 35% (lưới `48×32`, 23×15 ô logic). Tuy nhiên mê cung của Aether chỉ có **một** cặp nguồn–hút; thí nghiệm thật có hai nguồn thức ăn ở hai đầu và nhiều lối rẽ, với plasmodium lan tỏa ban đầu rồi rút nhánh. Aether bắt đầu từ toàn bộ cạnh mở đều $D=1$, không mô phỏng pha lan tỏa ban đầu.
- **Tero et al. (2010, *Science*) — mạng tàu Tokyo:** Mô hình không có nhiều nguồn cố định (36 ga), không có mạng địa lý thật, và không có cơ chế phạt chi phí (cost) hay chỉ số fault tolerance. Do đó nó **không** tái tạo được cân bằng cost–transport–fault-tolerance; nó chỉ là mạng hai cực đơn giản hóa. Đây là khoảng cách lớn nhất về mặt sinh học tính toán.
- Chỉ số `Path Length` là **hop count BFS** qua cạnh `d ≥ 0.15·max_d`, trong khi cạnh được trọng số bởi `len_e`; nên `path_length` và `shortest` không cùng thang đo khi có cạnh dài ngẫu nhiên. Lỗi nhỏ nhưng cần nêu.

---

## 4. Chế độ `streaming`: dòng chảy con thoi

### 4.1 Cơ chế đã cài
- Lưới `16 × 12` (`SN=192`, 356 cạnh), $r_e=0.8$, pha ban đầu $\phi_i = 0.12x_i + 0.1(\text{rand}-0.5)$, tần số $\omega_i = (2\pi/60)(1+0.05(\text{rand}-0.5))$ (chu kỳ ~60 bước, lệch ±2.5%).
- Nguồn áp `src_i = −0.6·ω_i·cos(φ_i)·(0.4 + 0.6x_i)`, độ dẫn $c_e = r_e^4$ (Poiseuille), 20 vòng SOR giãn 1.4, neo `p[0]=0`, $Q_e = c_e(p_u-p_v)$.
- Thích nghi bán kính theo ứng suất cắt $\tau_e = |Q_e|/(r_e^3+0.05)$, $r_e \leftarrow \text{clamp}(r_e + 0.02\cdot\text{scale}\cdot(\tau_e - 0.4 r_e), 0.15, 2.2)$ — đúng dạng $\tau \propto |Q|/r^3$ của Poiseuille, và hồi tiếp âm $\tau \propto |Q|/r^3$, $c \propto r^4$ tự ổn định $r$.
- Kuramoto thuần (không trễ pha Sakaguchi): $\dot\phi_u = \omega_u + 0.8\cdot(\sum_{v\sim u}\sin(\phi_v-\phi_u))/\deg_u$; chỉ số `sync_order` = $|\sum e^{i\phi_i}|/SN \in [0,1]$.

### 4.2 Đối chiếu sinh học thật
- Thí nghiệm thật (Kamiya 1950; Tero 2010): **sóng co bóp actomyosin lan dọc thành ống**, chu kỳ đảo chiều ~90 s (1–3 phút tùy mẫu), tốc độ đỉnh ~1 mm/s. Aether cố định chu kỳ 60 bước (không liên quan thang giây), không có sóng lan truyền không gian thật, không có đàn hồi thành ống, không có nhớt động lực học.
- **Mâu thuẫn nội tại quan trọng:** nguồn áp phụ thuộc $\cos(\phi_i)$ trong khi ghép pha là $\sin(\phi_v-\phi_i)$. Khi $K=0.8$ khóa pha mạnh ($r\to 1$), mọi nguồn đổi dấu cùng lúc (tạo đảo chiều toàn cục) nhưng **xóa gradient pha không gian** $0.12x$ vốn tạo sóng co bóp lan truyền. Ngược lại, ghép yếu cho sóng cục bộ nhưng `flow_reversal` yếu. Mô hình không có tham số tách biệt giữa tốc độ sóng và mức đồng bộ.
- `src_i` không tổng bằng 0 nên nút neo `p[0]=0` hấp thụ thông lượng ròng — đây là **gauge áp suất**, không phải hồ chứa vật lý; đây là giả định phi vật lý nhưng cần thiết để ma trận không suy biến.
- Ramp không gian `(0.4 + 0.6x)` phá đối xứng trái–phải một cách nhân tạo; không dẫn xuất từ cơ học actomyosin.
- Đối chiếu Saigusa (2008)/Reid (2012): không có cơ chế trí nhớ hay dự đoán nào trong chế độ này; đây thuần là mô hình lưu lượng.

---

## 5. Chế độ `memory`: quen và dự đoán định kỳ

### 5.1 Những gì đã cài
- Lõi PTS như `foraging` trên `160×120`; thức ăn bán kính 8 tại `(0.85W, 0.5H)`, dải `repel=1.0` 9 cột `gx ∈ [W/2−4, W/2+4]`, tác nhân spawn tại `(0.34W, 0.5H)` bán kính 8.
- Lịch cố định theo `period = max(round(stimulus_period), 5)`: `pulse` (3 chu kỳ đầu, 4 bước đầu mỗi chu kỳ), `withheld_window` (4 bước cuối chu kỳ 4), `strip_on = (cycle mod 8) < 6`.
- `defensive = pulse || withheld_window` → tốc độ 0.4, ngừng lắng đọng vết (không phải thay đổi trường `repel`).
- Quen từng tác nhân `h_i ∈ [0,1]`: trong `|gx − W/2| ≤ 14` và `strip_on`, $h_i \leftarrow \text{clamp}(h_i + 0.006\cdot\text{scale}(1-h_i), 0, 1)$; khi `!strip_on`, $h_i \leftarrow \text{clamp}(h_i - 0.002\cdot\text{scale}\cdot h_i, 0, 1)$ (phục hồi tự phát). Trọng số repel hiệu dụng `1 − 0.9·h_i`.
- `habituation` = trung bình `h_i`; `anticipation` = `1.0` trong `withheld_window`, `0.0` khi `cycle < 3`, còn lại `×0.9` mỗi bước.

### 5.2 Đối chiếu Boisseau (2016) và Boussard (2019)
- **Boisseau et al. (2016):** quen với kích thích vô hại lặp lại (caffeine/muối nồng độ thấp) làm plasmodium băng qua nhanh hơn; Aether tái tạo **định tính** hiện tượng này qua giảm trọng số repel theo $h_i$.
- **Boussard et al. (2019):** quen gắn với thay đổi cấu trúc mạng mạch và dòng chảy, lưu trữ phân tán trong mạng (mất khi phân mảnh). Aether lưu `h_i` **theo từng tác nhân**, không lưu trong cấu trúc mạng hay trường vết — do đó **không** mô phỏng được hiệu ứng phân mảnh/mất trí nhớ.
- **Hạn chế then chốt:** tiếp xúc quen là **vị trí** (`|gx−W/2| ≤ 14`, rộng hơn dải 9 cột), không phải cảm giác (không kiểm tra `repel` thực sự được cảm nhận). Dải `repel` **không bao giờ tắt**; `strip_on` chỉ điều khiển động lực học `h_i`. Vì vậy "phục hồi tự phát" thực chất là suy giảm $h_i$ trong 2 chu kỳ nghỉ, trong khi kích thích vẫn hiện diện.
- **Anticipation (Saigusa 2008; Reid 2012):** đây là **cờ sự kiện cửa sổ cố định** (`cycle == 3`, 4 bước cuối), không phải bộ dự đoán học pha từ chuỗi kích thích. Nó đọc `1.0` bất kể hành vi tác nhân có hướng về nguồn thức ăn hay không. Không tái tạo được thí nghiệm bỏ kích thích một vài lần của Reid (2012). `pulse` cũng chỉ là cửa sổ cố định 3 chu kỳ đầu, không phải học từ dữ liệu.

---

## 6. Ánh xạ chỉ số đo lường sang quan sát thí nghiệm

| Chỉ số Aether | Cách tính trong mã | Quan sát thí nghiệm tương ứng | Mức độ ánh xạ |
|---|---|---|---|
| `Trail Mass` | Trung bình `trail` / `d` / `r` | Sinh khối mạng, tổng chiều dài mạch | Định tính; thang đo không chuẩn hóa |
| `Food Reached` | Tỉ lệ ô `food > 0.5` có `trail > 0.2` | Xác suất tìm thấy nguồn thức ăn | Gần đúng cho khả năng nối mạng |
| `Active Veins` | Số ô `trail > 0.15` / cạnh `d > 0.1 max_d` | Số nhánh mạch hoạt động, mức pruning | Tương đối tốt cho `maze` |
| `Path Length` | BFS hop count qua cạnh active | Độ dài đường tối ưu (Nakagaki 2000) | Bước rời rạc, không phải mm |
| `Mean Flow` | `q_ref` (maze) / $\sum|Q|/E$ (streaming) | Tốc độ dòng chảy trung bình (~1 mm/s) | Không có đơn vị vật lý |
| `Flow Reversal` | $\sum_h Q / \sum_h |Q|$ trên cạnh ngang | Chu kỳ đảo chiều ~90 s | Chỉ là dấu tổng, không phải tần số |
| `Sync Order` | $|\sum e^{i\phi_i}|/SN$ | Mức đồng bộ pha toàn mạng | Đúng dạng Kuramoto order parameter |
| `Habituation` | Trung bình `h_i` | Giảm phản ứng né tránh theo lần lặp | Định tính |
| `Anticipation` | Cờ cửa sổ + suy giảm 0.9 | Hướng về nguồn trước giờ cho ăn | **Không ánh xạ** hành vi; chỉ là cờ |

**Kết luận ánh xạ:** chỉ `Sync Order` và (một phần) `Active Veins`/`Path Length` có định nghĩa toán học gắn với đại lượng đo được. `Mean Flow`, `Flow Reversal`, `Habituation`, `Anticipation` là proxy không đơn vị, cần hiệu chỉnh thang thời gian/không gian trước khi so sánh định lượng với thực nghiệm.

---

## 7. Các giả định lý tưởng hóa và sai khác so với syncytium thật

1. **Không có khối lượng/nội chất:** tác nhân là hạt điểm; không có thể tích, không có sự phân bố lại nội chất giữa các mạch.
2. **Không có anastomosis/dung hợp:** trong `foraging`, các tác nhân không bao giờ hợp nhất thành mạch có tiết diện; mạng chỉ là trường vết mờ.
3. **Không có tính đàn hồi thành ống:** bán kính trong `streaming` thích nghi tức thời theo ứng suất cắt, không có độ trễ cơ học hay đàn hồi viscoelastic.
4. **Không có tiêu thụ thức ăn / chi phí chuyển hóa:** `food` và `repel` tĩnh, không suy giảm; không có ngân sách năng lượng nối liền kiếm ăn với duy trì mạng.
5. **Thang thời gian nhân tạo:** chu kỳ dao động cố định 60 bước, `stimulus_period` tính bằng bước mô phỏng, không gắn với 90 s hay 1 mm/s; `time_scale` chỉ co giãn đồng nhất mọi quá trình.
6. **Rời rạc hóa không kiểm soát hội tụ:** SOR 30/20 vòng cố định, Euler tường minh cho $D_e$ và $\phi_i$; các kẹp `gain ≤ 50`, $D \in [10^{-4}, 200]$, $r \in [0.15, 2.2]$ là **chốt ổn định số**, không phải sinh học.
7. **Không có nhiễu sinh học có cấu trúc:** chỉ LCG 64-bit; không có biến động nhiệt độ, độ ẩm, ánh sáng xanh.
8. **Bốn chế độ tách rời:** không có chuyển tiếp trạng thái; reset khi đổi `behavior_mode` hoặc preset xóa toàn bộ trường.

---

## 8. Khuyến nghị cải thiện có thứ tự ưu tiên

1. **`memory`:** chuyển cập nhật `h_i` sang dựa trên `repel` cảm nhận thực tế; cho phép dải `repel` tắt trong chu kỳ nghỉ để phục hồi tự phát có ý nghĩa; thay `anticipation` bằng bộ học pha thực sự (ví dụ lưu pha kỳ vọng và đo độ lệch hướng tác nhân trước cửa sổ cho ăn).
2. **`maze`:** thêm kiểm tra residual SOR hoặc giải trực tiếp Laplacian thưa; tách thang đo `path_length` (hop count) khỏi trọng số `len_e`; hỗ trợ nhiều nguồn–hút để tiến gần Tero (2010).
3. **`streaming`:** thêm trễ pha Sakaguchi $\sin(\phi_v - \phi_u - \alpha)$ hoặc nối nguồn với gradient pha cục bộ để tách biệt tốc độ sóng và mức đồng bộ; thêm sóng co bóp lan truyền theo thời gian trễ cạnh.
4. **`foraging`:** thêm tiêu thụ thức ăn và chi phí duy trì vết; thêm khối lượng/dung hợp tác nhân hoặc cặp trường–đồ thị để nối với `maze`.
5. **Toàn mô hình:** ghi đơn vị vật lý quy ước (ô ↔ mm, bước ↔ s) để các chỉ số `Mean Flow`, `Path Length` có thể so sánh trực tiếp với thực nghiệm.

---

## 9. Kết luận

Aether mô hình hóa *Physarum polycephalum* như **bốn bộ mô phỏng hiện tượng học tách biệt** chứ không phải một plasmodium thống nhất. Chế độ `maze` là phần trung thành toán học nhất với Tero–Nakagaki (2007) và giải đúng bài toán mê cung của Nakagaki (2000) ở mức định tính, nhưng không vươn tới mạng tối ưu đa nguồn của Tero (2010). `streaming` tái tạo định tính dòng con thoi và thích nghi ứng suất cắt nhưng thiếu sóng co bóp lan truyền và có mâu thuẫn nội tại giữa đồng bộ Kuramoto và nguồn $\cos(\phi)$. `foraging` bám sát Jones (2010) ở lõi PTS nhưng bổ sung hóa hướng động/âm theo quy ước riêng. `memory` tái tạo định tính quen của Boisseau (2016) nhưng không nắm được cơ chế mạng phân tán của Boussard (2019), và `anticipation` hiện chỉ là cờ thời gian. Các tài liệu `slime-mold-vi.md`, `slime-mold-math-notes.md`, `slime-mold-faq-vi.md` đã mô tả trung thực phần lớn các giới hạn này; bản đánh giá này hệ thống hóa đối chiếu với thực nghiệm và chỉ rõ thứ tự ưu tiên cải thiện.
