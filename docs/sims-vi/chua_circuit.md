# Mạch Chua (`chua_circuit`) — Hỗn loạn

Mạch hỗn loạn tự trị với điốt Chua phi tuyến từng đoạn (piecewise-linear), sinh hấp dẫn hai cuộn xoáy (double-scroll) kinh điển trong không gian pha 3D. Hệ được tích phân bằng RK4 với bước con tối đa `0.005` và chiếu lên màn hình dưới góc nhìn 3D tự xoay chậm.

## 1. Hiện tượng quan sát được trên màn hình

- Một vệt quỹ đạo 3D liên tục quấn quanh hai điểm cân bằng bất ổn định ở hai phía trái/phải của `x`, thỉnh thoảng nhảy đột ngột giữa hai cuộn xoáy tạo thành hấp dẫn dạng "hai cuộn giấy" đối xứng.
- Vệt được chiếu xoay chậm quanh trục đứng (`angle += 0.004 rad/frame`, bắt đầu `0.5 rad`), góc nghiêng cố định `0.55 rad`; đoạn mới ở đầu vệt sáng rõ, đoạn cũ mờ dần (`fade` tăng từ `0.10` đến `0.92`).
- Màu từng đoạn theo tốc độ di chuyển trong không gian pha (chuẩn hóa với ngưỡng `0.45`): chậm → xanh lam, trung bình → cam đồng, nhanh → vàng kem; nền bảng màu mặc định là `copper`.
- Góc trên bên phải có **khung chiếu phẳng `(x, y)`** (khung viền xám mờ) để thấy hình chiếu 2D của cùng vệt và vị trí hiện tại, kèm khung phóng theo từng preset.
- Điểm đầu hiện tại là một chấm tròn vàng kem (`[1.0, 0.92, 0.65]`) ở cả hình chiếu 3D lẫn khung nhỏ.
- Nhấn chuột (hoặc kéo giữ chuột) vào màn hình sẽ đẩy trạng thái pha `(x, y, z)` sang vị trí mới, làm quỹ đạo chuyển nhánh khác; nhấn chuột còn xóa vệt cũ và bắt đầu vệt mới từ điểm vừa đẩy.

## 2. Cơ chế vật lý / toán học (theo code)

Hệ phương trình vi phân tự trị 3 chiều từ `META.equation`:

```
x' = α(y − x − f(x)),   y' = x − y + z,   z' = −βy
f(x) = m1·x + ½(m0 − m1)(|x + 1| − |x − 1|)
```

- `f(x)` mô tả đặc tuyến của **điốt Chua từng đoạn**: tuyến tính với độ dốc `m1` khi `|x| ≤ 1` và độ dốc `m0` khi `|x| > 1` (vì `|x+1| − |x−1|` bằng `2x` khi `|x| ≤ 1`, `2` khi `x > 1`, `−2` khi `x < −1`).
- `deriv(x, y, z)` tính đúng 3 đạo hàm trên; `rk4(h)` thực hiện 4 lần đánh giá đạo hàm để cập nhật `(x, y, z)`.
- Mỗi khung hình `step(dt)` tính tổng thời gian mô phỏng `total = clamp(dt · time_scale · 3.0, 0, 0.5)`, chia thành `n = max(ceil(total / 0.005), 1)` bước con đều nhau `h = total / n`, chạy `n` lần `rk4(h)`. Ở `dt = 1/60 s`, `time_scale = 1`: `total = 0.05`, `n = 10`, `h = 0.005`. Bước `h` luôn `≤ 0.005`; tăng `time_scale` chỉ tăng số bước con mỗi frame (tối đa `n = 100` khi `total` chạm trần `0.5`).
- Sau mỗi bước RK4, cả `x, y, z` bị kẹp cứng vào `[−20, 20]` để chống tràn số.
- Mỗi frame đẩy một điểm `(x, y, z)` vào `trail`, cắt bớt phần cũ nếu vượt `trail_length`. Đổi `alpha`, `beta`, `m0`, `m1` (qua thanh trượt) giữ nguyên trạng thái hiện tại nhưng **xóa vệt** và bắt đầu vệt mới từ điểm hiện tại; đổi preset gọi `reset()` (nạp lại tham số, trạng thái đầu, xóa vệt, `steps = 0`, `angle = 0.5`).
- Tương tác chuột (`pointer`): `nx = (x − w/2)/w`, `ny = (y − h/2)/h`; nhấn (`Down`, `k = 1`) cộng `Δx = 2k·nx`, `Δy = −1.5k·ny`, `Δz = 2k·(nx − ny)`, kéo (`Move` khi giữ chuột, `k = 0.2`) cộng cùng công thức nhưng nhỏ hơn 5 lần, sau đó kẹp `[−20, 20]`.
- Phép chiếu 3D: xoay quanh trục đứng bởi `angle`, nghiêng trục `y` bởi `cos/sin(0.55)`, hệ số tỉ lệ `sc = min(w,h)·0.36 / extent` với `extent = 22.0` cho preset `periodic` và `4.8` cho các preset còn lại. Khung nhỏ `(x, y)` dùng `extent` riêng: `periodic (8.5, 5.0)`, `funnel (2.5, 0.8)`, còn lại `(3.2, 1.2)`.

