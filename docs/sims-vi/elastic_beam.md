# Oằn dầm đàn hồi (Elastic Beam Buckling)

- **Mã mô phỏng:** `elastic_beam`
- **Danh mục:** Cơ học (Mechanics)
- **Phương trình hiển thị trong META:** `ρ A ü = ∂/∂x(EI ∂²u/∂x²) + ρ A g,  |p_{i+1} - p_i| = L0`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Một thanh đàn hồi 2D gồm các nút rời rạc nối liền nhau, được vẽ chồng lên hình dáng ban đầu bằng nét xanh xám mờ (`[0.28, 0.38, 0.46]`). Màu từng đoạn dầm chuyển theo độ cong cục bộ: xanh lam nhạt khi thẳng (`k ≈ 0`) sang cam đỏ khi uốn mạnh (`k → 1`), giúp nhận ra ngay vị trí tập trung ứng suất uốn. Nút cố định hiển thị thành vòng tròn xanh lớn (bán kính `5 px`), nút tự do là chấm cam nhỏ (`2,2 px`); khi đầu phải bị cố định, một mũi tên đỏ cam chỉ sang phải được vẽ tại nút cuối.

Tùy cấu hình mẫu và tham số, thanh có thể võng dần dưới trọng lực (dầm công-xôn hoặc nhịp cầu), đột ngột oằn sang một bên khi bị nén dọc quá tải tới hạn Euler, rung theo kích tuần hoàn ở đáy, hoặc bật qua trạng thái lõm khi vòm cong chịu tải. Người dùng có thể nhấp và kéo bất kỳ nút nào trong bán kính `55 px` để bẻ cong thanh trực tiếp; thả chuột để xem dao động tắt dần.

## 2. Cơ chế vật lý / toán học theo code

Mô hình là thanh đàn hồi rời rạc biến dạng lớn (discrete elastica) gồm `n` nút (`pos[i]`) với chiều dài nghỉ `rest_len = L0` không đổi trên từng đoạn:

- **Bước thời gian:** `dt` được kẹp trong `[0; 0,05]` giây rồi nhân `time_scale`; mỗi lần gọi `step()` chia thành `sub = 4` bước con `h = total / 4` và tăng bộ đếm `steps` lên 1.
- **Kích đáy tuần hoàn:** nếu `drive_amp > 0`, nút 0 bị ép theo phương đứng `y_0 = y_base + drive_amp · sin(2π · drive_freq · t)` (x cố định tại `base_anchor`), với vận tốc bằng 0 (`prev[0] = pos[0]`).
- **Trọng lực:** mọi nút nhận gia tốc `+gravity` theo trục `y` hướng xuống dưới.
- **Lực uốn đàn hồi:** đặt `kb = stiffness × 45`; tại mỗi nút trong `i = 1..n−2` tính sai phân bậc hai `d_i = p_{i−1} − 2p_i + p_{i+1}` rồi phân bổ gia tốc `a_i += 2·kb·d_i`, `a_{i−1} −= kb·d_i`, `a_{i+1} −= kb·d_i` (tương ứng gradient của năng lượng uốn `E_b = ½·kb·Σ|d_i|²`).
- **Tích phân và tắt dần:** kiểu Verlet vị trí với hệ số tắt dần `damp = clamp(1 − 0,5·damping, 0,5, 1)` mỗi bước con: `v = (p − p_prev)·damp`, `p_mới = clamp(p + v + a·h², −40, w+40)` (và `−40..h+40` theo trục y). Nút cố định và nút đang bị kéo được bỏ qua.
- **Ràng buộc không giãn:** sau bước tích phân, chạy 4 vòng chiếu khoảng cách cặp nút `i, i+1` để ép `|p_{i+1} − p_i| = rest_len`; nếu một đầu bị cố định (hoặc đang kéo) thì đầu kia dịch toàn bộ, nếu cả hai tự do thì chia đôi, nếu cả hai cố định thì bỏ qua.
- **Độ nén và hạt giống:** tham số `compression` chỉ làm co khoảng cách neo `span = span0·(1 − compression)` (`span0 = 0,56w`) trong preset `buckling_column`, và cập nhật trực tiếp vị trí `end_anchor` khi kéo thanh trượt. `seed` tạo nhiễu cong ban đầu `sin(πt) · amp` với `amp = 0,6 + (seed mod 7)×0,1 px` cho cột oằn.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `stiffness` | Độ cứng uốn | Độ cứng chống uốn (`kb = stiffness × 45`) | 0,1–12,0 (bước 0,1) | 2,5 |
| `compression` | Độ nén | Tỷ lệ co khoảng cách hai đầu (áp dụng cho `buckling_column`) | 0,0–0,6 (bước 0,01) | 0,0 |
| `damping` | Tắt dần | Hệ số cản vận tốc mỗi bước con | 0,0–0,4 (bước 0,01) | 0,04 |
| `gravity` | Trọng lực | Gia tốc trọng trường hướng xuống (`px/s²`) | 0,0–1500,0 (bước 25) | 500,0 |
| `drive_amp` | Biên độ kích | Biên độ dao động điều hòa của nút đáy (`px`, 0 = tắt) | 0,0–60,0 (bước 1,0) | 0,0 |
| `drive_freq` | Tần số kích | Tần số dao động đáy (`Hz`) | 0,2–4,0 (bước 0,05) | 1,0 |
| `node_count` | Số nút | Số nút rời rạc của thanh (đổi sẽ khởi tạo lại) | 12–64 (bước 1) | 36 |
| `time_scale` | Tốc độ thời gian | Hệ số nhân thời gian mô phỏng | 0,1–2,5 (bước 0,1) | 1,0 |
| `seed` | Hạt giống | Hạt giống tạo biên độ nhiễu ban đầu của cột oằn | 1–9999 (bước 1) | 1337 |
| `reset` | Đặt lại dầm | Nút bấm khởi tạo lại thanh về trạng thái ban đầu | nút bấm | — |

