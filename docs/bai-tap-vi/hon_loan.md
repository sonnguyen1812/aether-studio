# Hỗn loạn & Động lực phi tuyến — Bộ bài tập trên Aether

Bộ bài tập này dùng 6 mô phỏng thuộc nhóm **Chaos / Mechanics** trong Aether:
`lorenz` (*Strange Attractors*), `double_pendulum` (*Double Pendulum Chaos*),
`chua_circuit` (*Chua's Circuit*), `rossler_attractor` (*Rössler Attractor*),
`chaos_map` (*Chaos Maps & Bifurcation*) và `magnetic_pendulum` (*Magnetic Pendulum Chaos*).
Các câu hỏi chia làm 3 mức: **Khái niệm**, **Vận dụng** (thao tác với preset/tham số thật
trên giao diện và đọc chỉ số) và **Nâng cao** (mở rộng, suy luận, liên hệ giữa các mô phỏng).

---

## Mức 1 — Khái niệm

### Bài 1. Nhạy cảm với điều kiện đầu
**Câu hỏi:** Hệ động lực phi tuyến tất định (deterministic) nhưng thể hiện hỗn loạn là gì?
**Thao tác trên Aether:** Mở `double_pendulum`, chọn preset **Chaotic** (θ1 = 120°, θ2 = 0°).
Quan sát chỉ số **Lyapunov Estimate** và đường quỹ đạo đuôi.
**Đáp án / gợi ý:** Quỹ đạo hoàn toàn xác định bởi phương trình Lagrange, không có yếu tố ngẫu nhiên,
nhưng hai điều kiện đầu lệch nhau cực nhỏ sẽ tách xa theo hàm mũ. Aether mô phỏng điều này bằng một
quỹ đạo “bóng” lệch `1e-6` rad ở θ1; chỉ số **Lyapunov Estimate** dương và tăng dần chứng tỏ tốc độ
tách xa trung bình > 0. Vì vậy dự đoán dài hạn không khả thi dù luật vật lý chính xác.

### Bài 2. Hấp dẫn lạ và không gian pha co–giãn
**Câu hỏi:** “Strange attractor” khác điểm cân bằng hay chu trình giới hạn (limit cycle) ở điểm nào?
**Thao tác trên Aether:** Mở `lorenz`, chọn preset **Lorenz Butterfly** (σ = 10, ρ = 28, β = 8/3),
đọc các chỉ số **Divergence** và **Lyapunov λ**.
**Đáp án / gợi ý:** Điểm cân bằng là một điểm trong không gian pha; chu trình giới hạn là đường cong kín
tuần hoàn. Strange attractor là tập hút có cấu trúc fractal, quỹ đạo bị kéo giãn rồi gập lại
(stretch-and-fold). Với Lorenz, **Divergence** = −σ − 1 − β = −13.67 luôn âm (thể tích pha co lại),
nhưng **Lyapunov λ** vẫn dương (khoảng 0.9) nhờ một hướng giãn mạnh bù lại hai hướng co.

### Bài 3. Số mũ Lyapunov
**Câu hỏi:** Dấu và độ lớn của số mũ Lyapunov λ nói gì về chế độ chuyển động?
**Thao tác trên Aether:** Mở `chaos_map`, chọn preset **Logistic Bifurcation** (Logistic, r = 3.7);
sau đó chọn preset **Period Doubling** (Logistic, r = 3.2, view Cobweb). So sánh **Lyapunov λ** và **Regime**.
**Đáp án / gợi ý:** λ < 0 → quỹ đạo hút về điểm bất động hoặc chu trình tuần hoàn (Regime hiển thị
`Period-N`); λ ≈ 0 tại điểm phân nhánh; λ > 0 → tách xa theo hàm mũ và Regime là `Chaotic`.
Ở r = 3.2 ánh xạ logistic rơi vào chu kỳ 2 nên λ âm; ở r = 3.7 hệ hỗn loạn nên λ dương.

### Bài 4. Bản đồ ánh xạ rời rạc vs hệ liên tục
**Câu hỏi:** Sự khác nhau giữa mô hình rời rạc (logistic map) và hệ ODE liên tục (Lorenz) về mặt toán học?
**Thao tác trên Aether:** Mở `chaos_map` (preset **Logistic Bifurcation**) và `lorenz` (preset **Lorenz Butterfly**).
**Đáp án / gợi ý:** `chaos_map` lặp `x_{n+1} = r x_n (1 − x_n)` theo từng bước rời rạc, chỉ có một biến trạng thái
đối với logistic/tent; `lorenz` tích phân RK4 hệ 3 phương trình vi phân liên tục theo thời gian với
bước `dt`. Cả hai đều cho hỗn loạn nhưng cơ chế gập của ánh xạ rời rạc (stretch-and-fold trên đoạn [0,1])
đơn giản hơn nhiều so với dòng chảy 3D liên tục nơi thể tích bị nén lại.

---

## Mức 2 — Vận dụng trên Aether

### Bài 5. Phân nhánh chu kỳ đôi (period-doubling)
**Câu hỏi:** Quan sát sự chuyển từ chu kỳ 1 → 2 → 4 → … → hỗn loạn trên ánh xạ Logistic.
**Thao tác trên Aether:** Mở `chaos_map`, chọn preset **Logistic Bifurcation**; chọn view **Lyapunov**
(preset **Chaos & Windows** có r = 3.9, iterations = 240, view Lyapunov). Quét r trong khoảng 2.4–4.0.
**Đáp án / gợi ý:** Ở r < 3 có một điểm bất động (`Period-1`); r = 3 xuất hiện phân nhánh chu kỳ 2;
r = 3.2 cho chu kỳ 2; tiếp tục nhân đôi chu kỳ đến r∞ ≈ 3.5699 thì λ chuyển dương và Regime chuyển
`Chaotic`. Trên view Lyapunov, đường λ cắt mức 0 đúng tại các điểm phân nhánh; vùng λ < 0 nhỏ nằm trong
vùng hỗn loạn chính là “cửa sổ tuần hoàn” (periodic windows).

### Bài 6. Cửa sổ tuần hoàn trong vùng hỗn loạn
**Câu hỏi:** Tại sao r = 3.83 lại không hỗn loạn dù nằm giữa vùng r > 3.57?
**Thao tác trên Aether:** Mở `chaos_map`, chọn preset **Chaos & Windows**, đọc view **Lyapunov**; sau đó
chỉnh `r` lên 3.83 và xem **Lyapunov λ** cùng **Regime**.
**Đáp án / gợi ý:** Tại r = 3.83 hệ rơi vào cửa sổ chu kỳ 3 (sau đó là bản đồ nhân đôi 6, 12…).
Lyapunov λ âm trở lại và Regime hiển thị `Period-3`. Trên đồ thị Lyapunov có các “vực” λ âm nằm xen
giữa dải λ dương; biên của các cửa sổ này là các điểm tiếp xúc (tangent bifurcation). Đây là ví dụ
hỗn loạn không phải “hỗn loạn đồng đều” mà bị đan xen cấu trúc trật tự.

### Bài 7. Bướm Lorenz: thay đổi tham số ρ
**Câu hỏi:** Điều gì xảy ra khi giảm ρ từ 28 xuống gần ngưỡng phân nhánh?
**Thao tác trên Aether:** Mở `lorenz`, chọn preset **Lorenz Butterfly**; kéo `rho` từ 28 xuống khoảng 24.74,
rồi xuống 0.5–1. Đọc **Lyapunov λ**, **Speed |v|** và hình dạng quỹ đạo.
**Đáp án / gợi ý:** Ở ρ = 28 quỹ đạo bay quanh hai “cánh bướm” và λ dương. Tại ρ ≈ 24.74 (giá trị tới hạn
Hopf) các điểm bất động không ổn định mất ổn định, quỹ đạo chuyển từ hội tụ về một điểm sang hỗn loạn;
với ρ < 1 hệ hội tụ về gốc (0,0,0). Preset **Lorenz Wide Wing** (σ = 16, ρ = 45.92, β = 4) cho đôi cánh
rộng hơn với λ lớn hơn, quỹ đạo trải rộng hơn.

### Bài 8. Mạch Chua: double scroll vs periodic
**Câu hỏi:** So sánh “hai cuộn” với quỹ đạo tuần hoàn trong mạch Chua.
**Thao tác trên Aether:** Mở `chua_circuit`, lần lượt chọn preset **Double Scroll** (α = 15.6, β = 28,
m0 = −1.143, m1 = −0.714), **Periodic Orbit** (α = 12, β = 20, m0 = −1.0, m1 = −0.5) và **Single Scroll**
(α = 10.5, β = 14.87). Quan sát vết 3D, **x/y/z** và **Speed**.
**Đáp án / gợi ý:** **Double Scroll** cho quỹ đạo chuyển qua lại giữa hai xoắn ốc đối xứng quanh x = ±1
với dấu hiệu hỗn loạn, formed by phần tuyến tính từng đoạn của diode Chua f(x) với hai độ dốc m0, m1.
**Periodic Orbit** cho một vòng kín ổn định (quỹ đạo tuần hoàn, không tách xa). **Single Scroll** chỉ
xoắn quanh một phía do α, β nhỏ hơn. Kéo chuột trên canvas sẽ đẩy trạng thái (x, y, z) và xóa vết cũ —
một cách kiểm tra tính hút của attractor.

### Bài 9. Rössler: phân nhánh theo c
**Câu hỏi:** Sự thay đổi hình thái attractor Rössler khi tăng c.
**Thao tác trên Aether:** Mở `rossler_attractor`; lần lượt chọn các preset **Classic Rössler** (a = 0.2,
b = 0.2, c = 5.7), **Period Doubling** (c = 4.0), **Sparse Chaos** (c = 6.5), **Möbius Band** (a = 0.1,
b = 0.1, c = 4.0) và **Funnel Chaos** (a = 0.1, b = 0.1, c = 14.0). Quan sát inset x–y và **Speed**.
**Đáp án / gợi ý:** Phương trình `x' = −y − z, y' = x + a y, z' = b + z(x − c)`: khi tăng c, mặt phẳng x–y
bị “nhấc” và gập mạnh hơn ở z lớn. c = 4.0 là vùng chuyển tiếp (Period Doubling), c ≈ 5.7 cho dải hỗn loạn
kinh điển, c = 6.5 thưa hơn (Sparse), c = 14 (Funnel) tạo phễu cuộn lớn với biên độ z lớn hơn nhiều;
các giá trị a, b nhỏ ở Möbius làm dải xoắn mỏng hơn.

### Bài 10. Con lắc kép: năng lượng và chế độ
**Câu hỏi:** Preset nào cho chuyển động gần tuần hoàn ổn định, preset nào cho hỗn loạn mạnh? Năng lượng có được bảo toàn không?
**Thao tác trên Aether:** Mở `double_pendulum`; thử lần lượt **Small Oscillation** (θ1 ≈ 0.25, θ2 ≈ −0.1),
**Near Separatrix** (θ1 ≈ 2.4, θ2 ≈ −0.2), **Full Flip** (θ1 ≈ 2.8), **High Energy** (θ1 ≈ 3.05) và **Chaotic** (θ1 = 120°, θ2 = 0°).
Đọc **Energy**, **Max Angle**, **Lyapunov Estimate** với damping = 0.
**Đáp án / gợi ý:** **Small Oscillation** gần điều hòa, quỹ đạo đuôi lặp lại, Lyapunov ≈ 0. **Near Separatrix**
nằm sát đường phân ly (thanh đứng) nên rất nhạy và dễ chuyển sang hỗn loạn; **Full Flip** và **High Energy**
thanh lật qua đỉnh, góc lớn, hỗn loạn rõ. Với `damping = 0` và tích phân RK4, chỉ số **Energy** (E/E0)
gần như giữ nguyên ≈ 1.000 (sai lệch nhỏ do rời rạc hóa); tăng `damping` lên 0.1–0.5 thì Energy giảm dần,
hệ tiến về điểm cân bằng dưới (Max Angle thu nhỏ, Lyapunov về 0). Nhấn chuột trái/phải khi chạy sẽ bơm/kéo xung vận tốc để kích thích quỹ đạo mới.

---

## Mức 3 — Nâng cao / Mở rộng

### Bài 11. Lưu vực hút fractal của con lắc từ
**Câu hỏi:** Vì sao ranh giới giữa các “lưu vực” nam châm có cấu trúc fractal, và làm sao thấy nó?
**Thao tác trên Aether:** Mở `magnetic_pendulum`, chọn preset **Fractal Basins** (magnet_strength = 5.0,
damping = 0.02, gravity_pull = 0.3, initial_x = 0.05, initial_y = 0.02, bật **Show Basins**).
Sau đó thử preset **Two Magnets** (2 nam châm, damping = 0.14) và **Driven Swirl** (có lực điều khiển theo thời gian).
Quan sát lưới điểm màu (24×18) và chỉ số **Nearest Magnet**, **Distance**.
**Đáp án / gợi ý:** Mỗi điểm lưới được thả với vận tốc 0, tích phân 90 bước Euler để xem vật kết thúc gần nam châm nào.
Vì lực từ `~ m·r / (r² + ε²)^{3/2}` phi tuyến mạnh gần mỗi nam châm và giảm damping khiến quỹ đạo đi qua vùng
khuếch đại sai số nhiều lần, các lưu vực đan xen vô hạn ở mọi thang → biên fractal. Khi tăng damping
(ví dụ preset **Two Magnets**, damping = 0.14 hoặc kéo damping lên 0.45), vật nhanh chóng rơi vào nam châm gần nhất,
biên lưu vực mịn hơn và **Speed** về 0. Ở **Driven Swirl**, lực xoay phụ thuộc thời gian (`sin(1.8t)`) phá vỡ
bảo toàn năng lượng nên hệ có thể không dừng ở nam châm.

### Bài 12. Liên hệ tổng hợp: nhiễu cực nhỏ, λ và giới hạn dự đoán
**Câu hỏi:** Dùng số mũ Lyapunov để ước lượng thời gian dự đoán được khi điều kiện đầu sai lệch 10⁻⁶.
**Thao tác trên Aether:** So sánh `lorenz` (preset **Lorenz Butterfly**, đọc **Lyapunov λ** ≈ +0.9) và
`double_pendulum` (preset **Chaotic**, đọc **Lyapunov Estimate**); thử đổi `seed` hoặc `dt` nhỏ hơn.
**Đáp án / gợi ý:** Hai quỹ đạo lệch nhau ε0 tách theo ε(t) ≈ ε0·e^{λt}; để sai số đạt bậc O(1) (mất dự đoán)
cần thời gian t ≈ ln(1/ε0)/λ. Với ε0 = 10⁻⁶ và λ ≈ 0.9, t ≈ 13.8/0.9 ≈ 15 đơn vị thời gian (vài chu kỳ bay
quanh cánh bướm). Với con lắc kép, λ thường vào cỡ vài đơn vị /giây nên chỉ vài giây mô phỏng đã tách hẳn.
Vì vậy mặc dù phương trình xác định hoàn toàn, mọi sai số làm tròn dù nhỏ (như `1e-6` mà Aether cố tình dùng
cho quỹ đạo bóng) cuối cùng đều bị khuếch đại — đây là bản chất giới hạn dự đoán của hệ hỗn loạn.

---

**Gợi ý chung khi làm bài:** Luôn ghi lại preset, giá trị tham số và các chỉ số đọc được
(**Lyapunov λ**, **Divergence**, **Energy**, **Regime**, **Nearest Magnet**…) trước và sau mỗi thay đổi;
các chỉ số này do chính mô phỏng tính từ quỹ đạo chứ không phải giá trị cài sẵn.