## 3. Bảng điều khiển & Cấu hình mẫu

### Khóa điều khiển

| Khóa | Nhãn UI (VI) | Kiểu | Miền giá trị / bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `alpha` | Tham số α | range | `5.0` – `20.0`, bước `0.1` | `15.6` | Hệ số khuếch đại `α` của nhánh `x'`; đổi giá trị sẽ xóa vệt |
| `beta` | Tham số β | range | `10.0` – `40.0`, bước `0.5` | `28.0` | Hệ số hồi tiếp `β` của nhánh `z'`; đổi giá trị sẽ xóa vệt |
| `m0` | Độ dốc m0 của điốt Chua | range | `−2.0` – `−0.2`, bước `0.05` | `−1.143` | Độ dốc ngoài miền `|x| > 1` của `f(x)`; đổi giá trị sẽ xóa vệt |
| `m1` | Độ dốc m1 của điốt Chua | range | `−1.0` – `−0.01`, bước `0.02` | `−0.714` | Độ dốc trong miền `|x| ≤ 1` của `f(x)`; đổi giá trị sẽ xóa vệt |
| `time_scale` | Tốc độ thời gian | range | `0.1` – `3.0`, bước `0.1` | `1.0` | Nhân vào `dt` để tính `total`; tăng số bước con mỗi frame, không xóa vệt |
| `trail_length` | Độ dài vệt quỹ đạo | range | `50` – `2000`, bước `50` | `800` | Số điểm 3D tối đa trong vệt (kẹp trong `[50, 2000]`) |
| `seed` | Hạt giống | range | `1` – `9999`, bước `1` | `1337` | Lưu và kẹp `≥ 1`; hiện không tham gia phương trình hay trạng thái đầu (hệ hoàn toàn tất định theo preset) |

### Cấu hình mẫu (preset)

| Preset ID | Tên hiển thị (VI) | `alpha` | `beta` | `m0` | `m1` | Trạng thái đầu `(x, y, z)` | Đặc trưng |
|---|---|---|---|---|---|---|---|
| `double_scroll` | Hai cuộn xoáy | `15.6` | `28.0` | `−1.143` | `−0.714` | `(0.1, 0.0, 0.0)` | Mặc định — hấp dẫn hai cuộn xoáy kinh điển, nhảy qua lại hai phía |
| `single_scroll` | Một cuộn xoáy | `10.5` | `14.87` | `−1.27` | `−0.68` | `(0.1, 0.0, 0.0)` | Bộ tham số kinh điển của Chua cho một cuộn đơn ổn định quanh một phía |
| `periodic` | Quỹ đạo tuần hoàn | `12.0` | `20.0` | `−1.0` | `−0.5` | `(0.87, −2.28, −16.42)` | Quỹ đạo đóng lặp lại gần điểm đầu; khung chiếu mở rộng `extent = 22` vì `|z|` lớn |
| `funnel` | Phễu hấp dẫn | `15.6` | `36.0` | `−1.143` | `−0.714` | `(0.1, 0.0, 0.0)` | Tăng `β` lên `36` tạo hấp dẫn dạng phễu; khung nhỏ phóng theo `(2.5, 0.8)` |
| `chaos_2` | Hỗn loạn thay thế | `14.0` | `24.0` | `−1.2` | `−0.6` | `(0.1, 0.0, 0.0)` | Tổ hợp tham số trung gian cho hấp dẫn hỗn loạn khác dáng |

Mọi preset khi áp dụng đều gọi `reset()`: đặt lại tham số, trạng thái đầu, `steps = 0`, `angle = 0.5`, xóa vệt và thêm điểm đầu. Kiểm thử trong code xác nhận `double_scroll` đi qua cả hai phía (`x < −1` và `x > 1` trong 600 frame), `periodic` quay lại gần điểm đầu (khoảng cách `< 0.25`), và cả 5 preset render hữu hạn.

