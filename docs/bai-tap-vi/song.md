# Bài tập: Sóng & Quang học (Aether Studio)

Bộ 12 câu hỏi & bài tập chia 3 mức độ: **Khái niệm** (câu 1–3), **Vận dụng trên Aether** (câu 4–8), **Nâng cao & mở rộng** (câu 9–12). Tất cả preset/tham số dưới đây khớp với mã nguồn trong `crates/aether-core/src/sims/`.

---

## Mức 1 — Khái niệm

### Câu 1. Phương trình sóng và điều kiện biên
Mô phỏng **Wave Interference** (`wave`) giải phương trình `∂²u/∂t² + 2γ ∂u/∂t = c² ∇²u + S(x,y,t)`. Hãy giải thích vai trò của từng số hạng và sự khác biệt giữa hai chế độ biên **Absorbing (Open Sea)** và **Reflective Walls**.
- **Gợi ý thao tác:** Mở `wave`, chọn preset `Double Slit` (biên absorbing) rồi đổi `Boundaries` sang `Reflective Walls` và quan sát vùng rìa bản đồ.
- **Đáp án:** `∂²u/∂t²` là quán tính thời gian; `c²∇²u` lan truyền với tốc độ `c`; `2γ ∂u/∂t` tắt dần theo thời gian (γ = `Damping`); `S` là nguồn. Biên absorbing được cài bằng lớp xốp (sponge) hấp thụ năng lượng ở rìa; biên reflective phản xạ như tường cứng, tạo sóng dội lại và giao thoa với sóng tới.

### Câu 2. Quan hệ tán sắc của sóng mặt biển
Trong **Nonlinear Ocean Waves** (`ocean_wave`), phương trình tán sắc là `ω² = g·k + σ·k³`. Hãy nêu ý nghĩa hai nhánh tần số thấp/cao và chỉ số nào trên bảng đo phản ánh trực tiếp chu kỳ sóng.
- **Gợi ý thao tác:** Mở `ocean_wave`, đọc bảng metrics: `Wave Height`, `Steepness`, `Wave Energy`, `Period`, `Steps`.
- **Đáp án:** Với `k` nhỏ (bước sóng lớn), số hạng `g·k` chiếm ưu thế → sóng trọng lực, `ω ≈ √(g·k)`; với `k` lớn (bước sóng ngắn), `σ·k³` chiếm ưu thế → sóng mao dẫn. Chỉ số `Period` = `2π/ω(k0)` phản ánh trực tiếp chu kỳ; `Steepness` = `h·k` đặc trưng cho độ dốc sóng.

### Câu 3. Nguyên lý Chladni và đường nút
Trong **Chladni Plate Modes** (`chladni`), vì sao hạt cát tụ lại thành các đường/hoa văn? Chỉ số `Nodal Fraction` và `Sand Concentration` cho biết gì?
- **Gợi ý thao tác:** Mở `chladni`, chọn preset `Square Symmetry`, nhấn giữ chuột vào bản để khuấy cát rồi thả ra và chờ cát lắng.
- **Đáp án:** Mode dao động của bản là `ψ = sin(mπx)sin(nπy)` (chữ nhật) hoặc `J_m(kr)cos(mθ)` (tròn). Trên đường nút biên độ bằng 0 nên cát không bị hất; cơ chế mô phỏng cho hạt trôi ngược gradient biên độ về đúng các đường nút. `Nodal Fraction` là % diện tích bản gần nút, `Sand Concentration` là % hạt cát nằm sát đường nút (càng gần 100% càng lắng tốt).

---

## Mức 2 — Vận dụng trên Aether

