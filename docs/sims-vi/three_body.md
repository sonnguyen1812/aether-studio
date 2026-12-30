# Bài Toán Ba Vật Thể (`three_body`)

**Danh mục:** Hấp dẫn · **Phương trình:** `r_i'' = G Σ_{j≠i} m_j (r_j − r_i) / (|r_j − r_i|² + ε²)^{3/2}` · **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Ba khối điểm khối lượng `m1`, `m2`, `m3` chuyển động trong mặt phẳng 2D dưới lực hút hấp dẫn đôi một. Mỗi vật để lại vệt quỹ đạo mảnh màu riêng:

- Vật 1: cam đồng `[0.95, 0.62, 0.32]`
- Vật 2: xanh lam nhạt `[0.35, 0.75, 0.92]`
- Vật 3: vàng nhạt `[0.85, 0.85, 0.55]`

Bán kính hiển thị của mỗi vật tỉ lệ với khối lượng: `r_px = 3.0 + 3.0·m_i` (pixel). Vùng tọa độ thế giới được căn giữa màn hình với tỉ lệ `sc = min(width, height) × 0.14` pixel trên một đơn vị chiều dài.

Tùy điều kiện đầu, người xem sẽ thấy một trong các chế độ điển hình: quỹ đạo hình số tám tuần hoàn khép kín (`figure_eight`), ba vật xếp thành tam giác đều quay (`lagrange`), quỹ đạo lệch nhau và bắn văng do gặp gần (`chaotic`), cặp đôi quay nhanh bên trong kèm vật thứ ba quay chậm ở ngoài (`hierarchical`), hoặc bài toán Pythagoras 3–4–5 đứng yên ban đầu rồi đổ sập vào tương tác gần (`burrau`).

## 2. Cơ chế vật lý và thuật toán

- **Phương trình chuyển động:** mỗi vật `i` chịu tổng gia tốc hấp dẫn Newton đã làm mềm từ hai vật còn lại:
  `a_i = Σ_{j≠i} G · m_j · (r_j − r_i) / (r_i² + ε²)^{3/2}`, với `r_i = |r_j − r_i|` và `ε = softening`.
- **Làm mềm hấp dẫn (Plummer softening):** cộng `ε²` vào bình phương khoảng cách để tránh phân kỳ `1/r²` khi hai vật tiến sát nhau. Thế năng tương ứng dùng cùng quy ước: `U_{ij} = −G·m_i·m_j / sqrt(r_{ij}² + ε²)`.
- **Tích phân số:** mỗi lần gọi `step(dt)` tính tổng thời gian `total = dt · time_scale · 1.5`, chia thành **8 bước con**, mỗi bước `h = min(total / 8, 0.005)`. Trong mỗi bước con, code dùng **semi-implicit Euler (symplectic Euler)**: cập nhật vận tốc trước (`v_i += h·a_i`) rồi mới cập nhật vị trí (`r_i += h·v_i`).
- **Vệt quỹ đạo:** sau mỗi khung hình, tọa độ của từng vật được thêm vào hàng đợi vệt; nếu vượt quá `trail_length`, điểm cũ nhất bị xóa. Bộ đếm `steps` tăng thêm 1 mỗi khung hình (không phải mỗi bước con).
- **Tương tác chuột:** chỉ phản ứng khi nhấn chuột (`PointerKind::Down`). Tọa độ chuột được đổi sang hệ thế giới `wx = (x/width − 0.5)·4`, `wy = (0.5 − y/height)·4`, rồi truyền xung vận tốc vào **vật 1**: `vx₁ += −0.2·wy`, `vy₁ += +0.2·wx`.

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển

| Khóa | Nhãn tiếng Việt | Ý nghĩa | Miền giá trị | Bước | Mặc định |
|---|---|---|---|---|---|
| `g` | Hằng số hấp dẫn G | Cường độ lực hút | 0.1 – 5.0 | 0.1 | 1.0 |
| `m1` | Khối lượng 1 | Khối lượng vật 1 | 0.1 – 5.0 | 0.1 | 1.0 |
| `m2` | Khối lượng 2 | Khối lượng vật 2 | 0.1 – 5.0 | 0.1 | 1.0 |
| `m3` | Khối lượng 3 | Khối lượng vật 3 | 0.1 – 5.0 | 0.1 | 1.0 |
| `softening` | Tham số làm mềm ε | Ngăn lực phân kỳ khi gặp gần | 0.01 – 0.3 | 0.01 | 0.05 |
| `time_scale` | Tốc độ thời gian | Hệ số nhân bước thời gian | 0.1 – 3.0 | 0.1 | 1.0 |
| `trail_length` | Độ dài vệt quỹ đạo | Số điểm tối đa mỗi vệt | 20 – 1200 | 20 | 400 |
| `seed` | Hạt giống | Lưu giá trị và gọi `reset()` | 1 – 9999 | 1 | 1337 |

### Cấu hình mẫu (preset)

Mỗi khi chọn preset, khối lượng được đặt lại `[1.0, 1.0, 1.0]` và trạng thái được reset (riêng `burrau` ghi đè khối lượng `[3.0, 4.0, 5.0]`).

