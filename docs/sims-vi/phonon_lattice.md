# Mạng Phonon 2D (`phonon_lattice`)

**Danh mục:** Thống kê — **Mô tả:** Mạng vuông 2D gồm các khối lượng và lò xo: mode chuẩn, đường tán sắc và dao động nhiệt.

## 1. Hiện tượng quan sát được trên màn hình

- Bên trái (chiếm khoảng 72% chiều rộng khung hình) là lưới vuông **12 × 12 = 144 nút mạng**. Mỗi nút được vẽ thành hình tròn bán kính 4 px, màu chuyển từ xanh lam nhạt (biên độ lệch nhỏ) sang vàng/cam (biên độ lệch lớn, thang chuẩn hóa theo `|u| / 1.2`).
- Các thanh lò xo nối giữa các nút kề nhau theo hàng và cột; màu của mỗi lò xo mã hóa độ biến dạng tương đối giữa hai đầu `Δu = |u_n - u_i|` (chuyển từ xanh lam sang đỏ qua hàm `strain_rgb(Δu / (0.6√k_eff))`).
- Khi chạy, mạng dao động theo các dạng sóng đặc trưng: đồng pha (âm học), xen kẽ dấu giữa các ô lân cận (quang học), gói sóng khu trú lan tỏa ra xung quanh, hoặc rung động hỗn loạn do nhiệt.
- Góc dưới bên phải hiển thị **đường cong tán sắc** `ω(q)` với `q ∈ [0, π]` (64 đoạn thẳng màu xanh ngọc), trục tung chuẩn hóa theo `ω_max = 2√(k_eff/m)`. Một **chấm tròn màu cam** đánh dấu điểm mode chuẩn tương ứng với `(mode_kx, mode_ky)` đang chọn.
- Nhấn chuột hoặc kéo chuột gần một nút mạng sẽ truyền một cú xung kích: tăng vận tốc `vx += 4.0`, `vy += 2.0` và dịch chuyển `ux += 0.3` tại nút gần nhất (trong bán kính `0.6 × cell`).

## 2. Cơ chế vật lý và toán học theo code

- **Phương trình chuyển động (từ `META.equation`):**
  `m u'' = k_eff Σ_nn (u_j - u_i)`, với `k_eff = stiffness × coupling` và tổng chạy trên 4 láng giềng gần nhất hợp lệ (biên tự do, không có lò xo vòng tuần hoàn ngoài biên).
- **Hệ thức tán sắc:** `ω(q) = 2 √(k_eff / m) |sin(q a / 2)|` (với hằng số mạng `a = 1` theo đơn vị ô lưới). Với mode 2D có số sóng `kx = π·mode_kx/N`, `ky = π·mode_ky/N`, tần số mode chuẩn được tính:
  `ω_mode = 2 √(k_eff / m) √(sin²(kx/2) + sin²(ky/2))`.
- **Tích phân số:** Phương pháp **Verlet vận tốc** (`step_verlet`). Mỗi lần gọi `step(dt)`, tổng bước thời gian `total = dt × time_scale` được chia làm 2 bước con với `h = min(total/2, 0.02)`. Mỗi bước con:
  1. Nửa bước cập nhật vận tốc từ lực hiện tại kèm hệ số tắt dần `exp(-damping · h)`.
  2. Dịch chuyển vị trí `u += h·v`.
  3. Tính lại lực và nửa bước cập nhật vận tốc còn lại.
- **Trạng thái ban đầu theo từng mẫu (`init_pattern`):**
  - `Acoustic` / `Defect`: `a = 0.8 sin(kx·x) sin(ky·y)`, đặt `ux = uy = a` (dao động cùng pha giữa các nút lân cận).
  - `Optical`: `a = 0.8·(-1)^(i+j) sin(kx·x) sin(ky·y)`, đặt `ux = a`, `uy = -a` (đảo dấu theo tính chẵn lẻ `i+j`, tạo dao động ngược pha).
  - `Wavepacket`: bao Gauss `g = exp(-(cx²+cy²)/12)·cos(1.2cx + 0.8cy)` quanh tâm lưới `(cx, cy) = (i-5.5, j-5.5)`, đặt `ux = 0.9g`, `uy = 0.5g`.
  - `Thermal`: biên độ `amp = 0.5·√max(T, 1e-4)`; các thành phần `ux, uy, vx, vy` được sinh ngẫu nhiên Gauss (bộ sinh LCG + Box–Muller, hạt giống `seed + 1`).
