# Bài tập: Cơ học & Dao động

Bộ 12 bài tập cho các mô phỏng cơ học trên Aether: **Double Pendulum Chaos** (`double_pendulum`), **Coupled Pendulum Chain** (`coupled_pendulums`), **Magnetic Pendulum Chaos** (`magnetic_pendulum`), **Mass-Spring Cloth** (`cloth`), **Elastic Beam Buckling** (`elastic_beam`), **Rigid Body Dynamics** (`rigid_body`), **Chaotic Billiards** (`billiards`), **Galton Board & Monte Carlo** (`galton`), **Three-Body Problem** (`three_body`), cùng chế độ con lắc kép có "bóng ma" (`pendulum`).

> Mẹo chung: nhấn **Reset** sau mỗi lần đổi preset/tham số; đọc các chỉ số ở bảng **Metrics** bên cạnh khung mô phỏng (tên chỉ số trích theo đúng nhãn giao diện).

---

## Mức 1 — Khái niệm

### Bài 1. Con lắc kép và độ nhạy ban đầu
- **Câu hỏi:** Vì sao con lắc kép được gọi là hệ hỗn loạn, trong khi con lắc đơn biên độ nhỏ thì tuần hoàn?
- **Thao tác:** Mở `pendulum` (bộ có Ghost Pendulums). Chọn preset `classic` → `sensitivity`; so sánh với `near_periodic`. Bật 1–2 ghost (`sensitivity_ghosts`), quan sát đường quỹ đạo màu khác nhau.
- **Đáp án/gợi ý:** Con lắc đơn biên độ nhỏ dao động điều hòa gần đúng với một tần số cố định (ω ≈ √(g/L)). Con lắc kép có hai bậc tự do phi tuyến (θ₁, θ₂) liên kết yếu, phương trình chứa sin θ và ω² nên pha giữa hai thanh không cố định. Hai trạng thái chênh nhau cỡ 10⁻⁶–10⁻⁹ ban đầu tách xa theo hàm mũ (số mũ Lyapunov > 0), khiến dài hạn không dự đoán được dù hệ không hao tán (damping = 0).

### Bài 2. Bảo toàn năng lượng trong mô phỏng
- **Câu hỏi:** Tích phân số có làm trôi năng lượng không? Đo bằng chỉ số nào?
- **Thao tác:** `double_pendulum` → preset `chaotic`, đặt `damping = 0.0`; đọc chỉ số **Energy** (năng lượng chuẩn hóa theo năng lượng đầu). Chạy vài phút rồi đọc lại. Sau đó tăng `damping = 0.2` và quan sát.
- **Đáp án/gợi ý:** Mô phỏng dùng RK4 với bước nhỏ, nên khi `damping = 0` chỉ số Energy gần như đứng ở 1.000 (trôi rất nhỏ). Khi bật damping, lực cản −γ·ω làm Energy giảm dần đơn điệu — đúng với tiêu tán năng lượng cơ học, không phải lỗi số.

### Bài 3. Chế độ chuẩn và bước sóng của chuỗi con lắc
- **Câu hỏi:** Chuỗi N con lắc ghép lò xo κ thấp có những mode dao động nào? Mode cơ bản khác mode thứ hai thế nào về hình dạng?
- **Thao tác:** `coupled_pendulums`, mặc định `count = 24`, `coupling = 0.2`, `amplitude = 15°`. So sánh preset **Fundamental Mode** (`fundamental`) với **Second Mode** (`second`). Quan sát đường bao góc (màu đồng) ở dải dưới màn hình.
- **Đáp án/gợi ý:** Với chuỗi mở, mode r có dạng sin(rπi/(N−1)) và tần số ω_r² ≈ g/L + 4κ·sin²(rπ/2N). Mode cơ bản (r = 1) là "nửa sóng" cùng pha, đường bao hình cung duy nhất; mode thứ hai (r = 2) có một nút ở giữa, hai nửa dao động ngược pha nên đường bao đổi dấu ở giữa chuỗi và tần số cao hơn.

