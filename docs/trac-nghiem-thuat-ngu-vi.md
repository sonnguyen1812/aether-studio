# Trắc nghiệm thuật ngữ và khái niệm vật lý trong Aether

Bộ 40 câu hỏi trắc nghiệm khái niệm (4 lựa chọn A–D) bám sát nội dung [thuat-ngu-vi.md](thuat-ngu-vi.md) và [simulations.md](simulations.md), bao quát các lĩnh vực mô phỏng trong Aether. Đáp án và giải thích ngắn nằm ở phần cuối tài liệu.

---

## 1. Cơ học và Hỗn loạn

**Câu 1.** Trong một hệ kín không chịu mômen lực ngoại, đại lượng nào được bảo toàn và đặc trưng cho chuyển động quay?
A. Mômen động lượng L = r × p · B. Động năng · C. Hoàn lưu · D. Nhiệt dung

**Câu 2.** Chuỗi Fermi–Pasta–Ulam–Tsingou (FPUT) yếu phi tuyến thể hiện hiện tượng đặc biệt nào thay vì tiến tới cân bằng nhiệt?
A. Phân tách spinodal · B. Sự lặp lại năng lượng (recurrence) về mode chuẩn ban đầu · C. Dao động Bloch · D. Chuyển pha thấm

**Câu 3.** Trong phương trình sine-Gordon, nghiệm kink / phản kink mô tả điều gì?
A. Sóng phi tuyến giữ nguyên dạng khi va chạm · B. Chuyển tiếp tô-pô giữa hai giếng thế · C. Nghiệm tuần hoàn co giãn tại chỗ · D. Giới hạn nhiệt động của chuỗi lò xo

**Câu 4.** Số mũ Lyapunov dương trong con lắc kép hoặc hấp dẫn Lorenz cho biết điều gì?
A. Hệ đang tiến về trạng thái tĩnh · B. Năng lượng toàn phần tăng theo hàm mũ · C. Hai quỹ đạo lân cận phân kỳ theo hàm mũ (nhạy cảm điều kiện đầu) · D. Hệ bảo toàn tính ergodic tuyệt đối

## 2. Sóng và Quang học

**Câu 5.** Trong thí nghiệm khe đôi Young với tốc độ sóng c không đổi, tăng tần số nguồn f làm khoảng cách giữa các vân giao thoa thay đổi thế nào?
A. Tăng tỉ lệ thuận với f · B. Giảm vì bước sóng λ = c/f nhỏ đi · C. Không đổi · D. Chỉ phụ thuộc biên độ nguồn

**Câu 6.** Lớp hấp thụ hoàn hảo (PML) hoặc lớp bọt biển ở biên miền mô phỏng sóng dùng để làm gì?
A. Khuếch đại sóng phản xạ · B. Tiêu tán sóng đi ra để tránh phản xạ giả từ biên · C. Biến sóng chạy thành sóng dừng · D. Tạo hiệu ứng nón Mach

**Câu 7.** Trong FDTD Maxwell, việc đặt điện trường E và từ trường B lệch nửa bước trên lưới Yee có tác dụng gì?
A. Bảo toàn chính xác rô-to rời rạc và tính chất cấu trúc của phương trình Maxwell · B. Tăng tốc độ ánh sáng trong mô phỏng · C. Loại bỏ hoàn toàn mọi sai số tán sắc số · D. Biến trường điện từ thành trường vô hướng

**Câu 8.** Hiện tượng tán sắc ánh sáng khi đi qua lăng kính xảy ra vì lý do gì?
A. Ánh sáng bị hấp thụ chọn lọc theo bước sóng · B. Chiết suất của thuỷ tinh phụ thuộc bước sóng nên các màu lệch góc khác nhau · C. Tốc độ ánh sáng trong chân không thay đổi theo màu · D. Lăng kính chỉ cho tia đơn sắc đi qua

## 3. Lượng tử