### Câu 4. Bước sóng hiệu dụng trong `wave`
Dùng preset `Double Slit` của `wave`. Đọc chỉ số `Wavelength` với `Wave Speed c = 150 cell/s`, `Source Freq f = 1.4 Hz`. Nếu kéo `Source Freq` lên `2.8 Hz` thì bước sóng đổi thế nào? Hãy dự đoán xu hướng và kiểm chứng.
- **Gợi ý thao tác:** `wave` → `Scenario: Double Slit` → ghi lại `Wavelength` → tăng `Source Freq` lên 2.8 Hz, quan sát bảng metrics.
- **Quan sát kỳ vọng:** Ban đầu `λ = c/f = 150/1.4 ≈ 107.1 cell`; khi `f = 2.8 Hz` thì `λ ≈ 53.6 cell` (giảm một nửa). Khoảng cách giữa các vân giao thoa trên màn phía sau khe cũng thu hẹp tương ứng.
- **Đáp án:** Với sóng tuyến tính không tán sắc, `λ = c/f`; tăng tần số gấp đôi làm bước sóng giảm nửa, số vân giao thoa dày hơn.

### Câu 5. Cộng hưởng và mode dừng
Trên `wave`, chọn preset `Standing Modes` (`c = 175`, `γ = 0.02`, biên reflective). So sánh với `Ripple Tank` (`c = 135`, `γ = 0.08`, biên reflective). Vì sao `Standing Modes` gần như không tắt?
- **Gợi ý thao tác:** Lần lượt chọn `Standing Modes` và `Ripple Tank`, theo dõi `Wave Energy` và `Peak |u|` sau vài giây.
- **Quan sát kỳ vọng:** `Standing Modes` có damping rất nhỏ (`0.02`) và nguồn tắt (`Manual Only`), nhưng có biên phản xạ nên năng lượng gần như giữ nguyên, sóng dội tới dội lui thành hình ảnh sóng dừng. `Ripple Tank` có damping `0.08` (lớn hơn 4 lần) nên biên độ giảm nhanh hơn.
- **Đáp án:** Biên reflective giữ năng lượng; damping nhỏ → thời gian tắt `τ ∝ 1/γ` dài. Kiểu dừng xuất hiện khi kích thước khoang phù hợp điều kiện `L = nλ/2`.

### Câu 6. Phản xạ góc và giao thoa
Chạy preset `Corner Reflection` của `wave` (`c = 160`, `damping = 0.04`, biên reflective) và quan sát xung lan tới hai tường rồi dội lại.
- **Gợi ý thao tác:** `wave` → `Scenario: Corner Reflection`; theo dõi vùng góc trên-trái; bật/tắt `Time Scale` để xem chậm.
- **Quan sát kỳ vọng:** Xung ban đầu phát tại khoảng (0.22W, 0.28H), lan đi rồi phản xạ ở hai cạnh, xung phản xạ gặp xung tới tạo giao thoa.
- **Đáp án:** Biên reflective hành xử như gương: góc tới = góc phản xạ; sóng phản xạ kết hợp với sóng tới tạo vân giao thoa và có thể tạo vùng tăng cường/triệt tiêu cục bộ.

### Câu 7. Khúc xạ và phản xạ toàn phần
Trong **1D Maxwell EM Waves** (`em_wave`), chạy preset `Dielectric Slab` (`n = 2.0`, `slab_width = 60`, nguồn `Gaussian Pulse`) rồi so với `Impedance Mismatch` (`n = 3.5`, `slab_width = 30`). Chỉ số `Reflection` và `Transmission` thay đổi ra sao? Và trong **Ray Optics Lab** (`rayoptics`), preset `TIR` minh hoạ hiện tượng gì?
- **Gợi ý thao tác:** `em_wave` → chọn `Dielectric Slab` → đọc `Reflection`, `Transmission`, `Total Energy`; đổi sang `Impedance Mismatch` → đọc lại. Mở `rayoptics` → `TIR`.
- **Quan sát kỳ vọng:** `Dielectric Slab` có phản xạ yếu hơn; `Impedance Mismatch` với `n = 3.5` (sai khớp trở kháng mạnh hơn) cho `Reflection` lớn hơn rõ rệt. Trong `rayoptics` preset `TIR` với chiết suất `n = 1.50`, tia tới xiên trong môi trường chiết quang hơn bị phản xạ toàn phần khi `sinθ > 1/n` (góc tới hạn ≈ 41.8°).
- **Đáp án:** Hệ số phản xạ tại mặt phân cách tăng khi chênh lệch chiết suất `n` tăng (theo Fresnel). Phản xạ toàn phần xảy ra khi ánh sáng đi từ môi trường chiết suất cao sang thấp với góc tới vượt góc tới hạn.