---

## Mức 2 — Vận dụng trên Aether

### Bài 4. Chuyển đổi năng lượng kiểu "beat"
- **Câu hỏi:** Khi chỉ nửa trái chuỗi con lắc được kéo lệch, năng lượng chuyển giữa hai nửa như thế nào?
- **Thao tác:** `coupled_pendulums` → preset **Energy Beat** (`beat`), để `damping` nhỏ (≈0.01). Quan sát động năng (đường bao tốc độ màu xanh ngọc) chạy qua lại từ nửa trái sang nửa phải. Thử tăng `coupling` lên 0.6–0.8 và giảm `damping = 0`.
- **Đáp án/gợi ý:** Trạng thái "nửa trái lệch, nửa phải đứng yên" là chồng chập của các mode chuẩn kề nhau; hiệu tần số Δω tạo đường bao beating. κ lớn làm khoảng cách giữa các mode tăng → chu kỳ trao đổi năng lượng ngắn lại, sóng lan nhanh hơn dọc chuỗi. Với `damping = 0`, biên độ đỉnh không giảm (năng lượng toàn phần bảo toàn).

### Bài 5. Nhảy pha 180° và cú lật toàn vòng
- **Câu hỏi:** Preset `flip` khác `periodic_small` ở điều kiện đầu như thế nào, và tại sao góc lật lớn lại làm quỹ đạo bất thường?
- **Thao tác:** `double_pendulum` → lần lượt chọn **Small Oscillation** (`periodic_small`, θ₁ = 0.25 rad, θ₂ = −0.1 rad) và **Full Flip** (`flip`, θ₁ = 2.8 rad, θ₂ = 0.2 rad). Đọc chỉ số **Max Angle** và **Tip Speed**; thử preset **Near Separatrix** (`near_separatrix`, θ₁ = 2.4 rad).
- **Đáp án/gợi ý:** `periodic_small` nằm gần đáy thế năng, chuyển động gần điều hòa và tái hiện lặp lại (Max Angle nhỏ, vệt quỹ đạo khép kín). `flip` bắt đầu gần đỉnh ngược (θ₁ ≈ 160°), năng lượng gần ngưỡng lật nên thanh quay vòng qua điểm cao, Tip Speed lớn, chuyển sang chế độ hỗn loạn. `near_separatrix` ở sát đường phân ly — quỹ đạo rất nhạy với nhiễu nhỏ, vệt chuyển giữa lật và dao động.

### Bài 6. Đo số mũ Lyapunov bằng cặp quỹ đạo
- **Câu hỏi:** Làm sao nhìn thấy sự phân kỳ theo hàm mũ trên mô phỏng billiards?
- **Thao tác:** `billiards`, bật `Show Lyapunov Pair` và `Show Poincaré Section`. So sánh preset **Sinai Billiard** (`sinai`, bàn vuông có chướng ngại tròn) với **Circular (Integrable)** (`circular`). Đọc **Lyapunov**; thử tăng `Time Scale` lên 2–3.
- **Đáp án/gợi ý:** Hai quả cầu khởi đầu lệch góc chỉ 10⁻⁵ rad. Với bàn Sinai, mỗi lần chạm chướng ngại cong làm khoảng cách tăng theo hàm mũ → Lyapunov dương rõ rệt, tiết diện Poincaré là đám điểm loang. Bàn tròn là hệ khả tích (hai bảo toàn: năng lượng và mômen động lượng quanh tâm), tia phản xạ giữ nguyên góc tới → Lyapunov ≈ 0, tiết diện Poincaré là một đường cong kín.

