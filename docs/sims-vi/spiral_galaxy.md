# Sóng Mật Độ Thiên Hà Xoắn Ốc (`spiral_galaxy`)

- **Tên hiển thị:** Sóng Mật Độ Thiên Hà Xoắn Ốc (`Spiral Galaxy Density Waves`)
- **Danh mục:** Hấp dẫn (`Gravity`)
- **Mô tả:** Mô hình sóng mật độ Lin–Shu 2D trong thế năng lôgarit với đường cong quay phẳng.
- **Phương trình:** $\Phi = v_c^2 \ln(r) + A \cos(m(\theta - \Omega_p t) - k \ln r)$
- **Bảng màu mặc định:** `copper`

---

## 1. Hiện tượng quan sát được trên màn hình

Trên màn hình là một đĩa sao phẳng quanh lõi sáng đồng tâm: các ngôi sao chuyển động tròn ngược chiều kim đồng hồ với tốc độ gần như không đổi trên mọi bán kính, đồng thời tụ lại dọc theo các nhánh xoắn ốc quay quanh tâm với tốc độ góc `pattern_speed` ($\Omega_p$).

Điểm cốt lõi của mô hình là các nhánh xoắn ốc **không phải cấu trúc vật chất cố định**: sao liên tục chạy xuyên qua nhánh, bị nén lại khi đi qua rồi tiếp tục quỹ đạo của mình, trong khi hình xoắn ốc vẫn giữ nguyên dạng và quay đều. Bật vệt quỹ đạo (`trail_length > 0`) giúp nhìn rõ quỹ đạo cong của từng sao; màu và kích thước sao biểu diễn chu kỳ "tuổi" `age` (sao trẻ màu lam nhạt, to hơn; sao già chuyển vàng đồng, nhỏ hơn). Với preset `m51_interaction`, xuất hiện thêm một chấm tròn lam nhạt biểu diễn thiên hà vệ tinh đang bay quanh đĩa. Nhấn hoặc di chuột trên vùng đĩa sẽ truyền một xung vận tốc xoắn ốc kèm nhiễu ngẫu nhiên nhỏ cho các sao gần con trỏ.

---

## 2. Cơ chế vật lý và toán học

### Thế năng và gia tốc

- **Thế nền lôgarit:** $\Phi_0(r) = \ln r$ (tức $v_c = 1$), tạo gia tốc hướng tâm $a_r = -1/r$, cho **đường cong quay phẳng** $v_c = 1$ ở mọi bán kính. Vì vậy, khi khởi tạo (`reset`), mọi sao được đặt bán kính $r = 0.15 + \xi^{0.6} \cdot 2.6 \in [0.15, 2.75]$ (với $\xi \in [0,1)$ từ LCG) và vận tốc quay tròn $(v_x, v_y) = (-\sin\theta, \cos\theta)$.
- **Thiên lệch mật độ ban đầu:** Góc $\theta$ được thử tối đa 8 lần để ưu tiên vùng pha nhánh: nhận nếu $\text{rng} < 0.5 + 0.42 \cos(m(\theta - \phi(r)))$, với pha nhánh $\phi(r) = m \ln r \tan(\text{pitch\_angle})$.
- **Nhiễu loạn sóng mật độ Lin–Shu:** Trong `accel`, đặt $m = \max(\text{arm\_count}, 1)$, $k = m / \max(\tan(\text{pitch\_angle}), 0.05)$, pha $\psi = m(\theta - \text{pattern\_angle}) - k \ln r$ và biên độ hiệu dụng
  $$s = \text{perturbation} \cdot \frac{0.45\,r}{1 + r^2} \sin(\psi).$$
  Gia tốc cực - Descartes được cộng thêm từ hai thành phần:
  $$f_r = \frac{s k}{r}, \qquad f_\theta = -\frac{s m}{r},$$
  sau đó xoay sang trục $(x, y)$ theo $(\cos\theta, \sin\theta)$.
- **Tốc độ mẫu:** Mỗi bước cập nhật $\text{pattern\_angle} \leftarrow \text{pattern\_angle} + \Omega_p \cdot dt$.

### Thế năng bổ sung theo preset

- **Thanh trung tâm (`bar`):** Lực kéo phi tuyến về tâm $w(r) = 0.25 e^{-0.5 r^2}$ với $\vec{a} \mathrel{+}= -w(r)\,(x, y)$.
- **Vòng cộng hưởng (`ring`):** Lực phục hồi hướng về bán kính $r_0 = 2.1$:
  $$f(r) = -\frac{0.45\,(r - 2.1)\,e^{-4(r - 2.1)^2}}{r}, \qquad \vec{a} \mathrel{+}= f(r)\,(x, y).$$
- **Thiên hà vệ tinh (`satellite`):** Hút mỗi sao bằng lực $f = 0.9 / (d^2 \sqrt{d^2})$ với $d^2 = \max((s_x - x)^2 + (s_y - y)^2, 0.08)$. Bản thân vệ tinh cũng chuyển động theo phương pháp Euler bậc 1 với bước `dt` (chưa có phản lực từ các sao).

