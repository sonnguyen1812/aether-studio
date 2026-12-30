# Cơ học & Kết cấu — Thực hành trong Aether

> Phòng thí nghiệm từng bước cho 17 mô phỏng cơ học, va chạm, mạng lưới và hệ thích ứng: từ con lắc kép, dầm đàn hồi, vải mềm, vật rắn 3D đến bi-a hỗn loạn, xoáy điểm, mạng Hopfield, neuron Izhikevich, Lenia, Galton và giao thông.

## 1. Giới thiệu & mục tiêu học tập

Chương này gom các mô phỏng thuộc nhóm **Cơ học**, **Hỗn loạn**, **Hệ phức hợp**, **Chất lưu**, **Thần kinh**, **Sinh thái**, **Xác suất – Thống kê**, **Hấp dẫn** và **Hoa văn** vào cùng một lộ trình thực hành:

- **Dao động & hỗn loạn:** `double_pendulum`, `pendulum`, `coupled_pendulums`, `magnetic_pendulum`.
- **Kết cấu & va chạm:** `elastic_beam`, `cloth`, `rigid_body`, `billiards`.
- **Quỹ đạo & trường xoáy:** `three_body`, `vortex`.
- **Mạng lưới & sinh học:** `hopfield`, `izhikevich_network`, `fitzhugh_nagumo`, `lotka_volterra`, `lenia`.
- **Thống kê & dòng chảy:** `galton`, `traffic`.

Sau khi hoàn thành, bạn có thể: (1) đọc được cơ chế vật lý đằng sau mỗi hiện tượng; (2) biết đổi preset và tham số nào để bộc lộ độ nhạy điều kiện đầu, cộng hưởng, oằn, đứt vải, đồng bộ neuron hay nghẽn giao thông; (3) phân biệt hệ bảo toàn năng lượng với hệ tắt dần/hỗn loạn; (4) tự đặt câu hỏi và kiểm chứng bằng số liệu đo.

## 2. Chuẩn bị & giao diện tiếng Việt

- Mở Aether — **Vật lý tính toán** trong trình duyệt, chọn ngôn ngữ **VI** ở thanh trên. Phím tắt: `Space` chạy/tạm dừng, `R` đặt lại, `.` tiến một bước, `F` toàn màn hình, `/` lọc mô phỏng, `S` gắn sao yêu thích.
- **Cột trái:** danh sách theo **Lĩnh vực** (Cơ học, Hỗn loạn, Hệ phức hợp, Chất lưu, Thần kinh, Sinh thái, Xác suất – Thống kê, Hấp dẫn, Hoa văn) cùng **Gần đây**, **Yêu thích** và ô tìm kiếm.
- **Cột phải:** **Cấu hình mẫu** (preset), **Tham số** (thanh trượt/nút gạt), **Bảng màu**, **Đo lường** (chỉ số trực tiếp + đồ thị lịch sử), **Hiện tượng & Giải thích** (mô tả cơ chế của từng mô phỏng), **Sổ thí nghiệm** và nhóm **Xuất** (PNG, CSV, JSON trạng thái, Sao chép URL).
- **Tương tác canvas khác nhau tùy mô phỏng:** kéo/nhấp để kích thích con lắc, kéo nút dầm, vẽ sự sống Lenia, rạch vải, đẩy vận tốc góc vật rắn (chuột phải), kích neuron hoặc tạo vùng trơ (chuột phải). Đọc nhanh dòng hướng dẫn trong **Hiện tượng & Giải thích** trước khi tinh chỉnh.
- Lưu ý: `double_pendulum` (nhóm Cơ học, có góc thả `theta1`/`theta2`, Lyapunov) và `pendulum` (nhóm Hỗn loạn, có **Ghost Pendulums**) cùng hiển thị tên "Double Pendulum Chaos" — hãy chọn theo mã ID.

## 3. Các bài hướng dẫn từng bước

### Bài 1 — Con lắc kép: biên hỗn loạn và độ nhạy điều kiện đầu

