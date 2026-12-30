# Phòng thí nghiệm quang hình học (`rayoptics`)

Mô phỏng truy vết tia sáng hình học 2D thuộc danh mục **Quang học** (`crates/aether-core/src/sims/rayoptics.rs`). Phương trình hiển thị trong META:

> n1·sin(θ1) = n2·sin(θ2),   1/f = 1/do + 1/di

## 1. Hiện tượng quan sát được trên màn hình

- Nền tối, một trục quang học mờ chạy ngang qua tâm; nguồn sáng là vòng tròn màu hổ phách; các tia sáng mang 5 màu lặp lại (đỏ cam → cam → vàng → xanh lục → xanh lam), độ mờ giảm dần theo mỗi bước vẽ.
- **Thấu kính hội tụ**: thấu kính mỏng là vạch thẳng đứng màu xanh lam, hai tiêu điểm đánh dấu bằng chấm vàng đối xứng hai bên (`x = lx ± f`). Chùm tia từ nguồn tới thấu kính, sau đó hội tụ về đúng tiêu điểm phía sau.
- **Gương cầu lõm**: cung parabol màu xanh lam với đỉnh tại `(0.18, 0)` và chấm tiêu điểm vàng tại `(0.18 - f, 0)`. Tia tới đập vào gương, phản xạ nhiều lần; có thể hiện pháp tuyến mờ tại điểm chạm đầu tiên.
- **Lăng kính**: tam giác màu xanh lam ở giữa; chùm tia đi vào mặt bên trái, bị khúc xạ hai lần và tách thành dải màu có góc lệch khác nhau (tán sắc cầu vồng).
- **Phản xạ toàn phần**: khối môi trường có biên vào thẳng đứng (`x = -0.25`) và mặt trên nghiêng đi lên về bên phải; tia đi ngang vào môi trường rồi bật khỏi mặt nghiêng.
- **Bàn thí nghiệm thấu kính**: cùng hình ảnh thấu kính hội tụ nhưng thấu kính đặt lệch trái (`x = -0.15`), nguồn sáng gần thấu kính hơn.

## 2. Cơ chế vật lý và toán học

Không gian mô phỏng chuẩn hóa: 1 đơn vị (u) = `min(w, h) × 0.46` pixel, gốc tọa độ ở giữa khung, trục `y` hướng xuống dưới. Mô hình tĩnh (`step` rỗng): mọi thứ được tính lại ngay mỗi khi đổi tham số hoặc kéo chuột (`trace()`).

