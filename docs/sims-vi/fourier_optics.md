# Quang học Fourier & Nhiễu xạ (`fourier_optics`)

> Danh mục: Quang học · Mô phỏng 2D vô hướng 64×64 bằng FFT · Màu mặc định: `copper`

## 1. Hiện tượng quan sát được trên màn hình

Màn hình hiển thị **phân bố cường độ ánh sáng nhiễu xạ** qua một khẩu độ 2D trên lưới 64×64 điểm ảnh:
- **Khe đơn (`single_slit`)**: một dải sáng trung tâm rộng theo phương ngang, hai bên là các vân phụ song song yếu dần.
- **Khe đôi (`double_slit`)**: hệ vân giao thoa sáng–tối song song, được bao trong đường bao nhiễu xạ của từng khe.
- **Lỗ tròn (`circular`)**: đốm sáng tròn ở tâm (đĩa Airy) bao quanh bởi các vòng sáng đồng tâm yếu.
- **Lục giác (`hexagonal`)**: đốm tâm có đối xứng 6 cạnh cùng các vân phụ tỏa theo các hướng đối xứng của lục giác.
- **Cách tử (`grating`)**: nhiều dải sáng sắc nét, song song, cách đều — thể hiện các bậc nhiễu xạ bậc cao.

Do cường độ chênh lệch lớn, màn hình luôn hiển thị theo thang nén logarit chuẩn hóa về [0, 1] để thấy cả vân yếu. Kéo chuột trên vùng hiển thị sẽ dịch chuyển vị trí khẩu độ (trong giới hạn ±0,7 nửa bề ngang lưới), làm phổ nhiễu xạ kèm pha nghiêng tương ứng.

## 2. Cơ chế vật lý và toán học

Phương trình trong `META`:
```text
I = |FFT(aperture)|^2
Fresnel = |IFFT(FFT(a) * exp(-i pi lambda z (fx^2+fy^2)))|^2
```

Quy trình tính toán trong `FourierOpticsSim::recompute` trên lưới `N = 64` (`half = 32`):
1. **Dựng hàm truyền khẩu độ nhị phân** `a(x, y) ∈ {0, 1}` quanh tâm lưới (có dịch theo chuột `cx, cy`):
   - Đặt `w = max(slit_width × 32, 0.8)`, `d = max(slit_separation × 32, 1.5)`. Tọa độ cục bộ `dx = x - 31.5 - cx·32`, `dy = y - 31.5 - cy·32`.
   - Khe đơn: `|dx| ≤ w/2` và `|dy| ≤ 16`.
   - Khe đôi: `||dx| - d/2| ≤ 0.35w` và `|dy| ≤ 16` (mỗi khe rộng `0.7w`, cách tâm `d/2`).
   - Lỗ tròn: `dx² + dy² ≤ (1.2w)²`.
   - Lục giác: với `r = 1.2w`, `|dx| ≤ 0.866r`, `|dy| ≤ r` và `0.5|dx| + 0.866|dy| ≤ 0.866r`.
   - Cách tử: bước rãnh `pitch = max(1.6w, 3.0)`, rãnh thỏa `|dx - k·pitch| ≤ 0.25w`, `|dy| ≤ 16`, `k = round(dx/pitch)` với `|k| ≤ 4` (tối đa 9 rãnh).
2. **Biến đổi Fourier thuận 2D**: gọi `fft2d(re, im, 64, 64, false)` để chuyển khẩu độ sang miền không gian tần số `(fx, fy)`.
3. **Fraunhofer vs Fresnel**:
   - `fraunhofer`: giữ nguyên phổ sau FFT (tương ứng quan sát trường xa khi `z → ∞`).
   - `fresnel`: nhân phổ với pha lan truyền bậc hai `exp(-iπ·scale·(fx²+fy²))`, trong đó `scale = wavelength × propagate_z × 32`, `fx = (kx - 32)/64`, `fy = (ky - 32)/64`; sau đó biến đổi ngược `fft2d(..., true)`.
4. **Cường độ và căn giữa phổ**: dịch tần số 0 về giữa màn hình (`fftshift`), tính `I = re² + im²`.
5. **Nén logarit**: với `g = log_gain`, `max_i = max(I)`, giá trị hiển thị là `ln(1 + g·I) / ln(1 + g·max_i)` ánh xạ vào thang màu `copper`.