1. Chọn `double_pendulum`. Giữ preset **Chaotic** (`theta1 = 120°`, `theta2 = 0°`, `damping = 0`), đặt `trail_length = 300`, `time_scale = 1`. Quan sát vệt quỹ đạo và hình chèn không gian pha `(θ1, ω1)` ở góc phải.
2. Lần lượt chọn **Small Oscillation**, **Full Flip**, **Near Separatrix**, **High Energy**. Sau đó tăng `damping` từ `0` lên `0.05` rồi `0.2`: chuyển động tắt dần về vị trí treo thẳng đứng.
3. Nhấp chuột trái vào canvas để cộng `+1,5 rad/s` vào `ω1` và `−1,05 rad/s` vào `ω2` (chuột phải ngược lại) — cú đá tức thời làm đổi hẳn quỹ đạo.
4. Chuyển sang `pendulum` (nhóm Hỗn loạn), chọn **Coupled Pair / Sensitivity**, rồi kéo `sensitivity_ghosts` từ `1` lên `7` (hoặc chọn **Swarm of 5**). Các bóng con lắc lệch nhau ban đầu chỉ `10⁻⁴` nhưng tách nhanh theo thời gian.
5. Chọn `magnetic_pendulum` → **Fractal Basins** (bật sẵn `Show Basins`), rồi kéo thả quả lắc trên canvas. Nó sẽ rơi về một trong ba nam châm; đường biên giữa các lưu vực có cấu trúc phân dạng.
6. **Cơ chế:** `double_pendulum` tích phân phương trình Lagrange bằng RK4 với bước con nhỏ, bảo toàn năng lượng khi `damping = 0`; quỹ đạo bóng lệch `10⁻⁶` cho ước lượng Lyapunov. `magnetic_pendulum` là hệ lực phi tuyến với ba hố thế cạnh tranh, nên vùng thu hút bị chia nhỏ đến mức phân dạng.
7. **Câu hỏi:** Vì sao hai con lắc gần như giống hệt nhau lại tách xa sau vài giây? Vì sao **Small Oscillation** gần điều hòa còn **Near Separatrix** thì hỗn loạn? `damping` lớn làm mất loại thông tin nào?

### Bài 2 — Kết cấu: dầm đàn hồi, vải mềm và vật rắn quay

1. Chọn `elastic_beam` → **Buckling Column** (`stiffness = 2,0`, `compression = 0,35`, `gravity = 0`). Kéo `compression` lên `0,5` rồi hạ về `0,2`; tiếp theo nâng `stiffness` từ `2,0` lên `8,0`. Quan sát màu từng đoạn dầm đổi từ xanh (thẳng) sang cam đỏ (uốn mạnh).
2. Chọn **Driven Oscillator** (`drive_amp = 18`, `drive_freq = 1,2`, `gravity = 200`), đổi `drive_freq` qua `0,6` và `2,5`; thử **Snap Arch** rồi nhấp kéo một nút dầm (bán kính `55 px`) và thả ra để xem dao động tắt dần. Cơ chế: thanh đàn hồi rời rạc (elastica) với năng lượng uốn `½·kb·Σ|dᵢ|²` và ràng buộc không giãn `|pᵢ₊₁ − pᵢ| = L0`.
3. Chọn `cloth` → **Flag in Storm** (`wind = 15`, `turbulence = 1,5`, `tear_strength = 1,6`). Đổi **Pointer Mode** sang **Tear / Cut** để rạch vải, hoặc hạ `Tear Strength` xuống `0,3` để thấy mép vải tự xé lan; thử **Balloon Inflate** (`pressure = 1,6`, vải không ghim) rồi kéo `Pressure` xuống `0,5`. Tăng `Iterations` giúp vải cứng và ổn định hơn.
4. Chọn `rigid_body` → **Dzhanibekov Flip** (`I = [1,0; 2,5; 3,5]`, `ω = [0,25; 3,0; 0,05]`). Quan sát hộp lật `180°` quanh trục quán tính trung gian `I₂`. Chuyển sang **Stable Spin** (quay quanh `I₃`) để thấy chuyển động ổn định; chọn **Precessing Gyro** (`gravity_torque = 1,5`) để thấy tiến động. Kéo chuột phải để đẩy thêm `ω₁, ω₂`; kéo chuột trái để xoay góc nhìn.
5. **Cơ chế:** dầm và vải dùng tích phân Verlet vị trí + chiếu ràng buộc lò xo; vật rắn dùng phương trình Euler 3D + quaternion, bảo toàn động năng quay và mô-men động lượng khi không có cản/mô-men ngoài.
6. **Câu hỏi:** Vì sao cột chỉ oằn khi `compression` vượt một ngưỡng và `stiffness` đủ nhỏ? Tại sao trục quán tính trung gian `I₂` bất ổn định? Điều gì làm vải rách nhanh hơn: gió mạnh, `Tear Strength` thấp hay `Iterations` thấp?