### Bài 7. Lật Dzhanibekov và trục quay trung gian
- **Câu hỏi:** Vì sao vật rắn quay quanh trục có mômen quán tính trung bình lại bị lật?
- **Thao tác:** `rigid_body` → preset **Dzhanibekov Flip** (`dzhanibekov`, I = [1.0, 2.5, 3.5], ω = (0.25, 3.0, 0.05)). Quan sát trục quay đảo chiều định kỳ; đối chiếu preset **Stable Spin** (`stable_spin`, I = [1, 2, 3], quay quanh trục 3).
- **Đáp án/gợi ý:** Phương trình Euler: I₁ω̇₁ = (I₂−I₃)ω₂ω₃ (chưa có mômen ngoài). Quay quanh trục quán tính lớn nhất (I₃) hoặc nhỏ nhất (I₁) là ổn định; quay quanh trục trung gian (I₂) thì nhiễu nhỏ ω₁, ω₃ bị khuếch đại, dấu ω₂ đảo qua lại — định lý tennis-racket / hiệu ứng Dzhanibekov. Có thể bật `gravity_torque` để thấy tuế sai (preset **Precessing Gyro**).

### Bài 8. Mất ổn định Euler và gập cong dầm
- **Câu hỏi:** Ngưỡng nén nào làm dầm thẳng mất ổn định? Dầm mềm hơn thì sao?
- **Thao tác:** `elastic_beam` → preset **Buckling Column** (`buckling_column`). Đặt `gravity = 0`, `damping = 0.05`, `stiffness = 2.0`; tăng `compression` từ 0.0 lên 0.35. Đọc **Mode** và **Max Curvature**. Thử giảm `stiffness` xuống 0.5 rồi `compression = 0.1`.
- **Đáp án/gợi ý:** Lực nén dọc trục vượt tải Euler tới hạn P_cr = π²EI/L² làm dầm chuyển từ thẳng sang cung gập sang một phía (Mode ≈ 2); `compression = 0.35` với `stiffness = 2.0` đủ vượt ngưỡng, độ võng ngang lớn hơn nhiều lần. Giảm `stiffness` (EI nhỏ) làm P_cr giảm theo → chỉ nén 0.1 đã gập. Preset **Cantilever Sag** cho thấy dầm một đầu ngàm võng dưới trọng lực; **Snap Arch** cho hiện tượng bật qua thế năng kép.

### Bài 9. Vải khối–lò xo: độ cứng, gió và áp suất
- **Câu hỏi:** Độ cứng, gió và áp suất ảnh hưởng thế nào đến hình dạng vải?
- **Thao tác:** `cloth` → preset **Flag in Wind** (`flag_in_wind`) rồi tăng `wind` từ 0 lên 10–18 và `turbulence = 1.0`. Sau đó chọn **Balloon Inflate** (`balloon_inflate`), tăng `pressure` từ 0 lên 1.8. Cuối cùng thử **Torn Strip** (`torn_strip`) với `tear_strength` nhỏ rồi lớn.
- **Đáp án/gợi ý:** Mô phỏng là Verlet kéo–đẩy với lò xo kết cấu, cắt và uốn: `stiffness` càng cao (tới 1.0) vải càng ít nhão; `wind` tạo lực ngang F = wind·(1 + gió giật) nên cờ phất mạnh, `turbulence` gây rung loang. `pressure > 0` làm điểm neo giãn dài `rest_scale = 1 + 0.1·P` và đẩy nút ra xa tâm → phồng như bóng. `tear_strength` là ngưỡng biến dạng tương đối: lò xo đứt khi |d−L₀|/L₀ vượt ngưỡng, thấy ở chỉ số **Broken Springs** tăng.

### Bài 10. Lưỡi kéo của con lắc nam châm
- **Câu hỏi:** Vì sao quỹ đạo con lắc nam châm rất nhạy với vị trí đầu, và bản đồ bồn hút có cấu trúc phân dạng ra sao?
- **Thao tác:** `magnetic_pendulum` → preset **Fractal Basins** (`fractal_basins`: `show_basins` bật, 3 nam châm). Quan sát vùng màu quanh ba nam châm. So sánh **Two Magnets** (`two_magnets`, hai nam châm đặt trên–dưới) và **Driven Swirl** (`driven_swirl`, có lực kéo xoáy theo thời gian). Đổi `initial_x`, `initial_y` nhỏ.
- **Đáp án/gợi ý:** Lực hút từng nam châm có mẫu số (|r−mᵢ|² + ε²)^{3/2} với ε² = 0.015, nên gần đường trung tính giữa các nam châm lực gần triệt tiêu. Điểm đầu lệch li ti sẽ rơi vào bồn hút khác nhau; biên giữa các bồn hút lặp lại ở mọi tỉ lệ — bồn hút phân dạng. `damping` quyết định quả lắc có dừng hẳn tại một nam châm hay tiếp tục lắc; `driven_swirl` phá thêm tính bảo toàn thế năng nên quỹ đạo không dừng.

