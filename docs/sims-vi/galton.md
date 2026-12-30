# Bàn Galton & Monte Carlo (`galton`)

- **Mã mô phỏng:** `galton`
- **Danh mục:** Thống kê (`Statistical`)
- **Bảng màu mặc định:** `copper`
- **Phương trình hiển thị trong META:**
  `B(k) = C(n,k) p^k (1-p)^(n-k),  N(x) ~ exp(-(x-np)^2 / 2np(1-p))`

## 1. Hiện tượng quan sát được trên màn hình

Mô phỏng gồm ba chế độ độc lập chọn qua khóa `mode`:

- **Bàn Galton (`galton`):** Các viên bi màu đồng rơi từ trên xuống qua lưới chốt tam giác gồm `rows` hàng. Mỗi lần chạm chốt, bi lệch ngẫu nhiên sang trái hoặc sang phải rồi rơi vào một trong `rows + 1` cột thu gom phía dưới. Qua thời gian, các cột đồng tạo thành dạng chuông đối xứng (hoặc lệch phải khi tăng `bias`), đè lên một đường cong chuẩn màu lam nhạt (khi bật `show_curve`).
- **Monte Carlo tính Pi (`monte_carlo_pi`):** Các chấm điểm ngẫu nhiên được rải đều trong hình vuông `[-1, 1]²` có nội tiếp đường tròn đơn vị. Điểm nằm trong đường tròn hiện màu lam nhạt, điểm ngoài hiện màu đồng. Khi giữ chuột trong chế độ này, con trỏ bơm thêm một cụm 40 điểm ngẫu nhiên quanh vị trí nhấn.
- **Bước nhảy ngẫu nhiên 2D (`random_walk`):** 8 hạt màu đồng xuất phát gần tâm và bước đều theo hướng ngẫu nhiên, để lại vệt quỹ đạo màu lam nhạt trên hệ trục tọa độ.

## 2. Cơ chế vật lý và toán học

### Bàn Galton

Mỗi viên bi thực hiện `n = rows` phép thử Bernoulli độc lập với xác suất lệch phải `p = bias` và lệch trái `1 - p`. Sau `n` hàng, số lần lệch phải `k ∈ [0, n]` tuân theo phân bố nhị thức:

`B(k) = C(n, k) p^k (1 - p)^(n - k)`

Trong code (`step_galton`):
- Mỗi khung hình sinh thêm bi theo bộ đếm tích lũy `balls_per_frame × clamp(dt × 60, 0, 3)` (tối đa 64 bi/lần, tối đa 600 bi đang bay cùng lúc).
- Bi rơi với tốc độ `fall = 10.0 × speed × dt` hàng mỗi bước.
- Mỗi khi `y >= row`, code rút số ngẫu nhiên `u = rng.next_f64()`: nếu `u < bias` thì `k += 1` và tọa độ ngang tăng `+0.5`, ngược lại giảm `-0.5`. Tọa độ cuối của bi là `k - rows/2`; khi chạm hàng cuối (`y >= rows`), bi được cộng vào `bins[k]` và `landed += 1`.
- Đường cong chuẩn lý thuyết vẽ theo xấp xỉ Gauss liên tục với `p = bias.clamp(0.01, 0.99)`, kỳ vọng `μ = rows × p`, độ lệch chuẩn `σ = √(rows × p × (1 - p))`, mật độ `N(x) = exp(-0.5 × ((x - μ)/σ)²) / (σ × √(2π))`; giá trị kỳ vọng theo cột là `landed × N(k, μ, σ)` tại 81 điểm mẫu liên tục trên khoảng `[-0.5, rows + 0.5]`.

### Monte Carlo tính Pi

Mỗi bước sinh `n = clamp(round(balls_per_frame × 4 × max(dt × 60, 0.5)), 1, 160)` điểm `(x, y)` phân bố đều trên `[-1, 1]²`. Điểm được tính là nằm trong đường tròn nếu `x² + y² ≤ 1`. Diện tích hình tròn đơn vị là `π`, diện tích hình vuông ngoại tiếp là `4`, nên ước lượng:

`π ≈ 4 × mc_inside / mc_total`

Bộ đệm hiển thị giữ tối đa 1300–2600 điểm gần nhất, còn bộ đếm `mc_total` và `mc_inside` vẫn tích lũy liên tục.

### Bước nhảy ngẫu nhiên 2D

8 hạt xuất phát tại các vị trí ngẫu nhiên trong `[-0.1, 0.1]²`. Mỗi bước, mỗi hạt lặp `clamp(round(balls_per_frame × 0.25 × max(dt × 60, 1.0)), 1, 16)` lần bước đi với góc ngẫu nhiên `a ∈ [0, 2π)` và bước dài cố định `0.035`:

`(x, y) → (x + 0.035·cos a, y + 0.035·sin a)`

Tọa độ bị kẹp trong `[-1.15, 1.15]²`; quỹ đạo lưu tối đa 3200 đoạn gần nhất.

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển

