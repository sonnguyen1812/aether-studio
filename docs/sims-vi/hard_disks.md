# Động lực học phân tử đĩa cứng (`hard_disks`)

- **Mã mô phỏng:** `hard_disks`
- **Phân loại:** Thống kê (`Statistical`)
- **Tên hiển thị:** Động lực học phân tử đĩa cứng (`Hard-Disk Molecular Dynamics`)
- **Mô tả ngắn:** Khí đĩa cứng 2D với va chạm đàn hồi giữa các đĩa và thành hộp, điều nhiệt bằng co giãn vận tốc, kèm biểu đồ phân bố tốc độ đối chiếu phân bố Maxwell-Boltzmann 2D.

## 1. Hiện tượng quan sát được trên màn hình

Trong khung hộp chữ nhật viền trắng xanh, hàng chục đến hàng trăm đĩa tròn chuyển động hỗn loạn, va chạm đàn hồi vào nhau và vào bốn thành hộp. Màu mỗi đĩa biểu thị tốc độ tức thời: từ xanh lam nhạt (`CYAN`, chậm) sang xanh lá (`SAGE`, trung bình) tới đồng (`COPPER`, nhanh), chuẩn hóa theo `vref = 3√max(T, 0.05)`.

- Ở góc dưới bên phải có hộp biểu đồ nhỏ hiển thị phân bố tốc độ đo được (cột xanh lam) đối chiếu với đường cong lý thuyết Maxwell-Boltzmann 2D (đường kem).
- Ở preset **Nén bằng pít-tông**, một vạch thẳng màu đồng ở thành phải dao động ngang qua lại như mặt pít-tông, làm buồng co giãn và thay đổi mật độ hạt.
- Ở preset **Khí Lorentz**, 20 hình tròn cố định (tâm tán xạ) xếp thành mạng so le tạo ra các quỹ đạo gấp khúc, tán xạ liên tục cho 10 đĩa bay qua.
- Kéo chuột trái trên vùng mô phỏng sẽ khuấy các hạt trong bán kính `0.18` quanh con trỏ, đẩy chúng bật ra xa theo hướng ly tâm.

## 2. Cơ chế vật lý và toán học theo code

Mô phỏng mô hình hóa khí đĩa cứng 2D với khối lượng đơn vị (`m = 1`) và hằng số Boltzmann `k_B = 1` trong không gian chuẩn hóa `[0, 1] × [0, 1]` (thành phải ở `x = piston_x`, mặc định `1.0`; khi bật pít-tông, giới hạn phải ban đầu là `0.98`).

**Phương trình cốt lõi (từ `META`):**

- Va chạm đàn hồi: `m v' = m v + 2(v·n)n`
- Nhiệt độ (2 bậc tự do): `T = ⟨v²⟩ / 2`
- Phân bố tốc độ Maxwell-Boltzmann 2D: `f(v) = (v / T) e^(−v² / 2T)`

**Va chạm đĩa–đĩa (`collide_pair`):** Với hai đĩa cùng bán kính `r`, đặt `d = |p_j − p_i|`, `n = (p_j − p_i)/d`. Khi `d < 2r`, hai đĩa được đẩy tách đối xứng mỗi bên `0.5(2r − d + 1e-9)`. Nếu thành phần vận tốc tương đối theo pháp tuyến đang tiến lại gần `rel = (v_i − v_j)·n > 0`, xung lực đàn hồi được áp dụng: `v_i ← v_i − rel·n`, `v_j ← v_j + rel·n`. Phép biến đổi này bảo toàn động lượng và động năng chính xác (tương đương hoán đổi thành phần vận tốc pháp tuyến).

**Va chạm thành hộp và tâm tán xạ:**

- Thành trái, trên, dưới: phản xạ đàn hồi `vx ← −vx` hoặc `vy ← −vy` khi hạt vượt biên và đang đi ra ngoài.
- Thành phải (cố định hoặc pít-tông chuyển động với vận tốc `wall_u`): đặt lại vị trí về `right − r`; nếu `vx > wall_u` thì `vx ← 2·wall_u − vx`.
- Tâm tán xạ cố định (khí Lorentz, bán kính `SCATTER_R = 0.032`): va chạm khi khoảng cách tâm `< r + SCATTER_R`, phản xạ `v ← v − 2(v·n)n` khi `v·n < 0`.

**Pít-tông:** Khi `piston_amp > 0`, mỗi bước con cập nhật `phase += h * 1.2`, vị trí `piston_x = clamp(0.75 + piston_amp·sin(phase), 0.45, 0.98)` và vận tốc thành `wall_u = piston_amp·1.2·cos(phase)`.

**Tích phân theo bước thời gian:** Mỗi khung hình dùng bước tổng `total = clamp(dt, 1e-4, 0.05) * time_scale`, chia đều thành `SUBSTEPS = 4` bước con `h = total / 4`. Trong mỗi bước con diễn ra tuần tự: cập nhật pít-tông → dịch chuyển vị trí `p += v·h` → xử lý va chạm thành hộp và tâm tán xạ → kiểm tra va chạm từng cặp đĩa–đĩa `(i < j)`.

