# Sóng Biển Phi Tuyến (`ocean_wave`)

- **Danh mục:** Chất lưu (`Fluid`)
- **Mô tả:** Phổ sóng biển Gerstner/Stokes có hướng với tán sắc trọng lực–mao dẫn, phao trôi theo quỹ đạo và xung kích từ chuột.
- **Phương trình nền:** $\omega^2 = g k + \sigma k^3$
- **Bảng màu mặc định:** `ocean`

## 1. Hiện tượng quan sát được trên màn hình

Màn hình hiển thị mặt biển 2D nhìn từ trên xuống trên miền kích thước $6\lambda \times 4\lambda$ (với $\lambda$ là bước sóng cài đặt). Mặt nước là tổng chồng của **12 thành phần sóng có hướng** khác nhau:

- Vùng nước có tông xanh đậm/nhạt theo độ cao mặt nước chuẩn hóa (hiệu ứng caustic) và các vệt **bọt trắng** xuất hiện nơi bề mặt dốc đứng, thể hiện gợn sóng và vùng đỉnh nhọn.
- **14 phao trắng** nhỏ (điểm sáng $3\times3$ pixel) trôi liên tục theo trường vận tốc quỹ đạo cộng dồn của các sóng, nhấp nhô và lệch hướng thay vì trôi thẳng hàng.
- Khi **nhấn hoặc kéo chuột** lên vùng biển, một gói sóng vòng tròn lan tỏa ra xung quanh vị trí tác động rồi suy giảm dần trong vài giây, giống vết sóng do vật rơi hoặc đuôi tàu.

## 2. Cơ chế vật lý và thuật toán

### Hệ thức tán sắc trọng lực–mao dẫn
Mỗi thành phần sóng có số sóng $k$ tuân theo tán sắc:

$$\omega(k) = \sqrt{\max\left(0,\; g k + \sigma k^3\right)}$$

Sóng dài ($k$ nhỏ) do trọng lực $g$ chi phối; sóng rất ngắn ($k$ lớn) do sức căng bề mặt $\sigma$ (`capillary`) chi phối. Tốc độ pha $c_p = \omega / k$ tăng theo $\sigma k$ ở nhánh mao dẫn.

### Khởi tạo phổ 12 sóng (`rebuild`)
Từ `seed` cố định (bộ sinh Lehmer $x_{n+1} = 16807 x_n \bmod 2147483647$), chương trình tạo 12 thành phần $i = 0 \dots 11$ với $\text{frac} = i / 11$:

- Số sóng trội $k_0 = 2\pi / \max(\lambda, 0.5)$.
- $k_i = k_0 \left(0.55 + 1.35\,\text{frac} + 0.25(r_i - 0.5)\right)$: trải dải phổ quanh $k_0$ từ sóng dài sang sóng ngắn.
- Hướng truyền $\theta_i = (r_i - 0.5)\,\text{spread}\,\pi$ với $\text{spread} = \max(\text{spectrum\_width}, 0.02)$, phân tán quanh trục $x$.
- Biên độ thô $a_i^{(0)} = 1 / (1 + 2.2\,\text{frac})$, chuẩn hóa lại sao cho tổng biên độ bằng $H \cdot f_{\text{gió}}$, trong đó $H$ là `wave_height` và $f_{\text{gió}} = 1 + 0.8\,\text{wind\_speed}/30$.
- Pha ban đầu $\phi_i \in [0, 2\pi)$.

### Độ cao mặt nước và biến dạng phi tuyến (`height_at`)
Với tọa độ thế giới $(x, y)$ và thời gian $t$:

$$\theta_i = k_i\left(x\cos\theta_i + y\sin\theta_i\right) - \omega_i t + \phi_i$$

$$h(x,y,t) = \sum_{i=0}^{11} a_i\left(\sin\theta_i + \tfrac{1}{2}\,\text{steep}\,\cos^2\theta_i\,\sin\theta_i\right) + \sum_{\text{xung kích}} h_{\text{imp}}$$

Trong đó $\text{steep} = \min(H \cdot k_0,\; 0.85)$. Số hạng $\cos^2\theta \sin\theta$ làm **đỉnh sóng nhọn hơn và đáy bẹt hơn** (xấp xỉ Stokes/Gerstner bậc hai).

### Xung kích từ chuột
Mỗi lần chuột `Down` hoặc `Move` ánh xạ sang tọa độ $(x_w, y_w)$ trong miền $6\lambda \times 4\lambda$ và tạo xung kích biên độ $1.4 \cdot \max(H, 0.3)$. Với tuổi $\text{age} = t - t_0 \in (0, 6\,\text{s})$:

$$h_{\text{imp}} = A \exp\left(-0.25(r - 3\,\text{age})^2\right)\cos\left(3(r - 3\,\text{age})\right)\left(1 - \frac{\text{age}}{6}\right)$$

Vành sóng lan ra với tốc độ cố định $3\,\text{m/s}$ và tắt dần sau $6\,\text{s}$.

### Trôi phao và hiển thị
- 14 phao sinh ngẫu nhiên từ seed khi `reset`, trôi trong miền bao tuần hoàn theo vận tốc quỹ đạo:
  $v_x = \sum_i 0.35\,\omega_i a_i \cos\theta_i \cos\theta_i^{(\text{dir})}$, tương tự cho $v_y$.
- Bước thời gian cộng $\Delta t \cdot \text{time\_scale}$ với $\Delta t \le 0.05\,\text{s}$.
- Ảnh hiển thị trộn 65% caustic chuẩn hóa $\left(0.5 + 0.5\frac{h - h_{\min}}{h_{\max} - h_{\min}}\right)^{1.4}$ và 35% bọt trắng $\text{clamp}\left((1.8\,|\nabla h| - 0.18)\cdot 2.5,\, 0,\, 1\right)$, vẽ đè các phao rồi ánh xạ bảng màu `ocean`.

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển (9 khóa)

| Khóa | Tên hiển thị (VI) | Ý nghĩa | Miền giá trị | Bước | Mặc định |
|---|---|---|---|---|---|
| `wave_height` | Chiều cao sóng | Thang biên độ tổng của phổ sóng (`m`) | `0.05 – 4.0` | `0.05` | `0.8` |
| `wavelength` | Bước sóng | Bước sóng trội $\lambda$ (`m`), quy định $k_0$ và miền $6\lambda \times 4\lambda$ | `4.0 – 120.0` | `1.0` | `24.0` |
| `wind_speed` | Tốc độ gió | Nhân biên độ sóng thêm tối đa 1.8 lần ở 30 m/s (`m/s`) | `0.0 – 30.0` | `0.5` | `8.0` |
| `spectrum_width` | Độ rộng phổ | Góc phân tán hướng sóng quanh trục $x$ (radian phổ, tỉ lệ $\pi$) | `0.05 – 1.5` | `0.05` | `0.45` |
| `gravity` | Trọng lực | Gia tốc trọng trường $g$ (`m/s²`) | `0.0 – 20.0` | `0.1` | `9.81` |
| `capillary` | Hệ số mao dẫn | Sức căng bề mặt $\sigma$ (`N/m`) | `0.0 – 0.2` | `0.001` | `0.074` |
| `time_scale` | Tốc độ thời gian | Hệ số nhân tốc độ mô phỏng | `0.1 – 3.0` | `0.05` | `1.0` |
| `resolution` | Độ phân giải lưới | Cạnh lưới tính toán tối đa khi dựng ảnh (pixel) | `32.0 – 320.0` | `8.0` | `160.0` |
| `seed` | Hạt giống | Hạt giống sinh phổ sóng và vị trí 14 phao | `1.0 – 9999.0` | `1.0` | `1337.0` |

### Cấu hình mẫu (5 preset)

| ID | Tên (VI) | `wave_height` | `wavelength` | `wind_speed` | `spectrum_width` | `gravity` | `capillary` | Ghi chú |
|---|---|---|---|---|---|---|---|---|
| `swell` | Sóng lừng | `0.7` | `48.0` | `5.0` | `0.25` | `9.81` | `0.074` | Sóng dài, hướng gần như song song |
| `storm_sea` | Biển bão | `1.8` | `22.0` | `24.0` | `0.9` | `9.81` | `0.074` | Gió mạnh, phổ rộng, nhiều bọt trắng |
| `rogue_wave` | Sóng hung thần | `2.6` | `36.0` | `14.0` | `0.55` | `9.81` | `0.074` | Biên độ lớn, đỉnh sóng dốc nhọn |
| `capillary_ripples` | Gợn mao dẫn | `0.15` | `5.0` | `2.0` | `1.2` | `9.81` | `0.15` | Bước sóng ngắn, mao dẫn gấp đôi mặc định |
| `ship_wake` | Đuôi tàu | `0.9` | `14.0` | `10.0` | `0.35` | `9.81` | `0.074` | Tạo sẵn 1 xung kích biên độ `0.9` tại tâm |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Công thức trong code | Đơn vị | Cách đọc |
|---|---|---|---|
| **Wave Height** | `wave_height` | `m` | Giá trị tham số $H$; biên độ thực tế còn nhân thêm $1 + 0.8\,\text{wind\_speed}/30$. |
| **Steepness** | $\min(H \cdot k_0,\; 9.99)$, $k_0 = 2\pi/\lambda$ | không thứ nguyên | Độ dốc danh nghĩa $H k_0$; trên $0.85$ biến dạng đỉnh trong `height_at` bão hòa. |
| **Wave Energy** (chính) | $\sum_{i=0}^{11} \frac{1}{2} g a_i^2$ | `J/m²` | Mật độ năng lượng sóng ước lượng theo biên độ chuẩn hóa; tăng khi $g$, $H$ hoặc gió tăng. |
| **Period** | $2\pi / \omega(k_0, g, \sigma)$ | `s` | Chu kỳ sóng ứng với bước sóng trội; giảm khi $g$ hoặc $\sigma$ tăng. |
| **Steps** | `steps` | bước | Số bước mô phỏng đã thực thi kể từ lần reset. |