---

## Mức 3 — Nâng cao & mở rộng suy luận

### Bài 11. Ba vật thể: quỹ đạo tuần hoàn và hỗn loạn
- **Câu hỏi:** Với cùng g = 1, khối lượng 1–1–1, vì sao presets cho hành vi hoàn toàn khác nhau? Chỉ số nào kiểm chứng định luật bảo toàn?
- **Thao tác:** `three_body` → lần lượt chọn **Figure-Eight Choreography** (`figure_eight`), **Lagrange Triangle** (`lagrange`), **Pythagorean Problem** (`burrau`), **Hierarchical Binary** (`hierarchical`), **Chaotic Scattering** (`chaotic`). Đọc **Energy** (chuẩn hóa), **Momentum**, **Min Distance**; thử giảm `softening` từ 0.05 xuống 0.01.
- **Đáp án/gợi ý:** `figure_eight` là nghiệm tuần hoàn chính xác (3 khối lượng chung một quỹ đạo số 8, mỗi vật lệch pha 1/3 chu kỳ); `lagrange` là tam giác đều quay đều; `burrau` (bài toán Pitago 3–4–5) có các lần tiếp cận gần gũi bật ra hỗn loạn — Min Distance tụt mạnh; `hierarchical` là một cặp sát nhau cộng vệ tinh xa; `chaotic` tán xạ rồi phân ly. Energy gần 1.000 và Momentum giữ nguyên (hệ cô lập, tích phân Verlet bảo toàn tốt). Giảm `softening` cho tương tác gần sát thực nhưng bước tích phân cần nhỏ hơn.

### Bài 12. Từ con lắc đến phân bố Gauss: mô hình ngẫu nhiên
- **Câu hỏi:** Dùng bảng Galton và mô phỏng Monte Carlo để kiểm chứng định lý giới hạn trung tâm; so sánh với dao động tắt dần và tán xạ hỗn loạn về vai trò "ngẫu nhiên".
- **Thao tác:** `galton` → preset **Fair Galton** (`fair`, `bias = 0.5`, `rows = 10`), chạy đến vài nghìn viên, so sánh cột đồng với đường chuẩn cyan (`show_curve`) và đọc **Chi-square**. Thử **Biased Board** (`biased`, `bias = 0.7`) rồi **Monte Carlo Pi** (`monte_carlo_pi`). Cuối cùng chuyển `mode = random_walk`.
- **Đáp án/gợi ý:** Mỗi viên qua n hàng peg là n bước Bernoulli độc lập; số lần sang phải k ~ Binomial(n, p) với trung bình np và phương sai np(1−p). Khi n = 10, xấp xỉ Gauss khớp tốt (chi-square/df cỡ 1); `bias ≠ 0.5` làm đỉnh lệch sang phải, đường chuẩn vẫn bám theo vì dùng đúng μ = np, σ = √(np(1−p)). Chế độ Monte Carlo Pi ước lượng π = 4·N_trong/N_tổng với sai số cỡ 1/√N. Mở rộng: "ngẫu nhiên hiệu dụng" trong con lắc kép/billiards là hỗn loạn tất định (tách mũ do động lực học), còn Galton là ngẫu nhiên xác suất thực sự — nhưng cả hai đều dẫn đến phân bố Gauss khi tổng hợp nhiều biến độc lập/trộn.