### Tích phân số và tương tác chuột

- Mỗi lần gọi `step`, bước thời gian là $dt = dt_{\text{frame}} \cdot \text{time\_scale} \cdot 0.25$, chia thành 2 bước con $h = dt / 2$. Mỗi bước con cập nhật từng sao bằng **Velocity Verlet**: dự đoán vị trí $x' = x + v_x h + \frac{1}{2}a_x h^2$, tính gia tốc mới tại $x'$, rồi cập nhật $v_x \leftarrow v_x + \frac{1}{2}(a_x + a_x')h$. Sau mỗi bước con, `age` tăng thêm `0.002` (cuộn vòng trong $[0,1)$).
- **Vệt quỹ đạo:** Mỗi bước đẩy tọa độ mới vào `trails[i]`, xóa điểm cũ nhất khi vượt quá `trail_length`.
- **Chuột (`pointer`):** Khi nhấn hoặc di chuyển trên vùng đĩa, đổi tọa độ màn hình sang thế giới và cộng xung vận tốc cho sao gần đó: $\text{kick} = 0.9 / (d^2 + 0.05)$, với thành phần xoắn ốc $(-dy \cdot 0.6, dx \cdot 0.6)$ cộng nhiễu ngẫu nhiên $\pm 0.2$.

---

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển (`CONTROLS`)

| Khóa | Nhãn hiển thị | Miền giá trị | Bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `arm_count` | Số nhánh | 2.0 – 8.0 | 1.0 | 2.0 | Số nhánh $m$ của vân sóng mật độ |
| `pitch_angle` | Góc nghiêng nhánh | 5.0 – 45.0° | 1.0 | 20.0 | Góc nghiêng nhánh; nhỏ hơn → nhánh quấn chặt hơn |
| `pattern_speed` | Tốc độ mẫu | 0.0 – 1.0 | 0.01 | 0.35 | Tốc độ góc $\Omega_p$ của vân sóng mật độ |
| `perturbation` | Độ nhiễu loạn | 0.0 – 1.0 | 0.01 | 0.25 | Biên độ $A$ của nhiễu loạn sóng xoắn ốc |
| `star_count` | Số sao | 200 – 4000 | 100.0 | 1200 | Số lượng sao (thay đổi sẽ gọi `reset`) |
| `trail_length` | Độ dài vệt | 0 – 24 | 1.0 | 8.0 | Số điểm vệt quỹ đạo giữ lại (`0` để tắt) |
| `time_scale` | Tốc độ thời gian | 0.1 – 4.0 | 0.1 | 1.0 | Hệ số nhân bước thời gian `dt` |
| `seed` | Hạt giống | 1 – 9999 | 1.0 | 1337.0 | Hạt giống khởi tạo vị trí/góc (gọi `reset`) |

### Cấu hình mẫu (`PRESETS`)

Mỗi lần chọn preset, hệ tự đặt lại `bar = false`, `ring = false`, `satellite = None`, gán các tham số bên dưới rồi gọi `reset()` (các tham số không liệt kê giữ nguyên giá trị hiện tại; riêng `barred`, `m51_interaction`, `ring` không đặt lại `pattern_speed`):

| ID preset | Tên hiển thị | Tham số thiết lập |
|---|---|---|
| `grand_design` | Thiết kế lớn | `arm_count = 2`, `pitch_angle = 18°`, `perturbation = 0.35`, `pattern_speed = 0.30` |
| `flocculent` | Xoắn ốc bông | `arm_count = 6`, `pitch_angle = 32°`, `perturbation = 0.45`, `pattern_speed = 0.20` |
| `barred` | Thiên hà xoắn ốc có thanh | `arm_count = 2`, `pitch_angle = 22°`, `perturbation = 0.30`, `bar = true` |
| `m51_interaction` | Tương tác M51 | `arm_count = 2`, `pitch_angle = 25°`, `perturbation = 0.40`, `satellite = (2.2, 1.4, -0.35, 0.25)` |
| `ring` | Thiên hà vòng | `arm_count = 3`, `pitch_angle = 12°`, `perturbation = 0.15`, `ring = true` |

---

## 4. Chỉ số đo lường (metrics) và cách đọc

| Chỉ số | Công thức / Nguồn | Cách đọc |
|---|---|---|
| `Pattern Speed` | Giá trị `pattern_speed` | Tốc độ góc $\Omega_p$ hiện tại của vân sóng mật độ |
| `Arm Contrast` *(chính)* | Chia sao trong vành khăn $0.4 \le r \le 2.8$ vào 4 ngăn theo $\text{ph} = \cos(m(\theta - \phi(r)))$; trả về $(\max - \min)/\max$ (hoặc `0` nếu rỗng) | Nằm trong $[0, 1]$: càng gần `1` thì sao tập trung vào pha nhánh càng rõ (tương phản sáng–tối cao); gần `0` khi các nhánh bị nhòe hoặc phân bố đều |
| `Mean Radius` | Trung bình $\sqrt{x^2 + y^2}$ trên mọi sao | Cho biết đĩa đang co vào tâm hay bị khếch tán/phóng ra ngoài |
| `Energy` | Tổng $E_i = \frac{1}{2}(v_x^2 + v_y^2) + \ln r$ chia cho $E_0$ ngay sau `reset` | Kiểm tra độ ổn định số trị của tích phân khi thế nền $\ln r$ chi phối (xem hạn chế bên dưới) |
| `Steps` | Bộ đếm `steps` | Số bước mô phỏng đã thực hiện kể từ lần `reset` gần nhất |

---

## 5. Thí nghiệm gợi ý

1. **Ảnh hưởng của số nhánh và góc nghiêng:**
   Chọn preset `grand_design` (2 nhánh, $18^\circ$), quan sát `Arm Contrast` sau vài trăm bước. Giữ nguyên `perturbation = 0.35`, lần lượt tăng `arm_count` lên `4`–`6` rồi giảm `pitch_angle` xuống `10°`; sau đó đối chiếu với `flocculent` (6 nhánh, $32^\circ$).
   *Quan sát:* độ quấn chặt và độ rộng của các cánh, sự biến đổi của `Arm Contrast`.
   *Câu hỏi:* Vì sao giảm `pitch_angle` làm nhánh quấn chặt hơn? Số nhánh $m$ tác động thế nào đến tương phản mật độ đo được?

2. **Đối chứng với `perturbation = 0` và thay đổi `pattern_speed`:**
   Bắt đầu từ `grand_design`, kéo `perturbation` về `0.0` để quan sát các sao quay tròn thuần túy dưới thế $\ln r$. Sau đó tăng `perturbation` lên `0.8`, đặt `trail_length = 16`, rồi hạ `pattern_speed` về `0.05` hoặc `0.0`.
   *Quan sát:* khi tắt nhiễu loạn, nhánh xoắn ốc biến mất và `Arm Contrast` giảm; khi bật lại, các vệt sao chạy xuyên qua nhánh còn vân sóng quay chậm hoặc đứng yên.
   *Câu hỏi:* Vì sao nhánh xoắn ốc không bị cuốn trôi theo chuyển động của sao? Điều gì xảy ra với vận tốc sao khi $\Omega_p$ khác tốc độ góc quay quanh tâm?

3. **Tương tác vệ tinh (M51) và thế năng vòng / thanh:**
   Chọn `m51_interaction`, đặt `star_count = 2000`, `trail_length = 16`, `time_scale = 2.0`. Quan sát chấm lam vệ tinh bay quanh đĩa, theo dõi `Mean Radius` và `Energy`. So sánh với preset `ring` (vòng quanh $r = 2.1$) và `barred` (thanh trung tâm), hoặc nhấn chuột vào một điểm trên đĩa để truyền xung vận tốc.
   *Quan sát:* sự khuếch tán bán kính, biến dạng nhánh xoắn ốc gần vệ tinh/vòng/thanh và thay đổi của `Energy`.
   *Câu hỏi:* Lực hấp dẫn của vệ tinh hay lực phục hồi của vòng tác động lên phân bố sao khác nhau ra sao?

---

## 6. Hạn chế của mô hình

- **Trường thế giải tích, không phải N-body tự trọng trường:** Các sao không hút lẫn nhau; tương tác hấp dẫn giữa các sao được xấp xỉ bởi thế nền $\ln r$ cộng nhiễu loạn sóng mật độ. Chỉ trong preset `m51_interaction` mới có một vệ tinh thế ngoài (không nhận phản lực từ các sao).
- **Tích phân vệ tinh tuyến tính:** Vệ tinh được cập nhật bằng Euler bậc 1 với bước `dt`, không bảo toàn năng lượng như tích phân Verlet dùng cho các sao.
- **`Energy` không tính thế nhiễu loạn và thế phụ:** Công thức năng lượng chỉ gồm động năng và $\ln r$; thế sóng mật độ phụ thuộc thời gian (theo `pattern_angle`) và các lực thanh/vòng/vệ tinh không nằm trong $E$, nên `Energy` có thể trôi khi bật chúng.
- **Không có hiệu ứng vật lý khí/nhiệt/3D:** Tuổi `age` chỉ phục vụ hiển thị màu và kích thước, không gắn với phản ứng hạt nhân hay kéo bụi khí; không có va chạm sao hay động lực học thẳng đứng.
- **Tổ hợp preset kế thừa trạng thái:** `apply_preset` không đặt lại `pattern_speed`, `star_count`, `trail_length`, `time_scale` hay `seed`, nên cùng một preset có thể cho `pattern_speed` khác nhau tùy giá trị đang có; bước thời gian cố định 2 bước con mỗi frame có thể mất chính xác khi `time_scale` lớn hoặc sao tiến rất gần tâm.
