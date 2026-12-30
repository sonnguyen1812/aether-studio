# Hỗn loạn & Hấp dẫn lạ — Hướng dẫn thực hành

## 1. Giới thiệu & mục tiêu học tập

Hỗn loạn tất định (*deterministic chaos*) là hiện tượng một hệ hoàn toàn xác định bằng phương trình toán học nhưng lại rất khó dự báo lâu dài, bởi hai quỹ đạo gần nhau ban đầu sẽ tách xa theo cấp số nhân. Trong không gian pha, quỹ đạo bị **kéo giãn** theo hướng bất ổn định rồi **gập lại** (*stretch-and-fold*) để nằm gọn trong một tập hút có cấu trúc phân dạng — gọi là **hấp dẫn lạ** (*strange attractor*).

Trong Aether, nhóm **Hỗn loạn** gồm năm mô phỏng bao quát cả hệ phương trình vi phân liên tục lẫn ánh xạ rời rạc:

| ID mô phỏng | Nhóm | Hệ / đối tượng |
|---|---|---|
| `lorenz` | Hỗn loạn | Bốn hấp dẫn lạ 3D: Lorenz, Rössler, Aizawa, Thomas |
| `chaos_map` | Hỗn loạn | Ánh xạ rời rạc Logistic, Hénon, Standard, Tent (giản đồ phân nhánh, mạng nhện, Lyapunov) |
| `double_pendulum` | Cơ học | Con lắc kép Lagrangian với quỹ đạo bóng và hình chèn không gian pha |
| `rossler_attractor` | Hỗn loạn | Hệ Rössler 3D với dải băng kéo giãn–gập quanh tâm bất ổn |
| `chua_circuit` | Hỗn loạn | Mạch Chua với điốt phi tuyến từng đoạn, hấp dẫn hai cuộn xoáy |

Sau khi hoàn thành hướng dẫn này, bạn sẽ:

- Phân biệt được quỹ đạo tuần hoàn ổn định, phân nhánh nhân đôi chu kỳ và vùng hỗn loạn.
- Biết cách đọc **hấp dẫn lạ** 3D, hiểu vì sao quỹ đạo không tự cắt và vì sao thể tích pha vẫn co lại dù hệ có hỗn loạn.
- Nhận biết ý nghĩa của **số mũ Lyapunov** (`λ > 0` hỗn loạn, `λ < 0` ổn định, `λ ≈ 0` biên chuyển pha) và hiểu giới hạn của từng cách ước lượng trong studio.
- Tự thiết kế thí nghiệm kiểm chứng **độ nhạy điều kiện đầu** và **thay đổi tham số điều khiển**.

## 2. Chuẩn bị & giao diện tiếng Việt

- Mở ứng dụng Aether (bản web chạy WebAssembly) trên trình duyệt có hỗ trợ WebGL/WebGPU; chọn nhóm **Hỗn loạn** trong danh mục mô phỏng (riêng `double_pendulum` nằm ở nhóm **Cơ học**).
- Mỗi mô phỏng có ba vùng chính: **bảng điều khiển bên cạnh** (chọn mô phỏng, **Cấu hình mẫu / Preset**, các thanh trượt tham số, nút chạy–tạm dừng–đặt lại), **khung mô phỏng**, và **dải chỉ số đo lường** đi kèm.
- **Panel Hiện tượng & Giải thích** cung cấp diễn giải hiện tượng đang quan sát, phương trình mô hình, gợi ý thí nghiệm và các hạn chế cần lưu ý. Hãy mở panel này song song khi chạy để đối chiếu hiện tượng thị giác với cơ chế toán học.
- **Quy ước đọc kết quả chung**:
  - **Hấp dẫn lạ 3D**: quỹ đạo không khép kín và không tự giao nhau trong không gian pha 3D. Do hình chiếu lên màn hình 2D không có bộ đệm độ sâu hoàn chỉnh (*z-buffer*), các nhánh khác lớp có thể trông như đang cắt nhau — hãy kéo chuột xoay góc nhìn để kiểm chứng.
  - **Số mũ Lyapunov (`λ`)**: đo tốc độ tách khoảng cách giữa hai quỹ đạo lân cận (`δ(t) ≈ δ₀·e^{λt}`). `λ > 0`: nhạy cảm điều kiện đầu (hỗn loạn); `λ < 0`: co hút về điểm cố định hoặc chu trình tuần hoàn; `λ ≈ 0`: biên phân nhánh hoặc tuần hoàn trung tính.
  - **Lưu ý từng mô phỏng**: `lorenz` tính `Lyapunov λ` bằng phương trình biến phân RK4; `chaos_map` tính `Lyapunov λ` kèm nhãn `Regime` (`Chaotic` / `Period-p`); `double_pendulum` chỉ có `Lyapunov Estimate` dạng EMA thô từ một quỹ đạo bóng; `rossler_attractor` và `chua_circuit` chưa hiển thị `λ` mà đọc qua hình học quỹ đạo và các tọa độ pha.