**Câu 9.** Trong hiệu ứng xuyên hầm lượng tử, một hạt có năng lượng E < V₀ vẫn truyền qua hàng rào thế vì:
A. Hạt nhận thêm năng lượng từ hàng rào · B. Hàm sóng suy giảm theo hàm mũ trong rào nhưng biên độ truyền qua vẫn khác 0 · C. Phương trình Schrödinger mất tính unita bên trong rào · D. Hạt luôn bị phản xạ hoàn toàn

**Câu 10.** Sơ đồ tách bước Fourier (split-step Fourier) cho phương trình Schrödinger có ưu điểm nổi bật nào?
A. Luôn chính xác tuyệt đối với mọi thế năng · B. Bảo toàn chuẩn ||ψ|| (unitary), vô điều kiện ổn định và chính xác bậc hai nhờ tách toán tử động năng/thế năng · C. Không cần dùng FFT · D. Biến hàm sóng phức thành hàm thực

**Câu 11.** Dao động Bloch của electron trong mạng tinh thể tuần hoàn dưới tác dụng của điện trường không đổi biểu hiện thế nào?
A. Electron trôi thẳng gia tốc không giới hạn · B. Electron dao động tuần hoàn tại chỗ thay vì trôi tự do · C. Electron lập tức thoát khỏi tinh thể · D. Phổ năng lượng liên tục hoàn toàn

**Câu 12.** Bước đi lượng tử rời rạc thời gian (discrete-time quantum walk) khi không có mất kết hợp lan toả với độ rộng tỉ lệ như thế nào so với bước ngẫu nhiên cổ điển?
A. Tỉ lệ t (ballistic), nhanh hơn tỉ lệ √t của bước ngẫu nhiên · B. Tỉ lệ √t, chậm hơn bước cổ điển · C. Tỉ lệ log t · D. Không lan toả

## 4. Chất lỏng và Nhiệt động lực học

**Câu 13.** Trong phương pháp Boltzmann mạng D2Q9, độ nhớt động học ν = (1/ω − 1/2)/3. Khi tăng tham số thư giãn ω (tiến gần 2) thì ν và số Reynolds thay đổi thế nào?
A. ν tăng, Re giảm · B. ν giảm, Re tăng · C. ν không đổi, Re không đổi · D. ν âm, mô phỏng luôn mất ổn định

**Câu 14.** Bất ổn định Kelvin–Helmholtz hình thành do nguyên nhân nào?
A. Chất lưu nặng nằm trên chất lưu nhẹ · B. Chênh lệch vận tốc (cắt) giữa hai lớp chất lưu tạo cuộn xoáy ở giao diện · C. Gradient nhiệt độ dọc theo thành ống kín · D. Giảm áp suất đột ngột trong chất khí lý tưởng

**Câu 15.** Bất ổn định Rayleigh–Taylor xảy ra trong điều kiện nào?
A. Chất lưu nhẹ nằm dưới chất lưu nặng trong trọng trường · B. Chất lưu nặng nằm trên chất lưu nhẹ trong trọng trường · C. Hai chất lưu cùng mật độ chuyển động ngược chiều · D. Chất lưu chảy tầng trong ống tròn

**Câu 16.** Hiệu suất cực đại của một động cơ nhiệt hoạt động giữa hai nguồn nhiệt (hiệu suất Carnot) phụ thuộc vào yếu tố nào?
A. Chất công tác và áp suất trung bình · B. Chỉ phụ thuộc nhiệt độ nguồn nóng và nguồn lạnh: 1 − T_lạnh/T_nóng · C. Thể tích xylanh và số chu trình · D. Độ nhớt của chất công tác

**Câu 17.** Xấp xỉ Boussinesq trong mô phỏng đối lưu nhiệt bỏ qua biến thiên mật độ ở hạng nào?
A. Ở mọi số hạng, kể cả lực nổi · B. Ở mọi số hạng trừ số hạng lực nổi do nhiệt độ gây ra · C. Chỉ ở phương trình liên tục · D. Không bỏ qua bất kỳ số hạng nào

## 5. Điện từ và Plasma