### Bài 3 — Va chạm, quỹ đạo và xoáy

1. Chọn `billiards` → **Circular (Integrable)**: cặp quả bóng gần nhau không tách xa, mặt cắt Poincaré gọn và trơn. Chuyển sang **Sinai Billiard** (và **Stadium (Bunimovich)**): quỹ đạo rối, cặp Lyapunov tách theo hàm mũ, chỉ số Lyapunov dương. Kéo chuột trong bàn để đổi vị trí và hướng bóng; tăng `Obstacle Radius` từ `0,18` lên `0,30`.
2. Chọn `three_body` → **Figure-Eight Choreography**: ba khối lượng chạy chung một quỹ đạo hình số 8. Nhấp một lần vào canvas (truyền thêm `0,35` vận tốc cho vật 0) để phá vỡ quỹ đạo tuần hoàn. Thử **Pythagorean Problem** (khối lượng `3, 4, 5`, vận tốc đầu bằng 0) và **Lagrange Triangle**; theo dõi `Energy` (chuẩn hóa), `Momentum` và `Min Distance`.
3. Chọn `vortex` → **Vortex Dipole** (hai xoáy ngược dấu `±Γ` tiến cùng nhau), rồi **Karman Street** (dãy xoáy xen dấu), **Merger Pair** và **Ring Collapse**. Nhấp trái để thêm xoáy `+Γ`, nhấp phải để thêm `−Γ`, kéo chuột để khuấy. Nếu hai xoáy bắn quá nhanh khi áp sát, tăng `Core Softening` từ `3` lên `8` hoặc giảm `Time Step` từ `0,016` xuống `0,005`.
4. **Cơ chế:** bi-a phản xạ đàn hồi `v' = v − 2(v·n)n` bảo toàn tốc độ; ba vật thể tích phân velocity-Verlet với trọng lực Newton và `softening`; xoáy điểm là hệ Hamiltonian `H = −Σ ΓᵢΓⱼ ln rᵢⱼ` nên năng lượng và tổng lưu số được bảo toàn.
5. **Câu hỏi:** Vì sao bàn tròn không hỗn loạn còn bàn Sinai thì có? Tại sao chỉ một cú nhấp phá vỡ vũ đạo số 8? `Core Softening` ngăn hiện tượng số nào khi hai xoáy lại gần nhau?

### Bài 4 — Mạng lưới, ghi nhớ và nhịp tập thể

1. Chọn `coupled_pendulums` → **Energy Beat** (`count = 24`, `coupling = 0,2`, `damping = 0,01`): nửa chuỗi lệch ban đầu rồi năng lượng chảy qua lại. Giảm `Coupling κ` về `0,05` (truyền chậm), rồi tăng lên `0,8` (truyền nhanh, phân tán mạnh); chọn **Localized Wavepacket** để thấy gói sóng lan dọc chuỗi. Nhấp vào một con lắc để cộng `ω = 2 rad/s`; đặt `damping = 0` để kiểm tra bảo toàn năng lượng.
2. Chọn `hopfield` → **Recall Letter A** (`64` neuron = lưới `8×8`, `3` mẫu, `noise = 0,2`, `temperature = 0,1`): mạng hội tụ về chữ A, chỉ số `Overlap` tiến tới `+1`. Thử **Noisy Recall** (`noise = 0,35`), rồi **Crosstalk** (`8` mẫu, `temperature = 0,4`): quan sát `Overlap` thấp hơn. Tăng `Neurons` từ `64` lên `100` (lưới `10×10`) để tăng dung lượng lưu trữ; nhấp vào một ô để lật trạng thái rồi xem mạng tự sửa.
3. Chọn `izhikevich_network` → **Tonic Spiking**. Tăng `Input Current` từ `5` lên `9` để tăng `Firing Rate`; giảm `Noise` về `0,2` và tăng `Synaptic Coupling` từ `0,5` lên `1,2` để thấy `Sync Index` tăng (đồng bộ). Thử `Excitatory Ratio` `0,55` rồi `0,95`, và nhấp vào một cột neuron để kích nó phát xung (`v = 30`).
4. **Cơ chế:** chuỗi con lắc là mạng lò xo lân cận với mode chuẩn; Hopfield dùng trọng số Hebb `wᵢⱼ = (1/N)Σξᵢξⱼ` và cập nhật bất đồng bộ theo gradient năng lượng, dung lượng xấp xỉ `0,138·N` mẫu; mạng Izhikevich có `v' = 0,04v² + 5v + 140 − u + I`, tế bào hưng phấn/ức chế tác động đối kháng.
5. **Câu hỏi:** Vì sao mạng Hopfield trả lời sai khi lưu quá nhiều mẫu? Tăng `Coupling κ` làm gì cho tốc độ truyền năng lượng? Vì sao tăng coupling kèm giảm nhiễu lại làm mạng neuron đồng bộ?

