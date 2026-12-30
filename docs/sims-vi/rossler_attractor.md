# Hệ hút Rössler (`rossler_attractor`)

**Danh mục:** Hỗn loạn · **Không gian:** 3D, chiếu phối cảnh phẳng · **Bảng màu:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Một dải quỹ đạo sáng màu đồng cuộn quanh một tâm bất ổn duy nhất, liên tục nở ra theo mặt phẳng \((x, y)\), rồi đột ngột gập lên theo trục \(z\) để quay lại vòng bên trong — tạo thành dải băng hỗn loạn đặc trưng của hệ Rössler. Đầu quỹ đạo được đánh dấu bằng một chấm tròn sáng hơn, đuôi quỹ đạo là các đoạn thẳng nối các điểm lịch sử (`trail_length` điểm gần nhất).

Hình chiếu được cố định theo góc quay `angle` tăng đều `0.002 rad` mỗi bước (xoay quanh trục \(z\)), trục \(y\) bị ép hệ số `0.35`, trục \(z\) hệ số `0.8`, tâm lệch xuống `0.12 × height`; tỉ lệ `0.05 × min(width, height)`. Nhấp chuột trái vào canvas đẩy điểm hiện tại `x += 0.2`, `z += 0.2` (tạo nhiễu nhỏ vào quỹ đạo).

## 2. Cơ chế vật lý và toán học

Phương trình trong `META`:

\[
\dot{x} = -y - z,\qquad \dot{y} = x + a y,\qquad \dot{z} = b + z(x - c)
\]

- Trong mặt phẳng \((x, y)\), hệ là dao động tử tuyến tính có tâm bất ổn tại gốc khi \(a > 0\) (xoắn ốc nở ra). Khi \(z\) vượt ngưỡng \(x > c\), phương trình \(\dot{z}\) bùng nổ theo hàm mũ; số hạng \(b > 0\) kéo \(z\) trở lại, tạo cơ chế **kéo giãn rồi gập** (stretch-and-fold) sinh hỗn loạn.
- Tích phân bằng **Runge–Kutta bậc 4 (RK4)** với 12 bước con mỗi khung hình:
  - `total = dt * time_scale * 3.0`; nếu `total ≤ 0` thì bỏ qua.
  - `h = min(total / 12, 0.01)` — bước con bị chặn trên 0.01 để ổn định số học.
  - Sau mỗi bước con, tọa độ bị kẹp: \(x, y \in [-60, 60]\), \(z \in [-10, 80]\).
- Sau 12 bước con, điểm mới được đẩy vào `trail`; nếu vượt `trail_length` thì bỏ điểm cũ nhất (`remove(0)`), tăng `steps`, xoay `angle`.
- `reset()` đặt lại \(x = 0.1, y = 0, z = 0\), `steps = 0`, xóa `trail` (không đổi `angle`). Lưu ý: `seed` được lưu nhưng **không được dùng** khi khởi tạo — quỹ đạo luôn bắt đầu từ cùng một điểm.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn giao diện | Miền giá trị (bước) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `a` | Parameter a | 0.05 – 0.4 (0.01) | 0.2 | Hệ số nở của xoắn ốc trong mặt phẳng \((x, y)\); lớn → xoắn nở nhanh, hỗn loạn mạnh hơn. |
| `b` | Parameter b | 0.05 – 1.0 (0.01) | 0.2 | Số hạng kích thích trục \(z\); nhỏ → gập thưa, lớn → \(z\) bị đẩy mạnh hơn. |
| `c` | Parameter c | 1.0 – 12.0 (0.1) | 5.7 | Ngưỡng \(x = c\) để \(z\) tăng vọt; quyết định biên độ dải quỹ đạo. |
| `time_scale` | Time Scale | 0.1 – 3.0 (0.1) | 1.0 | Nhân tốc độ mô phỏng; ảnh hưởng trực tiếp `total` và `h`. |
| `trail_length` | Trail Length | 50 – 2000 (50) | 900 | Số điểm tối đa của đuôi quỹ đạo được vẽ. |
| `seed` | Seed | 1 – 9999 (1) | 1337 | Được lưu trữ nhưng không ảnh hưởng quỹ đạo (khởi tạo cố định). |

