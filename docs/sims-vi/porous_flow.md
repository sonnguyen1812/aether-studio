# Dòng Darcy Trong Môi Trường Xốp (`porous_flow`)

**Danh mục:** Chất lưu — **Phương trình:** `div(K grad p) = 0,  v = -(K/mu) grad p` — **Colormap mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Trên lưới 64 × 64 ô, chất lỏng chảy từ biên trái sang biên phải qua một môi trường xốp có độ thấm thay đổi. Ở chế độ mặc định **Thuốc nhuộm + Vận tốc**, các vệt nhuộm bơm vào cạnh trái bị kéo trôi uốn lượn quanh những vùng độ thấm thấp, tách thành những dải nhanh trong vùng thấm tốt và để lại các "bóng tối" đứng yên phía sau vật cản. Chuyển sang **Áp suất** thấy trường áp giảm tuyến tính/gấp khúc từ trái sang phải; **Độ thấm** hiển thị bản đồ độ thấm theo thang log; **Tốc độ** cho thấy các đường dòng nhanh nhất tập trung ở khe dẫn hay kênh thấm cao.

Tương tác chuột: **chuột trái** vẽ thêm thuốc nhuộm (bán kính ~√5 ô), **chuột phải** tô thêm vách chắn độ thấm thấp hoặc mở lại vùng thấm. Vì áp suất được giải lại mỗi bước, mọi thay đổi vách chắn có hiệu lực tức thì lên toàn bộ đường dòng.

## 2. Cơ chế vật lý / toán học

- **Mô hình:** dòng Darcy 2D gần dừng, bỏ qua quán tính. Phương trình liên tục cho dòng không nén là `div(K grad p) = 0`; vận tốc Darcy `v = -(K/μ) grad p` với `K` là độ thấm cục bộ và `μ` là độ nhớt.
- **Lưới và biên:** lưới `N = 64`, 4096 ô. Biên trái `p = flow_rate`, biên phải `p = 0` (Dirichlet); biên trên/dưới không thông lượng (bỏ qua lân cận ngoài lưới).
- **Giải áp suất:** mỗi bước chạy 24 vòng lặp Gauss–Seidel có giãn SOR (hệ số 1,6). Hệ số dẫn truyền giữa hai ô kề dùng trung bình điều hòa `f = 2·K_c·K_n / (K_c + K_n + 1e-9)`, nhờ đó mặt tiếp xúc giữa vùng thấm cao và gần chặn không bị "rò" phi vật lý. Trường `p` khởi tạo tuyến tính `p = flow_rate·(1 - x/63)`.
- **Vận tốc:** hiệu trung tâm hai phía `vx = -(K·0.5·N/μ)·(p_r - p_l)`, `vy = -(K·0.5·N/μ)·(p_u - p_d)`. Vùng thấm lớn hoặc áp suất biên lớn cho tốc độ cao; độ nhớt cao làm chậm mọi nơi theo tỉ lệ `1/μ`.
- **Thuốc nhuộm:** bơm đều vào cột trái (`dye += dye_rate·d·8`), kéo trôi bằng sơ đồ bán Lagrange với nội suy song tuyến tính tại vị trí ngược dòng `x - vx·d, y - vy·d`. Bước dịch chuyển `d = clamp(dt_frame·60, 0.1, 2.0) · dt · time_scale · 4`. Nồng độ nhuộm được kẹp trong `[0, 4]`.
- **Chế độ hiển thị:** áp suất ánh xạ `[0, max(1, flow_rate)]`; độ thấm ánh xạ `ln(max(K, 1e-3))·0.25 + 0.5` vào `[0, 1]`; tốc độ và thuốc nhuộm tự động chuẩn hóa theo giá trị lớn nhất trên màn hình (thuốc nhuộm cộng thêm `0.15·(|vx| + |vy|)`).
- **Tham số nhân độ thấm:** `permeability` nhân toàn bộ bản đồ nền: `K = base · permeability`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|
| `permeability` | Hệ số nhân độ thấm toàn cục (`K = base·permeability`) | 0,1 – 5,0 (bước 0,05) | 1,0 |
| `viscosity` | Độ nhớt `μ` trong `v = -(K/μ)∇p` | 0,2 – 5,0 (bước 0,05) | 1,0 |
| `flow_rate` | Áp suất biên trái `p_in`; cũng quyết định thang màu áp suất | 0,1 – 3,0 (bước 0,05) | 1,0 |
| `dye_rate` | Tốc độ bơm thuốc nhuộm từ cột trái | 0,0 – 2,0 (bước 0,05) | 0,6 |
| `dt` | Bước thời gian mô phỏng (nhân với hệ số khung hình) | 0,005 – 0,08 (bước 0,005) | 0,02 |
| `time_scale` | Hệ số tốc độ thời gian | 0,1 – 4,0 (bước 0,1) | 1,0 |
| `view_mode` | Chế độ hiển thị: `pressure`, `permeability`, `dye`, `velocity` | chọn 1 trong 4 | `dye` |
| `seed` | Hạt giống cho trường ngẫu nhiên (chỉ dựng lại khi đang ở preset `random_field`) | 1 – 9999 (bước 1) | 1337 |