**Điều nhiệt (`rescale_to`):** Khi thay đổi tham số `temperature` hoặc khi `reset()`, code tính nhiệt độ hiện tại `T_cur = ⟨v²⟩/2` rồi co giãn toàn bộ vận tốc bằng hệ số `k = √(T_target / T_cur)` (nếu `T_cur ≤ 1e-12` thì sinh vận tốc Gauss mới với độ lệch chuẩn `√T_target` từ bộ sinh ngẫu nhiên hạt giống `seed ^ 0xA5A5`). Lưu ý: trong vòng lặp `step()`, điều nhiệt không được gọi lại từng bước; do va chạm đàn hồi bảo toàn động năng, `T` gần như giữ nguyên cho đến khi pít-tông hoặc thao tác chuột truyền thêm năng lượng.

**Tâm tán xạ Lorentz:** Lưới so le 4 hàng × 5 cột (20 tâm): `x = 0.14 + gx·0.175 + (0.0875 nếu gy lẻ)`, `y = 0.14 + gy·0.24`, giữ các điểm `x < 0.95`.

## 3. Bảng điều khiển và cấu hình mẫu

### Các khóa điều khiển

| Khóa | Tên hiển thị (VI) | Kiểu | Miền giá trị | Mặc định | Ý nghĩa / Hành vi |
|---|---|---|---|---|---|
| `particle_count` | Số hạt | range (bước 10) | 10 – 300 | 120 | Số đĩa trong buồng; đổi giá trị sẽ tự gọi `reset()` |
| `radius` | Bán kính đĩa | range (bước 0.002) | 0.008 – 0.04 | 0.018 | Bán kính mỗi đĩa (đơn vị chuẩn hóa); đổi giá trị sẽ tự gọi `reset()` |
| `temperature` | Nhiệt độ | range (bước 0.1) | 0.1 – 5.0 | 1.0 | Nhiệt độ đích `T`; gọi `rescale_to` ngay khi đổi |
| `show_mb_curve` | Hiện đường Maxwell-Boltzmann | toggle | `true` / `false` | `true` | Bật/tắt hộp biểu đồ phân bố tốc độ và đường lý thuyết |
| `time_scale` | Tốc độ thời gian | range (bước 0.1) | 0.1 – 4.0 | 1.0 | Hệ số nhân bước thời gian mỗi khung hình |
| `seed` | Hạt giống | range (bước 1) | 1 – 9999 | 1337 | Hạt giống để tạo vị trí/vận tốc ban đầu; đổi sẽ gọi `reset()` |
| `reset` | Đặt lại | button | — | — | Khởi tạo lại hệ theo các tham số hiện tại |

### Cấu hình mẫu (`PRESETS`)

Khi áp dụng bất kỳ preset nào, code đặt nền `particle_count = 120`, `radius = 0.018`, `temperature = 1.0`, `piston_amp = 0.0`, xóa các tâm tán xạ cố định, bật `show_mb_curve = true` (giữ nguyên `time_scale` và `seed` hiện tại), sau đó áp chỉnh sửa riêng và gọi `reset()`:

| ID preset | Tên (VI) | Cấu hình cụ thể |
|---|---|---|
| `gas_equilibrium` | Khí cân bằng | Giá trị nền: 120 hạt, `r = 0.018`, `T = 1.0`, không pít-tông, không tâm tán xạ |
| `heating` | Đun nóng khí | Nền với `T = 2.8` (vận tốc ban đầu cao hơn, đường MB dịch phải và thấp rộng hơn) |
| `cooling` | Làm lạnh khí | Nền với `T = 0.35` (vận tốc thấp, đường MB dịch trái và cao hẹp hơn) |
| `piston` | Nén bằng pít-tông | 100 hạt, `r = 0.016`, `T = 1.0`, `piston_amp = 0.2`; pít-tông dao động quanh `x = 0.75` biên độ `±0.2` (khoảng `0.55–0.95`) |
| `lorentz` | Khí Lorentz | 10 hạt, `r = 0.012`, `T = 1.0`, 20 tâm tán xạ cố định bán kính `0.032` |

## 4. Chỉ số đo lường (`metrics`) và cách đọc

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| `Temperature` | `T = ⟨v²⟩ / 2` (chỉ số chính `primary_metric`) | Nhiệt độ động học tức thời từ vận tốc các hạt; bằng nhiệt độ đặt ban đầu nếu không có công cơ học bên ngoài |
| `Kinetic Energy` | `KE = ½ Σ v_i²` | Tổng động năng của toàn hệ (không chia trung bình), xấp xỉ `N·T` |
| `Pressure` | `P = N·T / A`, với `A = max(piston_x − 0.02, 0.1) · 0.96` | Áp suất khí lý tưởng 2D ước lượng theo phương trình trạng thái; giảm khi pít-tông nén lại (A nhỏ) hoặc tăng theo `T` |
| `Collisions` | Bộ đếm lũy kế `u64` | Tổng số lần va chạm (thành hộp, tâm tán xạ, cặp đĩa–đĩa) từ lần `reset()` gần nhất |
| `Mean Speed` | `⟨v⟩ = (1/n) Σ |v_i|` | Tốc độ trung bình của các hạt; với phân bố 2D lý tưởng `⟨v⟩ ≈ √(πT/2) ≈ 1.253√T` |

