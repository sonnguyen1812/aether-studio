# Khám phá Fractal (`fractal`)

- **Danh mục**: Fractal
- **Mô tả ngắn**: Khám phá Mandelbrot, Julia, Burning Ship, Newton, Tricorn, Celtic, Phoenix và Multibrot với tô màu thời gian thoát mượt.
- **Phương trình (META)**: `z_{n+1} = z_n^2 + c`
- **Bảng màu mặc định**: `copper`

## 1. Hiện tượng quan sát được trên màn hình

- **Mandelbrot (`mandelbrot`)**: Hình "bọ hung" màu đồng trên nền tối: thân chính bên trái, vòng tròn lớn ở tâm, các nhánh phụ nhỏ dần bám dọc trục thực. Phần nội thất không thoát được tô tối (giá trị màu `0.0`, đầu tối của bảng `copper`), còn vùng ngoài phát sáng thành các dải đồng tâm uốn lượn theo thời gian thoát.
- **Julia (`julia`)**: Đối xứng hai bên tùy hằng số `c`; với `c ≈ -0,7269 + 0,1889i` xuất hiện các xoắn ốc và nhánh cây mảnh.
- **Burning Ship (`burning_ship`)**: Hình giống con tàu chiến bị lật, tập trung ở góc phần tư âm của mặt phẳng phức do phép lấy trị tuyệt đối từng thành phần.
- **Newton (`newton`)**: Ba lưu vực hội tụ mang ba sắc độ khác nhau (`0.18`, `0.48`, `0.78` trong thang `[0, 1]`), mỗi lưu vực có các vân đồng tâm nhấp nhô theo số bước hội tụ; biên giữa ba lưu vực là các cánh hoa fractal.
- **Tricorn, Celtic, Phoenix, Multibrot**: Các biến thể làm đổi đối xứng và số cánh; Multibrot bậc 3 cho hình ba thùy đối xứng bậc 3, bậc 4–6 tăng số cánh.
- **Tương tác chuột**: Kéo chuột trái để dịch khung nhìn (tâm đi ngược chiều kéo, kẹp trong `[-2,5, 1,5] × [-1,5, 1,5]`); cuộn chuột phóng to `×1.18` hoặc thu nhỏ `×0.85` quanh tâm khung nhìn, kẹp `0,2x – 200x`.

## 2. Cơ chế vật lý / toán học

Mỗi điểm ảnh ứng với một số phức $c = c_r + i c_i$ trên cửa sổ nhìn. Với kích thước nội bộ `(rw, rh)` (rộng tối đa `MAX_W = 360`, giữ tỷ lệ khung hình):

$$h_{\text{half}} = \frac{1.5}{\text{zoom}}, \quad w_{\text{half}} = h_{\text{half}}\cdot\frac{rw}{rh}, \quad c_r = \text{center\_x} - w_{\text{half}} + (p_x + 0.5)\Delta x,\ c_i = \text{center\_y} - h_{\text{half}} + (p_y + 0.5)\Delta y$$

Thuật toán lặp `escape(cr, ci)` cho đến khi $|z|^2 > 4$ (bán kính thoát 2) hoặc hết `max_iter` vòng. Điểm không thoát được coi là **nội thất** và gán giá trị màu `0.0`. Các biến thể trong code:

- **Mandelbrot**: $z_0 = 0$, $c$ = điểm ảnh, $z_{n+1} = z_n^2 + c$.
- **Julia**: $z_0 = c$ (điểm ảnh), hằng số cố định $c = \text{julia\_cx} + i\,\text{julia\_cy}$, $z_{n+1} = z_n^2 + c$.
- **Burning Ship**: $z_{n+1} = (|{\rm Re}\,z_n| + i|{\rm Im}\,z_n|)^2 + c$.
- **Tricorn**: $z_{n+1} = \overline{z_n}^2 + c = ({\rm Re}^2 - {\rm Im}^2 + c_r) + i(-2\,{\rm Re}\,{\rm Im} + c_i)$.
- **Celtic**: ${\rm Re}' = |{\rm Re}^2 - {\rm Im}^2| + c_r$, ${\rm Im}' = 2\,{\rm Re}\,{\rm Im} + c_i$.
- **Phoenix**: $z_{n+1} = z_n^2 + c + p\,z_{n-1}$ với $p = \text{julia\_c}$ và $z_{-1} = 0$.
- **Multibrot**: $z_{n+1} = z_n^{p} + c$, $p = \text{exponent}$ nguyên `2..6` (với `p = 2` rơi vào nhánh mặc định $z^2 + c$).
- **Newton**: Tìm nghiệm của $z^3 - 1 = 0$ bằng $z_{n+1} = z_n - \dfrac{z_n^3 - 1}{3 z_n^2}$; dừng khi bình phương bước nhảy $< 10^{-14}$ (hoặc bỏ qua nếu mẫu $|3z^2|^2 < 10^{-12}$). Phân lưu vực theo góc $\theta = \operatorname{atan2}({\rm Im}\,z, {\rm Re}\,z)$: $|\theta| < 1 \to$ lưu vực `0`, $\theta > 0 \to$ lưu vực `1`, còn lại $\to$ lưu vực `2` (ba căn bậc ba của 1).

