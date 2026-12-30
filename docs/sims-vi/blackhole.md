# Thấu kính hấp dẫn lỗ đen (`blackhole`)

- **Mã mô phỏng:** `blackhole` — **Tên:** Thấu kính hấp dẫn lỗ đen (Gravitational Lensing)
- **Phân loại:** Hấp dẫn (Gravity) — **Bảng màu mặc định:** `copper` (có thể đổi sang bảng màu khác của ứng dụng)
- **Phương trình chính:** `α = 4GM/(c²b)`, `b_crit = (3√3/2)Rs ≈ 2.598 Rs`, `θ_E = √(4Rs/D)`

## 1. Hiện tượng quan sát được trên màn hình

Giữa khung hình là một **bóng tối tròn** (black hole shadow) sắc nét, bao quanh bởi **vòng photon** sáng rực và **vòng Einstein** mờ hơn nằm xa hơn một chút. Bên ngoài bóng tối, các ngôi sao trong nền không gian bị bẻ cong và kéo giãn thành những vòng cung đồng tâm quanh lỗ đen, tạo cảm giác nền sao bị "bóp méo" qua một thấu kính khổng lồ.

Khi bật đĩa bồi tụ (`disk_intensity > 0`), một dải sáng hình elip nghiêng bao quanh bóng tối; phía tiến về phía người xem (bên phải theo quy ước `wx > 0`) sáng hơn và rộng hơn phía lùi xa do hiệu ứng Doppler. Ở chế độ lỗ đen đôi (`binary_blackhole`), xuất hiện thêm một bóng tối thứ hai nhỏ hơn lệch sang bên phải, cùng bẻ cong nền sao và làm biến dạng vùng lân cận. Mô phỏng là ảnh tĩnh theo tham số (không tiến hóa theo thời gian): kéo chuột để dịch chuyển khung nhìn, cuộn chuột để thu phóng.

## 2. Cơ chế vật lý và toán học

Mô phỏng dùng **xấp xỉ thấu kính mỏng Schwarzschild** trên từng pixel thay vì tích phân trắc địa lặp:

1. **Tọa độ chuẩn hóa:** Mỗi pixel `(px, py)` trên lưới nội bộ (tối đa `220 × 400` pixel, sau đó phóng to lân cận gần nhất lên kích thước canvas) được ánh xạ sang tọa độ thế giới `(wx, wy)` có tính tỉ lệ khung hình, `camera_zoom` và độ dịch `(pan_x, pan_y)`.
2. **Bán kính Schwarzschild và bóng tối:** Bán kính hiệu dụng `rs = 0.14 × mass` (trong đơn vị tọa độ thế giới). Mọi tia có khoảng cách va chạm `d1 < b_crit`, với `b_crit = 2.598076 × rs` (tức `(3√3/2)Rs`), bị hút vào bóng tối và cho giá trị cường độ bằng `0`.
3. **Lệch góc và đảo ảnh thấu kính:** Với tia thoát ra ngoài, góc lệch được xấp xỉ bằng công thức yếu `α = 4·rs / max(d1, 10⁻⁶)` (radian). Bán kính ảnh vòng Einstein tương ứng `r_ein = 2√rs` (từ `θ_E = √(4Rs/D)` với `D = 1`). Tọa độ nguồn nền được đảo xuyên tâm theo `r_src = |d1 − r_ein² / d1|` và xoay góc thêm `α` trước khi tra nền sao.
4. **Nền sao thủ tục:** Hàm `stars_at` dùng hash phi tuyến sinh sao trên hai thang ô lưới (`cell = 0.10` và `0.048`), mật độ xác suất tăng theo `starfield_density`, độ sáng giảm bậc hai theo khoảng cách tới tâm sao. Tham số `seed` cố định cách bố trí sao.
5. **Đĩa bồi tụ:** Đĩa nằm trong dải bán kính elip `inner = 2.6·rs < ρ < outer = inner + 0.85`, với `ρ = hypot(wx, wy / ty)` và hệ số ép dọc `ty = max(1 − 0.82·disk_tilt, 0.08)`. Hồ sơ bán kính `prof = (1 − t)^1.4 · min(t/0.06, 1)` tắt dần ra ngoài; bất đối xứng Doppler `asym = max(1 + 0.36·φ, 0.12)^2.6` và dịch chuyển màu `shift = max(1 + (0.5 − color_shift)·0.8·φ, 0.2)` với `φ = wx / ρ`. Ngoài ra có thêm một quầng Gauss mờ tại `ρ = inner`.
6. **Vòng photon và vòng Einstein:** Khi `photon_ring` bật, hai vân Gauss cộng thêm tại `d1 = 1.05·b_crit` (biên độ `0.85`) và `d1 = 1.16·b_crit` (biên độ `0.28`) với độ rộng `w = 0.035·rs + 0.012`. Vòng Einstein là vân Gauss biên độ `0.32` tại `d1 = r_ein`. Tổng cường độ bị kẹp về `[0.0, 1.8]` rồi ánh xạ qua bảng màu.
7. **Lỗ đen đôi:** Khi bật `binary`, lỗ đen phụ khối lượng `rs2 = 0.75·rs` đặt tại `(0.62, 0.12)` cũng có bóng tối `bc2 = 2.598076·rs2`, cộng thêm góc lệch `4·rs2 / d2`; vùng nào gần lỗ đen phụ hơn (`d2 < d1`) sẽ lấy đảo ảnh quanh lỗ đen phụ.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Tên hiển thị (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `mass` | Khối lượng (Rs) | Tỉ lệ bán kính Schwarzschild `rs = 0.14·mass`; quyết định kích thước bóng tối và độ lệch | `0.3` – `2.5` (bước `0.05`) | `1.0` |
| `disk_intensity` | Độ sáng đĩa bồi tụ | Hệ số nhân độ sáng đĩa; `≤ 0.001` thì tắt hẳn đĩa | `0.0` – `2.0` (bước `0.05`) | `0.9` |
| `disk_tilt` | Độ nghiêng đĩa | Độ nghiêng hình chiếu của đĩa: càng lớn `ty` càng nhỏ, đĩa càng dẹt | `0.0` – `1.0` (bước `0.02`) | `0.55` |
| `starfield_density` | Mật độ nền sao | Tăng xác suất xuất hiện sao và cường độ tổng nền sao | `0.0` – `1.0` (bước `0.02`) | `0.6` |
| `camera_zoom` | Thu phóng camera | Phóng to/thu nhỏ vùng quan sát (cuộn chuột cũng thay đổi khóa này) | `0.5` – `2.5` (bước `0.05`) | `1.0` |
| `color_shift` | Dịch chuyển Doppler | Điều chỉnh biên độ dịch sáng/tối hai phía đĩa (`0.5` là cân bằng) | `0.0` – `1.0` (bước `0.02`) | `0.35` |
| `photon_ring` | Vòng photon | Bật/tắt hai vân sáng vòng photon sát mép bóng tối | `bool` (bật/tắt) | `true` |
| `seed` | Hạt giống ngẫu nhiên | Đổi vị trí và độ sáng các ngôi sao nền | `1` – `999` (bước `1`) | `42` |

- **Tương tác chuột:** kéo chuột trái để dịch `(pan_x, pan_y)`; lăn con lăn để nhân `camera_zoom` theo bước `(1 + clamp(Δ, −60, 60)·0.002)` giới hạn trong `0.5` – `2.5`.

### Cấu hình mẫu (Presets)

| ID | Tên (VI) | Đặc điểm tham số chính |
|---|---|---|
| `starfield_lens` | Thấu kính nền sao | `mass=1.0`, `disk_intensity=0.35`, `starfield_density=0.7`, các tham số khác mặc định |
| `einstein_ring` | Vòng Einstein | `mass=1.6`, `disk_intensity=0.0`, `starfield_density=0.85`, `camera_zoom=0.9`, `photon_ring=true` |
| `accretion_disk` | Đĩa bồi tụ | `mass=1.1`, `disk_intensity=1.5`, `disk_tilt=0.35`, `starfield_density=0.35`, `color_shift=0.45` |
| `binary_blackhole` | Lỗ đen đôi | `mass=0.85`, `disk_intensity=0.9`, `disk_tilt=0.6`, `starfield_density=0.65`, bật `binary=true` |
| `extreme_shadow` | Bóng tối cực đoan | `mass=2.2`, `disk_intensity=0.7`, `disk_tilt=0.25`, `starfield_density=0.5`, `camera_zoom=1.35`, `color_shift=0.8` |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Tên (VI) | Công thức trong code | Cách đọc |
|---|---|---|---|
| `Lensing Deflection` (chỉ số chính) | Độ lệch thấu kính hấp dẫn | `(4·rs)` radian đổi sang độ (`≈ 32.1° × mass`) | Góc lệch đặc trưng ở khoảng cách `b = 1` (bằng `Rs`); tỉ lệ thuận tuyến tính với `mass` |
| `Shadow Radius` | Bán kính bóng tối | `b_crit · camera_zoom · (rh / 2)` px | Bán kính bóng tối trên bộ đệm kết xuất (chiều cao `rh`); tăng theo `mass` và `camera_zoom` |
| `Disk Flux` | Thông lượng đĩa | `100 · (Σ cường độ đĩa) / (rw·rh)` | Độ sáng trung bình trên toàn khung; bằng `0` khi tắt đĩa, tăng theo `disk_intensity` và vùng đĩa phủ |
| `Photon Steps` | Bước photon | `24 + min(số pixel không bị chặn, 1)` | Giá trị cố định `24` khi toàn bộ khung bị che, `25` khi có ít nhất một tia thoát ra |

## 5. Thí nghiệm gợi ý

1. **Khảo sát ngưỡng bóng tối và vòng Einstein:** Chọn preset `einstein_ring`, sau đó tăng dần `mass` từ `1.0` lên `2.2` và quan sát `Shadow Radius` cùng `Lensing Deflection`. *Câu hỏi:* Vì sao vòng sáng Einstein vẫn nằm cách xa mép bóng tối hơn khi khối lượng tăng, và vì sao `b_crit ∝ Rs` còn `r_ein ∝ √Rs`?
2. **Hiệu ứng Doppler trên đĩa bồi tụ:** Chọn preset `accretion_disk`, cố định `disk_intensity = 1.5`, rồi quét `color_shift` từ `0.0` qua `0.5` đến `1.0`. *Câu hỏi:* Tại sao ở `color_shift = 0.5` hai phía đĩa cân bằng hơn, còn lệch về `0.0` hay `1.0` làm một phía sáng vượt trội? So sánh với trường hợp thực tế khi đĩa quay quanh lỗ đen.
3. **Bẻ cong nền sao trong hệ lỗ đen đôi:** Chọn `binary_blackhole`, thử đổi `seed` vài lần (ví dụ `42`, `128`, `777`), rồi kéo chuột đưa lỗ đen phụ ra giữa khung. *Câu hỏi:* Vùng nào quanh hai lỗ đen có nhiều ảnh sao nhân đôi/kéo giãn mạnh nhất, và điều gì xảy ra khi bóng tối của lỗ đen phụ chồng lấn lên vòng Einstein của lỗ đen chính?

## 6. Hạn chế mô hình

- **Xấp xỉ thấu kính mỏng một lần:** Không tích phân đường trắc địa photon theo từng bước; do đó `Photon Steps` thực chất chỉ là hằng số `24`/`25`, và không mô phỏng chính xác ảnh bậc cao hay đĩa bồi tụ phía sau bị uốn cong lên trên/dưới bóng tối như trong ray-tracing Schwarzschild đầy đủ.
- **Đĩa bồi tụ là mô hình hình chiếu 2D:** Công thức elip + bất đối xứng `φ = wx/ρ` chỉ tạo hiệu ứng Doppler và dịch màu theo một chiều ngang, chưa tính quỹ đạo Kepler, nhiệt độ đĩa hay thấu kính của chính đĩa.
- **Độ phân giải nội bộ giới hạn:** Lưới kết xuất tối đa `220 × 400` pixel rồi phóng to lân cận gần nhất, nên vòng photon và sao có thể bị răng cưa khi phóng to mạnh.
- **Hệ lỗ đen đôi là ghép xấp xỉ:** Hai thấu kính Schwarzschild tĩnh cộng độ lệch và chọn đảo ảnh theo lỗ đen gần hơn, không phải nghiệm tương đối tổng quát hai vật thể chuyển động/quay quanh nhau.
