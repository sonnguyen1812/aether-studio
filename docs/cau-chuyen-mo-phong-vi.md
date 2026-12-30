# Sáu câu chuyện từ phòng mô phỏng Aether

Aether không chỉ giải phương trình hay vẽ đồ thị khô khan — mỗi khung hình là một thế giới vi mô đang tự tổ chức, đổ vỡ hoặc đàm phán với hỗn loạn. Dưới đây là sáu câu chuyện ngắn đưa bạn vào bên trong một mô phỏng, kèm preset cụ thể để tự mở ra và quan sát tận mắt.

---

## 1. Con nấm nhớt không có não nhưng biết tìm đường

Trong bóng tối của một lưới 160×120, hàng nghìn đại lý mù lòa bò lang thang mà không có bản đồ hay bộ não. Mỗi bước đi, chúng chỉ thăm dò hóa chất ở ba điểm trước mặt — phía trước, chếch trái và chếch phải. Nơi nào có thức ăn, cảm giác được khuếch đại và vệt nhớt rải xuống dày hơn; nơi nào có muối hay chất xua đuổi, chúng vội quay đầu. Vệt nhớt khuếch tán và bốc hơi dần, nhưng con đường nào được đi nhiều sẽ càng hấp dẫn hơn — thế là những mạch nhỏ đan thành mạng mạch máu.

Ở chế độ mê cung, mô hình dòng chảy Tero–Nakagaki gán cho mỗi mạch một độ dẫn `D` tiến hóa theo `dD/dt = |Q|^γ − μD` với lưu lượng `Q = (D/L)Δp`. Ngõ cụt không có lưu lượng sẽ teo rụi dưới `μD`, còn hành lang dẫn áp suất lớn nhất ngày một phình ra cho đến khi chỉ còn lại đường ngắn nhất.

**Mở preset:** **Maze Shortest Path** (`maze`) — theo dõi chỉ số `Food Reached` leo tới 100% trong khi `Active Veins` tụt xuống; thử đổi `Flow Nonlinearity γ` và `Tube Mortality μ` để xem mạng lưới cắt tỉa quá tay hay sụp đổ. Sau đó mở **Chemotaxis & Aversion** (`chemotaxis`) để ngắm đàn đại lý uốn lượn né bức tường muối ở giữa.

---

## 2. Cánh bướm trong không gian pha

Một điểm trôi trong không gian ba chiều theo ba phương trình tưởng chừng đơn giản: `dx/dt = σ(y−x)`, `dy/dt = x(ρ−z)−y`, `dz/dt = xy−βz`. Ở `ρ = 28`, nó không chịu đứng yên ở một điểm cân bằng mà cứ lượn quanh một cánh như cánh bướm, xoắn ốc bung rộng ra rìa rồi bất chợt nhảy sang cánh còn lại. Tập hút Lorenz là một mặt mỏng vô hạn diện tích gấp khúc trong 3D — không bao giờ tự cắt chính mình.

Điều kỳ lạ là thể tích pha vẫn co lại mỗi giây, nhưng hai điểm gần nhau lại bị kéo giãn tách xa theo hàm mũ với số mũ Lyapunov `λ > 0`. Chỉ một sai lệch bé xíu lúc đầu là đủ để hai vận mệnh thành người xa lạ trong vài giây. Bộ tích phân RK4 ở đây mang theo cả vectơ tiếp tuyến qua ma trận Jacobian giải tích để đo trực tiếp `λ` ngay lúc chạy.

**Mở preset:** **Lorenz Butterfly** (`lorenz_classic`) — để ý `Lyapunov λ` luôn dương và `Divergence` âm; tắt `Auto Rotate`, kéo góc nhìn sang ngang để thấy mặt gấp không hề cắt nhau. Thử hạ `ρ` về gần 10 để xem hỗn loạn thu về một điểm đứng yên.

---

## 3. Lời hứa bị lãng quên của Fermi, Pasta, Ulam và Tsingou

Năm 1953, nhóm Fermi gảy nhẹ mode hình sin cơ bản của một chuỗi 128 quả nặng gắn lò xo hai đầu cố định, tưởng rằng năng lượng sẽ loang dần ra mọi mode dao động riêng để đạt cân bằng nhiệt. Nhưng với phi tuyến bậc hai `α`, năng lượng chảy sang các hài bậc cao rồi đột ngột quay ngược trở lại gần như nguyên vẹn về mode ban đầu — đó là sự tái hồi kỳ dị của Fermi (`Recurrence` chạm lại gần 1.0).

Không có phi tuyến, hình sin cứ thế đung đưa mãi mãi; phi tuyến yếu cho các mode trò chuyện với nhau mà chưa xóa sạch ký ức tập thể. Khi tăng biên độ hoặc bật phi tuyến bậc bốn `β`, tốc độ chia sẻ năng lượng và độ hỗn loạn thay đổi rõ rệt. Bộ tích phân Velocity Verlet giữ tổng năng lượng ổn định trong vài phần trăm, đảm bảo cú trở về là vật lý thật chứ không phải may mắn số học.