## 3. Các bài hướng dẫn từng bước

### Bài 1 — Cánh bướm Lorenz và ngưỡng hỗn loạn theo `ρ` (`lorenz`)

**Chọn mô phỏng & preset**: mở `lorenz`, chọn preset `lorenz_classic` (**Cánh bướm Lorenz**: `σ = 10.0`, `ρ = 28.0`, `β ≈ 2.667`, `dt = 0.004`, `trail_length = 2200`). Tắt **Tự động xoay** (`auto_rotate`) nếu muốn cố định góc nhìn, sau đó kéo chuột trái để xoay 3D và cuộn chuột để thu phóng (`zoom` từ `0.3` đến `4.0`).

**Điều chỉnh tham số**: giữ `σ = 10.0`, `β = 2.6667`, `dt = 0.004`. Giảm `ρ` lần lượt xuống `0.5`, `1.0`, `13.0`, `24.0`, rồi tăng lại `28.0`. Sau đó thử preset `lorenz_wide` (**Cánh rộng Lorenz**: `σ = 16.0`, `ρ = 45.92`, `β = 4.0`, `zoom = 0.85`) và các preset `rossler_spiral`, `aizawa_bubble`, `thomas_cyclone` để so sánh dáng hấp dẫn.

**Quan sát hiện tượng**: ở `ρ = 0.5` quỹ đạo co về một điểm gần gốc; quanh `ρ = 13.0`–`24.0` có hai xoắn ốc đối xứng; từ `ρ = 28.0` quỹ đạo chuyển qua lại ngẫu nhiên giữa hai cánh bướm. Vệt đổi màu từ xanh lam tối ở đuôi sang đồng rồi vàng kem ở đầu. Theo dõi các chỉ số `Position`, `Speed |v|`, `Divergence`, `Lyapunov λ` và `Time`.

**Giải thích cơ chế**: `LorenzSim` tích phân đồng thời vị trí `p` và vectơ tiếp tuyến `v` theo RK4 (`4` bước/khung, có `min(trail_length, 600)` bước khởi động khi đặt lại). Mỗi bước lấy `ln|v|` cộng vào tổng để ước lượng `λ`, rồi chuẩn hóa `v` về độ dài 1. Với Lorenz, `Divergence = −(σ + 1 + β) ≈ −13.67` luôn âm (thể tích pha co lại cục bộ), nhưng nhánh bất ổn định vẫn kéo giãn theo hàm mũ nên `λ > 0` (khoảng `0.9` ở tham số cổ điển). Ở hệ Thomas, thanh trượt `sigma` và `rho` không tác dụng vì phương trình chỉ dùng `beta` (`b`).

**Câu hỏi**: Khi `ρ` giảm từ `28.0` xuống `13.0` rồi `0.5`, `Lyapunov λ` đổi dấu ở khoảng nào? Vì sao `Divergence` vẫn âm dù `λ > 0`?

### Bài 2 — Nhân đôi chu kỳ và cửa sổ hỗn loạn (`chaos_map`)