**Câu 18.** Trong plasma từ hoá, tốc độ trôi E×B (v_d = E/B) phụ thuộc vào những đại lượng nào của hạt?
A. Phụ thuộc điện tích q và khối lượng m · B. Không phụ thuộc q/m hay vận tốc ban đầu của hạt · C. Tỉ lệ thuận với năng lượng ban đầu của hạt · D. Chỉ phụ thuộc bán kính cyclotron

**Câu 19.** Bộ tích phân Boris (Boris pusher) được sử dụng trong mô phỏng plasma vì tính chất quan trọng nào?
A. Bảo toàn động năng chính xác khi chỉ có từ trường tĩnh và giữ bán kính hồi cyclotron chính xác · B. Không cần rời rạc hoá thời gian · C. Tự động giải phương trình Poisson · D. Chỉ áp dụng cho hạt không tích điện

**Câu 20.** Độ dài Debye trong plasma đặc trưng cho đại lượng vật lý nào?
A. Bước sóng của sóng hấp dẫn · B. Thang độ dài che chắn điện tích của plasma · C. Bán kính chân trời sự kiện · D. Khoảng cách trung bình giữa các ion âm

**Câu 21.** Trong lưới FDTD 2D, tăng hằng số điện môi tương đối ε_r của vật liệu làm tốc độ pha của sóng điện từ thay đổi thế nào?
A. Tăng theo √ε_r · B. Giảm theo v = c/√ε_r (bước sóng ngắn lại, tia khúc xạ lệch) · C. Không đổi · D. Đổi dấu

## 6. Thống kê và Vật liệu

**Câu 22.** Mô hình Ising 2D trên mạng vuông có nhiệt độ tới hạn T_c ≈ 2.269 J/k_B. Ở nhiệt độ T > T_c, pha cân bằng có đặc điểm gì?
A. Trật tự sắt từ với |m| ≈ 1 · B. Pha thuận từ mất trật tự với từ hoá |m| ≈ 0 · C. Phân tách spinodal hai pha · D. Từ hoá bão hoà không phụ thuộc nhiệt độ

**Câu 23.** Phương trình Cahn–Hilliard mô tả quá trình vật lý nào?
A. Lan truyền sóng đàn hồi · B. Phân tách spinodal và thô hoá vi cấu trúc (coarsening) · C. Hồi cyclotron của electron · D. Dòng chảy thế không xoáy

**Câu 24.** Trong mạng Hopfield, luật học Hebb cập nhật trọng số synapse như thế nào?
A. Giảm trọng số khi hai nơ-ron kích hoạt đồng thời · B. Tăng trọng số khi hai nơ-ron kích hoạt đồng thời · C. Đặt ngẫu nhiên trọng số mỗi bước · D. Chỉ phụ thuộc thời gian chạy

**Câu 25.** Hiện tượng cộng hưởng ngẫu nhiên (stochastic resonance) biểu hiện ở đâu?
A. Nhiễu làm mất hoàn toàn tín hiệu trong thế hai giếng · B. Nhiễu giúp tín hiệu yếu vượt ngưỡng trong thế hai giếng, đạt tỉ số tín hiệu/nhiễu cực đại ở mức nhiễu tối ưu · C. Hệ chỉ khuếch đại tín hiệu khi không có nhiễu · D. Tín hiệu lan toả chậm hơn khi tăng biên độ

## 7. Sinh học và Hệ phức hợp (gồm Physarum)

**Câu 26.** Trong mạng dẫn truyền thích nghi Tero–Nakagaki của nấm nhầy Physarum polycephalum, phương trình dD/dt = Q^γ − μD khiến ống có lưu lượng Q lớn thay đổi thế nào?
A. Teo đi do số hạng −μD chiếm ưu thế · B. Nở ra (tăng độ dẫn D), còn ống ít dùng teo đi · C. Giữ nguyên độ dẫn bất kể lưu lượng · D. Đảo chiều dòng chảy vĩnh viễn