**Mở preset:** **Fermi Recurrence** (`recurrence`) — nhìn chỉ số `Recurrence` rơi từ 1.0 rồi bò ngược lên, đồng thời chuyển `View Mode` giữa `displacement`, `velocity` và `energy` để thấy năng lượng rời đi rồi trở lại. So sánh với **Beta FPU** (`beta_chain`) (`β = 0.3, α = 0`) để cảm nhận nhịp trộn khác biệt của lò xo bậc bốn.

---

## 4. Bước đi lượng tử không giống kẻ say

Một hạt lượng tử xuất phát tại vị trí 128 trên chuỗi 256 điểm với đồng xu hai mặt `(|L⟩ + i|R⟩)/√2`. Mỗi nhịp, phép quay đồng xu 2×2 `C(θ)` trộn hai biên độ trái–phải, rồi toán tử dịch chuyển `S` bước cả hai nhánh sang hai bên. Vì biên độ giao thoa đồng pha, hạt không lê bước chậm chạp theo `√t` như một kẻ say đi ngẫu nhiên — hai mặt sóng sắc nét lao ra biên với vận tốc không đổi (`σ ~ t`), để lại những gợn giao thoa nhấp nhô ở giữa.

Khi `decoherence = 0`, tiến hóa hoàn toàn unita và `Norm` giữ đúng bằng 1. Chỉ cần thêm những cú đá pha ngẫu nhiên nhỏ liên tiếp lên từng vị trí, giao thoa tan vỡ và chuyển động lập tức quay về dáng chuông khuếch tán quen thuộc của vật lý cổ điển.

**Mở preset:** **Hadamard Ballistic** (`hadamard_ballistic`) — kiểm tra `Spread (σ)` tăng tuyến tính theo `Steps` cùng hai đỉnh biên nhô cao; chuyển `View Mode` sang `phase` để thấy các dải pha xen kẽ. Sau đó mở **Dephased / Classical-like** (`decoherent`) với `decoherence = 0.12` và xem tốc độ loang tụt từ bậc một xuống `√t`.

---

## 5. Trận chiến của 9.216 la bàn tí hon

Trên mặt phẳng 96×96 nối vòng, 9.216 spin `s_i = ±1` giằng co giữa hai thế lực. Tương tác sắt từ `−J s_i s_j` thưởng cho các spin láng giềng chịu nghe nhau; còn nhiệt độ `T` liên tục xáo trộn bằng luật Metropolis `min(1, exp(−ΔE/T))`. Khi trời lạnh, một miền đồng thuận nuốt chửng cả mạng lưới và độ từ hóa `|m|` áp sát 1. Nhưng hãy hơ nóng dần tới nhiệt độ tới hạn `T_c = 2J / ln(1+√2) ≈ 2.269`: các bức tường miền oằn oại, những hòn đảo mới mọc lên ở mọi kích thước, và `|m|` nhảy múa dữ dội như một chuyển pha bậc hai không có thang độ dài đặc trưng.

Vượt qua `T_c`, hơi nóng thắng thế, các cụm vỡ vụn và từ hóa trung bình biến mất về 0. Cập nhật theo bàn cờ đỏ–đen đảm bảo các spin kề nhau không thiên vị thứ tự cập nhật, giữ đúng cân bằng chi tiết.

**Mở preset:** **Critical (Tc=2.269)** (`critical`) — quan sát `|Magnetization|` dao động quanh mức 0 trong khi `Domain walls` luôn cao; bật `Domain Walls` để thấy biên cụm phân dạng. Thử hạ `temperature` xuống ngay dưới 2.269 và chờ hệ tự phá vỡ đối xứng, chọn một màu áp đảo.

---

## 6. Cơn mưa nấm của lớp chất lỏng nặng

Hãy đặt một lớp chất lỏng nặng nằm chễm chệ trên lớp nhẹ hơn, rồi chỉ gợn mặt tiếp giáp bằng một làn sóng cosin bé xíu. Ban đầu mọi thứ gần như đứng yên, nhưng trọng lực nhanh chóng khuếch đại gợn sóng theo hàm mũ với tốc độ tỉ lệ thuận `g·A` (trong đó `A` là số Atwood đo độ tương phản mật độ). Những ngón tay nặng lao xuống trong khi bong bóng nhẹ phình lên; lực cắt dọc thành ngón cuộn xoáy thành từng cặp mũ xoáy, tạo dáng nấm kinh điển.

Hạ độ nhớt và khuếch tán (`ν`, `κ`) làm các sợi mảnh sắc lẹm hơn và nở thêm xoáy Kelvin–Helmholtz dọc thân nấm; tăng chúng lên thì ma sát xóa nhòa biên giới thành một mớ trộn chậm rãi. Chỉ số `Mixing Fraction` đo chính phần diện tích đã bị hòa trộn.

**Mở preset:** **Single-Mode Mushroom** (`single_mode`) — theo dõi `Mixing Fraction` nhích chậm rồi tăng vọt khi mũ nấm cuộn tròn; đổi `View Mode` từ `density` sang `vorticity` để thấy cặp xoáy ngược chiều dưới mũ. So sánh với **Multi-Mode Fingers** (`multi_mode`) và **Bubble & Spike** (`bubble_spike`) để xem bước sóng nhiễu và số Atwood thay đổi cú lặn ra sao.
