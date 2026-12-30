# Nấm nhầy Physarum (`physarum`)

- **Mã mô phỏng:** `physarum` — **Nhóm:** Nổi lên (*Emergence*) — **Lưới:** 160 × 120 ô (biên tuần hoàn / hình xuyến), bảng màu mặc định `copper`.
- **Mô tả trong META:** Hàng nghìn tác nhân nấm nhầy cảm nhận chất dẫn dụ hóa học ở ba hướng, rẽ về phía vệt mạnh nhất, tiết pheromone và khuếch tán trên lưới tuần hoàn.
- **Phương trình trong META:**
  $$\frac{\partial \Phi}{\partial t} = D \nabla^2 \Phi - \delta \Phi + \sum_i q\,\delta(\mathbf{x} - \mathbf{x}_i), \qquad \theta' = \theta + \Delta\theta\,\operatorname{sign}(\Phi_R - \Phi_L)$$

---

## 1. Hiện tượng quan sát được trên màn hình

Khi chạy mô phỏng, hàng nghìn tác nhân (không vẽ trực tiếp) di chuyển và để lại các vệt sáng màu đồng trên nền tối. Ban đầu vệt phân tán, sau vài chục đến vài trăm bước, phản hồi dương giữa *di chuyển → tiết pheromone → cảm nhận → bám theo vệt mạnh* khiến các vệt rời rạc hợp lại thành cấu trúc vĩ mô:

- **Mạng lưới mạch:** các đường mòn nối các điểm mồi ban đầu, có nhánh giao nhau và vòng kín.
- **Cụm kết tụ:** đàn co về một vùng trung tâm duy nhất.
- **Vòng xoáy:** các dải vệt uốn cong và quay quanh tâm.
- **Đường nối giữa hai điểm mồi:** với `two_blobs` hoặc `maze`, các tác nhân dệt cầu nối giữa hai nguồn thức ăn.
- **Tương tác con trỏ:** giữ chuột trái rải thêm chất dẫn dụ và hút tác nhân vào vùng đó; giữ chuột phải đẩy tác nhân ra xa (không rải thức ăn); cuộn chuột chỉnh cường độ bán kính.

---

## 2. Cơ chế vật lý / toán học theo code

Mô phỏng chạy đồng bộ theo từng bước (`step`), không phụ thuộc `dt` thực:

1. **Rải thức ăn từ con trỏ (`apply_pointer_food`):** nếu chuột trái đang kích hoạt và không ở chế độ đẩy, mỗi bước đóng thêm một đốm parabol nồng độ `2.0`, bán kính $r = \operatorname{clamp}(5\sqrt{s}, 2, 14)$ ô với trọng số $w = 1 - d^2/r^2$.
2. **Cảm nhận và rẽ (`step_agents`):** mỗi tác nhân lấy mẫu trường vệt $\Phi$ tại 3 điểm cách vị trí một khoảng `sensor_offset` theo hướng trước $\theta$, trái $\theta - \alpha$, phải $\theta + \alpha$ (với $\alpha$ = `sensor_angle_deg`). Khi đó:
   - Nếu $\Phi_F \ge \Phi_L$ và $\Phi_F \ge \Phi_R$: đi thẳng.
   - Nếu $\Phi_L > \Phi_R$: quay trái $\theta \leftarrow \theta - \Delta\theta$.
   - Nếu $\Phi_R > \Phi_L$: quay phải $\theta \leftarrow \theta + \Delta\theta$.
   - Nếu $\Phi_L = \Phi_R > \Phi_F$: xoay ngẫu nhiên trong $\pm 0.25\,\Delta\theta$.
   - Tương tác con trỏ (nếu có): nếu khoảng cách hình xuyến $d < \operatorname{clamp}(8\sqrt{s}, 3, 24)$ ô, hướng của tác nhân được kéo về phía con trỏ (hoặc ngược lại khi giữ chuột phải) với hệ số $\min(0.25s, 0.8)$.
3. **Di chuyển và tiết pheromone:** vị trí cập nhật $x \leftarrow (x + \cos\theta \cdot v) \bmod 160$, $y \leftarrow (y + \sin\theta \cdot v) \bmod 120$ ($v$ = `move_speed`). Mỗi tác nhân cộng `deposit_amount` vào ô đích (chặn trên $10^4$). Trong một bước, mọi tác nhân đều đọc trường $\Phi$ *cũ*, lượng tiết được cộng dồn sau vòng lặp.
4. **Khuếch tán và suy giảm (`diffuse_and_decay`):** trường mới được tính trên lưới tuần hoàn bằng làm mờ hạt nhân nhị thức 3×3 trọng số `4, 2, 1` chia 16:
   $$\Phi_{\text{blur}} = \frac{4\Phi_c + 2(\Phi_N+\Phi_S+\Phi_W+\Phi_E) + (\Phi_{NW}+\Phi_{NE}+\Phi_{SW}+\Phi_{SE})}{16}$$
   $$\Phi_{\text{mới}} = \max\big(0,\; [(1-D)\Phi + D\,\Phi_{\text{blur}}] \cdot (1-\delta)\big)$$
   với $D$ = `diffusion_rate`, $\delta$ = `decay_rate`. Khuếch tán san phẳng vệt ngắn hạn; suy giảm xóa vệt cũ nên chỉ những đường được đàn liên tục củng cố mới tồn tại.