| ID | Tên tiếng Việt | Điều kiện đầu trong code |
|---|---|---|
| `figure_eight` | Vũ đạo hình số tám | `m=[1,1,1]`; `r=[[-0.97000436, 0.24308753], [0.97000436, -0.24308753], [0,0]]`; `v=[[0.46620368, 0.43236573], [0.46620368, 0.43236573], [-0.93240737, -0.86473146]]` (nghiệm hình số tám cổ điển, tổng động lượng bằng 0). |
| `lagrange` | Tam giác Lagrange | `m=[1,1,1]`; ba vật trên đường tròn bán kính `r=1` tại góc `a = i·2.0943951` rad (≈ 120°), vận tốc tiếp tuyến `[-0.5·sin a, 0.5·cos a]`. |
| `chaotic` | Tán xạ hỗn loạn | `m=[1,1,1]`; `r=[[-1, 0], [1, 0.2], [0, 1.5]]`; `v=[[0.1, 0.4], [-0.1, -0.3], [0, 0.1]]`. |
| `hierarchical` | Hệ đôi phân cấp | `m=[1,1,1]`; `r=[[-1, 0], [1, 0], [0, 3]]`; `v=[[0, 0.6], [0, -0.6], [-0.45, 0]]` (cặp trong quay đối lưu, vật 3 ở xa). |
| `burrau` | Bài toán Pythagoras | `m=[3, 4, 5]`; `r=[[1, 3], [-2, -1], [1, -1]]`; `v=[[0,0],[0,0],[0,0]]` (tam giác vuông 3–4–5 đứng yên, khối tâm tại gốc tọa độ). |

## 4. Chỉ số đo lường và cách đọc

- **`Energy` (chỉ số chính):** tỉ số `E / energy0`, hiển thị 4 chữ số thập phân. Tại thời điểm reset, `energy0 = max(|E_0|, 1e-9)`, nên chỉ số bắt đầu ở `+1.0000` nếu tổng năng lượng ban đầu dương, hoặc `-1.0000` nếu âm (hệ liên kết hấp dẫn thường có `E_0 < 0`). Khi tích phân tốt, chỉ số giữ gần `±1.0000`; độ lệch khỏi `±1` cho biết mức trôi năng lượng số.
- **`Steps`:** tổng số khung hình đã mô phỏng (mỗi khung gồm 8 bước con). Dùng để so sánh tốc độ trôi `Energy` theo cùng số bước.

Tổng năng lượng được tính bằng `E = Σ ½·m_i·|v_i|² − Σ_{i<j} G·m_i·m_j / sqrt(r_{ij}² + ε²)`.

## 5. Thí nghiệm gợi ý

1. **Phá vỡ vũ đạo tuần hoàn:** Chọn `figure_eight`, giữ `g=1.0`, `m1=m2=m3=1.0`, `softening=0.05`, `time_scale=1.0`, `trail_length=400`. Quan sát vệt ba màu tạo hình số 8 khép kín và `Energy` gần `±1.0000`. Sau đó nhấn chuột vào một vị trí bất kỳ để truyền xung vận tốc vào vật 1 (hoặc giảm `softening` về `0.01`). Quan sát vệt lệch dần rồi biến dạng. **Câu hỏi:** Vì sao một nhiễu vận tốc nhỏ đủ phá vỡ quỹ đạo tuần hoàn đặc biệt này?
2. **Sai số năng lượng khi gặp gần:** Chọn `burrau` (`m=[3,4,5]`, đứng yên ban đầu), đặt `trail_length=800`. Theo dõi `Energy` khi ba vật lao vào nhau lần đầu. Sau đó tăng `time_scale` lên `3.0` hoặc giảm `softening` xuống `0.01`, reset lại và so sánh độ lệch `Energy` sau cùng `Steps`. **Câu hỏi:** Vì sao `ε` nhỏ và tốc độ khung cao làm năng lượng trôi nhanh hơn?
3. **Cấu trúc phân cấp và tam giác Lagrange:** Chọn `hierarchical` (`trail_length=800`), quan sát cặp vật 1–2 quay nhanh quanh nhau trong khi vật 3 vạch vòng cung lớn bên ngoài. Sau đó chuyển sang `lagrange` và thử thay đổi `g` (ví dụ `1.0` → `1.5`) rồi chọn lại preset để reset; quan sát hình tam giác biến dạng. **Câu hỏi:** Điều kiện cân bằng giữa lực hấp dẫn và lực hướng tâm cho cấu hình tam giác đều là gì?

## 6. Hạn chế mô hình

- Chỉ mô phỏng **2D** (ba vật điểm trong mặt phẳng), không có chiều sâu, không có va chạm vật lý hay bán kính hữu hạn.
- Tích phân semi-implicit Euler với 8 bước con, `h ≤ 0.005`, không phải integrator cộng hưởng bậc cao; sai số tích lũy theo thời gian. Ở 60 FPS, khi `time_scale > 1.6` thì `total/8 > 0.005` nên `h` bị kẹp, thời gian mô phỏng mỗi khung không còn tăng tuyến tính theo `time_scale`.
- `seed` chưa được dùng để sinh điều kiện đầu ngẫu nhiên; các preset hoàn toàn tất định.
- Thay đổi `g` hoặc `m1..m3` giữa chừng **không** tính lại `energy0`, khiến chỉ số `Energy` lệch ngay khỏi `±1` dù chưa có sai số tích phân; cần reset/chọn lại preset trước khi đánh giá bảo toàn năng lượng.
- Preset `figure_eight` và `lagrange` chịu ảnh hưởng của `softening` mặc định `0.05` nên không trùng khít nghiệm tuần hoàn lý tưởng; vệt quỹ đạo tối đa 1200 điểm và bị cắt cũ dần.
