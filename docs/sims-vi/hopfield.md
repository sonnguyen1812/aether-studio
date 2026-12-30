# Trí Nhớ Mạng Hopfield (Hopfield Network Memory)

## 1. Hiện tượng quan sát được trên màn hình

Một lưới ô vuông `k×k` (mặc định `8×8 = 64` ô, mỗi ô là một nơ-ron spin `±1`) hiển thị trạng thái của mạng trí nhớ liên tưởng Hopfield:

- **Nền mờ màu đồng** (`[0.45, 0.32, 0.20]`, bán kính `0.48` ô): bóng mờ của mẫu chữ cái đích (target) đang được ghi nhớ — chỉ các ô có giá trị `+1` của mẫu đích mới được vẽ.
- **Các ô trạng thái** (bán kính `0.38` ô): màu đồng sáng (`[0.86, 0.62, 0.34]`) là spin `+1` (bật), màu xám xanh tối (`[0.18, 0.22, 0.26]`) là spin `−1` (tắt). Lưới chữ cái sẽ dần hiện rõ hình mẫu đích (chữ A, X, T…) khi mạng khôi phục.
- **Quá trình khôi phục**: khởi đầu một phần ô bị lật ngược theo xác suất `noise`, rồi từng bước các ô lần lượt "tự sửa" cho tới khi khớp với nền mờ. Nếu nhiệt độ cao, lưới dao động nhiệt; nếu lưu quá nhiều mẫu, lưới có thể hội tụ về ảnh lai/rác không khớp chữ nào.
- **Tương tác chuột**: nhấn chuột vào một ô sẽ lật spin của ô đó (`s_i ← −s_i`) và tính lại các chỉ số ngay lập tức.

## 2. Cơ chế vật lý và toán học

Phương trình trong `META`:

```text
w_ij = (1/N) Σ_μ ξ_i^μ ξ_j^μ  (i≠j),   E = −½ Σ w_ij s_i s_j,   s_i ← sign(Σ_j w_ij s_j)
```

- **Bộ nhớ mẫu**: có 10 glyph chữ cái 5×5 (`A, X, T, H, O, C, L, U, Z, E`), được lấy mẫu lại (nearest-neighbor) lên lưới `k×k`: ô `(x, y)` lấy ký tự `glyph[y·5/k][x·5/k]`; ký tự `#` → `+1`, còn lại → `−1`. Mỗi lần `reset()`, mạng nạp `patterns` mẫu đầu tiên trong danh sách này.
- **Trọng số Hebb, đường chéo bằng 0**: với mọi cặp `i ≠ j`, `w_ij = (1/N) Σ_p ξ_i^p ξ_j^p` (và `w_ii = 0`), đảm bảo ma trận đối xứng.
- **Khởi tạo trạng thái**: với mỗi nơ-ron, nếu số ngẫu nhiên `< noise` thì `s_i = −ξ_i^target`, ngược lại `s_i = ξ_i^target`. RNG dùng hạt giống `seed`.
- **Cập nhật bất đồng bộ Glauber**: mỗi bước chọn ngẫu nhiên một nơ-ron `i`, tính trường cục bộ `h = Σ_j w_ij s_j`, rồi xác suất bật `+1` là `p = 1 / (1 + exp(−2h / max(T, 10⁻³)))`. Khi `T` rất nhỏ, `p → 1` nếu `h > 0` và `p → 0` nếu `h < 0`, tức xấp xỉ luật `sign(h)`; năng lượng `E` giảm đơn điệu về cực tiểu (điểm hút mẫu gốc). Khi `T` lớn, cập nhật ngẫu nhiên hơn, giúp thoát cực tiểu giả nhưng dễ dao động nhiệt.
- **Nhịp cập nhật**: mỗi khung hình `acc += time_scale · dt · 60`, thực hiện `min(floor(acc), 16)` lần cập nhật (`dt` mặc định `1/60`). Ở 60 FPS và `time_scale = 1`, mạng thực hiện 1 cập nhật/khung.
- **Kích thước lưới**: `k = clamp(round(√neurons), 5, 10)`, `N = k²` (do đó `neurons` thực tế bị lượng tử hóa về `k²`: 25, 36, 49, 64, 81 hoặc 100).

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Ý nghĩa | Miền giá trị / bước | Mặc định |
|---|---|---|---|
| `neurons` | Số nơ-ron đầu vào `k×k` (bị làm tròn về `k²` với `k = 5..10`) | `25 – 100`, bước `1` | `64` (`k = 8`) |
| `patterns` | Số mẫu chữ cái được lưu (nạp từ 10 glyph) | `1 – 10`, bước `1` | `3` |
| `noise` | Tỉ lệ ô khởi tạo bị lật ngược so với mẫu đích | `0.0 – 0.6`, bước `0.02` | `0.2` |
| `temperature` | Nhiệt độ `T` trong luật Glauber (càng nhỏ càng tất định) | `0.001 – 2.0`, bước `0.05` | `0.1` |
| `time_scale` | Hệ số nhân tốc độ cập nhật (tối đa 16 cập nhật/khung) | `0.1 – 3.0`, bước `0.1` | `1.0` |
| `seed` | Hạt giống RNG cho chọn nơ-ron và lật nhiễu | `1 – 9999`, bước `1` | `1337` |

