# Phân tách pha Cahn–Hilliard (`cahn_hilliard`)

**Danh mục:** Mẫu hình · **Lưới:** tuần hoàn 64×64 · **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Mô phỏng theo dõi quá trình phân tách pha của một hỗn hợp nhị phân có nồng độ \(c \in [-1, 1]\) trên một miền lưới 64×64 với biên tuần hoàn. Ban đầu trường nồng độ gần như đồng nhất (cộng nhiễu làm trơn nhỏ), sau đó các vùng sáng (\(c > 0\)) và tối (\(c < 0\)) tự tổ chức thành các miền xen kẽ. Khi thời gian trôi qua, các miền nhỏ dần hợp nhất và thô hóa (coarsening) để giảm diện tích biên giới giữa hai pha, khiến năng lượng tự do giảm đơn điệu theo thời gian.

Ở chế độ xem **Thành phần c**, ảnh hiển thị trực tiếp giá trị \(c\) cố định trong khoảng \([-1, 1]\); các dải sáng là pha giàu thành phần dương, dải tối là pha âm, còn vùng chuyển tiếp là biên giới pha. Ở chế độ xem **Thế hóa học**, màn hình hiển thị \(\mu(c)\) với dải màu tự co giãn theo `[min, max]` hiện tại của \(\mu\), làm nổi bật các vùng biên giới nơi \(\mu\) biến thiên mạnh.

Người dùng có thể tương tác trực tiếp trên canvas: **kéo chuột trái** để vẽ thêm pha dương (\(c \to +1\)), **kéo chuột phải** để xóa/vẽ pha âm (\(c \to -1\)). Bán kính ảnh hưởng là 3 ô lưới với trọng số Gauss \(\exp(-d^2/3)\).

## 2. Cơ chế vật lý và toán học

Phương trình trong `META`:

\[
\frac{\partial c}{\partial t} = M \nabla^2 \mu, \qquad \mu = c^3 - c - \kappa \nabla^2 c
\]

- \(M\) là độ linh động (`mobility`), \(\kappa\) là tham số biên giới (`kappa`).
- Thế năng đôi \(f(c) = \frac{1}{4}(c^2 - 1)^2\) có hai cực tiểu tại \(c = \pm 1\); số hạng gradient \(-\kappa \nabla^2 c\) phạt sự thay đổi nồng độ không gian và tạo bề dày biên giới hữu hạn.
- Vì dạng bảo toàn \(\partial_t c = \nabla \cdot (M \nabla \mu)\), trung bình nồng độ trên toàn lưới được bảo toàn chính xác (mode \(k = 0\) không bị thay đổi).

**Thuật toán tích phân** (`advance`): sơ đồ bán ẩn trong miền Fourier trên lưới tuần hoàn 64×64:

1. Bước thời gian hiệu dụng `dt_sim = clamp(dt * time_scale, 1e-4, 0.5)`.
2. Biến đổi Fourier 2D của \(c\) và phần phi tuyến \(N(c) = c^3 - 2c\).
3. Với mỗi mode sóng có bình phương số sóng \(k^2\), đặt \(a = \Delta t_{\text{sim}} M k^2\) và
   \[
   \hat{c}^{\,n+1} = \frac{\hat{c}^{\,n} - a\,\widehat{N(c)}^{\,n}}{1 + a(1 + \kappa k^2)}
   \]
   (số hạng tuyến tính \(c^3 - c = (c^3 - 2c) + c\) được xử lý ẩn, giúp sơ đồ ổn định cho các bước thời gian lớn).
4. Biến đổi Fourier ngược để thu được \(c\) mới; số bước `steps` tăng 1.

Laplacian trong `compute_mu` và năng lượng dùng sai phân hữu hạn 5 điểm trên lưới tuần hoàn. Khi `reset()`/`apply_preset()`, nhiễu ban đầu được tạo bằng `smooth_noise`: nhiễu trắng \([-1, 1]\), lọc làm trơn 5 vòng (trọng số \(0.5\) tâm và \(0.125\) mỗi lân cận), chuẩn hóa về trung bình 0, RMS 1 rồi nhân biên độ `noise`; cuối cùng trường được dịch đều để có đúng trung bình `mean_c`.

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển

| Khóa | Nhãn giao diện | Miền giá trị (bước) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `mobility` | Độ linh động M | 0.1 – 4.0 (0.05) | 1.0 | Hệ số \(M\) trong \(\partial_t c = M \nabla^2 \mu\); tăng thì tiến trình phân tách và thô hóa nhanh hơn. |
| `kappa` | Tham số biên giới kappa | 0.25 – 4.0 (0.05) | 1.0 | Hệ số \(\kappa\); tăng thì bề dày biên giới pha lớn hơn, cấu trúc thô hơn. |
| `mean_c` | Nồng độ trung bình | −0.8 – 0.8 (0.05) | 0.0 | Giá trị trung bình mong muốn của \(c\); quyết định tỉ lệ thể tích pha dương/âm. Áp dụng khi reset/preset. |
| `noise` | Biên độ nhiễu | 0.0 – 0.6 (0.01) | 0.2 | Biên độ nhiễu làm trơn ban đầu (RMS). `0` tạo trường đồng nhất đúng bằng `mean_c`. |
| `dt` | Bước thời gian | 0.01 – 0.2 (0.01) | 0.1 | Bước thời gian gốc \(\Delta t\); nhân với `time_scale` thành `dt_sim`. |
| `time_scale` | Tốc độ thời gian | 0.25 – 4.0 (0.25) | 1.0 | Hệ số nhân tốc độ thời gian mô phỏng. |
| `view_mode` | Chế độ xem | `c` / `mu` | `c` | Hiển thị thành phần \(c\) (thang cố định \([-1, 1]\)) hoặc thế hóa học \(\mu\) (thang tự co giãn). |
| `seed` | Hạt giống ngẫu nhiên | 0 – 9999 (1) | 1337 | Hạt giống cho bộ sinh số ngẫu nhiên khởi tạo nhiễu và vị trí giọt. |

### Cấu hình mẫu (presets)

| ID preset | Tên hiển thị | Tham số đặt | Trường ban đầu |
|---|---|---|---|
| `spinodal` | Phân tách spinodal | `mean_c=0.0`, `noise=0.2`, `kappa=1.0`, `dt=0.1`, `time_scale=1.0`, `mobility=1.0` | Nhiễu làm trơn chuẩn hóa nhân `noise`, dịch về trung bình 0. |
| `droplets` | Giọt phân tán | `mean_c=-0.35`, `noise=0.04`, `kappa=1.0`, `dt=0.1`, `time_scale=1.0`, `mobility=1.0` | Nền \(c=-0.8\) với 7 giọt tròn \(c=+0.8\), bán kính ngẫu nhiên 4–7 ô, cộng nhiễu nhỏ 0.04 rồi dịch về −0.35. |
| `bicontinuous` | Cấu trúc liên tục đôi | `mean_c=0.0`, `noise=0.15`, `kappa=1.5`, `dt=0.1`, `time_scale=1.0`, `mobility=1.0` | Nhiễu làm trơn nhân 0.15, \(\kappa\) lớn hơn tạo mạng liên tục hai pha. |
| `coarsening` | Thô hóa | `mean_c=0.0`, `noise=0.2`, `kappa=2.0`, `dt=0.15`, `time_scale=2.0`, `mobility=1.0` | Nhiễu làm trơn nhân 0.2, \(\kappa=2.0\), tốc độ thời gian gấp đôi để thấy quá trình thô hóa nhanh. |
| `wetting` | Màng làm ướt | `mean_c=-0.5`, `noise=0.05`, `kappa=1.0`, `dt=0.1`, `time_scale=1.0`, `mobility=1.0` | Hai dải trên/dưới (\(y<4\) hoặc \(y\ge 60\)) có \(c=+0.8\), phần giữa \(c=-0.8\), cộng nhiễu 0.05 rồi dịch về −0.5. |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Công thức trong code | Ý nghĩa và cách đọc |
|---|---|---|
| **Free Energy** (Năng lượng tự do) | \(\sum \left[\frac{1}{4}(c^2-1)^2 + \frac{\kappa}{2}(g_x^2+g_y^2)\right]\) | Chỉ số chính. Giá trị lớn khi trường xa \(\pm 1\) hoặc nhiều biên giới; **giảm dần** khi hệ phân tách và thô hóa. |
| **Interface Length** (Độ dài biên giới) | \(\frac{1}{2}\sum \sqrt{g_x^2+g_y^2}\) | Tổng biến thiên không gian; tăng khi các miền mới hình thành, sau đó **giảm dần** khi các miền nhỏ nhập vào miền lớn. |
| **Mean Composition** (Nồng độ trung bình) | \(\frac{1}{N^2}\sum c\) | Giá trị trung bình của \(c\); gần như bất biến trong suốt quá trình chạy (trừ khi vẽ/xóa bằng chuột). |
| **Domain Count** (Số miền) | Số thành phần liên thông 4-lân cận của tập \(c > 0\) trên biên tuần hoàn | Đếm số vùng pha dương riêng biệt; giảm khi các giọt/đảo hợp nhất. |
| **Steps** (Số bước) | Bộ đếm `self.steps` | Số bước tích phân đã thực hiện kể từ lần reset gần nhất. |

