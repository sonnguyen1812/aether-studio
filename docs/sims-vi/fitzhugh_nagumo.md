# Môi trường kích thích FitzHugh–Nagumo (FitzHugh–Nagumo Excitable Medium)

## 1. Hiện tượng quan sát được trên màn hình

Một mô thần kinh hai chiều kích thích được (lưới `96×96` có biên tuần hoàn) hiển thị bằng bảng màu `fire` trên thang giá trị `[0.0, 3.5]`. Trên màn hình có:

- **Trường điện thế màng `v` (mặc định `view_mode = "v"`)**: vùng nghỉ tối màu, vùng đang kích thích (`v > 0`) sáng rực thành các ngọn xung điện thế hoạt động lan truyền như làn sóng cháy.
- **Trường hồi phục `w` (`view_mode = "w"`)**: hiển thị biến hồi phục chậm phía sau đầu sóng — chính là vệt trơ khiến mô vừa phát xung không thể kích thích lại ngay.
- **Chế độ Cả hai (`view_mode = "both"`)**: kết hợp `v` và `w` thành trường trộn `(v + 1.5 + 0.6·(w + 0.5)) × 0.5` để thấy đồng thời xung kích thích và đuôi hồi phục.
- **Sóng xoắn ốc và đầu sóng đứt gãy**: khi mặt sóng phẳng bị cắt ngang bởi vùng trơ (do chuột phải hoặc do khởi tạo `spiral_wave`), đầu sóng cuộn lại và quay đều quanh lõi.
- **Tương tác chuột**:
  - **Giữ chuột trái hoặc kéo**: gieo xung kích thích bằng cách đặt `v = 1.5` trên ô vuông `4×4` tại vị trí con trỏ (có bao biên tuần hoàn).
  - **Giữ chuột phải hoặc kéo**: phủ trạng thái trơ bằng cách đặt `w = 1.5` trên ô vuông `4×4`, dùng để chặn hoặc cắt đứt mặt sóng.

## 2. Cơ chế vật lý và toán học

Phương trình trong `META`:

```text
∂v/∂t = v − v³/3 − w + D∇²v + I,    ∂w/∂t = ε(v + β − γw)
```

- **Biến trạng thái**: `v` là điện thế màng (biến kích thích nhanh, có số hạng phi tuyến bậc ba `v − v³/3` tạo hai trạng thái ổn định âm/dương và một ngưỡng kích hoạt), `w` là biến hồi phục chậm kéo `v` trở lại trạng thái nghỉ.
- **Tham số**: `I` (`stimulus`) là dòng kích thích ngoài; `ε` (`epsilon`) điều khiển tốc độ hồi phục; `β` (`beta`) và `γ` (`gamma`) điều chỉnh ngưỡng kích hoạt và cân bằng nghỉ (`w = (v + β)/γ`); `D` (`diffusion`) là hệ số khuếch tán điện thế sang 4 ô láng giềng.
- **Toán tử Laplacian rời rạc trên lưới `N = 96` tuần hoàn**:

```text
∇²v(x,y) = v(x−1,y) + v(x+1,y) + v(x,y−1) + v(x,y+1) − 4·v(x,y)
```

  với chỉ số lấy modulo `N` ở cả hai trục (không chia cho `dx²`).
- **Tích phân hiện (explicit Euler) đồng bộ**: mỗi bước `step(dt)` tính bước thời gian `h = min(dt × time_scale × 4.0, 0.4)` (bỏ qua nếu `h ≤ 0`). Với mỗi ô:
  - `dv = v − v³/3 − w + D·∇²v + I + pulse`
  - `dw = ε(v + β − γw)`
  - `v_new = clamp(v + h·dv, −3.0, 3.0)`, `w_new = clamp(w + h·dw, −2.0, 3.0)`
