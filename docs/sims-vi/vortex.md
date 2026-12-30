# Động lực học xoáy điểm (`vortex`)

Mô phỏng các xoáy điểm lý tưởng 2D theo cơ học Hamilton, có lõi làm mềm và màu theo dấu lưu số `Γ`, thuộc danh mục **Chất lưu**, colormap mặc định `copper`.

## 1. Hiện tượng quan sát được trên màn hình

- **Xoáy dương và âm**: xoáy có `Γ ≥ 0` vẽ màu đồng (`COPPER`), xoáy có `Γ < 0` vẽ màu xanh lam (`CYANOTYPE`). Mỗi xoáy gồm một vòng tròn ngoài bán kính `max(7 × strength × scale, 2)` với `strength = sqrt(|Γ| / max(circulation, 1)).clamp(0.4, 2.5)` và một chấm giữa màu giấy da (`PARCHMENT`).
- **Vệt quỹ đạo**: mỗi xoáy để lại tối đa `trail_length` điểm; các đoạn cũ mờ dần với độ đậm từ `0.05` (cũ nhất) tới `0.40` (mới nhất). Khi `trail_length = 0`, vệt bị xóa sạch.
- **Chuyển động tập thể**: cặp lưỡng cực `+Γ / −Γ` tự đẩy đi theo phương ngang; vòng xoáy cùng dấu quay và biến dạng tùy số lượng; chuỗi xoáy xen kẽ tạo dải uốn lượn; nhiều xoáy ngẫu nhiên tương tác hỗn loạn và cuốn hút lẫn nhau.
- **Tương tác chuột**:
  - Nhấn chuột trái thêm một xoáy `+Γ` tại con trỏ; nhấn chuột phải (`buttons & 2`) thêm xoáy `−Γ`. Không giới hạn số xoáy khi thêm thủ công.
  - Kéo chuột khuấy các xoáy trong bán kính `STIR_RADIUS = 140` (đơn vị mô phỏng): mỗi xoáy được quay quanh con trỏ một góc `STIR_ANGLE × (1 − d / 140)` (tối đa `0.12 rad`), không đổi `Γ`.
  - Khi tương tác, hiển thị vòng tròn mờ màu giấy da bán kính `140 × scale` quanh con trỏ.

## 2. Cơ chế vật lý / toán học

Phương trình trong `META`:

```
dx_i/dt = Σ_j Γ_j (y_i − y_j) / r²
dy_i/dt = −Σ_j Γ_j (x_i − x_j) / r²
H = −Σ_{i<j} Γ_i Γ_j ln r_ij
```

Cài đặt thực tế trong `crates/aether-core/src/sims/vortex.rs`:

- **Trường vận tốc**: với mỗi cặp `i ≠ j`, đặt `dx = x_i − x_j`, `dy = y_i − y_j`, `r² = dx² + dy² + ε²` (`ε = softening`); bỏ qua nếu `r² < 1e-12`; `g = Γ_j / r²`, cộng `vx += g·dy`, `vy -= g·dx`. Số hạng `ε²` làm mềm lõi, hạn chế vận tốc phân kỳ khi hai xoáy tiến sát nhau.
- **Tích phân thời gian**: tham số `_dt` truyền vào `step()` bị bỏ qua. Mỗi bước tính `dt_eff = (dt × time_scale).clamp(0.0005, 0.08)`, chia thành `substeps = ceil(dt_eff / 0.01).clamp(1, 16)` bước con `h = dt_eff / substeps`. Mỗi bước con dùng **RK2 trung điểm**: `k1 = v(pos)`, `mid = pos + 0.5·h·k1`, `k2 = v(mid)`, `pos += h·k2`.
- **Biên và kích thước**: không có tường hay biên tuần hoàn; sau mỗi bước tọa độ bị kẹp vào `[-w, 2w] × [-h, 2h]`. Khi đổi kích thước cửa sổ, vị trí hiện có được kẹp vào `[0, w] × [0, h]`.
- **Ảnh hưởng khi đổi tham số**: đổi `vortex_count` hoặc `seed` gọi `reset()` (về `steps = 0`); đổi `softening` chỉ gọi lại `compute_stats()` mà không reset vị trí/bước; đổi `circulation` không hồi tố các xoáy đã tồn tại (chỉ áp dụng khi reset hoặc thêm xoáy mới bằng chuột).

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn (VI) | Miền / bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `vortex_count` | Số xoáy | 2–64, bước 1 | 24 | Số xoáy cho preset `karman`, `ring`, `turbulence`; đổi giá trị sẽ reset mô phỏng. |
| `circulation` | Lưu số xoáy Γ | 10–500, bước 5 | 120 | Độ lớn lưu số `Γ` của xoáy sinh mới hoặc sau reset. |
| `softening` | Làm mềm lõi xoáy | 0–20, bước 0.5 | 3.0 | Bán kính làm mềm `ε` trong mẫu số `r² + ε²` và trong năng lượng. |
| `dt` | Bước thời gian dt | 0.001–0.05, bước 0.001 | 0.016 | Bước thời gian cơ sở trước khi nhân `time_scale` và chia bước con. |
| `trail_length` | Độ dài vệt | 0–80, bước 1 | 28 | Số điểm quỹ đạo lưu cho mỗi xoáy; `0` tắt và xóa vệt. |
| `time_scale` | Tốc độ thời gian | 0.1–4.0, bước 0.1 | 1.0 | Hệ số nhân tốc độ mô phỏng (kẹp `dt_eff` trong `0.0005..0.08`). |
| `seed` | Hạt giống | 1–9999, bước 1 | 1337 | Khóa RNG cho preset `turbulence`; đổi sẽ reset mô phỏng. |
| `reset` | Đặt lại | nút bấm | — | Khởi tạo lại các xoáy theo preset hiện tại và đưa `steps` về `0`. |