**Chọn mô phỏng & preset**: mở `chaos_map`, chọn preset `logistic_bifurcation` (**Phân nhánh Logistic**: `view = bifurcation`, `r = 3.7`, `x0 = 0.4`, `iterations = 120`, `transient = 200`). Quan sát các chấm đồng xếp thành nhánh từ trái sang phải. Kéo chuột trái ngang trên khung vẽ để quét nhanh `r`, hoặc cuộn chuột để dịch `r` từng nấc `±0.05`.

**Điều chỉnh tham số**: lần lượt chuyển qua các preset `period_doubling` (`view = cobweb`, `r = 3.2`), `cobweb_plot` (`view = cobweb`, `r = 3.8`, `x0 = 0.2`), `chaos_windows` (`view = lyapunov`, `r = 3.9`, `iterations = 240`). Trên ánh xạ Logistic, thử đặt `r` qua các mốc `2.8`, `3.2`, `3.5`, `3.83` và `4.0`. Thử chọn `map = henon` cùng preset `henon_attractor` (`r = 1.4`, `x0 = 0.1`), hoặc `map = standard` / `tent`.

**Quan sát hiện tượng**: ở chế độ **Cobweb**, đường bậc thang màu đồng bước dọc tới đường cong `f(x)` rồi ngang tới đường chéo `y = x`; ở `r = 3.2` nó khép thành chu kỳ 2, sang `r = 3.8` chạy loạn khắp miền. Ở chế độ **Lyapunov**, đường cong đổi màu tại `λ = 0`: phần trên `0` màu đồng (`λ > 0`), phần dưới `0` màu xanh lam (`λ ≤ 0`), thấy rõ các cửa sổ ổn định hẹp như cửa sổ chu kỳ 3 quanh `r ≈ 3.83`. Đọc chỉ số `Lyapunov λ` (chỉ số chính), `Orbit Mean`, `Regime` (`Period-1` tại `r = 2.8`, `Period-2` tại `r = 3.2`, `Chaotic` tại `r = 4.0` với `λ > 0.3` và `Orbit Mean ≈ 0.5`) và `Points Plotted`.

**Giải thích cơ chế**: mô phỏng là ánh xạ rời rạc (không tiến hóa theo thời gian), mọi giá trị được tính lại ngay khi đổi tham số. Hệ bỏ qua `transient` bước quá độ, chạy `iterations` bước, đồng thời theo dõi một quỹ đạo bóng lệch `ε = 1e-7` và tái chuẩn hóa sau mỗi bước để ước lượng `λ`. Ngưỡng `λ > 0.01` được xếp là `Chaotic`; ngược lại hệ dò chu kỳ `p` trên tối đa 64 điểm cuối.

**Câu hỏi**: Vì sao trong vùng hỗn loạn tổng thể (`r > 3.57`) vẫn xuất hiện những khoảng hẹp `λ < 0`? Khi đổi `x0` từ `0.2` sang `0.201` ở `r = 3.8`, sau khoảng bao nhiêu bước thì quỹ đạo Cobweb tách hẳn?

### Bài 3 — Con lắc kép: độ nhạy điều kiện đầu và bảo toàn năng lượng (`double_pendulum`)

**Chọn mô phỏng & preset**: mở `double_pendulum` (nhóm **Cơ học**). Chạy lần lượt preset `periodic_small` (**Dao động nhỏ**: `θ1 ≈ 14.3°`, `θ2 ≈ −5.7°`), rồi `chaotic` (**Hỗn loạn**: `θ1 = 120°`, `θ2 = 0°`), `near_separatrix` (`137.5°`, `−11.5°`), `flip` (`160.4°`, `11.5°`) và `high_energy` (`174.8°`, `2.9°`).