**Câu 27.** Cơ chế stigmergy trong bầy đàn và nấm nhầy là gì?
A. Liên lạc trực tiếp bằng tín hiệu âm thanh · B. Phối hợp gián tiếp qua dấu vết môi trường (như vệt pheromone) do cá thể để lại · C. Phân chia lao động theo kích thước cơ thể · D. Đồng bộ pha hoàn toàn bằng từ trường

**Câu 28.** Hoa văn Turing trong hệ khuếch tán – phản ứng (Gierer–Meinhardt) hình thành khi đáp ứng điều kiện nào?
A. Hai chất có cùng tốc độ khuếch tán · B. Hoạt chất khuếch tán chậm tác dụng ngắn và chất ức chế khuếch tán nhanh lan xa · C. Chỉ có một chất phản ứng không khuếch tán · D. Khuếch tán bằng không hoàn toàn

**Câu 29.** Trong môi trường kích thích FitzHugh–Nagumo, sóng xoắn ốc (spiral wave) tự duy trì quay quanh đâu?
A. Một nguồn kích thích cố định bên ngoài · B. Một tâm xoắn (đầu mút sóng vỡ) nơi thời kỳ trơ ngăn sóng lan ngược · C. Biên hấp thụ của lưới · D. Vùng có nhiệt độ cao nhất

**Câu 30.** Mô hình đàn Boids của Reynolds dựa trên ba lực điều hướng cơ bản nào?
A. Lực hấp dẫn, lực đàn hồi và lực ma sát · B. Tách xa (separation), căn chỉnh (alignment) và gắn kết (cohesion) · C. Lực Lorentz, lực nổi và lực căng bề mặt · D. Hoá hướng động, quang hướng động và địa hướng động

## 8. Thiên văn và Hấp dẫn

**Câu 31.** Tín hiệu chirp của sóng hấp dẫn phát ra từ hai thiên thể đặc xoáy sít vào nhau có đặc điểm gì?
A. Tần số và biên độ giảm dần đều · B. Tần số và biên độ tăng dần theo thời gian cho tới khi sáp nhập · C. Tần số không đổi, chỉ đổi pha · D. Chỉ xuất hiện sau khi hai thiên thể đã sáp nhập

**Câu 32.** Vòng photon (photon ring) quanh lỗ đen là hình ảnh tạo bởi loại ánh sáng nào?
A. Ánh sáng phát ra từ bên trong chân trời sự kiện · B. Ánh sáng từ các quỹ đạo photon gần ổn định bị bẻ cong mạnh quanh lỗ đen · C. Bức xạ nhiệt của vành đai tiểu hành tinh · D. Tia vũ trụ phản xạ từ đĩa bồi tụ

**Câu 33.** Trong bài toán ba vật hạn chế tròn, hai điểm L4 và L5 (nơi cư trú của tiểu hành tinh Trojan) có tính chất gì?
A. Điểm cân bằng bất ổn định nằm trên trục nối hai vật chính · B. Điểm cân bằng tam giác lệch 60°, ổn định (khi tỉ số khối lượng nhỏ) nơi thiên thể dao động libration · C. Chân trời sự kiện của lỗ đen nhị phân · D. Điểm có gia tốc hấp dẫn bằng không tuyệt đối

**Câu 34.** Các khoảng trống Kirkwood trong vành đai tiểu hành tinh hình thành do nguyên nhân nào?
A. Va chạm trực tiếp với Sao Mộc · B. Cộng hưởng quỹ đạo hữu tỉ (như 2:1, 3:1, 3:2) với Sao Mộc gây nhiễu loạn tuần hoàn và dọn sạch tiểu hành tinh · C. Gió mặt trời thổi bay mọi tiểu hành tinh · D. Hiệu ứng thấu kính hấp dẫn của Mặt Trời

**Câu 35.** Sự tiến động bất thường của điểm cận nhật Sao Thuỷ là bằng chứng quan trọng cho lý thuyết nào?
A. Cơ học Newton thuần tuý · B. Thuyết tương đối tổng quát (đóng góp bổ sung ngoài nhiễu loạn Newton của các hành tinh) · C. Phương trình Maxwell · D. Nhiệt động lực học cổ điển

