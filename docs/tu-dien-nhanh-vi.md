# Từ điển nhanh thuật ngữ Vật lý Mô phỏng (Aether)

Tra cứu nhanh 30 thuật ngữ cốt lõi dùng xuyên suốt các mô phỏng trong Aether: tên tiếng Anh, cách gọi tiếng Việt thống nhất và định nghĩa một dòng.

## 1. Phương pháp số

- **CFL condition (Điều kiện Courant–Friedrichs–Lewy)**: Giới hạn bước thời gian Δt ≤ C·Δx/c để sóng hoặc dòng đặc trưng không truyền vượt quá một ô lưới mỗi bước.
- **Verlet integration (Tích phân Verlet)**: Sơ đồ tích phân thời gian đối xứng, bảo toàn năng lượng tốt cho hệ hạt (dùng phổ biến trong động lực học phân tử và hệ N vật).
- **RK4 (Runge–Kutta bậc 4)**: Phương pháp tích phân số bậc bốn ước lượng độ dốc tại bốn điểm trung gian trong mỗi bước để đạt sai số cục bộ O(Δt⁵).
- **FDTD (Sai phân hữu hạn miền thời gian)**: Sơ đồ rời rạc hóa không gian và thời gian trên lưới Yee để giải phương trình Maxwell theo bước nhảy cóc.
- **SOR (Lặp quá giãn liên tiếp – Successive Over-Relaxation)**: Phương pháp lặp giải phương trình Poisson ∇²φ = nguồn bằng cách ngoại suy với hệ số ω ∈ (1, 2) để tăng tốc hội tụ.
- **Split-step Fourier (Tách bước Fourier)**: Sơ đồ số tiến hóa phương trình Schrödinger bằng cách luân phiên nhân toán tử động năng trong miền sóng (FFT) và toán tử thế năng trong miền thực.

## 2. Hỗn loạn, vật lý thống kê và bất ổn định

- **Chaos (Hỗn loạn)**: Hành vi của hệ động lực tất định nhạy cảm theo hàm mũ với điều kiện đầu, khiến dự đoán dài hạn trở nên bất khả thi.
- **Lyapunov exponent (Số mũ Lyapunov)**: Đại lượng đo tốc độ phân kỳ theo hàm mũ của các quỹ đạo lân cận; giá trị dương biểu thị hỗn loạn.
- **Attractor (Hấp dẫn)**: Tập trạng thái trong không gian pha mà quỹ đạo hội tụ tới sau thời gian dài; hấp dẫn kỳ lạ (strange attractor) có cấu trúc phân hình và số mũ Lyapunov dương.
- **Metropolis algorithm (Thuật toán Metropolis)**: Thuật toán Markov Chain Monte Carlo chấp nhận hoặc từ chối bước thử theo xác suất min(1, e^{−ΔE/T}) để lấy mẫu phân bố Boltzmann.
- **Ising model (Mô hình Ising)**: Mô hình mạng spin nhị phân ±1 tương tác lân cận mô phỏng chuyển pha trật tự – rối loạn và từ tính.
- **Stochastic resonance (Cộng hưởng ngẫu nhiên)**: Hiện tượng nhiễu nền giúp tín hiệu yếu vượt hàng rào thế trong hệ phi tuyến (như thế hai giếng) và tăng độ nhạy đáp ứng.

## 3. Chất lưu, sóng và bất ổn định giao diện