**Điều chỉnh tham số**: giữ `m1 = m2 = 1.0`, `l1 = l2 = 1.0`, `gravity = 9.81`, `damping = 0.0`, `trail_length = 240`, `time_scale = 1.0`. Ở preset `chaotic`, ghi lại vệt xanh của đầu con lắc sau khoảng 10 giây; nhấn nút đặt lại, đổi `theta1` từ `120°` sang `121°` (nếu cần lệch nhỏ hơn, so sánh với quỹ đạo bóng nội bộ lệch `1e-6 rad`) rồi chạy cùng thời gian. Thử nhấn chuột trái/phải vào vùng vẽ để truyền cú đá vận tốc góc (`+1.5 rad/s` vào `ω1` và `−1.05 rad/s` vào `ω2`, chuột phải làm ngược lại). Cuối cùng tăng `damping` lên `0.2` rồi `1.0` trên preset `flip`.

**Quan sát hiện tượng**: đầu con lắc để lại vệt xanh; góc phải màn hình có hình chèn không gian pha `(θ1, ω1)` với dấu thập vàng đánh dấu trạng thái hiện tại. Ở `periodic_small` vệt gọn trong vùng hẹp; ở `chaotic` vệt loang rộng, hai lần chạy lệch `1°` nhanh chóng khác biệt hoàn toàn. Chỉ số `Energy` (chỉ số chính, chuẩn hóa `E/E₀`) giữ gần `1.000` khi `damping = 0` (trôi < `10⁻⁴` sau 100 bước) và giảm dần khi bật `damping`. `Max Angle` vượt `2π` cho biết con lắc đã lật vòng. `Tip Speed` và `Steps` cho biết tốc độ tiếp tuyến tổng và số khung đã chạy.

**Giải thích cơ chế**: hệ tích phân phương trình Lagrange chính xác bằng RK4 với bước con `h ≤ 0.002 s`. `Lyapunov Estimate` được làm trơn theo EMA (`0.995/0.005`) từ độ tách `|θ1 − s_θ1|` của quỹ đạo bóng lệch `10⁻⁶ rad`. Ở góc nhỏ, hệ gần điều hòa; ở năng lượng cao, hai bậc tự do phi tuyến trộn mạnh nên một cú đá nhỏ làm đổi hoàn toàn chuỗi vòng lật.

**Câu hỏi**: Vì sao khi `damping = 0`, `Energy` vẫn giữ `≈ 1.000` dù chuyển động hỗn loạn và khó đoán? Tại sao `seed` không làm đổi quỹ đạo của con lắc kép?

### Bài 4 — Dải băng kéo giãn–gập của hấp dẫn Rössler (`rossler_attractor`)

**Chọn mô phỏng & preset**: mở `rossler_attractor`, chạy preset `classic` (**Classic Rössler**: `a = 0.2`, `b = 0.2`, `c = 5.7`), rồi chuyển sang `period_doubling` (`a = 0.2`, `b = 0.2`, `c = 4.0`), `funnel` (`a = 0.1`, `b = 0.1`, `c = 14.0`), `möbius` (`a = 0.1`, `b = 0.1`, `c = 4.0`) và `sparse` (`a = 0.2`, `b = 0.2`, `c = 6.5`).

**Điều chỉnh tham số**: trên `classic`, thử giảm `c` dần từ `5.7` về `4.0` và `3.5` (bước `0.1`), đồng thời tăng `trail_length` từ `900` lên `2000` rồi giảm về `150` để tách biệt chi tiết tức thời và cấu trúc toàn cục. Nhấn hoặc kéo chuột trên khung vẽ để đẩy trạng thái pha sang vị trí mới và bắt đầu vệt mới từ đó.

**Quan sát hiện tượng**: một dải quỹ đạo cuộn quanh tâm bất ổn trong mặt phẳng `(x, y)`, nở dần ra rồi đột ngột bật lên theo trục `z` và gập trở lại vòng trong. Góc dưới bên phải có khung hình chiếu phẳng `(x, y)` của cùng quỹ đạo. Ở `classic`, `z` (chỉ số chính) nhảy thất thường giữa các đỉnh cao và đáy gần 0; ở `c` thấp hơn, quỹ đạo thu về các vòng tuần hoàn rồi nhân đôi chu kỳ. `Speed` cho biết độ lớn vận tốc pha hiện tại, `Steps` đếm số bước đã chạy.