### Cấu hình mẫu (presets)

| ID | Tên (VI) | Tham số chính | Cách khởi tạo |
|---|---|---|---|
| `cantilever_sag` | Võng dầm công-xôn | `stiffness=2,5`; `gravity=500`; `damping=0,04`; `compression=0`; `drive_amp=0`; `nodes=36` | Ngang từ `x=0,16w`, `y=0,42h`, dài `0,66w`; đầu trái cố định, đầu phải tự do |
| `buckling_column` | Cột oằn Euler | `stiffness=2,0`; `compression=0,35`; `damping=0,02`; `gravity=0`; `drive_amp=0`; `nodes=36` | Ngang từ `x=0,22w`, `y=0,5h`, dài nghỉ `0,56w`; cố định hai đầu (đầu phải bị nén lại), cộng nhiễu `sin(πt)` theo `seed` |
| `bridge_span` | Nhịp cầu | `stiffness=3,0`; `gravity=700`; `damping=0,05`; `compression=0`; `drive_amp=0`; `nodes=36` | Ngang từ `x=0,18w` đến `0,82w`, `y=0,30h`; cố định cả hai đầu |
| `driven_oscillator` | Dao động cưỡng bức | `stiffness=2,5`; `gravity=200`; `damping=0,02`; `drive_amp=18`; `drive_freq=1,2`; `nodes=36` | Ngang từ `x=0,18w`, `y=0,5h`, dài `0,60w`; đầu trái cố định và kích dọc, đầu phải tự do |
| `snap_arch` | Vòm bật | `stiffness=1,6`; `gravity=400`; `damping=0,03`; `compression=0`; `drive_amp=0`; `nodes=36` | Vòm cong lên `y = y0 − 0,30h·sin(πt)` từ `x=0,22w` đến `0,78w`, `y0=0,72h`; cố định cả hai đầu |

## 4. Chỉ số đo lường và cách đọc