**Làm mượt và tô màu**:

- Thời gian thoát mượt: $\mu = \max\left(0,\ i + 1 - \dfrac{\ln(\ln|z| / \ln b)}{\ln b}\right)$ với $b = \ln p$ cho Multibrot ($p > 2$), ngược lại $b = \ln 2$.
- Tô màu thường: `phase = 0.12·μ + 2π·palette_shift`, $t = \tfrac12 + \tfrac12\,[0.65\sin(\text{phase}) + 0.35\sin(\text{phase}/2 + 0.02\mu)]$, kẹp `[0, 1]` rồi ánh xạ qua bảng màu.
- Tô màu Newton: `(base + 0.10·(0.5 + 0.5·cos(0.25·it)) + palette_shift) mod 1` với `base` là `0.18 / 0.48 / 0.78` theo lưu vực; điểm không hội tụ trả về `0.0`.
- **Không tiến hóa theo thời gian** (`step()` rỗng): toàn bộ trường màu chỉ tính lại khi cờ `dirty` bật (đổi tham số, kéo, cuộn, đổi kích thước); kết quả phóng gần nhất (nearest-neighbor) từ lưới nội bộ lên màn hình.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn giao diện | Ý nghĩa | Miền / tùy chọn | Mặc định |
|---|---|---|---|---|
| `fractal` | Loại Fractal | Chọn họ fractal | `mandelbrot`, `julia`, `burning_ship`, `newton`, `tricorn`, `celtic`, `phoenix`, `multibrot` | `mandelbrot` |
| `max_iter` | Số lần lặp tối đa | Số vòng lặp tối đa mỗi điểm trước khi xếp vào nội thất | `16 – 512` (bước `8`) | `160` |
| `zoom` | Thu phóng | Hệ số phóng to (chiều cao khung nhìn $= 3/\text{zoom}$) | `0.2 – 200` (bước `0.1`) | `1.0` |
| `center_x` | Tâm phần thực Re | Hoành độ tâm khung nhìn | `-2.5 – 1.5` (bước `0.001`) | `-0.5` |
| `center_y` | Tâm phần ảo Im | Tung độ tâm khung nhìn | `-1.5 – 1.5` (bước `0.001`) | `0.0` |
| `julia_cx` | Hằng số Julia c Re | Phần thực của $c$ (dùng cho Julia và hệ số $p$ của Phoenix) | `-2.0 – 2.0` (bước `0.005`) | `-0.7269` |
| `julia_cy` | Hằng số Julia c Im | Phần ảo của $c$ (dùng cho Julia và Phoenix) | `-2.0 – 2.0` (bước `0.005`) | `0.1889` |
| `exponent` | Bậc Multibrot | Số mũ $p$ của $z^p + c$ (làm tròn nguyên) | `2 – 6` (bước `1`) | `2` |
| `palette_shift` | Dịch bảng màu | Dịch pha màu, quay vòng trên thang màu | `0.0 – 1.0` (bước `0.01`) | `0.0` |

**Cấu hình mẫu (`apply_preset`)** — mọi preset gọi `reset()` về nền `mandelbrot`, `max_iter = 160`, `zoom = 1.0`, tâm `(-0.5, 0.0)`, `julia_c = (-0.7269, 0.1889)`, `exponent = 2`, `palette_shift = 0` rồi ghi đè:

- `mandelbrot_seashore` — **Bờ biển Mandelbrot**: giữ nguyên nền mặc định (Mandelbrot toàn cảnh).
- `seahorse_valley` — **Thung lũng cá ngựa**: Mandelbrot, `max_iter = 280`, tâm `(-0.745, 0.11)`, `zoom = 25.0`.
- `julia_spiral` — **Xoắn ốc Julia**: `julia`, `max_iter = 200`, `julia_c = (-0.7269, 0.1889)`, `zoom = 1.2` (tâm vẫn `(-0.5, 0.0)` theo nền `reset`).
- `burning_ship` — **Burning Ship**: `burning_ship`, `max_iter = 180`, tâm `(-0.5, -0.5)`, `zoom = 1.2`.
- `newton` — **Newton**: `newton`, `max_iter = 64`, tâm `(0.0, 0.0)`, `zoom = 1.1`.
- `tricorn` — **Tricorn**: `tricorn`, `max_iter = 200`, tâm `(0.0, 0.0)`, `zoom = 1.2`, `palette_shift = 0.15`.
- `multibrot_cubic` — **Multibrot bậc ba**: `multibrot`, `exponent = 3`, `max_iter = 180`, tâm `(0.0, 0.0)`, `zoom = 1.2`, `palette_shift = 0.5`.

