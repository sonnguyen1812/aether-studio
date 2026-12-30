# Tĩnh điện 2D (`electrostatic`)

Mô phỏng tĩnh điện 2D trên lưới `128 × 96` thuộc danh mục **Điện từ học** trong Aether. Chương trình giải phương trình Poisson/Laplace bằng phương pháp giãn liên tiếp (SOR) và hiển thị điện thế, độ lớn điện trường, các dải đẳng thế cùng vector điện trường; người dùng có thể đặt/kéo điện tích và vẽ trực tiếp ô dẫn điện nối đất.

## 1. Hiện tượng quan sát được trên màn hình

- **Bản đồ điện thế (`coolwarm`)**: vùng điện thế dương hiện đỏ/cam, vùng âm hiện xanh lam; cặp lưỡng cực tạo các vòng màu đối xứng, còn hai bản tụ điện tạo vùng trường gần đều ở giữa.
- **Mũi tên điện trường màu vàng nhạt** (`RGB 255, 245, 180`) lấy mẫu thưa cách `8` ô lưới, luôn hướng từ điện thế cao sang thế thấp (`E = -∇φ`).
- **Ô dẫn điện** được phủ màu xám sáng (`235`) nếu giữ thế dương (`fixed > 0`) và xám tối (`45`) nếu giữ thế `0` hoặc âm. Biên ngoài khung hình luôn cố định `φ = 0`.
- **Tương tác chuột**: nhấp trái để đặt điện tích dương (`q = +1`) hoặc bắt và kéo điện tích có sẵn; giữ nút giữa khi nhấp trái để đặt điện tích âm (`q = -1`); nhấp phải để bật/tắt một khối `2 × 2` ô dẫn điện nối đất (`φ = 0`).
- **Tiến trình giãn trường**: sau khi thay đổi điện tích hoặc mỗi bước mô phỏng, điện thế hội tụ dần về nghiệm ổn định; kéo điện tích làm trường biến dạng tạm thời rồi tái hội tụ.

## 2. Cơ chế vật lý và thuật toán

Phương trình mô tả trong `META`: `∇²φ = -ρ/ε₀`, `E = -∇φ`, `U = ½∫|E|² dA`.

- **Lưới và điều kiện biên**: lưới logic cố định `GW = 128`, `GH = 96` (nếu kích thước hiển thị khác thì ảnh được lấy mẫu lại sau khi vẽ). Biên ngoài (`x = 0`, `x = 127`, `y = 0`, `y = 95`) cố định `φ = 0`; các ô dẫn điện giữ `φ = fixed[i]` và bị bỏ qua khi giải.
- **Nạp mật độ điện tích (`deposit`)**: xóa `rho`, rồi với từng điện tích (kẹp trong `[1, 126] × [1, 94]`), trải song tuyến tính lên 4 ô lân cận theo trọng số `wx * wy`: `rho[i] += q * charge_strength * 8.0 * wx * wy`, bỏ qua ô dẫn điện. Khi bật `symmetry`, mỗi điện tích được nhân bản thêm tại `x' = 127 - x` với cùng dấu `q`.
- **Bộ giải SOR (`relax_sweeps`)**: quét các ô tự do bên trong (`1..127`, `1..95`) theo thứ tự hàng–cột với hệ số giãn `ω = 1.85`:
  `avg = 0.25 * (φ[x-1,y] + φ[x+1,y] + φ[x,y-1] + φ[x,y+1] + ρ[x,y])`,
  `Δ = ω * (avg - φ[x,y])`, `φ[x,y] += Δ`.
  `reset()` chạy sẵn `30` vòng SOR; mỗi `step()` chạy thêm `solver_iterations` vòng (kẹp `1..200`) rồi tăng `Steps`.