| Khóa | Tên hiển thị (VI) | Kiểu | Miền giá trị | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `rows` | Số hàng chốt | Range | `4..16` (bước `1`) | `10` | Số hàng chốt của bàn Galton; đổi giá trị sẽ đặt lại trạng thái |
| `balls_per_frame` | Bi mỗi khung hình | Range | `1..24` (bước `1`) | `6` | Tốc độ sinh bi ở chế độ Galton, số điểm/bước ở Monte Carlo, số bước/hạt ở Random Walk |
| `bias` | Thiên vị sang phải | Range | `0.0..1.0` (bước `0.01`) | `0.5` | Xác suất `p` lệch sang phải tại mỗi chốt (không tự đặt lại trạng thái) |
| `speed` | Tốc độ rơi | Range | `0.25..3.0` (bước `0.05`) | `1.0` | Hệ số tốc độ rơi của bi ở chế độ Galton |
| `show_curve` | Hiện đường cong chuẩn | Toggle | `true` / `false` | `true` | Bật/tắt vẽ đường cong chuẩn lý thuyết ở chế độ Galton |
| `mode` | Chế độ | Select | `galton`, `monte_carlo_pi`, `random_walk` | `galton` | Chọn chế độ mô phỏng; đổi chế độ sẽ đặt lại trạng thái |
| `seed` | Hạt giống | Range | `1..99999` (bước `1`) | `1337` | Hạt giống bộ sinh số ngẫu nhiên; đổi giá trị sẽ đặt lại trạng thái |
| `reset` | Reset | Button | — | — | Đặt lại toàn bộ bộ đếm và trạng thái theo hạt giống hiện tại |

### Cấu hình mẫu (Presets)

| Preset ID | Tên hiển thị (VI) | Chế độ | `rows` | `balls_per_frame` | `bias` | `speed` | `show_curve` |
|---|---|---|---:|---:|---:|---:|---|
| `fair` | Bàn Galton cân bằng | `galton` | 10 | 6 | 0.50 | 1.0 | `true` |
| `biased` | Bàn lệch phải | `galton` | 10 | 6 | 0.68 | 1.0 | `true` |
| `wide` | Bàn rộng nhiều hàng | `galton` | 16 | 12 | 0.50 | 1.5 | `true` |
| `gaussian` | Khớp phân bố Gauss | `galton` | 14 | 10 | 0.50 | 1.0 | `true` |
| `monte_carlo_pi` | Monte Carlo ước lượng Pi | `monte_carlo_pi` | 10 | 12 | 0.50 | 1.0 | `false` |

Lưu ý: Không có preset riêng cho `random_walk`; chế độ này được chọn trực tiếp qua `mode`. Áp dụng preset không thay đổi `seed`.

## 4. Chỉ số đo lường (Metrics) và cách đọc

### Chế độ `galton` (chỉ số chính: `mean_bin`)

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| **Balls Landed** | `landed` | Tổng số bi đã rơi vào khay; càng lớn biểu đồ càng mượt |
| **Mean Bin** | `Σ k·bins[k] / landed` (khi `landed = 0` trả về `rows/2`) | Vị trí cột trung bình; lý thuyết tiến tới `rows × bias` |
| **Std Dev** | `√(Σ (k - mean)²·bins[k] / landed)` | Độ rộng phân bố thực nghiệm; lý thuyết là `√(rows·p·(1 - p))` |
| **Max Bin** | `max(bins)` | Số bi nhiều nhất trong một cột, dùng chuẩn hóa chiều cao biểu đồ |
| **Chi² Error** | `chi2 / df` so với xấp xỉ Gauss tại các cột có kỳ vọng `e > 0.5` | Đo độ lệch chuẩn hóa giữa biểu đồ thực nghiệm và đường cong chuẩn (đã chia bậc tự do `df`); càng nhỏ càng khớp |

### Chế độ `monte_carlo_pi` (chỉ số chính: `pi_estimate`)

| Chỉ số | Công thức | Cách đọc |
|---|---|---|
| **Pi Estimate** | `4 × mc_inside / mc_total` | Ước lượng `π` hiện tại, tiến gần `3.14159` khi mẫu tăng |
| **Abs Error** | `|Pi Estimate - π|` | Sai số tuyệt đối; giảm dần theo bậc `O(1/√N)` |
| **Points Inside** | `mc_inside` | Số điểm rơi vào đường tròn |
| **Total Points** | `mc_total` | Tổng số điểm đã lấy mẫu (bao gồm cả điểm bơm bằng chuột) |

### Chế độ `random_walk` (chỉ số chính: `mean_radius`)

| Chỉ số | Công thức | Cách đọc |
|---|---|---|
| **Walkers** | `walkers.len()` | Số hạt đi bộ (cố định 8) |
| **Total Steps** | `walk_steps` | Tổng số bước đã thực hiện của cả 8 hạt |
| **Mean Radius** | `mean(√(x² + y²))` | Bán kính trung bình từ gốc; tăng theo thời gian cho tới khi bị chặn bởi biên hộp |