## 9. Phương pháp số và Mô phỏng mở rộng

**Câu 36.** Điều kiện CFL cho lược đồ sai phân hữu hạn tường minh của phương trình sóng 2D yêu cầu gì?
A. c·Δt/Δx > 1 · B. c·Δt/Δx < 1/√2 ≈ 0.707 để lược đồ ổn định và sóng không vượt quá một ô mỗi bước · C. c·Δt/Δx = ∞ · D. Không có giới hạn về bước thời gian

**Câu 37.** Thuật toán Barnes–Hut trong mô phỏng N-body giảm độ phức tạp tính lực từ O(N²) xuống còn bao nhiêu?
A. O(N) · B. O(N log N) nhờ gom cụm khối tâm theo tiêu chí mở w² < θ²r² · C. O(log N) · D. O(2^N)

**Câu 38.** Bộ giải Poisson SOR (successive over-relaxation) tăng tốc hội tụ so với lặp Gauss–Seidel bằng cách nào?
A. Chia nhỏ lưới thành nhiều mảnh song song · B. Dùng hệ số quá giãn ω > 1: φ ← φ + ω(φ_GS − φ) · C. Bỏ qua hoàn toàn số hạng nguồn · D. Chỉ lặp một lần duy nhất

**Câu 39.** Trong mô hình cát Abelian (Abelian sandpile), phân bố kích thước các vụ lật đổ (avalanche) có đặc điểm thống kê gì?
A. Phân bố chuẩn hẹp quanh một kích thước cố định · B. Phân bố luỹ thừa (power-law) không thang đo, biểu hiện tự tổ chức tới hạn (SOC) · C. Phân bố đều trên mọi kích thước · D. Chỉ xảy ra vụ lật đổ đơn hạt

**Câu 40.** Điểm khác biệt cơ bản giữa SPH (thuỷ động lực học hạt trơn) và LBM (Boltzmann mạng) là gì?
A. SPH là phương pháp không lưới dùng nội suy hạt qua hạt nhân làm trơn, còn LBM rời rạc hoá hàm phân bố hạt trên lưới cố định · B. SPH dùng lưới Euler, còn LBM dùng hạt Lagrangian · C. Cả hai đều chỉ dùng cho vật liệu rắn · D. LBM không mô phỏng được chất lỏng nhớt

---

## Đáp án và giải thích ngắn