5. **Hiển thị (`render_field`):** chuẩn hóa động trường $\Phi$ theo giá trị lớn nhất hiện tại (tối thiểu `0.05`) rồi ánh xạ qua bảng màu `copper`; nếu canvas khác 160×120 thì lấy mẫu lưới gần nhất.

---

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa (`key`) | Tên hiển thị | Ý nghĩa | Miền giá trị | Bước | Mặc định |
|---|---|---|---|---|---|
| `agent_count` | Số tác nhân | Số tác nhân mô phỏng; thay đổi sẽ **reset** toàn bộ | 200 – 12000 | 200 | 4000 |
| `sensor_angle_deg` | Góc cảm biến ($\alpha$) | Nửa góc lệch giữa cảm biến trái/phải so với hướng trước | 5 – 90° | 1° | 22.5° |
| `sensor_offset` | Khoảng cách cảm biến | Khoảng cách từ tác nhân tới 3 điểm lấy mẫu | 2 – 30 ô | 0.5 | 9.0 ô |
| `turn_angle_deg` | Góc rẽ ($\Delta\theta$) | Độ xoay mỗi bước khi cảm biến trái hoặc phải mạnh hơn | 5 – 90° | 1° | 30° |
| `move_speed` | Tốc độ di chuyển ($v$) | Số ô tác nhân tiến mỗi bước | 0.1 – 3.0 ô/bước | 0.1 | 1.0 |
| `deposit_amount` | Lượng pheromone tiết ra ($q$) | Lượng vệt cộng vào ô mỗi tác nhân đi qua | 0.05 – 5.0 | 0.05 | 1.0 |
| `decay_rate` | Tốc độ suy giảm ($\delta$) | Tỷ lệ vệt bay hơi mỗi bước (`keep = 1 - δ`) | 0.0 – 0.2 | 0.005 | 0.04 |
| `diffusion_rate` | Tốc độ khuếch tán ($D$) | Tỷ lệ trộn giữa giá trị gốc và ảnh làm mờ 3×3 | 0.0 – 1.0 | 0.05 | 0.5 |

*Ghi chú con trỏ:* giữ chuột trái rải chất dẫn dụ + hút tác nhân; giữ chuột phải đẩy tác nhân (không rải thức ăn); cuộn chuột nhân `pointer_strength` với 0.85 hoặc 1.15 trong miền `[0.25, 4.0]`.

### Cấu hình mẫu (presets)

| ID | Tên hiển thị | Tham số (agents, góc CB, lệch, góc rẽ, tốc độ, tiết, suy giảm, khuếch tán) | Khởi tạo ban đầu |
|---|---|---|---|
| `network` | Mạng lưới (mặc định) | 4000, 22.5°, 9.0, 30°, 1.0, 1.0, 0.04, 0.5 | 4 đốm mồi ngẫu nhiên (r=6, mức 1.5) trong vùng 20%–80% lưới; tác nhân rải đều toàn lưới, hướng ngẫu nhiên |
| `aggregation` | Kết tụ | 5000, 18°, 8.0, 28°, 0.9, 1.4, 0.025, 0.45 | 1 đốm tại tâm (r=12, mức 2.0); tác nhân quanh tâm bán kính Gauss $\sigma=22$, hướng bán kính |
| `maze` (`maze_solver`) | Giải mê cung | 4500, 35°, 14.0, 35°, 0.85, 1.2, 0.03, 0.55 | 2 đốm mồi tại (20%, 50%) và (80%, 50%) (r=9, mức 4.0); tác nhân rải đều lưới, nửa trái hướng sang phải, nửa phải hướng sang trái kèm nhiễu $\pm 0.8$ rad |
| `swirl` | Xoáy lốc | 4000, 42°, 11.0, 40°, 1.25, 1.1, 0.035, 0.5 | 24 đốm xếp trên vành khuyên bán kính $0.32 \times 120$ ô (r=6, mức 1.2); tác nhân trên vành khuyên ($\sigma=10$), hướng tiếp tuyến |
| `two_blobs` (`two-blobs`) | Hai cụm khuẩn lạc | 4000, 24°, 10.0, 30°, 1.0, 1.2, 0.04, 0.5 | 2 đốm tại (25%, 50%) và (75%, 50%) (r=11, mức 2.5); tác nhân chia chẵn/lẻ vào 2 cụm ($\sigma=16$), hướng bán kính |

---

## 4. Chỉ số đo lường (metrics) và cách đọc