Trên biểu đồ nhúng: trục ngang biểu diễn tốc độ từ `0` đến `vmax = max(4√T, 1)` chia thành `BINS = 24` cột; chiều cao mỗi cột là mật độ `c / (n·dv)` chuẩn hóa theo `ymax = 2·peak` với `peak = e^(−0.5)/√T` (đỉnh lý thuyết tại `v = √T`).

## 5. Gợi ý thí nghiệm

### Thí nghiệm 1: Kiểm chứng phân bố Maxwell-Boltzmann 2D
- **Thiết lập:** Chọn preset `gas_equilibrium` (hoặc bấm `reset`), bật `show_mb_curve`, tăng `particle_count` lên `240–300`, đặt `time_scale = 2.0`. Sau đó so sánh khi chuyển sang `cooling` (`T = 0.35`) và `heating` (`T = 2.8`).
- **Quan sát:** Hình dạng 24 cột xanh lam bám sát đường cong kem; tăng `T` làm đỉnh dịch sang phải và cao độ giảm, giảm `T` làm đỉnh dịch trái và nhọn hơn. Đối chiếu `Mean Speed` với `1.253√T`.
- **Câu hỏi:** Vì sao khi tăng số hạt, biểu đồ thống kê mượt dần và bám đường lý thuyết? Vùng đuôi tốc độ lớn có bị cắt bớt bởi ngưỡng `vmax` không?

### Thí nghiệm 2: Mật độ đóng gói và bán kính đĩa
- **Thiết lập:** Từ `gas_equilibrium`, tăng dần `radius` từ `0.018` lên `0.036` rồi `0.04`, hoặc tăng `particle_count` lên `280–300`; bật `time_scale = 2.0`.
- **Quan sát:** Các đĩa chen chúc hơn, các cú va chạm dày đặc hơn nên `Collisions` tăng nhanh theo thời gian, trong khi `Temperature` và `Mean Speed` vẫn duy trì quanh giá trị cũ (`T ≈ 1`, `⟨v⟩ ≈ 1.25`). Đáng chú ý, chỉ số `Pressure` chỉ phụ thuộc `N`, `T`, `A` nên không đổi khi chỉ tăng `radius`.
- **Câu hỏi:** Vì sao va chạm đàn hồi giữ nguyên nhiệt độ trung bình dù mật độ tăng mạnh? Sự khác biệt giữa tính nén thực của khí đĩa cứng và công thức khí lý tưởng `P = N·T/A` thể hiện ở đâu?

### Thí nghiệm 3: Pít-tông, tán xạ Lorentz và khuấy bằng chuột
- **Thiết lập:** Chạy lần lượt preset `piston` và `lorentz`; sau đó ở `gas_equilibrium` nhấn giữ kéo chuột vài lần qua giữa hộp.
- **Quan sát:** Ở `piston`, thanh đồng dao động qua lại, diện tích `A` co giãn khiến `Pressure` nhấp nhô theo chu kỳ và `Temperature` trôi nhẹ quanh `1.0` do công của thành chuyển động. Ở `lorentz`, 10 đĩa tán xạ liên tục qua 20 tâm cố định làm quỹ đạo gấp khúc và `Collisions` tăng đều. Khi kéo chuột, các hạt lân cận nhận xung kích ly tâm `Δv = 1.4(1 − d/0.18)` làm `Temperature` vọt lên tạm thời.
- **Câu hỏi:** Vì sao kéo chuột hoặc nén pít-tông làm `Temperature` lệch khỏi `1.0` dù tham số `temperature` vẫn đặt `1.0`? (Gợi ý: điều nhiệt chỉ chạy khi đổi tham số `temperature` hoặc `reset`.)

## 6. Hạn chế mô hình

- Mô hình 2D thuần với đĩa không quay, khối lượng và `k_B = 1`, không có lực hút/tương tác mềm.
- Va chạm được xử lý sau khi dịch chuyển vị trí qua `SUBSTEPS = 4` bước con; với bán kính lớn (`0.04`) và tốc độ cao vẫn có thể xảy ra chồng lấn tạm thời hoặc va chạm bị bỏ qua giữa hai bước con.
- Điều nhiệt bằng co giãn vận tốc chỉ thực hiện khi thay đổi `temperature` hoặc `reset`, không khống chế nhiệt độ liên tục trong lúc mô phỏng.
- `Pressure` được tính bằng công thức khí lý tưởng 2D `N·T/A`, bỏ qua hiệu chỉnh do kích thước hữu hạn của đĩa và không đo trực tiếp xung lực lên thành.
- Khởi tạo ngẫu nhiên thử tối đa 400 lần cho mỗi hạt (có thể rơi về tâm `[0.5, 0.5]` nếu quá dày); biểu đồ MB chỉ gồm 24 bin và bỏ phần đuôi `v ≥ vmax`.