## 4. Chỉ số đo lường (metrics) và cách đọc

- **x** *(chỉ số chính)*, **y**, **z**: trạng thái pha tức thời (3 chữ số thập phân). Dấu và độ lớn của `x` cho biết đang ở cuộn trái (`x < −1`), cuộn phải (`x > 1`) hay vùng chuyển tiếp giữa hai cuộn.
- **Speed**: độ lớn vectơ pha `√(x'² + y'² + z'²)` tại trạng thái hiện tại (3 chữ số thập phân). Tăng vọt khi quỹ đạo nhảy giữa hai cuộn hoặc văng ra xa, nhỏ khi quấn chậm quanh lõi cuộn.
- **Steps**: số frame đã chạy kể từ lần `reset()` gần nhất (không đếm theo bước RK4 con). Dùng để ước lượng độ dài thời gian quan sát.

## 5. Thí nghiệm gợi ý

1. **So sánh các chế độ động lực**: lần lượt chọn `double_scroll`, `single_scroll`, `funnel`, `chaos_2`, giữ `time_scale = 1.0`, `trail_length = 800` (thử tăng lên `2000` để thấy cấu trúc hấp dẫn rõ hơn). Quan sát dáng vệt 3D, khung `(x, y)` góc trên phải và biên độ `x` hiển thị. *Câu hỏi*: Sự khác biệt giữa hai cuộn, một cuộn và phễu đến từ việc `m0/m1` đổi độ dốc điốt hay từ `β` thay đổi điểm cân bằng?
2. **Quỹ đạo tuần hoàn và ảnh hưởng của nhiễu chuột**: chọn `periodic` (`alpha = 12.0, beta = 20.0, m0 = −1.0, m1 = −0.5`, đầu tại `(0.87, −2.28, −16.42)`), để chạy vài trăm frame với `trail_length = 2000`. Quan sát vệt khép kín lặp lại và giá trị `Speed` lặp chu kỳ; sau đó nhấn chuột nhẹ vào màn hình để đẩy trạng thái pha. *Câu hỏi*: Sau cú đẩy, quỹ đạo quay lại vòng tuần hoàn cũ hay rơi sang chế độ hỗn loạn (nhờ theo dõi `x` và `Speed`)?
3. **Nhạy cảm với tham số và tốc độ thời gian**: trên `double_scroll`, kéo `beta` từ `28.0` lên `36.0` theo từng nấc `0.5`, mỗi lần chú ý vệt bị xóa và tái dựng từ điểm hiện tại; thử tăng `time_scale` lên `3.0` rồi giảm còn `0.1` để so sánh tốc độ tích lũy `Steps` và độ mịn của vệt. *Câu hỏi*: Vì sao cùng một thời gian quan sát nhưng `time_scale` lớn tạo vệt thưa điểm hơn trên mỗi đơn vị thời gian mô phỏng, và cần `trail_length` bao nhiêu để thấy trọn hai cuộn?

## 6. Hạn chế của mô hình

- Chỉ theo dõi một quỹ đạo đơn từ trạng thái đầu cố định; không có bước khởi động (warmup), không tính số Lyapunov, giản đồ phân nhánh hay phổ tần số.
- `seed` không ảnh hưởng đến động lực; mọi preset bắt đầu từ trạng thái cố định trong code.
- Tích phân RK4 bước cố định với `h ≤ 0.005` và kẹp cứng `[−20, 20]`: tham số cực đoan có thể làm quỹ đạo chạm biên kẹp, sai lệch so với nghiệm liên tục, hoặc biến thành điểm bất động/quỹ đạo tuần hoàn ngoài ý muốn.
- Phép chiếu 3D trực giao, không có z-buffer che khuất nên các nhánh khác độ sâu có thể trông giao nhau trên màn hình; màu theo độ dài đoạn vệt mỗi frame nên phụ thuộc `time_scale`/`dt` chứ không phải tốc độ tức thời.
- Khung chiếu `(x, y)` và hệ số phóng đại chỉ chọn theo tên preset (`periodic`, `funnel`, mặc định), không tự co giãn khi người dùng đổi tham số; đổi tham số qua thanh trượt xóa vệt cũ dù trạng thái `(x, y, z)` vẫn giữ nguyên.
- Mô hình trừu tượng hóa bằng 3 ODE; không mô phỏng linh kiện mạch thật (điện trở, tụ, cuộn cảm, điện áp nút) hay nhiễu nhiệt của điốt Chua.