**Preset:**

- `layered` — **Phân lớp:** các dải ngang dày 8 hàng xen kẽ `K = [0,25; 1,2; 0,5; 2,2]`, dòng chảy ưu tiên chạy trong dải thấm cao.
- `channel` — **Kênh dẫn:** kênh giữa `|y - 32| < 5` có `K = 3,0`, nền `K = 0,25`, rải các ô chặn thưa `((x+y) % 19 == 0)` với `K = 0,05`.
- `obstacle` — **Vật cản:** nền `K = 1,0` với bốn vật cản tròn `K = 0,01` tại `(20, 20, r = 8)`, `(40, 42, r = 10)`, `(28, 48, r = 6)`, `(46, 18, r = 7)`.
- `random_field` — **Trường ngẫu nhiên:** khối 8 × 8 ô được băm từ `seed`, `K = 0,15 + 2·h²` (từ 0,15 đến 2,15), tạo mạng thấm dị hướng không đều.
- `injection` — **Bơm phun:** lõi tròn bán kính 10 tại tâm `(32, 32)` có `K = 2,5`, vùng ngoài `K = 0,6`.

## 4. Chỉ số đo lường và cách đọc

- **Flow Rate (`q_flow`)** — tổng `vx` dọc theo cột giữa `x = 32` (đại diện thông lượng qua thiết diện đứng). Tăng khi `permeability` hoặc `flow_rate` tăng, giảm khi `viscosity` tăng. Đây là chỉ số chính (primary metric).
- **Pressure Drop (`dp`)** — chênh áp trung bình giữa cột `x = 1` và `x = 62`; phản ánh tổng trở lực của môi trường xốp. Với `K` đồng nhất, `dp` phụ thuộc chủ yếu vào `flow_rate`.
- **Mean Speed (`mean_speed`)** — độ lớn vận tốc trung bình trên toàn bộ 4096 ô; hữu ích để so sánh trước/sau khi vẽ vách chắn.
- **Dye Mass (`dye_mass`)** — tổng nồng độ nhuộm trên lưới; tăng khi bơm nhuộm, giảm thoát ra biên phải hoặc bị kẹp ở 4. Khi `dye_rate = 0`, đại lượng này đo mức bảo toàn khối lượng.
- **Steps** — số bước mô phỏng đã thực hiện.

## 5. Thí nghiệm gợi ý

1. **Ảnh hưởng của độ thấm và độ nhớt (preset `layered`):** giữ `flow_rate = 1,0`, ghi lại `Flow Rate` ở `permeability = 0,5` và `permeability = 2,0`; sau đó tăng `viscosity` từ 0,2 lên 5,0. Quan sát dòng nhuộm đổi tốc độ thế nào và hỏi: thông lượng có tỉ lệ thuận với `K/μ` không, hay bị bão hòa do 24 vòng lặp chưa hội tụ ở độ tương phản `K` lớn?
2. **Vật cản và vùng chết (preset `obstacle`):** chạy với `dye_rate = 0,6`, `flow_rate = 1,5` trong chế độ **Thuốc nhuộm + Vận tốc** rồi chuyển sang **Áp suất**. Quan sát đường dòng tách quanh bốn hình tròn và các túi nhuộm kẹt lại; dùng chuột phải tô thêm một vách ngang giữa lưới và theo dõi `Flow Rate` tụt mạnh ra sao.
3. **Dị hướng ngẫu nhiên (preset `random_field`):** so sánh `seed = 1`, `seed = 42`, `seed = 1337` với `view_mode = Permeability` rồi `Dye + Velocity`; giữ `flow_rate = 1,0`. Quan sát các đường ưu tiên hình thành trong mạng khối 8 × 8 và hỏi: thông lượng tổng phụ thuộc vào hạt giống nhiều đến mức nào?

## 6. Hạn chế mô hình

Lưới cố định 64 × 64 nên không phân giải được chi tiết dưới một ô; bộ giải chỉ chạy 24 vòng SOR mỗi bước nên chưa hội tụ hoàn toàn khi độ tương phản độ thấm hoặc `permeability` lớn. Mô hình Darcy bỏ qua quán tính, trọng lực và tính nén; thuốc nhuộm là chất thụ động không khuếch tán, chỉ bị khuếch tán số do sơ đồ bán Lagrange; độ thấm không biến đổi theo thời gian (không có bít lỗ hay hòa tan). Hai biên trên/dưới là không thông lượng nên không mô phỏng được dòng chảy hở theo phương đứng.