| ID preset | Tên hiển thị | \((a, b, c)\) |
|---|---|---|
| `classic` | Classic Rössler | `0.2, 0.2, 5.7` |
| `period_doubling` | Period Doubling | `0.2, 0.2, 4.0` |
| `funnel` | Funnel Chaos | `0.1, 0.1, 14.0` |
| `möbius` | Möbius Band | `0.1, 0.1, 4.0` |
| `sparse` | Sparse Chaos | `0.2, 0.2, 6.5` |

Mọi preset đều gọi `reset()` sau khi đặt tham số. ID không khớp sẽ rơi về `classic` (chú ý `möbius` chứa ký tự `ö`).

## 4. Chỉ số đo lường và cách đọc

- **x, y, z**: tọa độ hiện tại của quỹ đạo (3 chữ số thập phân). `z` là chỉ số chính (`primary_metric`).
- **Steps**: số bước `step()` đã thực hiện kể từ lần reset gần nhất.
- Cách đọc: quỹ đạo tuần hoàn (chu kỳ) có `z` lặp lại đều; ở vùng hỗn loạn, `z` nhảy thất thường giữa các đỉnh cao (gần 20–30 với `c = 5.7`) và các đáy gần 0.

## 5. Thí nghiệm gợi ý

1. **Bản đồ hỗn loạn theo `c`.** Chạy `classic` (`c = 5.7`), quan sát đuôi quỹ đạo phủ kín dải băng. Giảm `c` dần về 4.0 (preset `period_doubling`) hoặc 3.5: quỹ đạo chuyển từ dải hỗn loạn sang các vòng tuần hoàn rồi nhân đôi chu kỳ. Ghi lại giá trị `z` ở các đỉnh để thấy chu kỳ 1, 2, 4.
2. **Phễu và dải Möbius.** So sánh `funnel` (`a = b = 0.1, c = 14.0`) với `möbius` (`0.1, 0.1, 4.0`). Ở `funnel`, \(c\) lớn làm dải quỹ đạo phình rộng và gập cao hơn; ở `möbius`, \(a\) nhỏ làm xoắn nở chậm, quỹ đạo bám sát dạng dải xoắn.
3. **Độ nhạy và `trail_length`.** Giảm `trail_length` xuống 150 để thấy rõ cấu trúc tức thời của quỹ đạo, tăng lên 2000 để thấy toàn bộ họa tiết. Nhấp chuột trái một lần (cộng 0.2 vào \(x, z\)) rồi quan sát quỹ đạo tách khỏi bản gốc — minh họa tính nhạy cảm với điều kiện đầu.

## 6. Hạn chế mô hình

- Hệ số `3.0` nhân `dt * time_scale` là hằng số cố định trong code; `h` bị chặn `0.01` nên `time_scale` lớn không tăng tốc tuyến tính vô hạn mà bị bão hòa.
- `seed` không được sử dụng: mọi lần chạy đều bắt đầu từ \((0.1, 0, 0)\), không có nhiễu khởi tạo hay phân bố điều kiện đầu.
- Tọa độ bị kẹp cứng (`±60`, `z ∈ [-10, 80]`); với tham số ngoài vùng hỗn loạn ổn định, quỹ đạo có thể chạm biên kẹp và sai lệch khỏi nghiệm thật.
- Phép chiếu 2D cố định hệ số ép trục và không hỗ trợ zoom/xoay bằng chuột; `pointer()` chỉ cộng thêm 0.2 vào \(x\) và \(z\) mỗi lần nhấn.
- Không tính số mũ Lyapunov, mặt cắt Poincaré hay phổ tần số; chỉ có 4 chỉ số trạng thái.