1. **A** — Mômen động lượng L = r × p bảo toàn khi tổng mômen ngoại bằng không.
2. **B** — Chuỗi FPUT yếu phi tuyến trả năng lượng về mode đầu (recurrence) do phổ gần tuần hoàn.
3. **B** — Kink/phản kink nối hai giếng thế liên tiếp với năng lượng tô-pô hữu hạn.
4. **C** — λ > 0 nghĩa là khoảng cách giữa quỹ đạo lân cận tăng ~e^(λt), dấu hiệu hỗn loạn.
5. **B** — Khoảng vân tỉ lệ bước sóng λ = c/f nên tăng f làm vân sít lại.
6. **B** — PML/sponge hấp thụ sóng đi ra để tránh phản xạ giả ở biên hữu hạn.
7. **A** — Lưới Yee so le bảo toàn chính xác rô-to rời rạc, ngăn nghiệm giả phân kỳ từ.
8. **B** — Chiết suất n(λ) giảm khi bước sóng tăng nên tia tím lệch nhiều hơn tia đỏ.
9. **B** — Trong rào cản ψ ~ e^(−κx) nhưng vẫn khác không nên xác suất truyền qua > 0.
10. **B** — Tách Strang giữa toán tử thế và động năng (FFT) cho sơ đồ unitary, ổn định, chính xác O(Δt²).
11. **B** — Trong dải cho phép, điện trường không đổi làm vận tốc nhóm tuần hoàn (Bloch) với chu kỳ nghịch đảo lực.
12. **A** — Bước đi lượng tử có giao thoa nên độ rộng tăng tuyến tính theo t (ballistic).
13. **B** — ω tăng làm ν = (1/ω − 1/2)/3 giảm, do đó số Reynolds Re tăng.
14. **B** — Shear giữa hai lớp vận tốc khác nhau làm giao diện cuộn thành xoáy Kelvin–Helmholtz.
15. **B** — Chất lưu nặng trên nhẹ trong trọng trường chuyển thành ngón/mushroom bất ổn định.
16. **B** — Hiệu suất Carnot η = 1 − T_lạnh/T_nóng chỉ phụ thuộc nhiệt độ hai nguồn.
17. **B** — Boussinesq giữ ρ = ρ₀ ở mọi số hạng, chỉ giữ biến thiên ρ trong lực nổi.
18. **B** — Trôi E×B có v_d = (E×B)/B² độc lập điện tích và khối lượng hạt.
19. **A** — Bộ đẩy Boris tách cú đá điện và phép quay từ, bảo toàn động năng chính xác với B tĩnh.
20. **B** — Độ dài Debye λ_D là thang khoảng cách mà điện trường bị electron che chắn.
21. **B** — v = c/√ε_r, tăng ε_r làm sóng chậm lại và khúc xạ vào vật liệu có chiết suất cao.
22. **B** — Trên T_c nhiệt chiếm ưu thế, trật tự từ bị phá vỡ và |m| ≈ 0.
23. **B** — Cahn–Hilliard mô tả tách pha và thô hoá miền (Ostwald ripening/coarsening).
24. **B** — Luật Hebb tăng trọng số w_ij tỉ lệ với tích hoạt độ đồng thời ξ_i ξ_j.
25. **B** — Nhiễu tối ưu giúp tín hiệu yếu vượt rào thế, cộng hưởng với tần số tín hiệu.
26. **B** — Lưu lượng lớn củng cố ống (Q^γ), lưu lượng nhỏ bị cắt tỉa (−μD).
27. **B** — Stigmergy là phối hợp gián tiếp qua dấu vết môi trường không cần liên lạc trực tiếp.
28. **B** — Hoạt chất khuếch tán chậm + ức chế khuếch tán nhanh tạo bất ổn định Turing.
29. **B** — Đầu mút sóng vỡ quay quanh tâm, thời kỳ trơ ngăn xung lan ngược nên tạo xoắn ốc.
30. **B** — Boids dùng tách xa, căn chỉnh vận tốc và gắn kết vị trí trong bán kính tầm nhìn.
31. **B** — Quỹ đạo co lại phát sóng hấp dẫn tần số và biên độ tăng dần (chirp).
32. **B** — Photon ring đến từ ánh sáng vòng quanh quỹ đạo photon gần ổn định ở r ≈ 1.5 r_s.
33. **B** — L4/L5 lệch 60° tạo tam giác đều, ổn định khi M_phụ/M_chính < ~0.0385 (Routh).
34. **B** — Cộng hưởng mean-motion với Sao Mộc bơm độ lệch tâm tới mức tiểu hành tinh bị quét khỏi vành đai.
35. **B** — Tiến động 43″/thế kỷ của Sao Thuỷ khớp với hiệu chỉnh tương đối tổng quát.
36. **B** — CFL 2D yêu cầu c·Δt/Δx ≤ 1/√2; Aether chọn mục tiêu an toàn 0.45.
37. **B** — Cây tứ phân gom khối tâm cho lực xấp xỉ O(N log N) khi θ ~ 0.55.
38. **B** — SOR ngoại suy bước Gauss–Seidel với ω ∈ (1, 2) để giảm số vòng lặp.
39. **B** — Sandpile là ví dụ kinh điển của tự tổ chức tới hạn với phân bố avalanche dạng luỹ thừa.
40. **A** — SPH là Lagrangian không lưới với hạt nhân làm trơn; LBM là Euler trên lưới vận tốc rời rạc D2Q9.
