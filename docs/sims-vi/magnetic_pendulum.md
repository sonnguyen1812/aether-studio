# Hỗn loạn con lắc từ (`magnetic_pendulum`)

- **Danh mục**: Hỗn loạn
- **Mô tả ngắn**: Quả lắc từ tính 2D chịu lực hút của các nam châm cùng lò xo trọng trường, tắt dần, kích tuần hoàn, vệt quỹ đạo và bản đồ lưu vực phân dạng.
- **Phương trình (META)**: `a = -k*pull*r - c*v + sum s*(m_i - r)/(|m_i - r|^2 + eps^2)^(3/2)`
- **Bảng màu mặc định**: `copper`

## 1. Hiện tượng quan sát được trên màn hình

- **Ba nam châm đối xứng (mặc định)**: Ba đĩa màu đỏ san hô (`M1`), xanh lá (`M2`) và xanh lam (`M3`) đặt cách đều quanh tâm trên đường tròn bán kính `magnet_radius`, lần lượt ở các góc `90°`, `210°`, `330°` (đỉnh trên, dưới trái, dưới phải).
- **Quả lắc và vệt quỹ đạo**: Quả lắc màu kem sáng chuyển động trong mặt phẳng 2D, để lại vệt mảnh màu vàng đồng. Khi tắt dần thấp, quả lắc dao động hỗn loạn qua lại giữa các nam châm rồi dần hội tụ về một nam châm gần nhất; khi tắt dần bằng `0`, quả lắc chuyển động không suy giảm và có thể lật liên tục giữa các hố hút.
- **Bản đồ lưu vực (`show_basins`)**: Khi bật, nền xuất hiện lưới `24 × 18 = 432` chấm tròn mờ màu đỏ/xanh lá/xanh lam theo nam châm hút cuối cùng của từng điểm xuất phát. Ở vùng tắt dần thấp, ba màu đan xen thành các dải và xoáy mảnh tạo đường biên lưu vực phân dạng.
- **Hai nam châm & xoáy cưỡng bức**: Preset `two_magnets` chỉ đặt hai nam châm thẳng đứng tại `(0, +mr)` và `(0, -mr)`; preset `driven_swirl` bật kích xoáy tuần hoàn vuông góc với vectơ vị trí, khiến quả lắc lượn vòng liên tục quanh tâm thay vì dừng hẳn.
- **Tương tác chuột**: Nhấp chuột đặt lại vị trí quả lắc tại điểm chọn (vận tốc `0`, xóa vệt cũ); kéo chuột để ném quả lắc với vận tốc tỉ lệ `8×` độ dịch chuyển con trỏ giữa hai mẫu liên tiếp; thả chuột để buông.

## 2. Cơ chế vật lý / toán học

Mô hình là một hệ động lực 2D phi tuyến, tắt dần, mô tả quả lắc có khối lượng đơn vị ($m = 1$) chuyển động trong mặt phẳng với vị trí $\mathbf{r} = (x, y)$ và vận tốc $\mathbf{v} = \dot{\mathbf{r}}$:

$$\mathbf{a} = -k_{\text{pull}}\,\mathbf{r} - c\,\mathbf{v} + \sum_i s\,\frac{\mathbf{m}_i - \mathbf{r}}{\left(\|\mathbf{m}_i - \mathbf{r}\|^2 + \varepsilon^2\right)^{3/2}}$$