Quan hệ vật lý cốt lõi: bề rộng khe `w` càng nhỏ thì vùng trung tâm trên màn càng rộng (theo tỉ lệ nghịch); khoảng cách hai khe `d` càng lớn thì vân giao thoa càng mau; ở chế độ Fresnel, `wavelength` và `propagate_z` làm thay đổi pha bậc hai và biến dạng cấu trúc trường gần.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển (`CONTROLS`)

| Khóa | Nhãn | Kiểu / Miền giá trị | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `wavelength` | Bước sóng | range `0.2 – 4.0` (bước `0.05`, đơn vị `um`) | `1.5` | Bước sóng ánh sáng; tham gia pha lan truyền Fresnel |
| `slit_width` | Bề rộng khe | range `0.05 – 0.8` (bước `0.01`) | `0.25` | Kích thước tương đối của khẩu độ (`w = max(slit_width×32, 0.8)`) |
| `slit_separation` | Khoảng cách hai khe | range `0.05 – 0.9` (bước `0.01`) | `0.45` | Khoảng cách tương đối giữa hai khe (`d = max(slit_separation×32, 1.5)`) |
| `propagate_z` | Khoảng truyền z | range `0.0 – 100.0` (bước `1.0`) | `30.0` | Khoảng truyền; chỉ có tác dụng trong chế độ Fresnel |
| `mode` | Chế độ | select: `fraunhofer`, `fresnel` | `fraunhofer` | Chọn xấp xỉ trường xa (Fraunhofer) hay trường gần (Fresnel) |
| `aperture` | Khẩu độ | select: `single_slit`, `double_slit`, `circular`, `hexagonal`, `grating` | `single_slit` | Hình dạng lỗ/khe truyền sáng |
| `log_gain` | Độ khuếch đại log | range `0.1 – 20.0` (bước `0.1`) | `4.0` | Hệ số `g` trong nén `ln(1 + g·I)` giúp làm nổi vân yếu |
| `time_scale` | Tốc độ thời gian | range `0.1 – 4.0` (bước `0.1`) | `1.0` | Điều khiển vòng lặp bước (`> 0` đánh dấu `dirty` để vẽ lại) |
| `seed` | Hạt giống ngẫu nhiên | range `1.0 – 9999.0` (bước `1.0`) | `42.0` | Lưu cấu hình ngẫu nhiên; thuật toán hiện tất định nên không đổi hình ảnh |

### Cấu hình mẫu (`PRESETS`)

| Mã preset | Tên | Tham số áp dụng |
|---|---|---|
| `single_slit` | Khe đơn | `aperture=single_slit`, `mode=fraunhofer`, `slit_width=0.25` |
| `double_slit` | Khe đôi | `aperture=double_slit`, `mode=fresnel`, `slit_width=0.25`, `slit_separation=0.45`, `wavelength=1.5`, `propagate_z=30.0` |
| `airy_disk` | Đĩa Airy | `aperture=circular`, `mode=fraunhofer`, `slit_width=0.3` |
| `hex_aperture` | Khẩu độ lục giác | `aperture=hexagonal`, `mode=fraunhofer`, `slit_width=0.3` |
| `grating` | Cách tử nhiễu xạ | `aperture=grating`, `mode=fraunhofer`, `slit_width=0.35` |

Mọi preset đều căn lại khẩu độ về tâm (`cx = 0, cy = 0`); các tham số còn lại giữ theo giá trị hiện tại (trừ các khóa được nêu ở trên).

## 4. Chỉ số đo lường (`metrics`) và cách đọc

Các chỉ số lấy từ `intensity` 64×64 đã căn giữa phổ, riêng quét biên dọc trên **hàng giữa** (`y = 32`):

| Chỉ số | Cách tính | Cách đọc |
|---|---|---|
| `Peak Intensity` | Giá trị lớn nhất trên hàng giữa (`Peak` toàn mảng dùng cho `primary_metric`) | Cường độ đỉnh tuyệt đối (dạng `%.3e`); nếu kéo khẩu độ lệch tâm có thể đỉnh chính rời hàng giữa |
| `Central Width` | Số điểm ảnh trên hàng giữa có `I ≥ 0.5 × peak` | Bề rộng vùng trung tâm (FWHM) tính bằng pixel; giảm khi tăng `slit_width` |
| `First Minimum` | Khoảng cách từ `x = 32` sang phải tới cực tiểu cục bộ đầu tiên (`0` nếu không có) | Vị trí vân tối đầu tiên trên hàng giữa; tăng khi khe hẹp lại (Fraunhofer) |
| `Fringe Count` | Số đỉnh cục bộ trên hàng giữa thỏa `I > 0.1 × peak` | Mật độ vân sáng nổi bật; tăng khi `slit_separation` tăng hoặc bước sóng giảm trong Fresnel |
| `Energy` | Tổng `∑ I` trên toàn bộ 64×64 điểm ảnh | Năng lượng (thông lượng) tương đối của toàn ảnh nhiễu xạ |
| `Steps` | Số lần gọi `step()` | Số bước mô phỏng đã trôi qua |