- **Kích thích hình sin ở preset `periodic`**: chỉ khi `preset == "periodic"`, code cộng thêm `pulse = 0.25·sin(steps × 0.4)` vào phương trình `v`.
- **Khởi tạo theo preset**: `reset()` luôn đặt `v = −1.0`, `w = 0.0`, `steps = 0` rồi áp dụng điều kiện đầu riêng của từng preset (xem mục 3).
- **Khóa giá trị**: `v` bị kẹp trong `[−3.0, 3.0]`, `w` trong `[−2.0, 3.0]`; đầu vào tham số được kẹp đúng theo miền khai báo trong `CONTROLS`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Ý nghĩa | Miền giá trị / tùy chọn | Mặc định |
|---|---|---|---|
| `stimulus` | Dòng kích thích ngoài `I` | `0.0 – 1.0`, bước `0.02` | `0.3` |
| `epsilon` | Tốc độ hồi phục `ε` | `0.01 – 0.3`, bước `0.01` | `0.08` |
| `beta` | Ngưỡng kích thích `β` | `0.0 – 1.5`, bước `0.05` | `0.7` |
| `gamma` | Hệ số hồi phục `γ` | `0.2 – 2.0`, bước `0.05` | `0.8` |
| `diffusion` | Hệ số khuếch tán `D` | `0.05 – 1.0`, bước `0.05` | `0.3` |
| `time_scale` | Hệ số nhân tốc độ thời gian | `0.1 – 3.0`, bước `0.1` | `1.0` |
| `view_mode` | Chế độ hiển thị | `v` (Membrane v), `w` (Recovery w), `both` (Both) | `v` |
| `seed` | Hạt giống khởi tạo (đổi giá trị sẽ gọi `reset()`) | `1 – 9999`, bước `1` | `1337` |

Các cấu hình mẫu (`presets`):

- **`traveling_pulse` — Traveling Action Potential (Xung điện thế lan truyền)**: nền nghỉ `v = −1.0, w = 0.0`; cột `x = 0` được đặt `v = 1.5`, cột `x = 1` đặt `v = 0.8` trên toàn bộ chiều cao, tạo mặt sóng phẳng chạy ngang qua mô.
- **`spiral_wave` — Spiral Wave (Sóng xoắn ốc)**: nền nghỉ `v = −1.0, w = 0.0`; dọc cột giữa `x = 48`, nửa trên (`y < 48`) đặt `v = 1.5`, nửa dưới (`y ≥ 48`) giữ `v = −1.0`, và toàn cột `x = 48` đặt `w = 0.4` — tạo mặt sóng bị đứt gãy cuộn thành sóng xoắn ốc.
- **`periodic` — Periodic Oscillation (Dao động tuần hoàn)**: đặt `stimulus = 0.45`, khởi tạo ngẫu nhiên theo `seed` với `v = −0.8 + 0.3·U(0,1)` và `w = 0.1`; đồng thời thêm xung sin `0.25·sin(steps × 0.4)` mỗi bước.
- **`quiescent` — Quiescent (Trạng thái nghỉ)**: chỉ giữ nền nghỉ đồng nhất `v = −1.0, w = 0.0`, không gieo xung ban đầu.
- **`depressed` — Depressed / Refractory (Suy giảm / Vệt trơ)**: toàn mô đặt `v = −1.2, w = 0.6` — trạng thái bị ức chế mạnh, mô cần thời gian hồi phục trước khi có thể dẫn truyền.

*Lưu ý*: `reset()` không đưa `epsilon`, `beta`, `gamma`, `diffusion`, `time_scale`, `view_mode` về mặc định (chỉ `periodic` ghi đè `stimulus = 0.45`), nên sau khi đã chỉnh tay các tham số khác, đổi preset sẽ giữ nguyên chúng.

## 4. Chỉ số đo lường và cách đọc

