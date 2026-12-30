# Ống sốc Euler 1D (`shock_tube`)

- **Danh mục:** Chất lưu
- **Mô tả ngắn:** Phương trình Euler nén được 1D `(ρ, ρu, E)` với thông lượng hữu hạn thể tích HLL và chia bước con CFL; hiển thị biểu đồ không–thời gian (kymograph) mật độ ở 2/3 trên và biên dạng mật độ tức thời ở 1/3 dưới (bảng màu mặc định `copper`).

## 1. Hiện tượng quan sát được trên màn hình

- **Biểu đồ không–thời gian (2/3 trên):** lưu 192 hàng mật độ gần nhất; trục ngang là vị trí `x ∈ [0, 1]` trên 256 ô lưới, trục dọc từ trên xuống là thời gian tiến hóa. Từ vách ngăn ban đầu ở giữa (`x = 0.5`), trạng thái trái và phải tách thành ba cấu trúc điển hình:
  - **Sóng giãn nở (rarefaction):** quạt mật độ giảm dần lan sang trái với tốc độ không đều, vệt màu chuyển sắc mượt.
  - **Mặt tiếp xúc (contact discontinuity):** vạch sắc gián đoạn mật độ ở giữa, di chuyển chậm hơn sóng xung kích.
  - **Sóng xung kích (shock):** mặt gián đoạn dốc đứng nhất lan nhanh sang phải, phía sau là vùng nén mật độ và áp suất cao.
- **Biên dạng mật độ (1/3 dưới):** cột mật độ `ρ(x)` hiện tại của 256 ô, chuẩn hóa theo đỉnh `peak = max(max_rho × 1.05, 0.5)` và tô bằng bảng màu `copper`.
- **Tương tác chuột:** nhấn (giữ và kéo) chuột trái để bơm xung áp suất Gauss (`σ = 6` ô, biên độ khi nhấn `0.5 × max(max_p, 1.0)`, khi kéo `0.25 × max(max_p, 1.0)`) vào vị trí `x` tương ứng; xung nén này ngay lập tức tạo thêm sóng lan tỏa trên kymograph.

## 2. Cơ chế vật lý và toán học

### Phương trình điều khiển
Từ `META.equation`, hệ phương trình Euler nén được 1 chiều ở dạng bảo toàn:
```
∂U/∂t + ∂F(U)/∂x = 0
U = [ρ, ρu, E]
F(U) = [ρu, ρu² + p, u(E + p)]
p = (γ - 1)(E - ρu²/2)
```
Trong đó `ρ` là mật độ, `u = (ρu)/ρ` là vận tốc, `E` là mật độ năng lượng toàn phần, `p` là áp suất và `γ` là hệ số nhiệt dung. Tốc độ âm thanh cục bộ là `c = sqrt(γ p / ρ)`.

### Trạng thái ban đầu và lưới
- Miền tính toán dài `L = 1.0`, chia đều `N = 256` ô hữu hạn thể tích (`Δx = 1/256`).
- `i < 128`: `(ρ, p) = (left_rho, left_p)`; `i ≥ 128`: `(ρ, p) = (right_rho, right_p)`; vận tốc ban đầu `u = 0`, năng lượng `E = p / (γ - 1)`.
- Điều kiện biên dùng ô bóng sao chép (zero-gradient): `li = clamp(i - 1, 0, N - 1)`, `ri = clamp(i, 0, N - 1)` tại `N + 1` mặt tiếp giáp.

### Thông lượng HLL và tích phân số
- Tại mỗi mặt tiếp giáp giữa ô trái `(L)` và ô phải `(R)`, tính tốc độ sóng `s_L = min(u_L - c_L, u_R - c_R)` và `s_R = max(u_L + c_L, u_R + c_R)`.
- Thông lượng HLL:
  - Nếu `s_L ≥ 0`: dùng `F_L`; nếu `s_R ≤ 0`: dùng `F_R`.
  - Ngược lại: `F_HLL = (s_R F_L - s_L F_R + s_L s_R (U_R - U_L)) / (s_R - s_L)`.