## 5. Thí nghiệm gợi ý

### Thí nghiệm 1: Định luật tỉ lệ nghịch của khe đơn (Fraunhofer)
- **Thiết lập**: chọn preset `single_slit`; giữ `mode = fraunhofer`; lần lượt đặt `slit_width = 0.15` rồi `0.50`.
- **Quan sát**: ghi lại `Central Width` và `First Minimum` ở hai lần chạy.
- **Câu hỏi**: Khi bề rộng khe tăng khoảng 3,3 lần, bề rộng vân trung tâm và vị trí cực tiểu đầu tiên thay đổi thế nào? Có đúng xu hướng tỉ lệ nghịch `w` không?

### Thí nghiệm 2: So sánh Fraunhofer và Fresnel ở khe đôi
- **Thiết lập**: chọn preset `double_slit` (mặc định đang ở `mode = fresnel`, `wavelength = 1.5`, `propagate_z = 30.0`). Sau đó đổi `mode` sang `fraunhofer`, rồi quay lại `fresnel` và tăng `propagate_z` lên `80.0`, đổi `wavelength = 3.0`.
- **Quan sát**: đếm `Fringe Count`, theo dõi `Peak Intensity` và hình dạng đường bao vân.
- **Câu hỏi**: Vì sao pha bậc hai `exp(-iπ·λ·z·32·(fx²+fy²))` làm vân biến dạng khi `z` và `λ` thay đổi, trong khi ở chế độ Fraunhofer (không phụ thuộc `propagate_z`) hình ảnh gần như cố định?

### Thí nghiệm 3: Điều chỉnh thang log và dịch khẩu độ
- **Thiết lập**: chọn preset `grating` (hoặc `airy_disk`), kéo chuột lệch góc để dịch khẩu độ, lần lượt thử `log_gain = 1.0`, `4.0`, `20.0`.
- **Quan sát**: độ rõ của các vân bậc cao / vòng Airy phụ và vị trí đỉnh trên hàng giữa khi khẩu độ dịch chuyển.
- **Câu hỏi**: Tăng `log_gain` giúp thấy thêm bao nhiêu vân yếu, nhưng có làm `Fringe Count` và `Peak Intensity` thay đổi không? Vì sao `Peak Intensity` đo trên hàng giữa có thể sụt giảm rõ rệt khi kéo lệch khẩu độ?

## 6. Hạn chế của mô hình

- **Quang học vô hướng 2D, lưới nhỏ 64×64**: bỏ qua phân cực, chỉ dùng biên độ nhị phân 0/1, không zero-padding hay cửa sổ làm mượt nên biên khẩu độ gây rò rỉ phổ và răng cưa rời rạc.
- **Vùng khẩu độ bị giới hạn** theo nửa chiều cao lưới (`|dy| ≤ 16` với khe/cách tử, `r = 1.2w` với tròn/lục giác).
- **Xấp xỉ Fresnel paraxial**: pha bậc hai rời rạc với hệ số tỉ lệ `32` và đơn vị `wavelength` (µm) mang tính mô hình hóa tương đối, không phải nghiệm chính xác của phương trình Helmholtz hay nhiễu xạ góc rộng.
- **Tham số không hoặc ít tham gia vật lý**: `seed` không ảnh hưởng kết quả (mô phỏng tất định); `time_scale` chỉ kích hoạt tính lại mỗi bước (clamp tối thiểu `0.1` nên luôn `> 0`); `dt` truyền vào `step()` bị bỏ qua.
- **Chỉ số phụ thuộc hàng giữa**: `Peak Intensity`, `Central Width`, `First Minimum` và `Fringe Count` đều quét hàng `y = 32`; khi khẩu độ bị dịch `cy ≠ 0` hoặc vân không cắt trục giữa, phần đọc chỉ số có thể bỏ sót đỉnh hoặc trả `First Minimum = 0`.