- **Lực kéo đàn hồi về gốc** (`gravity_pull`, ký hiệu $k_{\text{pull}}$): $-\,k_{\text{pull}}\mathbf{r}$, đóng vai trò lò xo Hooke giữ quả lắc gần vùng trung tâm (không phải xấp xỉ con lắc trọng trường dạng $\sin\theta$).
- **Lực cản nhớt** (`damping`, ký hiệu $c$): $-\,c\mathbf{v}$, làm tiêu tán cơ năng để quả lắc dần dừng lại ở một nam châm.
- **Lực hút nam châm** (`magnet_strength`, ký hiệu $s$): mỗi nam châm tại $\mathbf{m}_i$ hút theo quy luật $1/r^3$ có làm mềm $\varepsilon^2 = 0{,}015$ ($\varepsilon \approx 0{,}1225$) để tránh kỳ dị tại tâm nam châm. Với 3 nam châm, $\mathbf{m}_i = \rho(\cos\alpha_i, \sin\alpha_i)$ với $\rho =$ `magnet_radius` và $\alpha_i = \frac{\pi}{2} + i\frac{2\pi}{3}$ ($i = 0,1,2$).
- **Kích xoáy tuần hoàn** (`driven = true`, chỉ bật qua preset `driven_swirl`): cộng thêm gia tốc tiếp tuyến $(-y\,s_d,\; x\,s_d)$ với $s_d = 0{,}9\sin(1{,}8\,t)$.
- **Tích phân RK4 thích ứng bước con**: Mỗi bước khung hình `dt` được nhân `time_scale` thành $h = dt \cdot \text{time\_scale}$, chia thành $n_{\text{sub}} = \operatorname{clamp}(\lceil h / 0{,}004 \rceil, 1, 8)$ bước con đều nhau $h_{\text{sub}} = h / n_{\text{sub}}$. Mỗi bước con cập nhật đồng thời $(\mathbf{r}, \mathbf{v})$ bằng Runge–Kutta bậc 4, tăng bộ đếm `Steps` và ghi vị trí mới vào hàng đợi vệt (giữ tối đa `trail_length` điểm).
- **Bản đồ lưu vực (`compute_basins`)**: Với lưới `24 × 18` điểm phủ miền $[-1{,}5,\, 1{,}5] \times [-1{,}125,\, 1{,}125]$, mỗi ô xuất phát từ tâm ô với $\mathbf{v} = \mathbf{0}$, chạy `90` bước Euler bán ẩn (bước $\Delta t = 0{,}02$, tổng thời gian $1{,}8$, luôn dùng $t = 0$) rồi gán màu theo nam châm gần vị trí kết thúc nhất.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn giao diện | Ý nghĩa | Miền / tùy chọn | Mặc định |
|---|---|---|---|---|
| `magnet_strength` | Độ mạnh nam châm | Hệ số hút $s$ của từng nam châm | `0.5 – 12.0` (bước `0.1`) | `4.0` |
| `magnet_radius` | Bán kính đặt nam châm | Bán kính $\rho$ đặt nam châm quanh gốc | `0.2 – 1.2` (bước `0.02`) | `0.7` |
| `damping` | Tắt dần | Hệ số cản nhớt $c$ | `0.0 – 1.0` (bước `0.01`) | `0.12` |
| `gravity_pull` | Lực kéo về tâm | Độ cứng lò xo kéo về gốc $k_{\text{pull}}$ | `0.0 – 2.0` (bước `0.02`) | `0.35` |
| `initial_x` | Vị trí đầu X | Tọa độ $x$ ban đầu khi reset | `-1.2 – 1.2` (bước `0.01`) | `0.08` |
| `initial_y` | Vị trí đầu Y | Tọa độ $y$ ban đầu khi reset | `-1.2 – 1.2` (bước `0.01`) | `0.0` |
| `trail_length` | Độ dài vệt | Số điểm tối đa lưu trong vệt quỹ đạo | `50 – 1000` (bước `10`) | `320` |
| `time_scale` | Tốc độ thời gian | Hệ số nhân bước thời gian mô phỏng | `0.1 – 3.0` (bước `0.05`) | `1.0` |
| `show_basins` | Hiển thị lưu vực | Bật/tắt bản đồ lưới lưu vực `24 × 18` | bật / tắt | `false` |
| `seed` | Hạt giống | Lưu giá trị hạt giống (không ảnh hưởng quỹ đạo) | `0 – 9999` (bước `1`) | `1337` |

**Cấu hình mẫu (`apply_preset`)** — mọi preset đặt lại toàn bộ tham số vật lý và cờ chế độ (`two`, `driven`, `show_basins`) rồi gọi `reset()`; riêng `seed` được giữ nguyên:

- `three_magnets` — **Ba nam châm**: `ms = 4.0`, `mr = 0.7`, `damp = 0.12`, `pull = 0.35`, `ix = 0.08`, `iy = 0.0`, `tlen = 320`, `ts = 1.0`; 3 nam châm, không kích, tắt lưu vực.
- `fractal_basins` — **Lưu vực phân dạng**: `ms = 5.0`, `mr = 0.7`, `damp = 0.02`, `pull = 0.3`, `ix = 0.05`, `iy = 0.02`, `tlen = 500`, `ts = 1.0`; 3 nam châm, bật `show_basins = true`.
- `two_magnets` — **Hai nam châm**: `ms = 4.5`, `mr = 0.65`, `damp = 0.14`, `pull = 0.35`, `ix = 0.12`, `iy = 0.0`, `tlen = 320`, `ts = 1.0`; bật `two = true` (2 nam châm đối xứng trên trục tung).
- `driven_swirl` — **Xoáy cưỡng bức**: `ms = 3.5`, `mr = 0.75`, `damp = 0.06`, `pull = 0.25`, `ix = 0.3`, `iy = 0.0`, `tlen = 400`, `ts = 1.2`; 3 nam châm, bật `driven = true`.
- `chaotic_swarm` — **Hỗn loạn mạnh**: `ms = 6.0`, `mr = 0.7`, `damp = 0.02`, `pull = 0.35`, `ix = 0.01`, `iy = 0.0`, `tlen = 600`, `ts = 1.0`; 3 nam châm, không kích, tắt lưu vực.

## 4. Chỉ số đo lường và cách đọc

Chỉ số chính (`primary_metric`) là **`Speed`**:

- **`Speed`**: tốc độ hiện tại $\|\mathbf{v}\| = \sqrt{v_x^2 + v_y^2}$ (3 chữ số thập phân). Khi đã ổn định gần một nam châm, `Speed` tắt dần về `0`.
- **`Energy`**: năng lượng cơ học $E = \frac{1}{2}\|\mathbf{v}\|^2 + \frac{1}{2}k_{\text{pull}}\|\mathbf{r}\|^2 - \sum_i \frac{s}{\sqrt{\|\mathbf{m}_i - \mathbf{r}\|^2 + \varepsilon^2}}$. Khi `damping > 0` và `driven = false`, `Energy` giảm dần đơn điệu (trừ sai số tích phân nhỏ); khi `damping = 0` hoặc bật `driven`, năng lượng dao động hoặc tăng nhờ nguồn kích ngoài.
- **`Nearest Magnet`**: nam châm gần quả lắc nhất hiện tại (`M1`, `M2` hoặc `M3`).
- **`Distance`**: khoảng cách Euclid tới nam châm gần nhất (3 chữ số thập phân); ở trạng thái dừng, giá trị này nhỏ và dao động nhẹ quanh vị trí cân bằng.
- **`Trail`**: số điểm hiện có trong vệt (`trail.len()`), chặn trên bởi `trail_length`.
- **`Steps`**: tổng số bước con RK4 đã thực hiện kể từ lần `reset()` gần nhất (tăng thêm `sub` bước mỗi lần gọi `step`).

## 5. Thí nghiệm gợi ý

1. **Độ nhạy điều kiện đầu (hiệu ứng cánh bướm)**: chọn preset `chaotic_swarm` (`magnet_strength = 6.0`, `damping = 0.02`), chạy vài giây để quan sát quỹ đạo bám gần `M1`. Nhấn reset, đổi `initial_x` từ `0.01` sang `0.015` (chênh lệch `0.005`) rồi reset lần nữa. *Quan sát*: sau cùng khoảng thời gian, hai quỹ đạo tách xa nhau và có thể kết thúc ở hai nam châm khác nhau (`Nearest Magnet` đổi từ `M1` sang `M2`/`M3`). *Câu hỏi*: vì sao sai khác vị trí ban đầu chỉ `0.005` lại quyết định hố hút cuối cùng của quả lắc?
2. **Khám phá đường biên lưu vực phân dạng**: chọn preset `fractal_basins` (`damping = 0.02`, `show_basins = true`), quan sát nền 432 chấm ba màu xếp xen kẽ quanh các nam châm. Giữ nguyên preset, kéo chuột ném quả lắc từ một điểm sát ranh giới đỏ–xanh lá với lực khác nhau, sau đó tăng `damping` lên `0.25` và reset. *Quan sát*: khi tắt dần thấp, quả lắc bay lượn qua nhiều lần đổi hướng trước khi rơi vào một nam châm; khi tăng tắt dần, vùng ổn định quanh mỗi nam châm mở rộng và biên phân dạng co lại. *Câu hỏi*: tại sao chỉ cần giảm `damping` là ranh giới giữa các lưu vực trở nên rối và nhạy với vị trí xuất phát?
3. **So sánh tắt dần, hai nam châm và kích xoáy**: lần lượt chọn `two_magnets` (`two = true`, `damping = 0.14`) và `driven_swirl` (`driven = true`, `damping = 0.06`, `time_scale = 1.2`). *Quan sát*: ở `two_magnets`, quả lắc chỉ dao động quanh trục tung giữa `M1` và `M2` rồi dừng hẳn; ở `driven_swirl`, vệt quỹ đạo tạo các vòng xoáy lớn và `Energy` không giảm về đáy tĩnh như trường hợp không kích. *Câu hỏi*: kích xoáy tuần hoàn `0.9 sin(1.8t)` bơm năng lượng vào hệ như thế nào để duy trì chuyển động hỗn loạn khi vẫn có `damping = 0.06`?

## 6. Hạn chế mô hình

- `two` (hai nam châm) và `driven` (kích xoáy) không có trong `CONTROLS`, nên chỉ có thể bật/tắt gián tiếp bằng cách chọn preset tương ứng; mọi preset khác đều đặt lại cả hai cờ về `false`.
- `seed` chỉ được lưu trong trạng thái, không được dùng trong `accel`, `reset` hay `compute_basins`; quỹ đạo và bản đồ lưu vực hoàn toàn tất định.
- Bản đồ lưu vực chỉ tính lại trong `reset()` (khi `show_basins` đang bật) hoặc khi bật `show_basins` lúc `basins.len() != 432`. Nếu đang bật lưu vực rồi kéo thay đổi `magnet_strength`, `magnet_radius`, `damping` hay `gravity_pull`, bản đồ cũ vẫn được giữ nguyên cho tới lần reset kế tiếp; ngoài ra `compute_basins` dùng Euler bán ẩn 90 bước với `t = 0` nên không phản ánh chế độ `driven` và độ phân giải chỉ là `24 × 18`.
- `gravity_pull` là lực lò xo tuyến tính $-\,k\mathbf{r}$ chứ không phải động học con lắc 3D đầy đủ; lực hút dùng làm mềm $\varepsilon^2 = 0{,}015$ và chỉ có tối đa 3 nam châm cố định.
- `pointer` khi nhấp (`Down`) đặt vận tốc về `0` và xóa vệt cũ nhưng không reset `t` hay `steps`; kéo chuột ước lượng vận tốc theo độ dịch chuyển một khung hình nên kết quả ném phụ thuộc tốc độ di chuột.