- Cập nhật hữu hạn thể tích: `U_i^{n+1} = U_i^n - (h/Δx)(F_{i+1} - F_i)`, kẹp dương `ρ ≥ 10⁻⁸` và `E ≥ (ρu)²/(2ρ) + 10⁻⁸` để bảo toàn tính dương của mật độ và áp suất.
- Mỗi lần gọi `step(dt)` chạy `n_sub = clamp(round(dt × 60 × time_scale), 1, 8)` vòng ngoài. Mỗi vòng tính tốc độ cực đại `v_max = max(|u| + c)`, giới hạn CFL `h_cfl = 0.4 Δx / v_max`, chọn `h = min(dt, h_cfl)`, chia thành `n = clamp(ceil(dt / h), 1, 16)` bước con đều nhau `hs = dt / n` rồi cộng `time += dt`. Sau mỗi `step`, ghi một hàng mật độ vào lịch sử 192 hàng và cập nhật chỉ số.

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển (`CONTROLS`)
| Khóa | Nhãn tiếng Việt | Ý nghĩa | Miền giá trị (bước) | Mặc định | Reset khi đổi |
|---|---|---|---|---|---|
| `left_rho` | Mật độ bên trái | Mật độ `ρ_L` nửa trái | 0.05 – 10.0 (0.05) | 1.0 | Có |
| `left_p` | Áp suất bên trái | Áp suất `p_L` nửa trái | 0.01 – 100.0 (0.5) | 1.0 | Có |
| `right_rho` | Mật độ bên phải | Mật độ `ρ_R` nửa phải | 0.05 – 10.0 (0.05) | 0.125 | Có |
| `right_p` | Áp suất bên phải | Áp suất `p_R` nửa phải | 0.01 – 100.0 (0.1) | 0.1 | Có |
| `gamma` | Hệ số gamma | Tỉ số nhiệt dung `γ` | 1.1 – 1.67 (0.01) | 1.4 | Có |
| `dt` | Bước thời gian | Bước thời gian vật lý mỗi vòng ngoài | 0.0002 – 0.005 (0.0002) | 0.001 | Không |
| `time_scale` | Tốc độ thời gian | Hệ số nhân số vòng tiến hóa mỗi frame | 0.1 – 3.0 (0.1) | 1.0 | Không |
| `seed` | Hạt giống ngẫu nhiên | Hạt giống (lưu trữ, solver tất định không dùng) | 1 – 9999 (1) | 42 | Có |

### Cấu hình mẫu (`PRESETS`)
Mọi preset đặt lại `gamma = 1.4`, `dt = 0.001`, `time_scale = 1.0` và các giá trị nền Sod trước khi áp dụng tham số riêng:
| ID preset | Tên tiếng Việt | Tham số `(left_rho, left_p, right_rho, right_p)` | Đặc trưng |
|---|---|---|---|
| `sod` | Ống sốc Sod | `(1.0, 1.0, 0.125, 0.1)` | Bài toán chuẩn, tỉ số áp suất 10:1; quan sát đủ 3 sóng giãn nở – tiếp xúc – xung kích. |
| `blast_wave` | Sóng nổ | `(1.0, 50.0, 1.0, 0.1)` | Cùng mật độ 2 bên nhưng áp suất trái rất cao (50 so với 0.1), sinh sóng xung kích mạnh. |
| `shu_osher` | Shu-Osher | `(3.857143, 10.33333, 1.0, 1.0)` | Trạng thái trái mật độ và áp suất cao (vận tốc ban đầu vẫn bằng 0 trong mô hình này). |
| `strong_shock` | Sốc mạnh | `(4.0, 100.0, 0.125, 0.01)` | Chênh lệch áp suất 10 000:1 và mật độ 32:1, sóng xung kích rất nhanh và nén mạnh. |
| `contact_discontinuity` | Mặt tiếp xúc | `(5.0, 1.0, 1.0, 1.0)` | Cân bằng áp suất `p = 1.0` hai bên, chỉ có bước nhảy mật độ 5:1 nên chỉ thấy mặt tiếp xúc khuếch tán dần. |

## 4. Chỉ số đo lường (Metrics) và cách đọc

