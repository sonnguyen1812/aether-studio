# Kết tụ giới hạn khuếch tán (Diffusion-Limited Aggregation — DLA)

**Danh mục:** Tăng trưởng (`Growth`) · **Mã mô phỏng:** `dla` · **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Từ một ô hạt giống ở giữa lưới (tô màu vàng ấm `RGB(255, 210, 90)`), các hạt đi bộ ngẫu nhiên (chấm xanh lam nhạt `RGB(120, 220, 255)`) lang thang trên lưới và dính lại khi chạm vào cụm đang lớn. Tùy chế độ tăng trưởng, màn hình cho thấy các hình thái khác nhau:

- **DLA hướng tâm (`radial`)**: cụm phân dạng tỏa tròn với nhiều nhánh mảnh, kẽ hở lớn; các đầu nhánh vươn ra ngoài hút hạt nhanh hơn vùng lõm bên trong.
- **DLA dạng cây (`tree`)**: cấu trúc giống cành cây mảnh, mỗi ô mới nhận một mã nhánh riêng nên khi xem `id` hiện các dải màu rực rỡ.
- **Tăng trưởng Eden (`eden`)**: cụm đặc gần tròn, bề mặt gồ ghề nhẹ, không có nhánh thưa.
- **Thấm ô ngẫu nhiên (`percolation`)**: các đám ô lấm tấm kết tụ quanh hạt giống trong bán kính cục bộ, phát triển theo từng ô kề cận.
- **DLA có định hướng (`directed`)**: hạt sinh ra từ biên trên/dưới và bị thiên lệch bước về phía hạt giống, cho cụm dày và thẳng hơn.

Có thể nhấp chuột trái để dời hạt giống đến ô được chọn (tự reset), hoặc kéo giữ chuột trái để tự tô thêm ô vào cụm.

## 2. Cơ chế vật lý / toán học theo mã nguồn

Mô hình mô tả kết tụ giới hạn khuếch tán trên lưới vuông 2D (kích thước tối thiểu `64 × 64`), xuất phát từ 1 ô hạt giống tại tâm `(width/2, height/2)` với `stuck = 1`, `frame = 1`. Phương trình trong `META`:

```text
N(R) ~ R^Df,  walker sticks with probability p on 4-neighbor contact
```

Trong đó `N(R)` là số ô đã kết tụ trong bán kính `R`, `Df` là số chiều fractal, `p` là xác suất dính trên mỗi lần tiếp xúc 4 lân cận. Mỗi bước khung hình (`step`) tăng `frame` lên 1 và thực hiện theo chế độ:

- **Đi bộ ngẫu nhiên (`radial`, `tree`, `directed`)**: duy trì đúng `walkers_per_frame` hạt đang hoạt động. Hạt mới sinh cách tâm một bán kính `R_cluster × k + 2.0 + U(0, 3.5)` với góc đều `U(0, 2π)` (`k = 0.85` cho `radial`, `0.75` cho `tree`); riêng `directed` sinh ngẫu nhiên theo trục `x` ở biên trên hoặc biên dưới (mỗi biên xác suất 50%). Mỗi khung hình, mỗi hạt thực hiện tối đa 4 bước con:
  - `radial`/`tree`: bước ngẫu nhiên đều 1 trong 4 ô kề (`±x`, `±y`); ra khỏi lưới thì hạt bị thay bằng hạt mới (`escaped`).
  - `directed`: với xác suất `0.45` bước dọc về phía hạt giống (`ty`), xác suất tiếp theo `0.35` (tổng `< 0.80`) bước ngang về phía hạt giống (`tx`), còn lại `0.20` bước ngẫu nhiên 4 hướng; chạm biên thì kẹp vào trong lưới thay vì thoát.
  - Khi ô đích đã bị chiếm hoặc ô hiện tại có lân cận 4 phía đã chiếm, hạt dính với xác suất `p_stick = stick_probability` (riêng `tree` nhân thêm `0.85`). Khi dính, ô mới kế thừa mã lân cận (`parent_id`); ở `tree`, mỗi ô dính được cấp mã nhánh mới (`new_branch = true`, `u8` cuộn vòng tránh 0).
- **Tăng trưởng Eden (`eden`)**: không có hạt bước. Mỗi khung hình lặp `walkers_per_frame` lần: chọn ngẫu nhiên 1 ô đã chiếm trong danh sách `occ_list`, chọn ngẫu nhiên 1 trong 4 ô kề; nếu ô đó trống và trong lưới thì chiếm với xác suất `stick_probability` (kế thừa mã ô cha).
- **Thấm ô ngẫu nhiên (`percolation`)**: mỗi khung hình lặp `walkers_per_frame` lần: lấy ngẫu nhiên đều trong đĩa bán kính `rad = max(R_cluster + 5.0, 7.0)` quanh hạt giống; nếu ô trống, trong lưới và có lân cận 4 phía đã chiếm thì chiếm với xác suất `stick_probability`.

Mỗi khi một ô được chiếm (`occupy`), mã `occupied[idx]`, thời điểm sinh `birth[idx] = frame` được ghi lại, `stuck` tăng 1 và bán kính cụm `r2_max` cập nhật theo khoảng cách bình phương lớn nhất từ hạt giống.

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển

| Khóa | Nhãn | Kiểu | Miền giá trị | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `mode` | Chế độ tăng trưởng | chọn | `radial`, `tree`, `eden`, `percolation`, `directed` | `radial` | Thuật toán tăng trưởng (đổi chế độ sẽ xóa danh sách hạt đang bước) |
| `walkers_per_frame` | Số hạt bước mỗi khung hình | khoảng | 1 – 64 (bước 1) | 12 | Số hạt đi bộ ở `radial`/`tree`/`directed`; số lần thử bồi mỗi khung hình ở `eden`/`percolation` |
| `stick_probability` | Xác suất dính | khoảng | 0.05 – 1.0 (bước 0.01) | 0.6 | Xác suất dính `p` khi tiếp xúc 4 lân cận (`tree` hiệu dụng `0.85p`) |
| `view` | Chế độ hiển thị | chọn | `time`, `density`, `id` | `time` | `time`: thời điểm sinh (`birth`); `density`: tổng ô chiếm trong cửa sổ 5×5; `id`: mã cụm/nhánh (`occupied`) |
| `seed` | Hạt giống ngẫu nhiên | khoảng | 1 – 9999 (bước 1) | 1337 | Khởi tạo lại bộ sinh số ngẫu nhiên (`Rng`) |
| `clear` | Xóa cụm | nút bấm | — | — | Đặt lại lưới về 1 ô hạt giống ở giữa, `stuck = 1` |

**Tương tác chuột:** nhấp chuột trái (`Down`, nút 1) dời hạt giống tới ô đó và reset; kéo giữ chuột trái (`Move`) tô thêm ô trống với mã `1`; nhả chuột dừng tô.

### Cấu hình mẫu (`PRESETS`)

Mọi preset giữ nguyên giá trị `seed` hiện tại, đặt hạt giống về chính giữa lưới và gọi `reset()`:

| ID preset | Tên hiển thị | `mode` | `walkers_per_frame` | `stick_probability` | `view` |
|---|---|---|---|---|---|
| `dla_radial` | DLA hướng tâm | `radial` | 12 | 0.6 | `time` |
| `dla_tree` | DLA dạng cây | `tree` | 10 | 0.5 | `id` |
| `eden_growth` | Tăng trưởng Eden | `eden` | 24 | 0.85 | `time` |
| `percolation` | Thấm ngẫu nhiên | `percolation` | 32 | 0.7 | `density` |
| `directed_dla` | DLA có định hướng | `directed` | 16 | 0.6 | `time` |

## 4. Chỉ số đo lường và cách đọc

- **Mode**: tên chế độ tăng trưởng hiện tại (ví dụ `DLA Radial`).
- **Particles Stuck** (chỉ số chính): tổng số ô đã kết tụ `stuck` (kể cả ô hạt giống).
- **Cluster Radius**: `sqrt(r2_max)` tính bằng pixel (`px`), là khoảng cách lớn nhất từ hạt giống tới một ô đã chiếm.
- **Fractal Dimension**: ước lượng `Df ≈ ln(stuck) / ln(Cluster Radius)`, kẹp trong `[0.5, 2.0]`; trả về `1.0` nếu `stuck < 4` hoặc bán kính `< 1.5`. Giá trị tiến gần ~1.7 ở DLA 2D lý tưởng, thấp hơn rõ rệt ở `directed`, gần ~2.0 khi cụm đặc như `eden`.
- **Active Walkers**: số hạt đang bước trong khung hình; chỉ khác 0 ở `radial`, `tree`, `directed`; luôn bằng `0` ở `eden` và `percolation`.

## 5. Thí nghiệm gợi ý

1. **Đo số chiều fractal của DLA hướng tâm**: chọn preset `dla_radial` (`view = time`), tăng `walkers_per_frame` lên 32–64 và quan sát `Particles Stuck`, `Cluster Radius`, `Fractal Dimension` theo thời gian. Câu hỏi: vì sao `Df` dao động quanh 1.5–1.8 thay vì hằng số chính xác, và cửa sổ thời gian sinh (`time`) cho thấy các nhánh nào hình thành trước?
2. **So sánh xác suất dính thấp và cao**: giữ `mode = radial`, đặt `stick_probability = 0.05` rồi so với `1.0` (và thử `view = density`). Quan sát mức độ thưa đặc, kẽ hở và tốc độ tăng `Particles Stuck`. Câu hỏi: khi `p` rất nhỏ, hạt dễ xuyên sâu vào khe cụm hay dính ngay ở mặt ngoài?
3. **Đối chiếu các chế độ tăng trưởng**: lần lượt chạy `dla_tree` (`view = id`), `eden_growth` và `directed_dla` với cùng `seed = 1337` và `walkers_per_frame = 24`. Quan sát cấu trúc nhánh, màu mã nhánh và giá trị `Fractal Dimension`, `Active Walkers`. Câu hỏi: thiên lệch bước đi về tâm ở `directed` làm thay đổi độ mịn của biên so với `radial` như thế nào?

## 6. Hạn chế mô hình

- Bước đi ngẫu nhiên chỉ trên lưới vuông 4 lân cận rời rạc, không phải Brownian liên tục; hiệu ứng bất đẳng hướng lưới (lattice anisotropy) có thể xuất hiện rõ ở cụm lớn.
- `Fractal Dimension` chỉ là tỉ số log đơn bán kính `ln(N)/ln(R)` bị kẹp `[0.5, 2.0]`, không phải hồi quy đa thang đo chuẩn; khi cụm còn nhỏ hoặc chạm biên lưới, chỉ số này sai lệch mạnh.
- Hạt sinh ra trên vòng tròn bao quanh bán kính cụm (không từ nguồn vô hạn ở xa), và giới hạn `walkers_per_frame ≤ 64` cùng biên lưới hữu hạn ảnh hưởng đến hình thái khi cụm tiến sát mép.
- Chế độ `tree` dùng hệ số nhân `0.85` cho xác suất dính và gán mã nhánh mới cho từng ô, mang tính minh họa trực quan hơn là mô hình vật lý riêng.
- Tương tác kéo chuột tô ô thủ công tạo cụm tùy ý không qua quá trình khuếch tán, nên số liệu đo sau khi vẽ tay không còn phản ánh thuần DLA.