Ngoài danh sách preset trên UI, code còn định nghĩa hai nhánh `apply_preset`: `celtic` (`celtic`, `max_iter = 200`, tâm `(-0.5, 0.0)`, `zoom = 1.2`, `palette_shift = 0.25`) và `phoenix` (`phoenix`, `max_iter = 220`, tâm `(0.0, 0.0)`, `zoom = 1.2`, `julia_c = (-0.5, 0.0)`, `palette_shift = 0.35`).

## 4. Chỉ số đo lường và cách đọc

Chỉ số chính (`primary_metric`) là **`Mean Escape`**:

- **`Fractal`**: tên họ đang chạy (`Mandelbrot`, `Julia`, `Burning Ship`, `Newton`, `Tricorn`, `Celtic`, `Phoenix`, `Multibrot`).
- **`Max Iter`**: số vòng lặp tối đa hiện tại.
- **`Zoom`**: hệ số phóng to, 2 chữ số thập phân kèm `x`.
- **`Center`**: tọa độ tâm khung nhìn `(Re, Im)` với 4 chữ số thập phân.
- **`Interior`**: phần trăm điểm ảnh nội bộ (trên lưới tối đa 360 px ngang) không thoát khỏi $|z| > 2$ (với Newton: không hội tụ trong `max_iter`). Đọc nhanh: tăng khi khung nhìn nằm sâu trong tập hoặc khi `max_iter` quá thấp; giảm khi phóng to ra vùng ngoài hoặc tăng `max_iter`.
- **`Mean Escape`**: trung bình số vòng lặp của các điểm **có thoát** (hoặc hội tụ với Newton), 1 chữ số thập phân; điểm nội thất không được tính vào trung bình. Giá trị nhỏ ở vùng ngoài xa (thoát trong vài bước), tăng dần khi tiến sát biên fractal; nếu tăng `max_iter` mà `Mean Escape` tăng và `Interior` giảm thì đó là các điểm biên trước đây bị đếm nhầm thành nội thất.

## 5. Thí nghiệm gợi ý

1. **Độ sâu vòng lặp và biên fractal**: chọn `seahorse_valley` (`zoom = 25`, `max_iter = 280`, tâm `(-0.745, 0.11)`). Hạ `max_iter` xuống `32` rồi tăng lên `512`. Quan sát `Interior` và `Mean Escape`: vì sao tăng số lần lặp lại làm một phần "nội thất" biến thành vùng ngoài có dải màu mịn? (Gợi ý: điểm sát biên cần rất nhiều bước mới vượt ngưỡng $|z| = 2$.)
2. **Julia là lát cắt của Mandelbrot**: chọn `julia_spiral` (`julia_c = (-0.7269, 0.1889)`), sau đó thử `julia_c = (0.0, 0.0)` (vòng tròn đơn vị), `(-1.0, 0.0)` (cây gai) và `(-0.8, 0.156)`. Quan sát hình dạng liên thông hay đứt đoạn và đối chiếu với việc điểm `c` đó nằm trong hay ngoài tập Mandelbrot; thử đổi `palette_shift` để thấy màu chỉ là ánh xạ thẩm mỹ.
3. **Newton và Multibrot**: chọn `newton` (`max_iter = 64`, tâm `(0, 0)`, `zoom = 1.1`) — giảm `max_iter` còn `16` để thấy biên ba lưu vực thô đi, tăng lên `256` để lộ các cánh hoa nhỏ hơn. Sau đó chọn `multibrot_cubic` và tăng `exponent` từ `3` lên `4`, `5`, `6`: số thùy đối xứng thay đổi thế nào, và vì sao `palette_shift = 0.5` giúp nhìn rõ các dải màu?

## 6. Hạn chế mô hình

- Mô hình tĩnh, không có tiến hóa thời gian; mọi thay đổi tham số tính lại toàn bộ lưới đồng bộ nên chậm khi `zoom` sâu kèm `max_iter` lớn.
- Độ phân giải nội bộ giới hạn ở 360 px chiều ngang và phóng gần nhất lên màn hình, nên chi tiết bị vỡ hạt khi phóng to; `zoom` kẹp `[0.2, 200]`, tâm kẹp `[-2.5, 1.5] × [-1.5, 1.5]`.
- Cuộn chuột phóng quanh tâm khung nhìn chứ không quanh vị trí con trỏ (tọa độ con trỏ không được dùng trong xử lý `Wheel`).
- Newton chỉ giải $z^3 - 1 = 0$ cố định; công thức làm mượt dùng $\ln 2$ cho mọi họ trừ Multibrot bậc $> 2$ (gần đúng cho Phoenix), và màu sắc mang tính thẩm mỹ chứ không phải đại lượng vật lý định lượng.