### Bài 5 — Hệ thích ứng, tự tổ chức và dòng chảy thống kê

1. Chọn `fitzhugh_nagumo` → **Traveling Action Potential**: xung điện lan trên lưới `96×96` tuần hoàn. Chọn **Spiral Wave**, đổi `View Mode` sang **Recovery w** để thấy đuôi trơ; nhấp chuột phải trước đầu sóng để tạo vùng trơ chặn sóng, nhấp trái để kích thích `v = 1,2`. Giảm `Diffusion` từ `0,3` xuống `0,08` để thấy truyền dẫn chậm/ngắt.
2. Chọn `lotka_volterra` → **Classic Cycles** (`α = 1,0`, `β = 0,4`, `γ = 0,5`, `δ = 0,2`): quỹ đạo khép kín trên mặt phẳng pha và hai đường mồi–thú lệch pha. Chọn **Stable Equilibrium** (điểm cân bằng `x* = γ/δ = 2,5`, `y* = α/β = 2,5`), **Damped Spiral** (xoắn vào tâm), **Harvesting** (thu hoạch `0,55` làm mức quân bình giảm). Tăng `Prey Growth α` từ `1,0` lên `1,5` để thấy đỉnh con mồi tăng.
3. Chọn `lenia` → **Orbium** (`μ = 0,10`, `σ = 0,035`, `R = 13`): sinh vật bơi tuần hoàn trên biên torus. Chạm nhẹ `Growth Center μ` lên `0,12` hoặc thu `Growth Width σ` về `0,015` để thấy Orbium tan rã; trả lại `0,10` / `0,035` rồi thử **Glider** (`μ = 0,11`) và **Maze**. Giữ chuột trái để vẽ thêm sự sống, cuộn chuột để đổi bán kính cọ.
4. Chọn `galton` → **Fair Galton** (`10` hàng, `bias = 0,5`): các quả cầu tạo cột hình chuông, đường chuẩn Gauss khớp dần. Chọn **Biased Board** (`bias = 0,68`): đỉnh lệch phải (`Mean Bin ≈ 6,8`) và hẹp lại; **Wide Board** (`16` hàng): chuông rộng hơn theo `√(npq)`; **Gaussian Fit** (`14` hàng). Đổi `Mode` sang **Monte Carlo Pi** rồi nhấp chuột để thả thêm điểm ước lượng `π`, hoặc **2D Random Walk**.
5. Chọn `traffic` → **Free Flow** (`density = 0,06`, `brake_prob = 0,05`), rồi **Critical Density** (`0,32`), **Traffic Jam** (`0,68`): dòng chảy sụp khi mật độ vượt ngưỡng tới hạn. Thử **Autonomous Mix** (`autonomous_fraction = 0,65`) và **Phantom Jam** (một xe tai nạn đứng yên gây dồn ứ lan ngược). Tăng `Brake Prob` và giảm `Speed Limit` để thấy sóng kẹt xe xuất hiện rõ hơn.
6. **Câu hỏi:** Vì sao vùng trơ chặn được sóng xoắn FitzHugh–Nagumo? Chu kỳ Lotka–Volterra phụ thuộc vào tham số nào? Vì sao Lenia cần `μ`, `σ`, `R` phối hợp chứ không chỉ riêng một tham số? Vì sao biến động ngẫu nhiên nhỏ trong giao thông vẫn tạo ra kẹt xe dù đường không có vật cản?

