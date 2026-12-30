# Thủy động lực học từ (`mhd`) — Plasma

Mô phỏng **MHD không nén được 2D** tuần hoàn trên lưới `64×64` trong miền `[0, 2π)²`, tiến hóa đồng thời trường xoáy `ω` và thế vectơ từ `A` bằng bộ giải Poisson phổ FFT kết hợp sai phân hữu hạn trung tâm và tích phân Runge-Kutta bậc 2 (RK2).

## 1. Hiện tượng quan sát được trên màn hình

- Một trường plasma 2D tuần hoàn được nội suy song tuyến tính từ lưới `64×64` lên khung hình và tô màu theo bảng màu mặc định `copper` (chuẩn hóa theo `[min, max]` của trường hiển thị).
- Có 3 chế độ xem: **Dòng điện `j`** (mặc định), **Xoáy `ω`** và **Từ trường `|B|`**. Ở chế độ `j` và `|B|` dễ thấy các **lớp dòng điện mỏng** sáng rực co kéo lại, gợi quá trình tái liên kết từ trường; ở chế độ `ω` thấy rõ các đám xoáy và dải cắt (shear layer) uốn cong, cuộn tròn.
- Các cấu trúc tuần hoàn gói qua biên (điều kiện biên tuần hoàn); khi tăng độ nhớt/điện trở suất, trường tắt dần mượt; khi giảm chúng, cấu trúc mịn và dốc dần xuất hiện rồi khuếch tán ở thang lưới.
- **Tương tác chuột**: nhấp hoặc kéo chuột trái (`buttons == 1`) để bơm đồng thời xoáy và thế từ cùng dấu; chuột phải (`buttons == 2`) bơm ngược dấu. Mỗi lần tác động cộng một gói Gauss bán kính `σ = 0.35` (ngưỡng `g > 10⁻⁴`): `ω += ±4.0·g`, `A += ±1.5·g`, rồi giải lại `ψ, j, B`.

## 2. Cơ chế vật lý / toán học (theo code)

Phương trình trong `META` (dạng xoáy–từ thông, mHD không nén được 2D):

`ω_t + {ψ,ω} = {A,j} + ν∇²ω`,  `A_t + {ψ,A} = η∇²A`

- **Trường và ngoặc Poisson**: `ω = ∇²ψ` (hàm dòng `ψ`), `j = ∇²A` (mật độ dòng), `B = α(∂_y A, −∂_x A)` với `α = alfven_speed`; vận tốc `v = (∂_y ψ, −∂_x ψ)`. Trong `rhs`, `{ψ,ω} = ψ_x ω_y − ψ_y ω_x`, `{A,j} = A_x j_y − A_y j_x` (nhân thêm `α`), `{ψ,A} = ψ_x A_y − ψ_y A_x`. Số hạng từ lực là `+α{A,j}` trong phương trình `ω`; số hạng khuếch tán là `ν∇²ω` và `η∇²A`.
- **Bộ giải Poisson phổ** (`solve_poisson`): biến đổi FFT 2D (`fft2d`), chia từng mode phức cho `k² = k_x² + k_y²` với số sóng `k(i)` lấy từ `−N/2…N/2` (`k² ≤ 10⁻¹²` đặt bằng `0`), rồi FFT ngược 2D. Nhờ vậy `ψ` và `j` được tính lại chính xác trên lưới tuần hoàn.
- **Đạo hàm không gian**: sai phân trung tâm bậc 2 tuần hoàn (`dx`, `dy`, bước lưới `DX = 2π/64`) và Laplacian 5 điểm (`lap`). Cấu trúc `A` được suy ra `B` qua `bx = α·dy(A)`, `by = −α·dx(A)`, nên `∇·B` tự triệt tiêu gần như tuyệt đối (kiểm thử `div_b_near_zero` yêu cầu `< 10⁻⁸`).
- **Tích phân thời gian** (`step`): `total = dt × time_scale`; bước tối đa `hmax = max(min(dt, cfl_dt()), 10⁻⁵)`, trong đó `cfl_dt = min(0.2·DX/(v_max + α + 1), 0.1·DX²/max(ν+η, 10⁻⁹))`. Số bước con `n = clamp(ceil(total/hmax), 1, 8)` và `h = min(total/n, hmax)`; mỗi bước con là **RK2 điểm giữa** (`k1 = rhs(w, A)`, `w_mid = w + ½h·k1`, `k2 = rhs(w_mid, A_mid)`, `w += h·k2`), sau đó `refresh()` tính lại `ψ, j, B`. Nếu `total > 8·hmax`, một khung chỉ tiến được tối đa `8·hmax`.
- **Điều kiện đầu & hạt giống**: `apply_preset` nạp `(ω, A)` trên lưới `fx, fy = x·DX, y·DX`, pha `ph = (seed % 360)·π/180`; `seed` chỉ ảnh hưởng dịch pha theo `ph`.