## 5. Thí nghiệm gợi ý

1. **So sánh vai trò trọng lực và mao dẫn**
   - Chọn preset `capillary_ripples`, sau đó đặt `capillary = 0.0` rồi tăng lên `0.2` (hoặc giảm `gravity` về `0.5` và tăng dần lên `20.0`).
   - Quan sát sự thay đổi nhịp lan của các gợn ngắn và giá trị **Period**/**Wave Energy**.
   - *Câu hỏi:* Khi $g \to 0$ nhưng $\sigma = 0.15$, vì sao sóng vẫn truyền đi được trong khi **Wave Energy** đo được bằng `0.00 J/m²`?

2. **Biến dạng đỉnh sóng và ngưỡng bọt trắng**
   - Chọn `rogue_wave`, sau đó giữ `wavelength = 36 m` và tăng `wave_height` từ `0.7 m` lên `2.6 m` (và thử `4.0 m`).
   - Quan sát **Steepness** tăng từ $\sim 0.12$ lên $\sim 0.45$–$0.70$, đỉnh sóng trở nên nhọn và bọt trắng lan rộng hơn; thử thêm `seed` khác để thấy cách pha sóng đôi khi chồng lên tạo đỉnh cục bộ cao.
   - *Câu hỏi:* Tại sao **Steepness** vẫn tăng tiếp sau khi biến dạng đỉnh trong code đã kẹp ở `0.85`?

3. **Xung kích đuôi tàu và trôi phao**
   - Chọn `ship_wake` để thấy một xung kích tạo sẵn tại $(1.5\lambda, 2.0\lambda)$, sau đó nhấn và kéo chuột nhanh qua mặt biển ở `time_scale = 0.3` rồi `2.0`.
   - Quan sát bán kính vành sóng mở rộng với tốc độ $3\,\text{m/s}$, tắt sau $6\,\text{s}$ mô phỏng, đồng thời theo dõi 14 phao trắng trôi theo quỹ đạo sóng.
   - *Câu hỏi:* Vận tốc lan của xung kích có phụ thuộc vào `wavelength` hay `gravity` không, và các phao có bị xung kích đẩy đi không?

## 6. Hạn chế của mô hình

- Là phổ tổng hợp 12 sóng cố định theo hạt giống, không phải bộ giải Navier–Stokes/thủy động lực học; không có vỡ sóng thực sự, không tiêu tán năng lượng động và không mô phỏng phổ gió thực nghiệm (JONSWAP/Pierson–Moskowitz).
- Biến dạng phi tuyến chỉ dùng hài bậc hai theo một độ dốc chung `comps[0].k` (kẹp `0.85`), không phải phép biến đổi Gerstner/Stokes đầy đủ.
- Năng lượng chỉ tính $0.5 g \sum a_i^2$, bỏ qua số hạng mao dẫn $\sigma k^2$ và phi tuyến, nên bằng 0 khi `gravity = 0` dù sóng mao dẫn vẫn dao động.
- Xung kích từ chuột lan với vận tốc cố định $3\,\text{m/s}$, không phản xạ/tán xạ lẫn nhau; phao chỉ trôi theo vận tốc ngang tuyến tính xấp xỉ ($\times 0.35$), không chịu xung kích và bị bao tuần hoàn.
- Miền không gian $6\lambda \times 4\lambda$ được lặp tuần hoàn (tiling), không có biên hấp thụ hay hiệu ứng nước nông/độ sâu biển.