**Giải thích cơ chế**: phương trình `x' = −y − z`, `y' = x + a·y`, `z' = b + z(x − c)` kết hợp dao động xoắn nở ra (`a > 0`) với phản hồi phi tuyến theo `z` khi `x` vượt ngưỡng `c`. Tích phân RK4 dùng `12` bước con mỗi khung (`h ≤ 0.008`), kẹp tọa độ trong `[−58, 58]` và tự xoay góc nhìn chậm. Lưu ý `seed` không ảnh hưởng quỹ đạo vì trạng thái đầu cố định theo preset.

**Câu hỏi**: Ở `funnel` (`c = 14.0`) so với `möbius` (`a = b = 0.1, c = 4.0`), vì sao dải quỹ đạo phình rộng và gập cao hơn hẳn? Khi đẩy trạng thái pha bằng chuột khỏi `classic`, quỹ đạo quay lại dải băng cũ hay chuyển nhánh khác?

### Bài 5 — Hai cuộn xoáy mạch Chua và biên tuần hoàn–hỗn loạn (`chua_circuit`)

**Chọn mô phỏng & preset**: mở `chua_circuit`, chạy preset `double_scroll` (**Hai cuộn xoáy**: `alpha = 15.6`, `beta = 28.0`, `m0 = −1.143`, `m1 = −0.714`), rồi so sánh với `single_scroll` (`alpha = 10.5`, `beta = 14.87`, `m0 = −1.27`, `m1 = −0.68`), `funnel` (`beta = 36.0`), `chaos_2` (`alpha = 14.0`, `beta = 24.0`, `m0 = −1.2`, `m1 = −0.6`) và `periodic` (`alpha = 12.0`, `beta = 20.0`, `m0 = −1.0`, `m1 = −0.5`).

**Điều chỉnh tham số**: trên `double_scroll`, tăng `trail_length` lên `2000` để thấy trọn hai cuộn, tăng `time_scale` từ `1.0` lên `3.0` rồi hạ về `0.5`. Sau đó kéo `beta` từ `28.0` lên `36.0` theo từng nấc `0.5`, rồi chọn preset `periodic`, chạy vài trăm khung rồi nhấn chuột nhẹ vào màn hình để đẩy trạng thái pha `(x, y, z)`.

**Quan sát hiện tượng**: quỹ đạo 3D tự xoay chậm quanh hai tâm cuộn đối xứng, thỉnh thoảng nhảy đột ngột từ cuộn trái (`x < −1`) sang cuộn phải (`x > 1`). Màu đoạn vệt chuyển theo tốc độ di chuyển (xanh lam → đồng → vàng kem). Góc trên bên phải có khung chiếu phẳng `(x, y)`. Ở `periodic`, quỹ đạo khép kín lặp lại đều; khi đổi `beta` qua thanh trượt, vệt cũ bị xóa và tái dựng từ trạng thái hiện tại. Đọc `x` (chỉ số chính), `y`, `z`, `Speed` và `Steps`.

**Giải thích cơ chế**: hệ mô hình hóa điốt Chua bằng đặc tuyến phi tuyến từng đoạn `f(x) = m1·x + ½(m0 − m1)(|x+1| − |x−1|)`: độ dốc `m1` khi `|x| ≤ 1` và `m0` khi `|x| > 1`. Sự chuyển đổi độ dốc tạo hai vùng bất ổn đối xứng sinh hai cuộn xoáy. Tích phân RK4 với bước con `h ≤ 0.005`, kẹp tọa độ trong `[−20, 20]`; cú nhấn chuột cộng trực tiếp độ lệch pha theo vị trí con trỏ rồi kẹp biên.