- **Điện trường và năng lượng (`update_diagnostics`)**: sai phân trung tâm bước `1` cho `Ex = 0.5 * (φ[x+1,y] - φ[x-1,y])`, `Ey = 0.5 * (φ[x,y+1] - φ[x,y-1])`. Năng lượng trường là tổng `0.5 * (Ex² + Ey²)` trên các ô không dẫn điện; `Max |Potential|` lấy cực đại `|φ|` trên toàn bộ ô bên trong (kể cả ô dẫn); `Solver Residual` là `max |Δ|` của vòng quét cuối cùng.
- **Dựng ảnh (`render_field`)**: đặt `vmax = max(max_potential, 0.1)`. Chế độ `potential` ánh xạ `φ` trên `[-vmax, vmax]`; `field` tính `|E| = sqrt(Ex² + Ey²)` ánh xạ trên `[0, max(emax, 1e-4)]`; `equipotential` tính `band = max(vmax / 8.0, 1e-3)`, lưu `round(φ / band)` và ánh xạ trên `[-8, 8]`. Mũi tên vector dùng `scale = 3.5 / max(|E|, 1e-3)` để có độ dài tương đương và bỏ qua ô có `|E| < 1e-4`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Tên tiếng Việt | Kiểu | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `preset` | Cấu hình mẫu | select | `dipole`, `capacitor`, `quadrupole`, `faraday_cage`, `point_pair` | `dipole` |
| `charge_strength` | Cường độ điện tích | range | `0.2..5.0`, bước `0.1` | `1.5` |
| `potential_mode` | Chế độ hiển thị | select | `potential`, `field`, `equipotential` | `potential` |
| `solver_iterations` | Số vòng lặp SOR mỗi bước | range | `1..120` (sweeps), bước `1` | `20` |
| `show_vectors` | Hiện vector điện trường | toggle | `true` / `false` | `true` |
| `symmetry` | Đối xứng gương | toggle | `true` / `false` | `false` |
| `seed` | Hạt giống ngẫu nhiên | range | `0..9999`, bước `1` | `1337` |

- Thay đổi `preset` gọi `apply_preset()` rồi `reset()` (chạy `30` vòng SOR và xóa `Steps` về `0`); id không hợp lệ quay về `dipole`.
- `charge_strength` chỉ nạp lại `rho` (`deposit()`), không xóa `phi`; lưu ý preset `capacitor` không chứa điện tích điểm nên tham số này chỉ có tác dụng sau khi bạn tự đặt thêm điện tích bằng chuột.
- `symmetry` chỉ nhân bản điện tích trong `deposit()`, không nhân bản ô dẫn điện; vì giữ nguyên dấu `q`, phân bố phản đối xứng theo trục dọc (như `dipole`, `quadrupole`) sẽ bị triệt tiêu tại chỗ khi bật gương, còn `point_pair` tăng gấp đôi mật độ điện tích.
- `seed` được lưu (`0` trong `new()` được thay bằng `1337`) nhưng không ảnh hưởng đến các preset xác định.
- Kéo điện tích: nhấp trái trong bán kính bình phương `< 36` (6 ô lưới) quanh một điện tích để bắt đầu kéo; nếu không trúng điện tích nào sẽ tạo điện tích mới (`+1` cho chuột trái, `-1` nếu giữ thêm nút giữa). Chưa có thao tác chuột để xóa hoặc đổi dấu điện tích đã tạo.
- Nhấp phải lật trạng thái `fixed` của khối `2 × 2` ô: `NaN` → `0.0` (thêm dây nối đất) hoặc `0.0` → `NaN` (gỡ dẫn, đặt lại `φ = 0`).

**Các cấu hình mẫu (`preset`):**

- `dipole` (**Lưỡng cực**): 2 điện tích tại tâm hàng ngang `y = 47.5`, lệch `±20` ô quanh `x = 63.5` — bên trái `+1`, bên phải `-1`.
- `capacitor` (**Tụ điện**): không có điện tích điểm; hai bản dẫn thẳng đứng dày `3` ô (`x = 41..43` thế `+0.6` và `x = 84..86` thế `-0.6`), kéo dài từ `y = 19` đến `y = 76`.
- `quadrupole` (**Tứ cực**): 4 điện tích tại 4 đỉnh hình vuông bán cạnh `14` ô quanh tâm, dấu xen kẽ `+1` ở góc trên-trái và dưới-phải, `-1` ở hai góc còn lại.
- `faraday_cage` (**Lồng Faraday**): vỏ dẫn nối đất dày `2` ô tạo khung chữ nhật ngoài `x = 40..88`, `y = 26..70` (lòng rỗng `x = 42..86`, `y = 28..68`), đặt một điện tích `+1` tại tâm lồng.
- `point_pair` (**Cặp điện tích điểm**): 2 điện tích **cùng dấu** `+1` trên hàng giữa tại `x = 63.5 ± 16`.

## 4. Chỉ số đo lường (metrics)