- **Max Deflection (chỉ số chính):** khoảng cách lớn nhất từ một nút tới vị trí ban đầu của nó (`px`); đo mức biến dạng tổng thể của thanh so với đường tham chiếu mờ.
- **End Shortening:** độ rút ngắn của khoảng cách nối hai đầu so với tổng chiều dài nghỉ `rest_len·(n−1)` (`px`, kẹp `≥ 0`); tăng khi dầm võng, uốn hoặc bị nén.
- **Max Curvature:** độ cong rời rạc cực đại `max |p_{i−1} − 2p_i + p_{i+1}| / rest_len` trên các nút giữa (không thứ nguyên); càng lớn khi thanh gập gắt, tương ứng đoạn chuyển cam/đỏ.
- **Energy:** năng lượng xấp xỉ gồm năng lượng uốn đàn hồi `½·kb·Σ|d_i|²` cộng động năng `½·Σ|p − p_prev|²·3600`; dùng để so sánh mức dao động và xu hướng tắt dần.
- **Mode:** số mode uốn theo số lần đổi dấu của sai phân bậc hai theo trục `y` (vượt ngưỡng `0,02·rest_len`) cộng 1; thanh thẳng có `Mode = 1`, thanh oằn thường có `Mode ≥ 2`.
- **Steps:** số bước gọi `step()` kể từ lần khởi tạo gần nhất.

## 5. Thí nghiệm gợi ý

1. **Ngưỡng oằn Euler và bước nhảy mode:** chọn `buckling_column` (`gravity = 0`, `stiffness = 2,0`, `damping = 0,05`), lần lượt đặt `compression` từ `0,0` lên `0,15`, `0,35` rồi `0,5`. Quan sát thời điểm thanh đang thẳng bỗng oằn sang một bên, `Mode` nhảy từ `1` lên `≥ 2`, và `End Shortening` tăng vọt. *Câu hỏi:* Ngưỡng `compression` tới hạn phụ thuộc thế nào vào `stiffness`, và vì sao đổi `seed` (chỉ thay `seed mod 7`) không xóa hẳn khuynh hướng oằn?
2. **Độ võng công-xôn và độ cứng uốn:** chọn `cantilever_sag`, tăng `gravity` lên `800–1200` rồi giảm `stiffness` từ `2,5` xuống `0,5`. So sánh `Max Deflection`, `End Shortening` và `Energy`; sau đó kéo thử một nút ở giữa thanh lên rồi thả tay để xem dao động tắt dần. *Câu hỏi:* Khi giảm `node_count` từ `64` xuống `12`, hình dạng võng và `Max Curvature` thay đổi ra sao do lưới thô hơn?
3. **Cộng hưởng kích đáy và vòm bật:** chọn `driven_oscillator` (`drive_amp = 18`, `damping = 0,02`), quét `drive_freq` từ `0,2` lên `4,0` theo bước `0,2` và theo dõi biên độ `Max Deflection`/`Energy`. Sau đó thử `snap_arch`, tăng `gravity` lên `900–1200` hoặc kéo đỉnh vòm xuống thấp rồi thả để quan sát vòm bật sang trạng thái lõm. *Câu hỏi:* Tần số kích nào gây biên độ mạnh nhất, và `Mode` thay đổi thế nào trước và sau khi vòm bật?

## 6. Hạn chế mô hình

- Thanh chỉ mô hình hóa uốn trong mặt phẳng 2D với ràng buộc độ dài không giãn; không có biến dạng dọc trục đàn hồi (lò xo dọc), xoắn hay độ dày tiết diện vật lý.
- Năng lượng uốn dùng xấp xỉ sai phân bậc hai theo chỉ số nút và ràng buộc chiều dài dùng 4 vòng chiếu Gauss-Seidel/PBD, nên khi uốn rất mạnh hoặc đổi `node_count` thấp kết quả có thể lệch nhẹ so với nghiệm elastica liên tục.
- Chỉ số `Energy` dùng khối lượng đơn vị ẩn và hệ số quy đổi cố định `3600` cho động năng; không bao gồm thế năng trọng trường hay công ràng buộc.
- `compression` chỉ ảnh hưởng hình học ở preset `buckling_column`; `drive_amp` luôn kích nút 0 theo phương đứng kể cả ở các preset có đầu phải cố định nếu người dùng bật thủ công; vùng kẹp biên `[−40, w+40]` × `[−40, h+40]` có thể giữ nút lại ở mép khung khi tải cực lớn.