## 5. Thí nghiệm gợi ý

### Thí nghiệm 1: Hội tụ về phân bố Gauss theo số hàng
- **Thiết lập:** Chọn preset `gaussian` (`rows = 14`, `bias = 0.5`, `show_curve = true`), quan sát khoảng 15–30 giây để `Balls Landed` đạt vài nghìn bi. Sau đó thử `rows = 4` rồi `rows = 16` (preset `wide`).
- **Quan sát:** Với `rows = 14`, `Mean Bin` dao động quanh `7.00`, `Std Dev` tiến gần `√(14 × 0.25) ≈ 1.87`, và biểu đồ ngày càng bám sát đường cong chuẩn khi `Balls Landed` lớn. Với `rows = 4`, cột thô hơn nhiều và `Chi² Error` phản ánh độ lệch đáng kể giữa phân bố rời rạc và đường cong liên tục.
- **Câu hỏi:** Vì sao khi số hàng `n` tăng, biểu đồ nhị thức có dạng chuông ngày càng rõ?

### Thí nghiệm 2: Ảnh hưởng của thiên vị `bias` lên đỉnh và độ rộng
- **Thiết lập:** So sánh preset `fair` (`bias = 0.5`) và `biased` (`bias = 0.68`, `rows = 10`). Sau đó giữ nguyên trạng thái và kéo `bias` lên `1.0` rồi về `0.0`.
- **Quan sát:** Ở `biased`, `Mean Bin` hội tụ về `10 × 0.68 = 6.80` và đường cong dịch sang phải; `Std Dev` lý thuyết `√(10 × 0.68 × 0.32) ≈ 1.48` nhỏ hơn ở `fair` (`√(2.5) ≈ 1.58`). Khi đặt `bias = 1.0`, toàn bộ bi rơi vào cột 10 nhưng đường cong chuẩn (dùng `p` kẹp `0.99`) vẫn trải rộng và lệch hẳn khỏi biểu đồ.
- **Câu hỏi:** Vì sao `Std Dev` đạt giá trị lớn nhất tại `bias = 0.5`, và vì sao đường cong Gauss không còn mô tả đúng ở hai biên `bias = 0` hoặc `1`?

### Thí nghiệm 3: Monte Carlo tính Pi và bước nhảy ngẫu nhiên 2D
- **Thiết lập:** Chọn preset `monte_carlo_pi`, tăng `balls_per_frame` lên `24`, nhấn giữ chuột vài lần để bơm thêm điểm. Sau đó đổi `mode` sang `random_walk` và tăng `balls_per_frame`.
- **Quan sát:** Ở `monte_carlo_pi`, tỉ lệ chấm lam nhạt (trong đường tròn) hội tụ về `π/4 ≈ 78.54%`, `Pi Estimate` tiến gần `3.14159` và `Abs Error` giảm dần dù có dao động ngẫu nhiên. Ở `random_walk`, `Total Steps` tăng nhanh theo `balls_per_frame`, `Mean Radius` tăng xấp xỉ tỉ lệ với `√số_bước` ban đầu rồi bão hòa gần biên `±1.15`.
- **Câu hỏi:** Vì sao sai số Monte Carlo giảm chậm dần theo `1/√N`, và điều gì làm `Mean Radius` ngừng tăng khi chạy đủ lâu?

## 6. Hạn chế của mô hình

- **Không mô phỏng va chạm vật lý ở bàn Galton:** Bi không tương tác với nhau (chỉ giới hạn tối đa 600 bi cùng lúc), mỗi chốt chỉ là phép thử Bernoulli độc lập; quỹ đạo được nội suy tuyến tính giữa hai chốt với tốc độ rơi đều thay vì tích phân động lực va chạm.
- **Đường cong chuẩn và `Chi² Error` là xấp xỉ Gauss:** Cả đường vẽ lẫn `chi_square` đều dùng `normal_pdf` tại `p = bias.clamp(0.01, 0.99)` thay vì xác suất nhị thức chính xác `C(n, k) p^k (1 - p)^(n - k)`, và bỏ qua các cột có kỳ vọng `≤ 0.5`; do đó `Chi² Error` chỉ là chỉ số đối chiếu gần đúng.
- **Đặt lại trạng thái ngầm:** Đổi `rows`, `mode`, `seed` hoặc nhấn `reset` xóa toàn bộ dữ liệu tích lũy, còn đổi `bias` hoặc `balls_per_frame` thì không xóa nên biểu đồ hiện tại có thể là hỗn hợp từ các thiên vị khác nhau nếu không reset thủ công.
- **Giới hạn bộ đệm hiển thị:** Monte Carlo chỉ vẽ tối đa 2600 điểm gần nhất trong khi bộ đếm tích lũy toàn bộ; Random Walk chỉ lưu 3200 đoạn quỹ đạo gần nhất và kẹp vị trí trong `[-1.15, 1.15]²` khiến `Mean Radius` bão hòa thay vì mở rộng vô hạn.