**Cấu hình mẫu (presets)** — đổi preset giữ nguyên `circulation`, `softening`, `dt`, `trail_length`, `time_scale`, `seed`; preset lạ quay về `dipole`. Riêng `karman`/`ring` kẹp `vortex_count` vào `[8, 32]`, `turbulence` kẹp vào `[8, 64]`:

| ID | Tên (VI) | Cách khởi tạo |
|---|---|---|
| `dipole` | Lưỡng cực xoáy | 2 xoáy cố định: `+Γ` tại `(0.5w, 0.5h − d)` và `−Γ` tại `(0.5w, 0.5h + d)`, với `d = 0.09h`. |
| `karman` | Đường xoáy Karman | `n = clamp(vortex_count, 2, 64)` xoáy xen kẽ `±Γ` trên hai hàng `y = 0.5h ∓ 0.08h`, `x = 0.12w + i·(0.75w / n)`. |
| `ring` | Vòng xoáy co sập | `n = clamp(vortex_count, 3, 64)` xoáy cùng dấu `+Γ` xếp đều trên đường tròn tâm `(0.5w, 0.5h)`, bán kính `0.3·min(w, h)`. |
| `turbulence` | Nhiễu động hỗn loạn | `n = clamp(vortex_count, 2, 64)` xoáy ngẫu nhiên trong `[0.1w, 0.9w] × [0.1h, 0.9h]`, dấu `±Γ` xác suất 50/50 theo `Rng(seed)`. |
| `merger` | Cặp xoáy sáp nhập | 4 xoáy cố định với `d = 0.05h`: hai xoáy `+Γ` tại `(0.45w, 0.5h)` và `(0.45w + 1.4d, 0.5h + 0.6d)`; hai xoáy `−0.6Γ` tại `(0.55w, 0.65h)` và `(0.55w − d, 0.35h)`. |

## 4. Chỉ số đo lường và cách đọc

- **Total Circulation (`Σ Γ_i`, 1 chữ số thập phân)**: tổng lưu số của mọi xoáy. Lưỡng cực `dipole` có tổng bằng `0`; `ring` có tổng `n·Γ`; `karman` xấp xỉ `0` khi `n` chẵn.
- **Hamiltonian Energy (2 chữ số thập phân, `primary_metric`)**: cài đặt tính `H = −0.5 Σ_{i<j} Γ_i Γ_j ln(dx² + dy² + ε²)`. Với `softening` nhỏ và bước thời gian đủ mịn, `H` gần như bảo toàn; thay đổi `softening` làm `H` đổi giá trị dù vị trí không đổi.
- **Momentum (1 chữ số thập phân)**: độ lớn `sqrt(P_x² + P_y²)` với `P_x = −Σ Γ_i y_i`, `P_y = Σ Γ_i x_i`. Là đại lượng bảo toàn của hệ xoáy điểm không ngoại lực; ở `dipole` giá trị ban đầu là `2·Γ·d` và giữ nguyên dù cặp xoáy dịch chuyển.
- **Max Speed (px/s, 1 chữ số thập phân)**: tốc độ lớn nhất trong số các xoáy; tăng khi tăng `circulation` hoặc giảm `softening`/khoảng cách giữa các xoáy.
- **Steps**: số lần gọi `step()` kể từ lần reset gần nhất.

