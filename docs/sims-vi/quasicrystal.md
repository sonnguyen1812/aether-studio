# Tinh thể giả & Nhiễu xạ (Quasicrystal & Diffraction)

- **ID mô phỏng:** `quasicrystal`
- **Nhóm:** Mẫu hình (`Patterns` / Mẫu hình)
- **Phương trình (META):** `psi(r) = sum_i cos(k_i . r + phi_i), k_i at 2 pi i / n; I(q) = log(1 + |FFT(psi)|^2)`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Màn hình hiển thị hoa văn hai chiều được tạo bởi tổng của `n` sóng phẳng có vector sóng phân bố đều trên vòng tròn. Hoa văn có **đối xứng quay bậc n** (5, 7, 8, 10 tia…) — những bậc đối xứng mà tinh thể tuần hoàn thông thường trong tự nhiên không thể có — nhưng lại **không tuần hoàn** theo phép tịnh tiến: mẫu hình lặp lại theo kiểu bán tuần hoàn (quasiperiodic).

Ở chế độ mặc định **Không gian thực** (`real`), ta thấy các vân sáng tối dạng hàng cầu vồng dệt chồng lên nhau. Khi bật **Nhiễu xạ (FFT)** (`diffraction`), màn hình chuyển sang ảnh nhiễu xạ: nền tối gần như đen với các **đỉnh Bragg sắc nét** xếp theo đúng đối xứng bậc `n` (ví dụ 5 tia → 10 đỉnh sáng quanh tâm kèm các đỉnh phụ dạng vòng). Khi chạy thời gian, toàn bộ hoa văn xoay chậm quanh tâm; kéo chuột làm hoa văn dịch tâm và dịch pha phason từng bậc.

## 2. Cơ chế vật lý/toán học

### Tổng sóng phẳng

Code dựng trường thực trên lưới `n x n` (với `n = resolution`), tọa độ chuẩn hóa `u, v = (pixel - n/2) / (n/2) - (cx, cy)` thuộc khoảng `[-1, 1]`:

- Số sóng vật lý `k = wave_number * pi` (mặc định `wave_number = 6` → `k = 6π ≈ 18.85`).
- Góc vector sóng thứ `i`: `θ_i = 2π i / folds + rot`, với `rot = 0.25 * t + seed * φ`, `φ = 0.6180339887498949` (tỉ lệ vàng).
- `psi(u,v) = (1/folds) * Σ_{i=0}^{folds-1} cos(k (cos θ_i · u + sin θ_i · v) + ph_i)`, trong đó pha phason `ph_i = phason * (1 + φ · i)`.
- Đường bao điều biến: `env = 1 + 0.35 * amplitude_mod * cos(2π φ · 0.7 (u - v) + phason)`, trường cuối cùng `psi * env`.

Vì `folds` sóng cùng biên độ trải đều góc và cùng trọng số, tổng mang đối xứng quay bậc `folds`; chuỗi pha `1 + φ·i` khiến các mặt sóng không khớp tuần hoàn mà tạo cấu trúc quasiperiodic. `seed` chỉ ảnh hưởng pha chung `rot` (góc quay ban đầu của mẫu), không phải nhiễu ngẫu nhiên.

### Chế độ nhiễu xạ

Khi `mode = "diffraction"`, code lấy `psi` ở không gian thực rồi chạy `fft2d` 2 chiều phức bất biến lặp (forward, không chuẩn hóa), tính cường độ logarit `I = ln(1 + |FFT(psi)|^2)`, chuẩn hóa theo giá trị lớn nhất và `fftshift` để tần số 0 nằm ở giữa. Ảnh ba chiều này cho thấy các đỉnh nhiễu xạ rời rạc — dấu hiệu "trật tự tầm xa" của tinh thể giả dù không có ô đơn vị tuần hoàn.

### Đếm đỉnh và vẽ