- **Khúc xạ Snell** (`refract`): với hướng tia đơn vị `d`, pháp tuyến `n`, tỉ số chiết suất `eta = n1/n2`: `ci = -d·n` (đảo `n` nếu cần để `ci ≥ 0`), `k = 1 - eta²(1 - ci²)`. Nếu `k < 0` thì không có tia khúc xạ (xảy ra phản xạ toàn phần); ngược lại `d' = normalize(eta·d + (eta·ci - √k)·n)`.
- **Phản xạ** (`reflect`): `d' = d - 2(d·n)·n`, chuẩn hóa lại.
- **Thấu kính mỏng** (`trace_lens`, dùng cho cả `convex_lens` và `bench`): `f = max(lens_focal, 0.04)`, khẩu độ vẽ `±0.55` quanh `lens_pos.y`. Nguồn `(-0.70, 0)` bắn `N` tia tới điểm `(lx, y0)` với `y0 = t·0.55`, `t = i/(N-1)·2 - 1 ∈ [-1, 1]`. Hướng ra là `normalize(1, -(y0 - lens_pos.y)/f)`, tức mọi tia tới song song trục đều hội tụ tại `(lx + f, lens_pos.y)` (xấp xỉ công thức `1/f = 1/do + 1/di`). Tia ra được kéo dài thành các đoạn thẳng dài `2.5u`, lặp tối đa `bounces` lần (chỉ để chia đoạn vẽ, không phải phản xạ thật), dừng khi `|x| > 1.5` hoặc `|y| > 1.2`.
- **Gương parabol** (`trace_mirror`): mặt gương `y = -(x - 0.18)² / (4f)` với `f = max(mirror_curvature, 0.05)`, vẽ trong `rx ∈ [-0.35, 0.35]` bằng 24 đoạn. Tia từ nguồn hướng tới `(0.18, t·0.28)`. Giao điểm giải phương trình bậc hai `a·t² + b·t + c = 0` với `a = dx²/(4f)`, `b = dx·rx/(2f) - dy`, `c = rx²/(4f) - oy`, chọn nghiệm `t > 1e-6` nhỏ nhất. Pháp tuyến tại điểm chạm `n = normalize((rx/(2f), 1))`. Tia phản xạ tối đa `bounces` lần; điểm xuất phát lệch `1e-4` theo hướng tia để tránh tự cắt; dừng khi `x < -0.95` hoặc `|y| > 1.2`. Nếu `show_normals` bật, vẽ pháp tuyến dài `0.09u` ở lần chạm đầu.
- **Lăng kính** (`trace_prism`): tam giác với đỉnh `p0 = (0, -0.22)`, đáy `p1 = (-0.26, 0.22)`, `p2 = (0.26, 0.22)`. Mỗi tia mang tham số "bước sóng" `lam = i/(N-1) ∈ [0, 1]`; chiết suất `ng = 1.52 + dispersion·(lam - 0.5)·4` (mặc định `dispersion = 0.04` cho `ng ∈ [1.44, 1.60]`). Tia xuất phát tại `(-0.85, -0.05 + t·0.06)`, hướng `normalize(1, t·0.10)`. Tại mặt `p0-p1` khúc xạ với `eta = 1/ng` (nếu thất bại thì phản xạ); bên trong tới mặt `p0-p2` (hoặc `p1-p2`) khúc xạ với `eta = ng`; tia ra dài `1.1u`. Màu lấy từ bảng 5 màu theo `lam`. `Dispersion Angle` = chênh lệch góc ra lớn nhất và nhỏ nhất (độ). `bounces` bị bỏ qua ở cảnh này.
- **Phản xạ toàn phần** (`trace_tir`): chiết suất cố định `ng = 1.50`; biên vào thẳng đứng `x = -0.25` (`y ∈ [-0.45, 0.45]`) và mặt nghiêng từ `(-0.25, -0.30)` tới `(0.55, -0.10)` (dốc ≈ 14,04° so với phương ngang). Tia ngang từ `(-0.90, t·0.35)` khúc xạ vào vuông góc (không đổi hướng), cắt mặt nghiêng. `sin θi = |d - (d·n)n|`; nếu `sin θi > 1/ng = 1/1.5` (góc tới hạn ≈ 41,81°) thì phản xạ toàn phần, ngược lại khúc xạ ra. Với hình học cố định này góc tới tại mặt nghiêng ≈ 76° nên mọi tia đều phản xạ toàn phần. Tia phản xạ được vẽ thành các đoạn `0.6u` lặp tối đa `min(bounces, 4)` lần; pháp tuyến vẽ tại tia giữa (`i = N/2`).
- **Tương tác chuột**: nhấn/kéo trong bán kính `0.18u` quanh điểm đánh dấu thấu kính (`lens_pos`) hoặc đỉnh gương `(0.18, 0)` để kéo. Kéo thấu kính đặt `lens_pos.x ∈ [-0.5, 0.5]`, `lens_pos.y ∈ [-0.4, 0.4]` và đồng thời tính `lens_focal = clamp(0.10 + |0.5 - x|·0.5, 0.10, 0.45)`; kéo gương chỉnh `mirror_curvature = clamp(0.15 + |0.8 - x|·0.8, 0.15, 0.80)`. Nhấn nơi khác đặt nguồn sáng tại `x ∈ [-0.9, 0.6]`, `y ∈ [-0.6, 0.6]`.
- `reset()` đưa nguồn về `(-0.70, 0)` và thấu kính về `(0, 0)`, giữ nguyên cảnh và các tham số khác.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn (VI) | Kiểu / miền giá trị | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `scene` | Cảnh mô phỏng | select: `convex_lens`, `concave_mirror`, `prism`, `tir`, `bench` | `convex_lens` | Chọn cảnh; đổi cảnh gọi `apply_preset` nên đặt lại nguồn và vị trí thấu kính |
| `ray_count` | Số tia sáng | số nguyên 3..21, bước 2 | 9 | Số tia vẽ trong mọi cảnh |
| `dispersion` | Độ tán sắc | 0..0.12, bước 0.005 | 0.04 | Biên độ chênh lệch chiết suất lăng kính: `ng = 1.52 ± 2·dispersion` |
| `lens_focal` | Tiêu cự thấu kính | 0.10..0.45, bước 0.01 | 0.22 | Tiêu cự `f` (đơn vị u) của thấu kính mỏng; cũng là `Focal Estimate` |
| `mirror_curvature` | Độ cong gương | 0.15..0.80, bước 0.01 | 0.32 | Tiêu cự `f` của parabol `y = -x²/(4f)` |
| `bounces` | Số lần phản xạ tối đa | số nguyên 1..12, bước 1 | 6 | Số đoạn kéo dài tia ra (thấu kính), số phản xạ thật (gương), số đoạn sau TIR tối đa `min(bounces, 4)` |
| `show_normals` | Hiện pháp tuyến | bật/tắt | bật | Vẽ pháp tuyến tại điểm chạm đầu (gương) hoặc tia giữa (TIR) |