**Câu hỏi**: Vì sao ở `periodic`, một cú đẩy chuột nhỏ có thể đưa quỹ đạo thoát khỏi vòng khép kín? Khi tăng `beta` từ `28.0` lên `36.0`, hình dáng hai cuộn thay đổi ra sao và `x` có còn nhảy đối xứng qua hai phía không?

## 4. Mẹo thực hành & lỗi thường gặp

- **Chờ `Lyapunov λ` hội tụ**: ở `lorenz`, sau mỗi lần đặt lại, `λ` bắt đầu từ `0` (không tính 600 bước khởi động) và chỉ ổn định sau hàng nghìn bước. Đừng kết luận hỗn loạn hay tuần hoàn chỉ sau vài khung hình đầu.
- **Tránh tràn số khi đẩy tham số cực đoan**: trên `lorenz`, kết hợp `dt = 0.02` với `rho = 80.0` dễ khiến RK4 tích lũy sai số hoặc chạm ngưỡng `|p|² > 10⁸` và tự đặt lại quỹ đạo. Hãy giảm `dt` (ví dụ `0.001`–`0.004`) khi tăng tham số phi tuyến.
- **Không nhầm `Lyapunov Estimate` của `double_pendulum` với `λ` chính xác**: đó là ước lượng EMA thô từ một quỹ đạo bóng lệch `10⁻⁶ rad` không được chuẩn hóa lại, nên dao động mạnh khi độ tách bão hòa. Ngoài ra `theta1`, `theta2` và `seed` đổi giá trị sẽ gọi đặt lại ngay; `seed` không tác động động lực.
- **Hiểu giới hạn thanh trượt của `rossler_attractor` và `chua_circuit`**: `seed` không ảnh hưởng quỹ đạo (trạng thái đầu cố định theo preset). Ở `rossler_attractor`, preset `funnel` dùng `c = 14.0` vượt trần thanh trượt `12.0` — chỉ cần chạm vào thanh trượt `c` là giá trị bị kẹp về `≤ 12.0`. Ở `chua_circuit`, đổi `alpha`, `beta`, `m0`, `m1` xóa vệt cũ dù trạng thái pha vẫn giữ nguyên.
- **Hiểu miền hiệu dụng của `chaos_map`**: thanh trượt `r` cho phép tới `6.5`, nhưng giá trị thực tính bị kẹp theo từng ánh xạ (Logistic `≤ 4.0`, Hénon `≤ 1.5`, Tent `≤ 2.0`, Standard giữ nguyên `r`). Nếu kéo vượt miền hiệu dụng, chỉ số `r / a / K` hiển thị có thể khác tham số thực dùng để tính. Ngoài ra dò chu kỳ chỉ xét 64 điểm cuối (chu kỳ tối đa 32) nên chu kỳ rất dài có thể bị gán nhầm `Period-1`.
- **Đừng nhầm giao cắt giả tạo trên hình chiếu 2D**: xoay góc nhìn (kéo chuột ở `lorenz`) hoặc tăng `trail_length` để phân biệt các nhánh ở độ sâu khác nhau. Với hệ nhạy cảm mạnh, hãy cố định góc nhìn trước khi so sánh hai lần chạy.

## 5. Liên kết tài liệu liên quan

- [Hấp dẫn lạ (`lorenz`) — chi tiết phương trình, 4 hệ và chỉ số](../sims-vi/lorenz.md)
- [Ánh xạ hỗn loạn & phân nhánh (`chaos_map`) — Logistic, Hénon, Standard, Tent và 3 chế độ vẽ](../sims-vi/chaos_map.md)
- [Con lắc kép hỗn loạn (`double_pendulum`) — phương trình Lagrange, năng lượng và quỹ đạo bóng](../sims-vi/double_pendulum.md)
- [Hệ hút Rössler (`rossler_attractor`) — 5 preset và khung chiếu 3D/2D](../sims-vi/rossler_attractor.md)
- [Mạch Chua (`chua_circuit`) — điốt Chua từng đoạn và hấp dẫn hai cuộn xoáy](../sims-vi/chua_circuit.md)