## 5. Thí nghiệm gợi ý

1. **Tốc độ lưỡng cực và ảnh hưởng lõi làm mềm**: chọn `dipole` với `circulation = 120`, `softening = 0`, `dt = 0.005`, `time_scale = 1.0` (cửa sổ 800×600, `d = 0.09h = 54`). Quan sát cặp `+Γ/−Γ` dịch sang phải; `Max Speed` xấp xỉ lý thuyết `Γ / (2d) = 120 / 108 ≈ 1.11 px/s` (đúng với kiểm thử `dipole_translates_at_expected_speed`). Sau đó tăng `softening` lên `10`, `20` hoặc tăng `circulation` lên `300`. Câu hỏi: vì sao lõi làm mềm lớn làm lưỡng cực chậm đi, và tốc độ phụ thuộc thế nào vào `Γ` và khoảng cách `2d`?
2. **Vòng xoáy cùng dấu: số lượng quyết định ổn định**: chọn `ring` (mặc định `N = 24`, bán kính `0.3·min(w, h)`), quan sát vòng tròn quay đều; sau đó giảm `vortex_count` xuống `8` rồi `6` (hoặc tăng lên `32`). Quan sát `Hamiltonian Energy` và hình dạng vệt quỹ đạo. Câu hỏi: vì sao vòng nhiều xoáy giữ gần dạng tròn, còn vòng ít xoáy bị méo/mất đối xứng và các xoáy dồn cụm lại?
3. **Bảo toàn năng lượng – động lượng trong hỗn loạn và sáp nhập**: chọn `turbulence` với `seed = 1337`, `dt = 0.016`, `softening = 3.0`, `trail_length = 40`; theo dõi `Hamiltonian Energy` và `Momentum` sau nhiều bước, rồi giảm `softening` về `0.5` hoặc tăng `dt`/`time_scale` (ví dụ `dt = 0.05`, `time_scale = 4`). So sánh với preset `merger` (hai xoáy `+Γ` gần nhau quay quanh nhau, tương tác với hai xoáy `−0.6Γ`). Câu hỏi: `softening` và `dt` lớn gây trôi `H` hay `Momentum` ra sao, và vì sao các xoáy không bao giờ thực sự nhập làm một?

## 6. Hạn chế mô hình

- Chỉ mô phỏng quỹ đạo các xoáy điểm lý tưởng 2D không nhớt; không hiển thị trường vận tốc, đường dòng hay trường xoáy của chất lưu nền, cũng không có tường/biên tuần hoàn (xoáy có thể trôi ra ngoài màn hình rồi bị kẹp ở `[-w, 2w] × [-h, 2h]`).
- Lõi làm mềm `ε` tránh kỳ dị vận tốc và giữ năng lượng hữu hạn nhưng làm sai lệch so với xoáy điểm thuần túy; công thức năng lượng thực tế dùng `−0.5 Γ_i Γ_j ln(r² + ε²)` (tức `−Γ_i Γ_j ln√(r² + ε²)`) thay vì `−Γ_i Γ_j ln r_ij` trong `META`.
- RK2 trung điểm không phải tích phân symplectic; `dt_eff` bị kẹp tối đa `0.08` và số bước con tối đa `16`, nên khi `dt`/`time_scale` lớn và `softening` nhỏ, năng lượng và động lượng có thể trôi.
- Không có cơ chế vật lý nhập/tách/hủy xoáy; preset `merger` chỉ đặt các xoáy gần nhau để tương tác. Preset `karman` chỉ là hai hàng xoáy xen kẽ ban đầu, không mô phỏng dòng chảy qua vật cản.
- Đổi `circulation` không cập nhật `Γ` của các xoáy đang có; `vortex_count` không ảnh hưởng `dipole` (luôn 2 xoáy) và `merger` (luôn 4 xoáy); nhấp chuột có thể thêm xoáy vượt quá 64.