**Cấu hình mẫu (`PRESETS`)** — mỗi preset đặt `scene`, đưa nguồn về `(-0.70, 0)` và đặt `lens_pos` (không đổi các tham số khác):

| id | Tên | Mô tả |
|---|---|---|
| `convex_lens` | Hội tụ qua thấu kính lồi | Thấu kính mỏng tại `x = 0`, nguồn tại `(-0.70, 0)` |
| `concave_mirror` | Gương cầu lõm | Gương parabol đỉnh `(0.18, 0)`, `lens_pos = (0.18, 0)` |
| `prism` | Tán sắc cầu vồng qua lăng kính | Tam giác giữa màn hình, chùm tia tán sắc hai lần khúc xạ |
| `tir` | Phản xạ toàn phần | Mặt vào `x = -0.25`, mặt nghiêng phía trên, `n = 1.50` |
| `bench` | Bàn thí nghiệm thấu kính | Cùng thuật toán thấu kính mỏng nhưng thấu kính đặt tại `x = -0.15` |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Cách đọc |
|---|---|
| `Rays Traced` | Tổng số tia đã truy vết; luôn bằng `ray_count` (clamp 3..21) ở mọi cảnh |
| `Max Bounces` | Số đoạn/bước lớn nhất mà một tia thực hiện: thấu kính = số đoạn `2.5u` trước khi ra khỏi khung (≤ `bounces`); gương = số phản xạ thật (≤ `bounces`); lăng kính = 2; TIR = 2..5 tùy `bounces`. Lưu ý đây là "số bước vẽ", không luôn là số phản xạ vật lý |
| `Focal Estimate` (u) | Tiêu cự ước lượng — thực chất là tiêu cự đang dùng: `max(lens_focal, 0.04)` ở cảnh thấu kính/bàn, `max(mirror_curvature, 0.05)` ở gương, `0` ở lăng kính/TIR. Đây là chỉ số chính (primary metric) |
| `Dispersion Angle` (°) | Độ tách góc giữa hai tia ra lệch nhau nhiều nhất ở cảnh lăng kính (`max - min` góc ra); bằng 0 ở các cảnh khác. Tăng theo `dispersion` (và dải màu dày hơn theo `ray_count`) |

## 5. Thí nghiệm gợi ý