- **Vorticity (Độ xoáy)**: Trường vectơ curl u đo mức độ xoáy cục bộ của chất lưu, bảo toàn trong dòng 2D không nhớt.
- **Lattice Boltzmann method (Phương pháp Boltzmann mạng)**: Mô phỏng chất lưu rời rạc trên lưới qua hai bước va chạm – truyền của hàm phân bố hạt.
- **Smoothed Particle Hydrodynamics (SPH – Thuỷ động lực học hạt trơn)**: Phương pháp không lưới xấp xỉ trường chất lưu bằng nội suy hạt qua hàm hạt nhân làm trơn.
- **Rayleigh–Bénard instability (Bất ổn định Rayleigh–Bénard)**: Sự hình thành các ô đối lưu khi lớp chất lưu bị đốt nóng từ dưới vượt ngưỡng số Rayleigh tới hạn.
- **Rayleigh–Taylor instability (Bất ổn định Rayleigh–Taylor)**: Sự đảo trộn giao diện khi chất lưu nặng hơn nằm đè lên chất lưu nhẹ hơn trong trường trọng lực.
- **Soliton (Sóng đơn độc)**: Sóng phi tuyến không tán sắc giữ nguyên biên dạng và vận tốc sau khi va chạm đàn hồi với sóng khác.

## 4. Lượng tử, plasma, chuỗi phi tuyến và hoa văn

- **Particle-in-Cell (PIC – Hạt trong ô)**: Phương pháp lai hạt – lưới tính lực trên hạt, chiếu trường lên lưới để giải phương trình Maxwell rồi nội suy ngược về hạt.
- **Quantum walk (Bước đi lượng tử)**: Tương tự lượng tử của bước đi ngẫu nhiên, trong đó toán tử coin quay trạng thái nội tại rồi dịch chuyển có điều kiện trên lưới.
- **Ballistic spreading (Lan toả ballistic)**: Sự lan rộng của gói sóng lượng tử kết hợp với độ rộng tỉ lệ thuận với thời gian t (khác với √t của khuếch tán cổ điển).
- **Decoherence (Mất kết hợp)**: Quá trình mất đồng bộ pha lượng tử do tương tác với môi trường hoặc phép đo, biến lan toả ballistic thành khuếch tán.
- **FPU recurrence (Sự lặp lại Fermi–Pasta–Ulam)**: Hiện tượng năng lượng trong chuỗi lò xo phi tuyến yếu quay trở lại tập trung ở mode ban đầu thay vì cân bằng nhiệt.
- **Turing pattern (Hoa văn Turing)**: Cấu trúc không gian (vân, sọc, đốm) tự phát sinh trong hệ khuếch tán – phản ứng khi chất ức chế khuếch tán nhanh hơn hoạt chất.

## 5. Mạng thích nghi, nấm nhầy và thiên văn

- **PTS (Physarum Transport System – Hệ vận chuyển nấm nhầy)**: Mô hình đa tác nhân của Jones (2010) mô phỏng nấm nhầy *Physarum* bằng ba cảm biến dò vệt và cập nhật pheromone trên lưới.
- **Conductance (Độ dẫn)**: Đại lượng D đo khả năng dẫn lưu lượng Q tỉ lệ với chênh lệch áp suất Δp trong mạng ống thích nghi (ống nhiều lưu lượng nở ra, ít dùng teo đi).
- **Habituation (Quen hoá)**: Sự giảm dần phản ứng của hệ trước kích thích lặp lại không gây hại, có thể phục hồi tự phát khi ngừng kích thích.
- **Anticipation (Dự đoán / đón trước)**: Phản ứng chuẩn bị xảy ra trước một kích thích định kỳ đã được học, ví dụ né sốc khô theo lịch lặp.
- **Kuramoto phase coupling (Ghép pha Kuramoto)**: Mô hình đồng bộ pha giữa các dao động tử liên kết, đo mức đồng bộ toàn cục bằng tham số trật tự r ∈ [0, 1].
- **Kirkwood gaps (Khoảng trống Kirkwood)**: Các dải thưa tiểu hành tinh trong vành đai chính bị dọn bởi cộng hưởng quỹ đạo (như 2:1, 3:2) với Sao Mộc.

> Đối chiếu bảng đầy đủ theo chủ đề tại [thuat-ngu-vi.md](thuat-ngu-vi.md) và bản đồ khái niệm tại [ban-do-khai-niem-vi.md](ban-do-khai-niem-vi.md).