- **Khuyết tật (`Defect`):** Khối lượng tại nút giữa `(i = N/2, j = N/2) = (6, 6)` được giảm còn `0.35 × mass` trong `mass_at()`, dùng cho cả tính lực, động năng và tích phân.
- **Tham số cập nhật:** Đổi `mode_kx` hoặc `mode_ky` (làm tròn về số nguyên) sẽ gọi lại `init_pattern()`. Đổi `temperature` hoặc `seed` chỉ khởi tạo lại mẫu khi đang ở chế độ `Thermal`.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển (9 khóa)

| Khóa | Nhãn hiển thị | Ý nghĩa | Miền giá trị | Bước | Mặc định |
|---|---|---|---|---|---|
| `stiffness` | Stiffness k | Độ cứng lò xo cơ bản `k` | 0.2 – 4.0 | 0.05 | 1.0 |
| `coupling` | Coupling | Hệ số liên kết, góp vào `k_eff = k × coupling` | 0.2 – 2.0 | 0.05 | 1.0 |
| `mass` | Mass m | Khối lượng mỗi nút (trừ nút khuyết tật) | 0.3 – 3.0 | 0.05 | 1.0 |
| `mode_kx` | Mode kx | Số nguyên chọn `kx = π·mode_kx/12` | 1.0 – 11.0 | 1.0 | 3.0 |
| `mode_ky` | Mode ky | Số nguyên chọn `ky = π·mode_ky/12` | 1.0 – 11.0 | 1.0 | 2.0 |
| `temperature` | Temperature | Nhiệt độ `T` điều khiển biên độ nhiệt | 0.0 – 1.0 | 0.01 | 0.1 |
| `damping` | Damping | Hệ số tắt dần nhân vận tốc `exp(-damping·h)` | 0.0 – 0.5 | 0.005 | 0.0 |
| `time_scale` | Time Scale | Hệ số nhân thời gian mô phỏng | 0.1 – 3.0 | 0.05 | 1.0 |
| `seed` | Seed | Hạt giống ngẫu nhiên cho mẫu nhiệt | 1.0 – 9999.0 | 1.0 | 1337.0 |

### Cấu hình mẫu (5 preset)

- `acoustic_mode` — **Mode âm học**: mẫu `Acoustic`, đặt `damping = 0.0`.
- `optical_mode` — **Mode quang học**: mẫu `Optical`, đặt `damping = 0.0`.
- `wavepacket` — **Gói sóng**: mẫu `Wavepacket`, đặt `damping = 0.0`.
- `defect` — **Mode khuyết tật**: mẫu `Defect` (nút giữa nhẹ hơn `0.35×m`), đặt `damping = 0.0`.
- `thermal_vibrations` — **Dao động nhiệt**: mẫu `Thermal`, đặt `temperature = 0.35`, `damping = 0.02`.

*Lưu ý:* Khi áp dụng preset, các tham số còn lại (`stiffness`, `coupling`, `mass`, `mode_kx`, `mode_ky`, `time_scale`, `seed`) giữ nguyên giá trị hiện có.

## 4. Chỉ số đo lường (metrics) và cách đọc

| Chỉ số | Công thức / nguồn trong code | Cách đọc |
|---|---|---|
| **Mode Frequency** | `ω_mode = 2√(k_eff/m)·√(sin²(kx/2)+sin²(ky/2))` | Tần số góc lý thuyết của mode chuẩn theo `(mode_kx, mode_ky)`; không phụ thuộc biên độ hay trạng thái tức thời. |
| **Max Displacement** | `max_i √(ux_i² + uy_i²)` trên 144 nút | Biên độ lệch cực đại tức thời; tăng vọt khi có xung kích hoặc nhiệt độ cao, giảm dần khi có tắt dần. |
| **Kinetic Energy** | `Σ 0.5·m_i·(vx_i² + vy_i²)` (chỉ số chính) | Động năng toàn phần; dao động tuần hoàn trao đổi với thế năng trong chế độ không tắt dần. |
| **Potential Energy** | `Σ 0.5·k_eff·[(Δux)²+(Δuy)²]` trên các liên kết kề | Thế năng đàn hồi tích lũy trong các lò xo; bằng 0 khi mạng ở trạng thái cân bằng. |
| **Steps** | Số lần gọi `step()` | Bộ đếm bước mô phỏng kể từ lần khởi tạo gần nhất. |