## 3. Bảng điều khiển & Cấu hình mẫu

### Khóa điều khiển

| Khóa | Nhãn UI | Kiểu | Miền giá trị / tùy chọn | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `resistivity` | Điện trở suất η | range | `0.0002` – `0.05`, bước `0.0002` | `0.002` | Điện trở suất `η` khuếch tán `A` (`η∇²A`); giảm để tái liên kết chậm lại và dốc trường hơn (clamp `10⁻⁵`–`0.2`) |
| `viscosity` | Độ nhớt ν | range | `0.0002` – `0.05`, bước `0.0002` | `0.002` | Độ nhớt `ν` khuếch tán xoáy `ω` (`ν∇²ω`); tăng để tắt xoáy nhanh (clamp `10⁻⁵`–`0.2`) |
| `alfven_speed` | Tốc độ Alfvén | range | `0.1` – `3.0`, bước `0.1` | `1.0` | Hệ số `α` nhân vào lực Lorentz `{A,j}` và quy mô `B`; đổi giá trị sẽ gọi `refresh()` (clamp `0.0`–`5.0`) |
| `dt` | Bước thời gian | range | `0.001` – `0.02`, bước `0.001` | `0.01` | Bước thời gian mục tiêu trước khi chia nhỏ theo CFL (clamp `10⁻⁴`–`0.1`) |
| `time_scale` | Tốc độ thời gian | range | `0.1` – `4.0`, bước `0.1` | `1.0` | Hệ số nhân thời gian mỗi khung: `total = dt × time_scale` (clamp `0.0`–`8.0`) |
| `view_mode` | Chế độ xem | select | `current` (Dòng điện `j`), `vorticity` (Xoáy `ω`), `bmag` (Từ trường `|B|`) | `current` | Trường hiển thị trên màn hình |
| `seed` | Hạt giống | range | `1` – `9999`, bước `1` | `42` | Đặt pha đầu `ph = (seed % 360)°`; đổi `seed` sẽ áp dụng lại preset hiện tại |

### Cấu hình mẫu (preset)

| Preset ID | Tên hiển thị (VI) | Điều kiện đầu `(ω, A)` | Đặc trưng |
|---|---|---|---|
| `orszag_tang` | Xoáy Orszag–Tang | `ω = cos fx + cos fy`; `A = cos fy + 0.5 cos 2fx` | Mặc định, bài toán plasma cổ điển với các đám xoáy đối xứng tạo lớp dòng điện và tái liên kết |
| `current_sheet` | Lớp dòng điện mỏng | `u = (fy − π)/0.4`; `ω = 0.08 sin(fx+ph) cos(fy−π)`; `A = 0.4 ln cosh u + 0.04 cos(fx+ph) cos(fy−π)` | Dải lớp dòng điện mỏng nằm ngang tại `fy = π`, dễ bị uốn nếp và tái liên kết |
| `kelvin_helmholtz` | Bất ổn Kelvin–Helmholtz | `dy = fy − π`; `sech² = sech²(dy/0.35)`; `ω = −(0.5/0.35)sech² + 0.05 sin(2fx+ph) cos dy`; `A = 0.1 cos fy + 0.03 sin(2fx+ph) cos dy` | Dòng cắt ngang kèm nhiễu sóng nhỏ, cuộn thành chuỗi xoáy Kelvin–Helmholtz |
| `magnetosonic` | Xung từ âm | `g = exp(−((fx−π)/0.45)²)`; `ω = 0.4 g sin(fy+0.3ph)`; `A = 0.3 g cos(fy+ph) + 0.08 sin fy` | Gói xung khu trú tại `fx = π` lan truyền dọc phương `y` trong nền từ trường đều |
| `taylor_green` | Taylor–Green MHD | `p = 0.2 sin ph`; `ω = 2 sin(fx+p) sin(fy+p)`; `A = 0.25 (cos(fx+p) + cos(fy+p))` | Mảng xoáy 2×2 đều đặn tương tác với trường từ hình sin, chuyển dần sang rối 2D |

Mọi preset đều đặt `steps = 0` và gọi `refresh()` sau khi nạp trường.

## 4. Chỉ số đo lường (metrics) và cách đọc