## 4. Mẹo & lỗi thường gặp

- **Tham số nào reset mô phỏng?** Ở `double_pendulum`, đổi `theta1`/`theta2`/`seed` sẽ đặt lại; ở `coupled_pendulums`, đổi `count`, `amplitude`, `initial_mode` sẽ reset; ở `lenia`, đổi `init_mode`/`seed` sẽ gieo lại; ở `cloth`/`elastic_beam`, một số preset dựng lại lưới/nút. Muốn thấy phản hồi tức thì, hãy kéo các tham số liên tục như `damping`, `coupling`, `stiffness`, `wind`, `input_current`, `mu`.
- **Bảo toàn năng lượng:** đặt `damping = 0` (và `gravity_torque = 0` với `rigid_body`) rồi xem `Energy` trong **Đo lường** có ổn định không. Hỗn loạn không có nghĩa là mất năng lượng.
- **Tránh bất ổn số:** với `vortex`, giảm `dt` hoặc tăng `Core Softening`; với `three_body`, hạ `time_scale` khi các vật áp sát; với `elastic_beam`/`cloth`, giảm `time_scale` hoặc tăng `Iterations` khi lưới rung dữ dội.
- **Không thấy chuyển động:** kiểm tra nút **Chạy / Tạm dừng** (`Space`) và `time_scale` có bị kéo về rất nhỏ không.
- **Nhầm chuột trái/phải:** `rigid_body` dùng chuột phải để đẩy `ω` (trái chỉ xoay camera); `fitzhugh_nagumo` chuột phải gây trơ (`w += 1,5`); `vortex` chuột phải thêm xoáy âm; `double_pendulum`/`pendulum` hai nút đá ngược chiều nhau.
- **Hopfield mãi không hội tụ:** nhiệt độ cao (`Crosstalk`, `temperature = 0,4`) làm cập nhật xác suất; hạ `Temperature` về `0,01–0,1` hoặc giảm `Stored Patterns` để thấy rõ hồi tưởng.
- **Lenia tan rã ngay:** đó không phải lỗi — `μ` và `σ` lệch khỏi vùng ổn định của mẫu gieo sẽ làm sinh vật chết; trả preset **Orbium**/`Glider` rồi thay đổi từng bước nhỏ `0,005–0,01`.
- **Đọc trước khi sửa:** bảng **Hiện tượng & Giải thích** ở cột phải nêu đúng phương trình, đơn vị và ý nghĩa tham số; dùng **Sổ thí nghiệm** để lưu ảnh chụp và **Xuất CSV** để phân tích chuỗi đo ngoài trình duyệt.

## 5. Liên kết tài liệu liên quan

- Hướng dẫn sử dụng & giao diện: [huong-dan-vi.md](../huong-dan-vi.md)
- Danh mục vật lý & phân nhóm mô phỏng: [danh-muc-vat-ly-vi.md](../danh-muc-vat-ly-vi.md)
- Bộ thí nghiệm gợi ý: [experiments-vi.md](../experiments-vi.md) · Thuật ngữ: [thuat-ngu-vi.md](../thuat-ngu-vi.md) · Hỏi đáp: [faq-vi.md](../faq-vi.md)
- Tài liệu chi tiết từng mô phỏng trong `docs/sims-vi/`:
  [double_pendulum](../sims-vi/double_pendulum.md) · [pendulum](../sims-vi/pendulum.md) · [coupled_pendulums](../sims-vi/coupled_pendulums.md) · [magnetic_pendulum](../sims-vi/magnetic_pendulum.md) · [elastic_beam](../sims-vi/elastic_beam.md) · [cloth](../sims-vi/cloth.md) · [rigid_body](../sims-vi/rigid_body.md) · [billiards](../sims-vi/billiards.md) · [three_body](../sims-vi/three_body.md) · [vortex](../sims-vi/vortex.md) · [hopfield](../sims-vi/hopfield.md) · [izhikevich_network](../sims-vi/izhikevich_network.md) · [fitzhugh_nagumo](../sims-vi/fitzhugh_nagumo.md) · [lotka_volterra](../sims-vi/lotka_volterra.md) · [lenia](../sims-vi/lenia.md) · [galton](../sims-vi/galton.md) · [traffic](../sims-vi/traffic.md)