- **Excited Fraction** (chỉ số chính): tỉ lệ ô trên toàn lưới `96×96` có `v > 0.0`, định dạng 3 chữ số thập phân (`0.000 – 1.000`). Giá trị gần `0` cho mô nghỉ hoặc đã hồi phục; tăng vọt rồi giảm dần cho thấy xung kích thích đang lan truyền; dao động đều cho thấy sóng xoắn ốc hoặc dao động tuần hoàn duy trì.
- **Mean Recovery**: giá trị trung bình của `w` trên toàn lưới (3 chữ số thập phân). Tăng lên khi mô vừa phát xung hoặc bị phủ trạng thái trơ; giảm dần khi `ε` kéo `w` về cân bằng nghỉ.
- **Steps**: tổng số bước tích phân đã thực hiện kể từ lần `reset()` gần nhất (số nguyên). Dùng để đo thời gian mô phỏng và pha của xung sin ở preset `periodic`.

## 5. Thí nghiệm gợi ý

1. **Lan truyền xung và ảnh hưởng khuếch tán**: chọn preset `traveling_pulse`, giữ các giá trị mặc định (`I = 0.3, ε = 0.08, β = 0.7, γ = 0.8`). Quan sát mặt sóng phẳng quét qua lưới rồi bật lên ở biên tuần hoàn, theo dõi `Excited Fraction` nhảy vọt theo chu kỳ. Sau đó tăng `diffusion` từ `0.05` lên `1.0` (nhấn chọn lại preset `traveling_pulse` sau khi đổi) và so sánh tốc độ lan truyền. *Câu hỏi*: vì sao `D` càng lớn thì sóng đi càng nhanh và độ dốc đầu sóng thay đổi ra sao?
2. **Tạo và cắt sóng xoắn ốc bằng chuột**: chọn preset `spiral_wave`, chuyển `view_mode` sang `both`. Quan sát lõi xoắn ốc quay đều và `Excited Fraction` dao động tuần hoàn. Giữ chuột phải kéo một vạch ngang qua lõi (đặt `w = 1.5`) để xem sóng bị chặn và tái tạo, hoặc nhấn chuột trái vào preset `quiescent` để tự tay tạo một đầu sóng gãy. *Câu hỏi*: vùng `w` cao ảnh hưởng thế nào đến hướng lan của đầu sóng?
3. **Chuyển đổi giữa nghỉ, tự dao động và trơ**: lần lượt chọn `quiescent`, `periodic` và `depressed`. Ở `periodic`, thử giảm `epsilon` xuống `0.01` rồi tăng lên `0.3`, theo dõi biên độ `Excited Fraction` và `Mean Recovery`. Ở `depressed`, kéo chuột trái gieo `v = 1.5` và quan sát xem xung có lan được hay bị dập tắt. *Câu hỏi*: `ε` điều khiển chu kỳ hồi phục và điều kiện để xung duy trì thế nào?

## 6. Hạn chế mô hình

- Đây là mô hình hai biến rút gọn, không mô tả chi tiết kênh ion (`Na⁺`, `K⁺`) hay điện dung màng như Hodgkin–Huxley.
- Lưới cố định `96×96` với biên tuần hoàn và Laplacian 4 điểm không chia `dx²`; không có biên vật lý hay bất đẳng hướng mô.
- Bộ tích phân Euler hiện (`h` tối đa `0.4`) không bảo toàn năng lượng/nghiệm chính xác; khi `D` và `time_scale` lớn có thể xuất hiện sai số rời rạc hóa hoặc bão hòa do kẹp `v ∈ [−3, 3]`, `w ∈ [−2, 3]`.
- Chuột trái/phải chỉ ghi đè trực tiếp một khối `4×4` mà không mô phỏng dòng điện kích thích phân bố theo thời gian; tương tác chuột phải đặt `w = 1.5` có thể vượt quá giá trị cân bằng tự nhiên.
- Các preset chỉ thiết lập trạng thái ban đầu (và riêng `periodic` đặt `stimulus = 0.45`); `reset()` không khôi phục các tham số điều khiển khác về mặc định.