Với \(g_x = \frac{1}{2}(c_{x+1,y} - c_{x-1,y})\) và \(g_y = \frac{1}{2}(c_{x,y+1} - c_{x,y-1})\).

## 5. Thí nghiệm gợi ý

1. **Phân tách spinodal và thô hóa theo thời gian**
   - Chọn preset `spinodal` (hoặc `bicontinuous`), để chạy với `view_mode = c`.
   - Quan sát: ban đầu trường gần như nhiễu mờ, sau vài chục bước xuất hiện các vân sáng/tối đều đặn; tiếp tục chạy, các vân dày lên và ít đi.
   - Đọc số liệu: **Free Energy** giảm, **Interface Length** tăng nhanh rồi giảm dần, **Domain Count** giảm.
   - Câu hỏi: Tăng `kappa` từ 1.0 lên 2.0 (hoặc thử preset `coarsening`) làm kích thước miền và tốc độ thô hóa thay đổi thế nào? Tăng `mobility` lên 2.0–4.0 có làm các chỉ số biến đổi nhanh hơn không?

2. **Giọt phân tán và hợp nhất giọt**
   - Chọn preset `droplets`, đặt `view_mode = c` và `noise = 0.0` (hoặc giữ 0.04), chạy với tốc độ `time_scale = 1.0`.
   - Quan sát: 7 giọt tròn sáng (\(c=+0.8\)) trên nền tối (\(c=-0.8\)); các giọt nhỏ dần co lại hoặc hợp nhất khi gần nhau.
   - Đọc số liệu: **Mean Composition** giữ gần −0.35; **Domain Count** giảm từ 7 xuống còn 1–3; **Free Energy** và **Interface Length** giảm khi tổng diện tích biên giới giảm.
   - Câu hỏi: Nếu đổi `mean_c` về `0.0` rồi reset, tỉ lệ pha dương thay đổi ra sao và các giọt còn co lại nữa không? Nếu tăng `noise` lên 0.3, nhiễu có tạo thêm giọt mới ngoài 7 giọt ban đầu không?

3. **Màng làm ướt và thế hóa học tại biên giới**
   - Chọn preset `wetting`, sau đó chuyển `view_mode` sang `mu`.
   - Quan sát: ở chế độ `c`, hai dải sáng nằm sát mép trên và mép dưới (\(y<4\) và \(y\ge 60\)) tiếp xúc qua biên tuần hoàn; ở chế độ `mu`, các đường biên giới nổi bật thành các vệt giá trị cực trị, còn trong lòng mỗi pha \(\mu\) gần như phẳng.
   - Đọc số liệu: so sánh **Interface Length** trước và sau khi màng co lại/ổn định; quan sát **Mean Composition** giữ gần −0.5.
   - Câu hỏi: Vì sao trên biên tuần hoàn hai dải sát trên/dưới trông như một dải duy nhất băng qua mép? Thay đổi `kappa` ảnh hưởng thế nào đến bề rộng vùng biên giới quan sát trong `mu`?

## 6. Hạn chế mô hình

- Chỉ mô phỏng 2D trên lưới thô 64×64 với sai phân hữu hạn bậc thấp, nên các cấu trúc dưới vài ô lưới không được phân giải chính xác; biên giới pha bị nhòe theo lưới.
- Phương trình dùng xấp xỉ năng lượng tự do đối xứng Ginzburg–Landau đơn giản (\(c^3 - c\), không có bất đối xứng pha, không có trường ngoài hay dị hướng bề mặt) và giả định \(M\), \(\kappa\) không đổi.
- Sơ đồ bán ẩn tuyến tính hóa phần phi tuyến nên có sai số thời gian \(O(\Delta t_{\text{sim}})\); `dt_sim` bị giới hạn trên ở 0.5, và lưới tuần hoàn không có biên cứng hay điều kiện tiếp xúc thành rắn.
- Vẽ/xóa bằng chuột trực tiếp thay đổi trường \(c\) không bảo toàn nồng độ trung bình, khác với động lực bảo toàn của phương trình.
