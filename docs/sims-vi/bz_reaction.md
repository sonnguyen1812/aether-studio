# Phản Ứng Belousov–Zhabotinsky (`bz_reaction`)

Mô phỏng môi trường phản ứng–khuếch tán dễ kích thích theo mô hình **Oregonator** hai biến trên lưới `128×128` có điều kiện biên tuần hoàn, tái hiện sóng chất hoạt hóa tự xúc tác, vệt trơ và sóng xoắn ốc quay trong phản ứng Belousov–Zhabotinsky (nhóm Hóa học, bảng màu mặc định `fire`).

## 1. Hiện tượng quan sát được trên màn hình

- **Ngọn sóng sáng đỏ–cam** lan tỏa khắp lưới khi nồng độ chất hoạt hóa `u` tăng vọt, để lại **vệt trơ tối** phía sau nơi chất ức chế `v` còn cao nên đầu sóng không thể quay ngược lại ngay.
- **Sóng xoắn ốc** xuất hiện khi đầu sóng bị đứt gãy hoặc có vùng trơ lệch pha: đầu sóng cuộn quanh lõi và quay đều.
- **Sóng mục tiêu** là các vòng tròn đồng tâm phát ra từ một vùng kích thích cục bộ rồi loang ra toàn lưới (và chồng lấp lại qua biên tuần hoàn).
- **Tương tác chuột**: nhấn hoặc kéo chuột trái để gieo vùng hoạt hóa (`u = 1.0`), nhấn/kéo chuột phải để phủ chất ức chế (`v = 0.8`) chặn hoặc bẻ gãy sóng đang chạy. Cả hai dùng cọ vuông `3×3` ô lưới theo tọa độ chuẩn hóa, bọc vòng qua biên.
- **Chế độ hiển thị** cho phép xem tổng hợp cả hai trường (`both`), hoặc tách riêng `u` và `v` để đối chiếu ngọn sóng với vệt trơ.

## 2. Cơ chế vật lý và toán học theo code

Phương trình trong `META`:

```
∂u/∂t = D_u ∇²u + (1/ε) [u − u² − f v (u − q)/(u + q)]
∂v/∂t = D_v ∇²v + u − v
```

- `u` là **chất hoạt hóa** tự xúc tác (`u − u²`), khuếch tán nhanh hơn; `v` là **chất ức chế**, khuếch tán chậm hơn và hồi phục theo `u − v`.
- Khi `u` thấp, số hạng `−f v (u − q)/(u + q)` ức chế phản ứng; khi `u` vượt ngưỡng, `u` bùng lên theo thang thời gian `ε` và kéo `v` tăng theo, tạo chu kỳ kích thích–trơ điển hình.
- `f` (tham số `feed_rate`) điều khiển tốc độ bơm; `ε` (`epsilon`) là thang thời gian của động học nhanh; `q` (`q_param`) là hằng số Oregonator. Tăng `f` hoặc giảm `ε` làm môi trường dễ tự dao động và kích thích hơn.
- **Rời rạc hóa**: mỗi lần gọi `step(dt)` chia khoảng thời gian `total = dt · time_scale · 4.0` thành 4 bước con Euler hiện với `h = min(total / 4, 0.08)`. Toán tử Laplace dùng mẫu 5 điểm trên lưới tuần hoàn: `f(x−1,y) + f(x+1,y) + f(x,y−1) + f(x,y+1) − 4 f(x,y)`. Sau mỗi bước con, `u` và `v` được kẹp trong `[0.0, 4.0]`; trong tính toán, `ε` có sàn `0.001` và `q` có sàn `0.0001`.
- **Hiển thị**: lưới `128×128` được lấy mẫu gần nhất lên kích thước màn hình. Giá trị đưa vào `write_field` với khoảng `[0.0, 1.6]`: chế độ `u` dùng `clamp(u, 0, 2)`, `v` dùng `clamp(v, 0, 2)`, còn `both` dùng `clamp(u + 0.6 v, 0, 2.5)`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn (code / giao diện vi) | Ý nghĩa | Miền giá trị (bước) | Mặc định |
|---|---|---|---|---|
| `feed_rate` | Feed Rate ε / Tốc độ bơm f | Tham số bơm `f` trong số hạng phản ứng | `0.02–0.20` (`0.005`) | `0.08` |
| `epsilon` | Time Scale ε / Thang thời gian ε | Hệ số thang thời gian `ε` của động học hoạt hóa | `0.005–0.08` (`0.005`) | `0.02` |
| `q_param` | Oregonator q / Hằng số Oregonator q | Hằng số `q` trong ngưỡng `(u−q)/(u+q)` | `0.0005–0.01` (`0.0005`) | `0.002` |
| `diff_u` | Diffusion u / Khuếch tán u | Hệ số khuếch tán `D_u` của chất hoạt hóa | `0.05–0.5` (`0.01`) | `0.2` |
| `diff_v` | Diffusion v / Khuếch tán v | Hệ số khuếch tán `D_v` của chất ức chế | `0.0–0.2` (`0.01`) | `0.08` |
| `time_scale` | Time Scale / Tốc độ thời gian | Nhân tốc độ mô phỏng mỗi bước | `0.1–3.0` (`0.1`) | `1.0` |
| `view_mode` | View Mode / Chế độ hiển thị | `both` (Cả hai trường), `u` (Chất hoạt hóa u), `v` (Chất ức chế v) | lựa chọn | `both` |
| `seed` | Seed / Hạt giống | Hạt giống RNG khởi tạo (đổi giá trị sẽ reset mô phỏng) | `1.0–9999.0` (`1.0`) | `1337.0` |