| Chỉ số | Ý nghĩa theo code | Cách đọc |
|---|---|---|
| `Agents` | Số tác nhân hiện có (`agents.len()`) | Bằng `agent_count` hiện tại |
| `Total Trail Mass` *(chỉ số chính)* | Tổng các giá trị dương hữu hạn của trường vệt $\Phi$ trên 160×120 ô | Cân bằng động giữa tổng tiết (`Agents × deposit`) và tổn thất do suy giảm/khuếch tán; tăng rồi bão hòa hoặc giảm nhẹ khi mạng hình thành |
| `Mean Speed` | Giá trị cấu hình `move_speed` (ô/bước) | Đây là tốc độ đặt trước, không phải tốc độ đo thực tế của đàn |
| `Heading Entropy` | Entropy Shannon chuẩn hóa của histogram 12 bin phương hướng $\theta \in [0, 2\pi)$, chia $\ln 12$, kẹp `[0, 1]` | Gần `1`: đàn chuyển động đẳng hướng/hỗn loạn; giảm dần về `0`: đàn đồng hướng rõ rệt (cụm chạy chung hoặc vòng xoáy có trật tự) |
| `Steps` | Số bước đã thực hiện | Dùng để so sánh tốc độ hình thành cấu trúc giữa các tham số |

---

## 5. Thí nghiệm gợi ý

1. **Hiệu ứng khuếch tán – suy giảm lên độ rõ nét của mạng (`network`):**
   - Giữ nguyên preset `network`, thử `diffusion_rate` lần lượt `0.0`, `0.5`, `1.0`; sau đó thử `decay_rate` `0.01` so với `0.15`.
   - *Quan sát:* mạng lưới giữ nét mảnh hay bị nhòe/đứt đoạn; `Total Trail Mass` tăng/giảm thế nào.
   - *Câu hỏi:* Khi $D$ quá cao hoặc $\delta$ quá lớn, vì sao các đường mòn không kịp củng cố để tạo mạng ổn định?

2. **Chuyển pha từ kết tụ sang xoáy (`aggregation` → `swirl`):**
   - Chạy `aggregation` và ghi lại `Heading Entropy` theo thời gian; sau đó chạy `swirl` và so sánh. Thử trên `network` tăng `sensor_angle_deg` từ `22.5°` lên `42°` và `turn_angle_deg` từ `30°` lên `40°`.
   - *Quan sát:* đàn co cụm về tâm hay tạo các dải xoáy quanh vành khuyên; entropy giảm nhanh hay chậm.
   - *Câu hỏi:* Góc cảm biến rộng và bước rẽ lớn thay đổi cách đàn bám vệt cong thế nào?

3. **Cầu nối giữa hai nguồn và tác động con trỏ (`maze` và `two_blobs`):**
   - Chạy `maze` ở 300–600 bước, sau đó giữ chuột trái vẽ một vệt thức ăn chéo qua giữa lưới; thử lại với chuột phải cắt ngang một đường mòn đang hình thành. Ở `two_blobs`, tăng `decay_rate` lên `0.12`.
   - *Quan sát:* hai đốm mồi nối với nhau bằng một hay nhiều cầu; chuột phải xóa mòn tạm thời hay đàn tự mọc lại đường vòng.
   - *Câu hỏi:* Vì sao `maze` cần `sensor_offset` lớn (`14` ô) hơn `aggregation` (`8` ô) để nối hai đốm cách xa nhau?

---

## 6. Hạn chế mô hình

- **Lưới cố định 160 × 120 và biên tuần hoàn:** tác nhân ra mép này xuất hiện ở mép đối diện; `resize` chỉ đổi kích thước hiển thị, không đổi độ phân giải vật lý.
- **Bước rời rạc không phụ thuộc `dt`:** kết quả phụ thuộc số bước mô phỏng, không có thang thời gian vật lý; tốc độ thực tế phụ thuộc tốc độ khung hình/CPU.
- **Cập nhật trường theo thứ tự trái/phải đơn giản:** tác nhân chỉ phản ứng với $\operatorname{sign}(\Phi_R - \Phi_L)$ cố định bước rẽ, không có quán tính, ma sát hay lực cản; trường vệt bị chặn trên `1e4` nên không mô phỏng bão hòa sinh hóa liên tục.
- **Khuếch tán rời rạc hạt nhân 3×3:** xấp xỉ $\nabla^2\Phi$ bằng hạt nhân nhị thức; vận tốc lan truyền hữu hạn ~1 ô/bước và không mô tả phương trình phản ứng–khuếch tán liên tục đầy đủ.
- **Không có vật cản tĩnh:** preset "Giải mê cung" chỉ gồm hai nguồn mồi trên lưới trống, không có tường hay chướng ngại hình học; thuật toán dựa vào tương tác đơn giản giữa các tác nhân, không phải quy tắc hóa học từng cá thể.