### Câu 8. Nhiễu xạ Fraunhofer vs Fresnel
Trong **Fourier Optics & Diffraction** (`fourier_optics`), chọn preset `Single Slit` (Fraunhofer, `slit_width = 0.25`), ghi `Central Width` và `First Minimum`. Đổi `slit_width` lên `0.5` thì hiện tượng gì xảy ra? Chuyển preset `Double Slit` (mặc định chạy `mode = fresnel`, `wavelength = 1.5`, `slit_separation = 0.45`, `propagate_z = 30`) và so sánh.
- **Gợi ý thao tác:** `fourier_optics` → `Scenario: Single Slit` → đọc `Central Width`, `First Minimum`, `Fringe Count`, `Peak Intensity` → tăng `Slit Width` → đọc lại. Sau đó đổi sang `Double Slit`.
- **Quan sát kỳ vọng:** Tăng `Slit Width` làm vùng sáng trung tâm hẹp lại và vân nhiễu xạ dày hơn (theo tỉ lệ nghịch `∝ λ/a`). Chuyển sang `Double Slit` cho ảnh giao thoa Fresnel (truyền trường gần `z = 30`) với các vân và `Fringe Count` khác hẳn Fraunhofer.
- **Đáp án:** Khẩu độ càng hẹp → nhiễu xạ càng loang rộng; Fraunhofer là giới hạn trường xa (`I = |FFT(aperture)|²`), Fresnel thêm pha bậc hai `exp(-iπλz(fx²+fy²))` rồi biến đổi ngược.

---

## Mức 3 — Nâng cao & mở rộng

### Câu 9. Soliton KdV va chạm đàn hồi
Trong **KdV Solitons** (`soliton`), chạy preset `Two-Soliton Collision` (`amplitude1 = 1.4`, `amplitude2 = 0.7`, `dispersion = 1.0`, `nonlinearity = 1.0`). Theo dõi đồ thị không gian-thời gian. Vì sao soliton cao hơn chạy nhanh hơn và sau va chạm chúng giữ nguyên dạng?
- **Gợi ý thao tác:** `soliton` → `Scenario: Two-Soliton Collision`; đọc `Max Amplitude`, `Peaks`, `L2 Norm`, `Mass` trước/sau va chạm; có thể tăng `Damping` > 0 để thấy biên độ suy giảm.
- **Quan sát kỳ vọng:** Soliton lớn bắt kịp soliton nhỏ; khi gặp nhau chúng chồng chập rồi tách ra với biên độ và tốc độ như cũ, chỉ lệch pha nhẹ. `Mass` và `L2 Norm` bảo toàn khi `damping = 0`.
- **Đáp án:** KdV cân bằng giữa phi tuyến `6nl·u u_x` và tán sắc `disp·u_xxx`; nghiệm `sech²` có tốc độ tỉ lệ biên độ. Va chạm là tán xạ đàn hồi thuần túy: chỉ trao đổi pha, không mất năng lượng.

### Câu 10. Kink, phản-kink và breather Sine-Gordon
Trong **Sine-Gordon Solitons** (`sine_gordon`), so sánh preset `Kink-Antikink Collision` (`initial_velocity = 0.4`), `Kink-Kink Collision` (`0.45`) và `Breather Oscillation` (`0.0`). Vì sao kink–antikink hút/hủ và kink–kink đẩy nhau?
- **Gợi ý thao tác:** `sine_gordon` → lần lượt chọn 3 preset; đọc `Kink Count`, `Soliton Energy`, `Max Amplitude`, `Speed`.
- **Quan sát kỳ vọng:** Kink–antikink tiến lại, tương tác rồi có thể tái tạo cặp hoặc triệt tiêu tùy vận tốc; kink–kink gặp nhau thì nảy ra xa bảo toàn hình dạng; breather có `initial_velocity = 0` dao động tại chỗ với biên độ bóng/vùng kẹp nhau.
- **Đáp án:** Kink (`+4 arctan`) mang điện tích tôpô +1, antikink (-1): tổng bằng 0 nên chúng hút. Kink–kink cùng dấu đẩy nhau. Breather là trạng thái liên kết kink–antikink dao động mà không phân rã.