- `count_peaks` quét các điểm nội `2..n-2`, đếm cực đại cục bộ theo 4 lân cận (trên/dưới/trái/phải) vượt ngưỡng: ngưỡng `0.55` ở chế độ thực, `0.35` trên ảnh FFT đã chuẩn hóa.
- `render_field` lấy mẫu lại gần nhất (nearest-neighbor) từ lưới `n x n` lên kích thước canvas; ở chế độ nhiễu xạ cận dưới thang màu cố định `lo = 0`, ở chế độ thực `lo = min(field)`. Cờ `dirty` kích hoạt tính lại khi đổi tham số, preset, reset hoặc mỗi bước thời gian có `time_scale > 0`.
- `step(dt)`: chỉ khi `time_scale > 0` mới tăng `t += dt * time_scale`, `steps += 1`; khi `time_scale = 0` mẫu đứng yên.
- Chuột (nhấn/kéo): tọa độ chuẩn hóa `nx, ny`, đặt `cx, cy = clamp((n - 0.5) * 1.4, -0.7, 0.7)` và tăng `phason = (phason + 0.05) mod 2π`.

## 3. Bảng điều khiển

| Khóa | Nhãn | Loại / Miền | Bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `fold` | Fold (n) / Số tia đối xứng (n) | range `3`–`14` (làm tròn, kẹp `3..14`) | `1` | `5` | Số sóng phẳng và bậc đối xứng quay |
| `wave_number` | Wave Number / Số sóng | range `1.0`–`24.0` | `0.25` | `6.0` | `k = wave_number * π`, mật độ vân sóng |
| `amplitude_mod` | Amplitude Mod / Điều biến biên độ | range `0.0`–`1.0` | `0.01` | `0.0` | Độ mạnh đường bao điều biến `cos(2π φ·0.7·(u-v)+phason)` |
| `phason` | Phason Shift / Dịch pha phason | range `0.0`–`6.2832` | `0.01` | `0.0` | Dịch pha phi tuyến theo từng sóng `ph_i = phason(1+φ i)` |
| `mode` | Mode / Chế độ | select: `real` (Không gian thực), `diffraction` (Nhiễu xạ FFT) | — | `real` | Hiển thị mẫu thực hay ảnh FFT log |
| `resolution` | Resolution / Độ phân giải | select: `64` (64×64), `128` (128×128) | — | `64` | Lưới tính toán/FFT |
| `time_scale` | Time Scale / Tốc độ thời gian | range `0.0`–`4.0` | `0.1` | `1.0` | Hệ số thời gian làm mẫu xoay (`0` = dừng) |
| `seed` | Seed / Hạt giống ngẫu nhiên | range `1`–`9999` | `1` | `42` | Chỉ xác định góc quay ban đầu qua `seed * φ` |

### Cấu hình mẫu (Presets)

Preset đặt lại `cx = cy = 0`, `t = 0`, `steps = 0` rồi gán bộ tham số:

| ID | Tên | `fold` | `mode` | `wave_number` | `amplitude_mod` | `phason` |
|---|---|---|---|---|---|---|
| `five_fold` | Five-Fold / Năm tia | 5 | `real` | 6.0 | 0.0 | 0.0 |
| `seven_fold` | Seven-Fold / Bảy tia | 7 | `real` | 7.0 | 0.15 | 0.4 |
| `eight_fold` | Eight-Fold / Tám tia | 8 | `real` | 6.0 | 0.0 | 0.0 |
| `ten_fold` | Ten-Fold / Mười tia | 10 | `real` | 8.0 | 0.25 | 0.7 |
| `diffraction` | Diffraction Peaks / Đỉnh nhiễu xạ | 5 | `diffraction` | 6.0 | 0.0 | 0.0 |

## 4. Chỉ số đo lường và cách đọc