- **Max Density** (`max_rho`): giá trị `ρ` lớn nhất trên 256 ô (cũng là `primary_metric`). Trong bài toán sốc nén, chỉ số này tăng lên sau mặt xung kích và giảm dần khi sóng phản xạ hoặc tắt dần.
- **Max Pressure** (`max_p`): áp suất lớn nhất trên toàn miền. Phản ánh cường độ nén của xung/sóng sốc; tăng tức thời khi nhấp chuột bơm xung áp suất.
- **Shock Speed**: tốc độ ước lượng của mặt sóng xung kích sang phải. Code dò từ phải sang trái trong nửa phải (`i = 254..128`) tìm ô phải nhất có `|ρ_{i+1} - ρ_i| > 0.015 × max_rho`, rồi tính `((i × Δx) - 0.5 L) / time` (kẹp `≥ 0`). Khi sóng chưa vượt ngưỡng hoặc chưa ra khỏi vùng giữa, giá trị có thể bằng `0`.
- **CFL**: số Courant `v_max × hs / Δx` của bước con cuối cùng trong frame (3 chữ số thập phân). Bình thường `≤ 0.4` nhờ chia bước con; nếu tăng `dt` quá lớn khiến `n` chạm trần 16, CFL có thể vượt 0.4.
- **Steps**: tổng số bước con hữu hạn thể tích đã thực hiện kể từ lần reset gần nhất.

## 5. Thí nghiệm gợi ý

1. **So sánh Sod và Sốc mạnh (`strong_shock`):**
   - Chọn lần lượt preset `sod` rồi `strong_shock`, giữ `dt = 0.001`, `time_scale = 1.0`, quan sát trong cùng khoảng thời gian chạy.
   - Quan sát: ở `strong_shock`, vạch xung kích dốc và nghiêng nhiều hơn trên kymograph, `Shock Speed` và `Max Density` lớn hơn rõ rệt; `Steps` tăng nhanh hơn do `v_max` lớn hơn.
   - Câu hỏi: Vì sao với cùng `dt`, `Steps` lại khác nhau giữa hai preset, và vì sao điều kiện CFL cần tự thích ứng theo tốc độ sóng?

2. **Ảnh hưởng của hệ số `gamma` lên tốc độ âm thanh và sóng sốc:**
   - Chọn preset `sod`, giảm `gamma` xuống `1.1` rồi tăng lên `1.67` (mỗi lần đổi sẽ reset mô phỏng).
   - Quan sát: độ dốc vạch sóng xung kích trên kymograph, giá trị `Shock Speed`, `Max Density` và `Max Pressure` thay đổi thế nào.
   - Câu hỏi: Tăng `gamma` làm tăng `c = sqrt(γ p / ρ)` và độ cứng của khí — điều đó ảnh hưởng ra sao đến tốc độ lan truyền của sóng giãn nở và sóng xung kích?

3. **Kiểm chứng mặt tiếp xúc thuần túy và tác động của xung chuột:**
   - Chọn preset `contact_discontinuity` (`left_rho = 5.0`, `right_rho = 1.0`, `left_p = right_p = 1.0`), quan sát kymograph không xuất hiện sóng xung kích hay quạt giãn nở, chỉ có một vệt đứng mờ dần do khuếch tán số.
   - Sau đó nhấn giữ và kéo chuột trái dọc theo miền để bơm xung áp suất và quan sát sự xuất hiện tức thì của các sóng nén mới cùng `Max Pressure`.
   - Câu hỏi: Vì sao chỉ gián đoạn mật độ ở cùng áp suất không sinh sóng lan truyền, và vì sao vệt mặt tiếp xúc lại dày dần lên theo thời gian?

## 6. Hạn chế của mô hình

- Chỉ là Euler 1D không nhớt (bỏ qua độ nhớt, dẫn nhiệt, lực nguồn và hiệu ứng đa chiều); thực tế sóng phẳng 1D là lý tưởng hóa.
- Lược đồ HLL bậc 1 có khuếch tán số đáng kể, làm nhòe mặt tiếp xúc và sóng giãn nở; không tái hiện chính xác cấu trúc dao động nhỏ sau sốc (như nghiệm Shu-Osher có dòng chảy siêu âm nền, còn ở đây vận tốc ban đầu bằng 0).
- Biên sao chép zero-gradient gây phản xạ không vật lý khi sóng chạm hai đầu ống; `Shock Speed` chỉ ước lượng gián đoạn mật độ phải nhất ở nửa phải nên có thể bằng 0 khi sóng chưa hình thành rõ hoặc đã đi qua biên.
- Chia bước con giới hạn tối đa `n = 16` mỗi vòng, nên đặt `dt` quá lớn kèm tốc độ cao có thể đẩy CFL vượt 0.4; `seed` không ảnh hưởng vì lược đồ hoàn toàn tất định.