### Cấu hình mẫu (preset)

| ID | Tên tiếng Việt | Khởi tạo ban đầu trong code |
|---|---|---|
| `spiral_wave` | Sóng xoắn ốc | Đoạn thẳng `u = 1` ở hai hàng giữa lệch trái (`x < 64`, `y = 64, 63`) cạnh một vùng trơ `v = clamp(0.6 − 0.004 d, 0.1, 0.8)` ở góc trên phải (`x ≥ 64, 64 ≤ y < 92`). |
| `target_waves` | Sóng mục tiêu | Đĩa tròn `u = 1` bán kính 6 tâm `(64, 64)`, lan ra thành các vòng sóng đồng tâm. |
| `turbulence` | Nhiễu loạn | Gán ngẫu nhiên theo `seed`: `u ∈ [0, 1)`, `v ∈ [0, 0.5)` trên toàn lưới, sinh nhiều đợt sóng và xoắn ốc hỗn loạn. |
| `broken_wave` | Sóng đứt gãy | Nền `v` biến thiên tuyến tính theo `y` (`0` đến `≈ 0.25`) và đầu sóng ngang `u = 1` tại `y = 64` có hai khe hở tại `x ∈ [40, 52)` và `x ∈ [76, 88)`. |
| `pacemaker` | Điểm tạo nhịp | Một ô duy nhất tại tâm `(64, 64)` có `u = 1`, `v = 0`, phát sóng tròn từ điểm kích thích đơn lẻ. |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Cách tính trong code | Cách đọc |
|---|---|---|
| `Excited Fraction` | Tỷ lệ ô có `u > 0.5` trên `128×128` (định dạng 3 chữ số thập phân; cũng là chỉ số chính `primary_metric`) | Diện tích lưới đang bị kích thích; dao động tuần hoàn khi có sóng đều, tăng vọt khi gieo kích thích hoặc khi môi trường rơi vào trạng thái hỗn loạn. |
| `Mean Inhibitor` | Trung bình `v` toàn lưới (3 chữ số thập phân) | Mức ức chế nền; tăng sau đợt sóng lớn thì môi trường trơ hơn, khó lan sóng ngay. |
| `Wave Speed` | Ước lượng làm trơn mũ (`0.8·cũ + 0.2·mới`) từ `sqrt(D_u / ε)` ghi nhận mỗi khi ô chuyển từ `u < 0.5` lên `u ≥ 0.5` trong 4 bước con | Tốc độ tương đối của mặt sóng; tăng khi tăng `diff_u` hoặc giảm `epsilon`, bằng `0.00` nếu chưa có ô nào vượt ngưỡng kích thích. |
| `Steps` | Số lần gọi `step` đã thực hiện (mỗi bước gồm 4 bước con) | Đếm thời gian mô phỏng theo số khung cập nhật. |

## 5. Thí nghiệm gợi ý

1. **Đo phụ thuộc tốc độ sóng vào khuếch tán và thang thời gian**: chọn preset `spiral_wave` với tham số mặc định, quan sát `Wave Speed` và hình thái sóng xoắn ốc. Sau đó tăng `diff_u` lên `0.35` hoặc `0.5`, rồi giảm `epsilon` về `0.01`. Câu hỏi: `Wave Speed` và `Excited Fraction` biến đổi ra sao, và bước sóng xoắn ốc bị nén hay giãn?
2. **Điểm tạo nhịp và chặn sóng bằng chuột**: chọn preset `pacemaker`, để sóng tròn lan rộng, rồi nhấn giữ chuột phải phủ một dải `v = 0.8` cắt ngang đường lan của sóng; sau đó nhấn chuột trái gieo một `u = 1.0` mới ở phía sau dải chặn. Quan sát `Excited Fraction` và `Mean Inhibitor` khi chuyển `view_mode` giữa `both`, `u` và `v`. Câu hỏi: vì sao vùng bị phủ chất ức chế chặn được đầu sóng đang tới, và phải chờ môi trường hồi phục bao lâu mới kích thích lại được?
3. **Từ sóng đứt gãy đến nhiễu loạn theo bơm `f` và hạt giống**: chọn preset `broken_wave`, chạy với `feed_rate = 0.08` để xem hai khe hở cuộn thành hai xoắn ốc; sau đó chuyển sang preset `turbulence`, tăng `feed_rate` lên `0.14–0.18` hoặc đổi `seed` (`42`, `777`) và theo dõi `Excited Fraction`. Câu hỏi: khi tăng `f`, môi trường dễ tự dao động hơn hay chết dần thành trạng thái trơ đồng nhất?

## 6. Hạn chế mô hình

- Đây là mô hình Oregonator hai biến giản lược trên lưới cố định `128×128` với Laplace 5 điểm và biên tuần hoàn, không mô tả đầy đủ các bước trung gian của phản ứng BZ thực hay hình học bình chứa.
- Tích phân dùng 4 bước Euler hiện mỗi khung (`h ≤ 0.08`) và kẹp biến trong `[0.0, 4.0]`; khi tăng mạnh `diff_u`, giảm mạnh `epsilon` hoặc tăng `time_scale`, sai số rời rạc hóa và hiệu ứng kẹp có thể làm biến dạng tốc độ và hình dạng sóng.
- `Wave Speed` là giá trị ước lượng theo công thức `sqrt(D_u / ε)` mỗi khi có ô vượt ngưỡng `0.5`, không phải phép đo trực tiếp vận tốc truyền đầu sóng trên lưới.
- `seed` chỉ ảnh hưởng đến khởi tạo của preset `turbulence`; bốn preset còn lại có cấu hình ban đầu tất định.