- **Rotational Order:** `"{fold}-fold"` — bậc đối xứng đang cài đặt (cũng là chỉ số chính `primary_metric = fold`). Đọc trực tiếp từ tham số `fold`, không phải kết quả đo từ ảnh.
- **Peak Count:** số cực đại cục bộ vượt ngưỡng. Ở chế độ thực (ngưỡng `0.55`) thường báo số "điểm sáng" của hoa văn; ở chế độ nhiễu xạ (ngưỡng `0.35` sau chuẩn hóa) phản ánh số đỉnh Bragg bắt được. Giá trị > 5 là dấu hiệu có nhiều đỉnh đối xứng (test kiểm chứng `five_fold` và `diffraction` đều cho `>= 5`).
- **Contrast:** `std(field) / max(|mean(field)|, 1e-6)` — độ tương phản tương đối. Ở chế độ thực dao động rõ theo `amplitude_mod`/`fold`; ở chế độ nhiễu xạ nền đen chiếm đa số nên `Contrast` lớn hơn đáng kể.
- **Entropy:** entropy Shannon chuẩn hóa của histogram 32 bin trên miền `[min, max]`, chia cho `ln(32)` (miền `0..1`). Cao gần 1 khi phân bố giá trị trải đều; thấp khi ảnh chỉ có vài đỉnh sáng trên nền tối (điển hình của chế độ nhiễu xạ).
- **Steps:** số bước thời gian đã tích lũy; chỉ tăng khi `time_scale > 0` và bị đặt lại về `0` khi reset/đổi preset.

## 5. Thí nghiệm gợi ý

1. **Đối xứng không tinh thể:** Chọn preset `five_fold`, ghi lại `Peak Count` và `Contrast`; sau đó tăng `fold` lần lượt lên `7`, `8`, `10` (hoặc thử preset `seven_fold`, `eight_fold`, `ten_fold`). Quan sát hoa văn vẫn sắc nét và đối xứng bậc `n` nhưng không lặp tuần hoàn. *Câu hỏi:* Vì sao tổng các sóng phẳng cách đều góc lại tạo đối xứng 5, 7, 8, 10 tia trong khi mạng tinh thể tịnh tiến chỉ cho phép 1, 2, 3, 4, 6 tia?
2. **Từ hoa văn đến đỉnh Bragg:** Bắt đầu với `five_fold` (`mode = real`, quan sát `Peak Count` và `Contrast`), rồi đổi `mode` sang `diffraction`. So sánh: ảnh FFT có các đỉnh rời rạc, `Contrast` tăng mạnh và `Entropy` giảm xuống thấp. Thử thêm `resolution = 128` để thấy đỉnh sắc hơn. *Câu hỏi:* Ảnh nhiễu xạ cho biết gì về trật tự tầm xa của mẫu hình mà ảnh thực khó thấy?
3. **Phason và điều biến:** Chọn `ten_fold` (`amplitude_mod = 0.25`, `phason = 0.7`), rồi kéo `phason` từ `0` đến `6.28` (hoặc kéo chuột để dịch pha và tâm) và thay đổi `amplitude_mod` từ `0` lên `1`. Quan sát hoa văn trượt pha bên trong dù gần như giữ nguyên bố cục tổng thể (biến dạng phason), còn `amplitude_mod` tạo dải sáng tối lớn phủ lên mẫu. *Câu hỏi:* Phason khác gì so với phép tịnh tiến thông thường của một tinh thể?

## 6. Hạn chế mô hình

- Đây là tổng sóng phẳng giải tích, không phải mô phỏng nguyên tử động lực hay năng lượng thực; `seed` chỉ xoay pha chung chứ không tạo nhiễu hay thay đổi cấu trúc.
- Đường bao `amplitude_mod` là một cosin một tần số tùy chỉnh, không phải biên độ riêng của từng sóng thành phần như công thức tổng quát `phi_i` gợi ý.
- FFT tính trên `64×64` hoặc `128×128` không cửa sổ, chưa hiệu chỉnh rò rỉ phổ; `Peak Count` chỉ là đếm cực đại cục bộ 4 lân cận theo ngưỡng cố định nên nhạy với độ phân giải và biên.
- `phason` qua `set_param` không bị kẹp trong `set_param` (chỉ slider giới hạn `0..6.2832` và chuột lấy modulo `2π`); `cx, cy` chỉ đổi được bằng chuột, không có trong bảng điều khiển.