- **Magnetic Energy** *(chỉ số chính)*: `ME = ½·⟨|B|²⟩ = ½·⟨bx² + by²⟩` trên toàn lưới `64×64`. Phản ánh năng lượng từ trường; chuyển hóa với động năng qua số hạng `α{A,j}` và tiêu tán qua `η`.
- **Kinetic Energy**: `KE = ½·⟨|v|²⟩ = ½·⟨vx² + vy²⟩` với `v = (∂_y ψ, −∂_x ψ)`. So sánh `ME` và `KE` để thấy hướng chuyển hóa năng lượng giữa trường vận tốc và từ trường.
- **Max Current**: `max |j|` trên lưới, phản ánh độ mỏng và cường độ cực đại của các lớp dòng điện (`j = ∇²A`). Giá trị tăng vọt báo hiệu lớp dòng điện đang bị nén mỏng gần ngưỡng lưới.
- **div B residual**: `√⟨(∂_x bx + ∂_y by)²⟩`; thường ở mức cỡ máy (`~10⁻¹²`–`10⁻¹⁰`) do `B` được dẫn xuất từ thế `A`. Giá trị tăng bất thường cảnh báo lỗi số học hoặc lưới bị phân giải kém.
- **Steps**: tổng số bước con RK2 đã thực hiện (tăng thêm `n` mỗi khung, không đếm khung vẽ).

## 5. Thí nghiệm gợi ý

1. **Quan sát tái liên kết trong lớp dòng điện mỏng**: chọn `current_sheet`, `seed = 42`, giữ `ν = 0.002`, `η = 0.002`, `α = 1.0`, `dt = 0.01`, `time_scale = 1.0`. Chuyển `view_mode` qua lại giữa `current`, `bmag` và `vorticity`; sau đó giảm `resistivity` xuống `0.0002` rồi `0.0006` và chạy lại. *Câu hỏi*: Khi giảm `η` 10 lần, `Max Current` thay đổi ra sao và thời điểm lớp dòng điện đứt thành đảo từ (plasmoid) dịch chuyển thế nào?
2. **Ảnh hưởng của tốc độ Alfvén tới chuyển hóa năng lượng**: áp dụng `orszag_tang` với `seed = 42`, `ν = η = 0.002`, `dt = 0.01`. Ghi `Magnetic Energy` và `Kinetic Energy` sau mỗi ~50 `Steps` khi chạy lần lượt với `alfven_speed = 0.2`, `1.0` và `2.5`. *Câu hỏi*: Khi tăng `α`, năng lượng từ ban đầu và tốc độ truyền năng lượng từ `B` sang `v` thay đổi thế nào? Thử `alfven_speed = 0.0` để kiểm chứng trường hợp tắt hoàn toàn lực Lorentz.
3. **Bất ổn Kelvin–Helmholtz và khuếch tán số**: chọn `kelvin_helmholtz` với `seed = 42`, `alfven_speed = 0.5`, `ν = η = 0.002`, quan sát bằng `view_mode = vorticity` rồi `current`. Tăng `seed` (ví dụ `120`, `240`) và so sánh pha cuộn xoáy; sau đó tăng `viscosity = 0.05` và `resistivity = 0.05` để xem chế độ tắt dần. *Câu hỏi*: Nhiễu pha đầu `ph` ảnh hưởng thế nào đến vị trí các xoáy cuộn, và độ nhớt lớn làm biên độ `Kinetic Energy` giảm nhanh ra sao?

## 6. Hạn chế của mô hình

- Chỉ là **MHD 2D không nén được** trên lưới thô `64×64`: không có biến mật độ/áp suất (bỏ qua sóng âm và sốc nén được), không có thành phần `B_z` ngoài mặt phẳng hay hiệu ứng Hall/động học điện tử.
- `B = α(∂_y A, −∂_x A)` được suy từ một thế vô hướng `A`, nên điều kiện không phân kỳ `∇·B = 0` đúng tới sai số số học; mô hình không mô tả tái liên kết từ vật lý (vốn cần hiệu ứng ngoài MHD lý tưởng) mà chỉ tạo dòng điện mỏng khuếch tán bằng điện trở suất `η`.
- Số hạng phi tuyến dùng sai phân hữu hạn trung tâm bậc 2 (không có lọc nhiễu/khử răng cưa phổ), nên với `ν, η` nhỏ và gradient dốc dễ sinh dao động bước lưới; bước thời gian bị giới hạn bởi CFL và tối đa `8` bước con mỗi khung (khi `dt × time_scale` quá lớn, mô phỏng chạy chậm hơn thời gian danh nghĩa).
- `seed` chỉ dịch pha `ph` trong công thức đầu (một số preset như `magnetosonic` dùng `0.3·ph`), không tạo nhiễu ngẫu nhiên độc lập; hiển thị chuẩn hóa lại `[min, max]` mỗi khung nên độ sáng tương đối không phản ánh trực tiếp biên độ tuyệt đối của trường.