Khi `damping = 0`, tổng `Kinetic Energy + Potential Energy` gần như được bảo toàn (sai lệch tương đối dưới `10⁻³` sau 500 bước thử nghiệm trong unit test). Khi bật tắt dần, cả hai năng lượng suy giảm theo thời gian về trạng thái tĩnh.

## 5. Thí nghiệm gợi ý

1. **Kiểm chứng hệ thức tán sắc và ảnh hưởng của `k_eff`, `m`:**
   - Chọn preset `acoustic_mode`, đặt `damping = 0.0`, `time_scale = 1.0`, ghi lại **Mode Frequency** và vị trí chấm cam trên đường cong tán sắc.
   - Tăng `stiffness` từ `1.0` lên `4.0` (hoặc `coupling` lên `2.0`): quan sát chấm cam dịch lên cao gấp đôi khi `k_eff` tăng gấp 4 lần, đồng thời nhịp dao động trên lưới nhanh hơn tương ứng.
   - Đổi `mode_kx` từ `3` sang `11` và `mode_ky` từ `2` sang `11`: **Mode Frequency** tiến gần đỉnh nhánh `ω_max = 2√(k_eff/m)`.
   - *Câu hỏi:* Vì sao tần số mode 2D là căn bậc hai của tổng `sin²(kx/2) + sin²(ky/2)` thay vì tổng hai tần số 1D?

2. **So sánh mode âm học, quang học và mode khuyết tật:**
   - Chạy lần lượt `acoustic_mode` và `optical_mode` với cùng `mode_kx = 3, mode_ky = 2`, `damping = 0.0`. Quan sát hướng lệch `(ux, uy)` của các nút kề nhau: âm học cùng pha, quang học đảo dấu `(-1)^(i+j)` và `uy = -a`.
   - Chuyển sang preset `defect`, theo dõi nút trung tâm `(6, 6)` (khối lượng `0.35m`): biên độ tại tâm lớn hơn và dao động khu trú cục bộ thay vì lan đều.
   - *Câu hỏi:* Tại sao giảm khối lượng nút giữa tạo ra dao động khu trú, và vì sao chỉ số **Mode Frequency** không phản ánh trực tiếp khối lượng khuyết tật?

3. **Gói sóng, tắt dần và dao động nhiệt:**
   - Chọn `wavepacket` (`damping = 0.0`): quan sát gói sóng ban đầu khu trú ở giữa rồi tách thành các gợn lan ra biên; theo dõi **Kinetic Energy** và **Potential Energy** dao động bù trừ nhau, tổng gần như không đổi.
   - Sau đó tăng `damping` lên `0.1` rồi `0.5`: cả hai năng lượng và **Max Displacement** suy giảm rõ rệt.
   - Chọn `thermal_vibrations`, thử `temperature = 0.1` so với `0.8` và đổi `seed`: biên độ rung và năng lượng trung bình tăng theo nhiệt độ.
   - *Câu hỏi:* Trong chế độ không tắt dần, sai số năng lượng nhỏ đến đâu và điều gì xảy ra nếu tăng `time_scale` lên `3.0`?

## 6. Hạn chế của mô hình

- **Tuyến tính hóa điều hòa:** chỉ có lực đàn hồi tuyến tính `k_eff(u_j - u_i)`, bỏ qua phi điều hòa, giãn nở nhiệt, tán xạ phonon–phonon và hiệu ứng Umklapp.
- **Tách rời hai thành phần `x` và `y`:** lực theo `x` chỉ phụ thuộc `ux`, lực theo `y` chỉ phụ thuộc `uy`; không có độ cứng uốn/góc hay liên kết chéo, nên không mô tả được tỉ số Poisson.
- **Mạng đơn nguyên tử 12 × 12, biên tự do:** không có hai nguyên tử trong ô cơ sở như mạng hai nguyên tử thật; "mode quang học" ở đây là mẫu đảo dấu theo `(-1)^(i+j)` với tần số gần đỉnh vùng Brillouin. Không mô phỏng biên tuần hoàn.
- **Thống kê cổ điển:** nhiệt độ chỉ cấp biên độ Gauss cổ điển, không có năng lượng điểm không hay thống kê Bose–Einstein.
- **Khuyết tật đơn lẻ & đo tần số danh định:** chỉ một nút tâm có khối lượng `0.35m`; hàm `mode_freq()` vẫn dùng khối lượng danh nghĩa `mass` chứ không dùng khối lượng hiệu dụng của nút khuyết tật.