### Câu 11. Sóng P, S và khuếch đại trong bồn địa
Trong **2D Seismic Elastic Waves** (`seismic`), chạy preset `Earthquake Point Source` (`vp = 140`, `vs = 80`, `damping = 0.08`) rồi `Layered Crust` (`layer_contrast = 1.7`, `layer_depth = 0.45`) và `Basin Amplification` (`vp = 150`, `vs = 86`, `layer_depth = 0.6`). Đọc `P Front Radius` và `S Front Radius`. Vì sao hai mặt trận tách nhau? Điều gì xảy ra ở bồn địa?
- **Gợi ý thao tác:** `seismic` → chọn từng preset; ghi `P Front Radius`, `S Front Radius`, `Layers`, `Energy` sau cùng thời điểm.
- **Quan sát kỳ vọng:** `P Front Radius` luôn lớn hơn `S Front Radius` (tỉ lệ `vp/vs ≈ 1.75`). Ở `Layered Crust` xuất hiện sóng phản xạ tại mặt phân cách độ sâu `0.45H` (Layers = 2). Ở `Basin Amplification` vùng bồn địa có tốc độ thấp hơn (`0.42×`) nên sóng bị dồn năng lượng, biên độ (màu sáng) tăng mạnh bên trong bồn (Layers = 2).
- **Đáp án:** Sóng dọc P nhanh hơn sóng ngang S nên mặt trận tách nhau theo thời gian; đây là cơ sở định vị chấn tâm. Bồn địa mềm hơn (mô đun đàn hồi thấp) hấp dẫn/giữ sóng lâu và khuếch đại biên độ — lý do địa chấn nguy hiểm hơn trên nền đất yếu.

### Câu 12. Thấu kính mỏng, tán sắc lăng kính và gương cầu
Trong **Ray Optics Lab** (`rayoptics`), hãy dùng preset `Convex Lens Focus` (`lens_focal = 0.22`), `Prism Rainbow Dispersion` (`dispersion = 0.04`) và `Concave Mirror` (`mirror_curvature = 0.32`). Giải thích ý nghĩa các chỉ số `Focal Estimate` và `Dispersion Angle`; dự đoán khi tăng `Dispersion` lên `0.12`.
- **Gợi ý thao tác:** `rayoptics` → chọn từng preset; kéo điểm nguồn hoặc thấu kính trên màn hình; đọc `Rays Traced`, `Max Bounces`, `Focal Estimate`, `Dispersion Angle`.
- **Quan sát kỳ vọng:** `Convex Lens Focus` cho chùm tia song song hội tụ tại tiêu điểm cách thấu kính `f = 0.22 u` (`1/f = 1/do + 1/di`); `Concave Mirror` hội tụ tia phản xạ về tiêu điểm `f = 0.32 u` khi `mirror_curvature = 0.32`. Ở `Prism Rainbow Dispersion`, chiết suất phụ thuộc bước sóng `n(λ) = 1.52 + dispersion·(λ-0.5)·4`; tăng `Dispersion` từ 0.04 lên 0.12 làm `Dispersion Angle` tăng khoảng gấp 3 lần và dải màu tách rộng hơn.
- **Đáp án:** `Focal Estimate` là tiêu cự đang dùng (đọc trực tiếp từ tham số `lens_focal`/`mirror_curvature`); `Dispersion Angle` là độ chênh góc lệch giữa các tia màu qua lăng kính, tỉ lệ với `Dispersion` — minh hoạ tán sắc ánh sáng trắng.

### Gợi ý tự kiểm tra nhanh
1. Đổi `c` hoặc `f` trong `wave` → bảng `Wavelength` phải khớp `c/f`.
2. Với `ocean_wave`, đổi `capillary` lớn → chu kỳ `Period` thay đổi rõ ở bước sóng ngắn (`wavelength ≈ 5 m`).
3. Với `fourier_optics`, giảm `wavelength` → `First Minimum` phải co lại; mở `log_gain` để nhìn vân phụ yếu.