Lưu ý: đổi `neurons`, `patterns`, `noise` hoặc `seed` sẽ gọi `reset()` (tạo lại mẫu, trọng số và trạng thái); đổi `temperature` và `time_scale` chỉ áp dụng tức thì mà không reset.

Các cấu hình mẫu (`presets`, giữ nguyên `neurons` và `seed` hiện tại):

- **`letter_A` — Gợi nhớ chữ A**: `target = 0` (A), `patterns = 3`, `noise = 0.2`, `T = 0.1`.
- **`letter_X` — Gợi nhớ chữ X**: `target = 1` (X), `patterns = 3`, `noise = 0.15`, `T = 0.05`.
- **`noisy_recall` — Gợi nhớ nhiễu**: `target = 0` (A), `patterns = 3`, `noise = 0.35`, `T = 0.1` — bắt đầu lệch mạnh rồi hội tụ về A.
- **`crosstalk` — Giao thoa mẫu**: `target = 0` (A), `patterns = 8`, `noise = 0.25`, `T = 0.4` — lưu gần quá tải nên dễ hội tụ về cực tiểu giả/ảnh lai.
- **`energy_descent` — Hạ năng lượng**: `target = 2` (T), `patterns = 3`, `noise = 0.3`, `T = 0.01` — nhiệt độ gần 0 để thấy năng lượng giảm đơn điệu.

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| **Overlap** (chỉ số chính) | `(1/N) Σ_i s_i · ξ_i^target` | Độ trùng lặp với mẫu đích, trong `[−1, +1]`; `+1` là khớp hoàn toàn, `0` là không tương quan, âm là lệch/đảo ngược. |
| **Recall Accuracy** | `(số ô có s_i·ξ_i^target > 0) / N × 100%` | Phần trăm pixel khớp đúng mẫu đích; `> 90%` thường là khôi phục thành công. |
| **Energy** | `−½ Σ_{i≠j} w_ij s_i s_j` | Năng lượng Lyapunov của mạng; ở nhiệt độ thấp, năng lượng giảm dần và chững lại tại đáy cực tiểu. |
| **Steps** | Số lần cập nhật một nơ-ron đã thực hiện | Tổng số bước bất đồng bộ từ lần `reset()` gần nhất. |

## 5. Thí nghiệm gợi ý

1. **Khôi phục từ nhiễu (`noisy_recall`)**: chọn preset `noisy_recall`, quan sát Overlap khởi đầu thấp (khoảng `< 0.6`), Recall Accuracy tăng dần khi từng ô tự sửa, Energy giảm về đáy; sau vài trăm bước Overlap vượt `0.8` và Accuracy `> 90%`. *Câu hỏi*: nếu tăng `noise` lên `0.5` thì mạng còn khôi phục được không, và ngưỡng nhiễu chịu đựng phụ thuộc thế nào vào `patterns`?
2. **Quá tải giao thoa (`crosstalk`)**: chọn preset `crosstalk` (`patterns = 8`, `T = 0.4`), so với `letter_A` (`patterns = 3`, `T = 0.1`). Quan sát lưới có thể kẹt ở ảnh lai hoặc dao động, Overlap thấp hơn rõ rệt. *Câu hỏi*: với `N = 64`, lưu tối đa bao nhiêu mẫu (xấp xỉ quy tắc `≈ 0.14N ≈ 9` mẫu) trước khi gợi nhớ suy giảm? Thử giảm `temperature` xuống `0.05` và giảm `patterns` từng bậc.
3. **Hạ năng lượng tất định (`energy_descent`)**: chọn preset `energy_descent` (`target = 2`, `T = 0.01`) rồi thử tăng `temperature` lên `0.5` và `1.5`. *Câu hỏi*: ở nhiệt độ thấp Energy giảm đơn điệu và mạng khóa vào chữ T; ở nhiệt độ cao năng lượng có dao động và mạng có thoát khỏi cực tiểu giả không? Có thể bấm chuột lật vài ô giữa chừng để đẩy mạng sang lưu vực khác.

## 6. Hạn chế của mô hình

- Chỉ có 10 glyph chữ cái 5×5 cố định, lấy mẫu thô lên `k×k`; không học mẫu mới từ người dùng.
- Giới hạn cứng `N ≤ 100` (`MAXN = 100`, `k ≤ 10`) và số mẫu `≤ 10`; trọng số Hebb không chuẩn hóa theo dung lượng nên dễ quá tải khi `patterns` lớn.
- Cập nhật bất đồng bộ một nơ-ron mỗi bước (tối đa 16 bước/khung); không có mô hình learning rule hiện đại hay đồng bộ song song.
- Preset chỉ đổi `target`, `patterns`, `noise`, `temperature`; không đổi `neurons`/`seed`, nên cùng `seed` vẫn có cùng kiểu lật nhiễu ban đầu.