- **`Total Field Energy`** (chỉ số chính `Field Energy`, định dạng `{:.4}`): tổng `0.5 * (Ex² + Ey²)` rời rạc trên các ô không dẫn điện. Tăng theo bình phương cường độ điện tích và diện tích vùng trường mạnh; hội tụ dần khi SOR ổn định.
- **`Max |Potential|`** (`{:.3}`): giá trị tuyệt đối lớn nhất của `φ` trên miền trong. Với `capacitor`, giá trị bị kẹp quanh `0.6` do biên dẫn cố định; với preset có điện tích điểm, giá trị tăng theo `charge_strength` và khoảng cách tới điện tích.
- **`Charge Count`**: số phần tử trong danh sách điện tích gốc (`self.charges`), không tính ảnh gương khi bật `symmetry` và không tính ô dẫn điện.
- **`Solver Residual`** (`{:.2e}`): sai lệch tuyệt đối lớn nhất `max |Δ|` trong vòng quét cuối của lần giãn gần nhất; càng nhỏ chứng tỏ nghiệm SOR càng hội tụ. Sau `deposit()` (kéo/đặt điện tích), giá trị này chỉ được cập nhật ở `step()` kế tiếp.
- **`Steps`**: số bước cập nhật đã thực hiện kể từ lần `reset()` gần nhất.

## 5. Thí nghiệm gợi ý

1. **Hội tụ SOR theo số vòng quét**:
   - Chọn `quadrupole`, đặt `solver_iterations = 1`, nhấn reset và ghi lại `Solver Residual`, `Total Field Energy`. Chạy thêm vài bước để thấy `Total Field Energy` dần ổn định.
   - Sau đó tăng `solver_iterations = 100`, nhấn reset rồi so sánh tốc độ giảm của residual/độ biến thiên năng lượng qua từng bước; thử kéo nhẹ một điện tích để thấy residual tăng vọt rồi giảm lại.
   - Câu hỏi: Vì sao `reset()` cố định `30` vòng SOR bất kể `solver_iterations`, và việc chọn `ω = 1.85` giúp hội tụ nhanh hơn Gauss–Seidel thuần (`ω = 1`) như thế nào?
2. **Tụ điện bản song song và hiệu ứng viền**:
   - Chọn `capacitor`, lần lượt xem `potential_mode = "potential"`, `"equipotential"` và `"field"` với `show_vectors = true`.
   - Quan sát các dải đẳng thế gần song song giữa hai bản, vector điện trường hướng đều từ bản sáng (`+0.6`) sang bản tối (`-0.6`), và điện trường loe ra ở mép trên/dưới hai bản. Thử đặt một điện tích điểm vào giữa lòng tụ rồi thay đổi `charge_strength` để xem trường tổng hợp thay đổi ra sao.
   - Câu hỏi: Vì sao thay đổi `charge_strength` khi chưa thêm điện tích không làm thay đổi gì trong preset này? `Max |Potential|` thay đổi thế nào khi thêm điện tích dương mạnh bên trong tụ?
3. **Lồng Faraday và đối xứng gương**:
   - Chọn `faraday_cage`, quan sát vỏ xám tối và vùng lòng lồng ở cả ba chế độ; nhấp trái kéo điện tích tâm lại gần thành lồng.
   - Quan sát trường và dải đẳng thế bên ngoài vỏ gần như trơ trước vị trí/thay đổi của điện tích bên trong, trong khi bên trong lòng lồng điện thế giảm mạnh khi vỏ được nối đất, và khi kéo điện tích sát thành lồng thì trường khu trú rất mạnh ở khe giữa điện tích và thành dẫn.
   - Câu hỏi: Khi chọn lại `point_pair` và bật `symmetry`, năng lượng trường và `Max |Potential|` thay đổi thế nào? Vì sao bật `symmetry` trên `dipole` lại làm thế năng biến mất gần như hoàn toàn?

## 6. Hạn chế mô hình

- **Đơn vị không chuẩn SI**: lưới cố định `128 × 96`, bước `h = 1`; tham số `charge_strength * 8.0` hấp thụ ngầm hằng số tỉ lệ kiểu `1/ε₀`, nên năng lượng và điện thế là đại lượng rời rạc tuỳ ý.
- **Biên ngoài Dirichlet `φ = 0`**: không có biên tuần hoàn/vô hạn; lưới thô trải điện tích song tuyến tính lên 4 ô nên làm mượt kỳ dị `1/r` tại lòng điện tích điểm.
- **Hình học 2D tĩnh điện thuần**: bỏ qua điện môi phân cực, từ trường, chiều sâu 3D; điện trường chỉ suy ra bằng sai phân trung tâm bậc thấp.
- **Hội tụ phụ thuộc hình học**: `ω = 1.85` cố định; khi có nhiều ô dẫn mỏng/phức tạp vẽ bằng chuột phải, cần nhiều bước để residual giảm.
- **Chỉ số và tương tác hạn chế**: `Solver Residual` là cực đại biến thiên một vòng quét cuối, `equipotential` bão hoà ngoài thang `±8` dải, và chưa hỗ trợ đổi dấu hay xóa điện tích điểm trực tiếp ngoài việc chọn lại preset/reset.