1. **Tiêu cự thấu kính mỏng**: chọn `convex_lens` với `lens_focal = 0.22`, `ray_count = 9`, `bounces = 6`. Quan sát chùm tia song song hội tụ đúng tại chấm vàng bên phải (`x = +0.22`). Đổi `lens_focal` lần lượt 0.10 rồi 0.45; sau đó kéo thấu kính ngang để thấy việc kéo vừa dời thấu kính vừa chỉnh tiêu cự theo `0.10 + |0.5 - x|·0.5`. *Câu hỏi*: vì sao mọi tia tới song song đều đi qua cùng một điểm, và khi `lens_focal` nhỏ hơn thì tiêu điểm dịch gần hay xa thấu kính?
2. **Gương cầu lõm nhiều lần phản xạ**: chọn `concave_mirror`, bật `show_normals`, lần lượt đặt `bounces = 1`, `6`, `12` rồi đổi `mirror_curvature` 0.15 → 0.80. Theo dõi `Max Bounces` tăng khi nhiều tia còn trong khung và vị trí tiêu điểm `(0.18 - f)` dịch lại gần đỉnh gương khi `f` giảm. *Câu hỏi*: quy luật góc tới = góc phản xạ thể hiện thế nào qua pháp tuyến và tia bật ra; vì sao với parabol, chùm tia tới song song hội tụ tốt tại tiêu điểm còn chùm tia từ nguồn điểm lệch trục thì không hội tụ hoàn hảo?
3. **Tán sắc lăng kính**: chọn `prism`, `ray_count = 21`, lần lượt đặt `dispersion = 0` → `0.04` → `0.12`. Đọc `Dispersion Angle`: bằng 0 khi `dispersion = 0` (mọi tia cùng `ng = 1.52`, chùm chỉ lệch hướng mà không tách màu), tăng khi `dispersion` tăng (biên độ `ng` lên ±0.24 ở mức 0.12). *Câu hỏi*: tia màu đỏ cam (`lam` nhỏ, `ng` nhỏ) lệch ít hơn hay nhiều hơn tia xanh lam (`lam` lớn, `ng` lớn); tăng `ray_count` có làm tăng `Dispersion Angle` không hay chỉ làm dải màu dày hơn?

## 6. Hạn chế mô hình

- Quang hình học 2D thuần túy: bỏ qua giao thoa, nhiễu xạ, cường độ sáng thật (độ mờ tia chỉ để trang trí) và phản xạ một phần tại mặt phân cách (chỉ khúc xạ hoặc phản xạ toàn phần).
- Thấu kính mỏng lý tưởng, không quang sai, không bề dày; ở cảnh thấu kính `bounces` chỉ chia đoạn vẽ tia ra chứ không mô phỏng phản xạ bên trong. Cảnh `bench` dùng lại đúng thuật toán của `convex_lens`, chỉ khác vị trí thấu kính ban đầu.
- Gương parabol chỉ được vẽ trong `rx ∈ [-0.35, 0.35]` nhưng phép giao vẫn dùng parabol kéo dài; không có vật/ảnh hay tia phản xạ phía sau.
- Lăng kính cố định hình học, không mô hình phản xạ toàn phần bên trong (chỉ phản xạ dự phòng khi khúc xạ thất bại), và ánh xạ "bước sóng" tuyến tính vào 5 màu thay vì quang phổ thực.
- Cảnh TIR cố định `ng = 1.50`, bỏ qua `dispersion`, `lens_focal`, `mirror_curvature`; mặt nghiêng dốc ≈ 14° khiến mọi tia đều vượt góc tới hạn 41,81° nên không quan sát được ngưỡng chuyển tiếp TIR. Tia không cắt được cạnh nghiêng sẽ rơi về điểm dự phòng `(-0.25, -0.30)` với pháp tuyến dự phòng.
- Mô hình tĩnh, không có tiến trình thời gian (`step` rỗng); `reset()` không đưa các tham số khác về mặc định.
