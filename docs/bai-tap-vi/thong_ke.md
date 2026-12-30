# Bài tập: Vật lý Thống kê & Vật liệu (Aether Studio)

Bộ 12 bài tập thực hành chia 3 mức độ, bám sát các mô phỏng thuộc nhóm **Statistical / Patterns** trong Aether. Mỗi bài ghi rõ tên preset, tham số/thanh trượt và các chỉ số cần quan sát trên HUD.

---

## Mức 1 — Khái niệm cơ bản

### Bài 1. Nhiệt độ, từ hóa và điểm tới hạn trong mô hình Ising 2D
**Câu hỏi:** Trong mô hình Ising 2D trên mạng vuông ($J=1, h=0$), khi hạ nhiệt độ từ rất cao xuống thấp, từ hóa tự phát $|M|$ và năng lượng trên mỗi spin thay đổi thế nào? Nhiệt độ tới hạn $T_c$ xấp xỉ bằng bao nhiêu?
**Gợi ý thao tác:** Mở mô phỏng **Ising Model** (`ising`), lần lượt chọn preset **Paramagnet** ($T=4.5$), **Critical Point (Tc=2.269)** ($T=2.269$) và **Ferromagnetic** ($T=1.2, h=0.05$). Đọc `|Magnetization|`, `Energy / spin`, `Domain walls`, `Susceptibility chi`.
**Đáp án:** Ở $T > T_c$ (`paramagnetic`), spin định hướng hỗn loạn, $|M|\approx 0$, $E/\text{spin}\approx 0$. Tại $T_c \approx 2.269\,J/k_B$ (`critical`), `chi` và `Cv` tăng vọt do thăng giáng mạnh, `Domain walls` tạo các cụm sáng–tối đan xen. Khi $T < T_c$ (`ferromagnetic`), tương tác trao đổi thắng entropy nhiệt, spin bão hòa về một pha trật tự ($|M|\to 1$), mật độ vách miền thấp và năng lượng đạt khoảng $-2J$ mỗi spin.

### Bài 2. Mất trật tự vị trí trong vật liệu vô định hình (Lennard-Jones MD)
**Câu hỏi:** Hàm phân bố xuyên tâm $g(r)$ của khí, chất lỏng và tinh thể có khác biệt gì? Vì sao chất lỏng không có trật tự tầm xa?
**Gợi ý thao tác:** Mở **Lennard-Jones Molecular Dynamics** (`molecular_dynamics`), bật `Show g(r)`, lần lượt chạy các preset **Gas** ($\rho=0.08, T=1.8$), **Liquid** ($\rho=0.72, T=0.9$), **Crystal** ($\rho=0.85, T=0.15$). So sánh các đỉnh và đáy của đồ thị $g(r)$.
**Đáp án:** Khí có $g(r)\approx 1$ gần như ngay lập tức (tương quan yếu). Tinh thể có các đỉnh nhọn, tuần hoàn ở khoảng cách xa do mạng tinh thể. Chất lỏng có đỉnh rất cao tại $r\approx 1\sigma$ và đáy sâu tại $r\approx 0.8\sigma$ (lõi đẩy $r^{-12}$), sau đó dao động tắt nhanh ở $r > 3\text{–}4\sigma$: cấu trúc cục bộ ngắn hạn nhưng mất trật tự tầm xa vì các hạt trượt khuếch tán qua nhau.

### Bài 3. Phân bố Maxwell–Boltzmann trong khí cầu cứng 2D
**Câu hỏi:** Trong khí hạt cầu cứng 2D ở cân bằng nhiệt, phân bố tốc độ $f(v)$ phụ thuộc vào nhiệt độ $T$ như thế nào? Tăng nhiệt độ làm thay đổi đỉnh và đuôi phân bố ra sao?
**Gợi ý thao tác:** Mở **Hard-Disk Molecular Dynamics** (`hard_disks`), bật `Show MB Curve`, chạy lần lượt **Cooling** ($T=0.35$), **Gas Equilibrium** ($T=1.0$) và **Heating** ($T=2.8$). Quan sát biểu đồ cột tốc độ so với đường cong lý thuyết $f(v)=\frac{v}{T}e^{-v^2/(2T)}$ ở góc dưới phải.
**Đáp án:** Nhiệt độ đo được $T=\langle v^2\rangle/2$. Khi $T$ tăng, vận tốc trung bình (`Mean Speed`) tăng tỉ lệ $\sqrt{T}$; đỉnh phân bố $v_{\text{đỉnh}}=\sqrt{T}$ dịch sang phải và hạ thấp, trong khi đuôi phân bố kéo dài hơn (nhiều hạt tốc độ cao). Do va chạm đàn hồi liên tục, histogram luôn hội tụ về đường MB 2D (không phải 3D) vì hệ số không gian là $2D$.

### Bài 4. Lan truyền ngưỡng thấm (Percolation)
**Câu hỏi:** Trên mạng vuông 2D, khi tăng mật độ chiếm chỗ $p$ từ 0 lên 1, cụm lớn nhất và xác suất xuất hiện cụm xuyên mạng (spanning cluster) biến đổi thế nào? Ngưỡng thấm $p_c$ là bao nhiêu?
**Gợi ý thao tác:** Mở **Percolation & Clusters** (`percolation`), chế độ `Site`. Chọn **Random Site** / **Near Threshold** ($p=0.5927$) rồi **Spanning Cluster** ($p=0.68$). Quan sát `Largest Cluster`, `Spanning`, `Order Parameter` và màu vàng của cụm xuyên biên.
**Đáp án:** Dưới $p_c \approx 0.5927$ (mạng vuông 2D), các cụm hữu hạn nhỏ rời rạc, `Spanning = 0`. Tại $p_c$, phân bố kích thước cụm có dạng lũy thừa và cụm khổng lồ bắt đầu xuất hiện. Trên $p_c$ (như $p=0.68$), xuất hiện cụm xuyên suốt nối hai biên đối diện (`Spanning = 1`, tô vàng), `Order Parameter` ($S_{\max}/N$) tăng nhanh.

---

## Mức 2 — Vận dụng trên Aether với preset và tham số cụ thể

### Bài 5. Chuyển pha trật tự trong Ising 3D và vai trò số chiều
**Câu hỏi:** So với Ising 2D ($T_c=2.269$), nhiệt độ tới hạn của Ising 3D lệch thế nào khi giữ $J=1$? Preset **Thermal Quench** cho thấy cơ chế tạo vùng đơn miền ra sao?
**Gợi ý thao tác:** Mở **3D Ising Model** (`ising_3d`), chạy **Near Critical Point** ($T=4.5$, mạng $10^3$), **Ferromagnetic Order** ($T=2.0$), **Paramagnetic** ($T=7.0$). Sau đó chạy **Thermal Quench** và quan sát diễn biến của `Magnetization`, `Susceptibility`, `Heat Capacity` khi $T$ tự giảm từ $7.0$ xuống $1.5$.
**Đáp án:** Ở 3D, mỗi spin có 6 lân cận (thay vì 4 ở 2D) nên liên kết bền hơn: $T_c \approx 4.51\,J$. Ở preset `critical` ($T=4.5$), `Susceptibility` và `Heat Capacity` tăng vọt do thăng giáng lớn; ở $T=2.0$, $|M|\approx 1$. Trong `quench`, hệ khởi đầu hỗn loạn ($T=7.0$) rồi nguội dần qua $T_c$, các đô-miền nhỏ hợp nhất (coarsening) thành trật tự ferromagnetic với $|M|$ tăng mạnh.

### Bài 6. Tự tổ chức tới hạn trong mô hình đống cát Abelian
**Câu hỏi:** Tại sao preset **Avalanche** ($z_0 \in \{2,3\}$, ngưỡng 4) tạo ra các sụt lở có kích thước đa thang mà không cần tinh chỉnh nhiệt độ hay trường ngoài? Điều gì xảy ra nếu tăng `Topple Threshold` lên 6?
**Gợi ý thao tác:** Mở **Abelian Sandpile** (`sandpile`), chọn **Avalanche** ($z_0$ gần đầy, `Grains / Frame = 32`, chế độ `Topple Count`). Đọc `Last Avalanche`, `Mean Avalanche`, `Total Topples`, `Lost to Sink`. Sau đó đổi `Topple Threshold` từ 4 lên 6 và reset.
**Đáp án:** Ngưỡng 4 là ngưỡng tới hạn không mất mát cho mạng vuông 4 lân cận ($z-4$ biến mất hoàn toàn). Với nền nhiễu sát ngưỡng, một hạt rơi vào gây chuỗi lật đổ dây chuyền với phân bố lũy thừa (tự tổ chức tới hạn — SOC). Khi nâng ngưỡng lên 6, mỗi lần lật đổ chỉ truyền 1 hạt cho 4 lân cận nên $6-4=2$ hạt bị mất vào `Lost to Sink` mỗi topple, làm hệ tiêu tán mạnh và giảm kích thước sụt lở.

### Bài 7. Chuyển động Brownian, phương trình Langevin và bẫy quang học
**Câu hỏi:** Hệ số khuếch tán $D$ trong mô hình Langevin quá giảm chấn phụ thuộc vào $T$ và lực cản $\gamma$ thế nào? Khi bật bẫy điều hòa ($k>0$), đường $MSD(t)$ thay đổi ra sao?
**Gợi ý thao tác:** Mở **Brownian Motion & Langevin** (`brownian`), chạy **Free Diffusion** ($T=6.0, \gamma=0.6$, đọc `Diffusion D` và `MSD`) rồi **Optical Trap** ($T=4.0, \gamma=0.8, k=3.5$). Theo dõi biểu đồ nhỏ $MSD(t)$ so với đường lý thuyết màu xanh $4Dt$.
**Đáp án:** Trong 2D, $D = k_BT/\gamma$ (ở preset mặc định $D = 6.0/0.6 = 10.0\,\text{px}^2/\text{s}$), và $MSD(t) = 4Dt$ tăng tuyến tính theo thời gian. Khi có bẫy điều hòa ($k>0$), lực hồi phục $-(k/\gamma)x$ kìm hạt quanh tâm nên $MSD(t)$ bão hòa về giá trị dừng tỉ lệ $T/k$ (có thể quan sát `Trap energy` ổn định thay vì tăng mãi).

### Bài 8. Tách pha Cahn–Hilliard và quá trình thô hóa đô-miền
**Câu hỏi:** Vì sao phương trình Cahn–Hilliard bảo toàn `Mean Composition` nhưng vẫn làm giảm `Free Energy`? Khi tăng `Interface kappa`, kích thước đô-miền và `Domain Count` thay đổi thế nào?
**Gợi ý thao tác:** Mở **Cahn-Hilliard Phase Separation** (`cahn_hilliard`), chạy **Spinodal Decomposition** ($\bar{c}=0, \kappa=1.0$), rồi **Coarsening** ($\bar{c}=0, \kappa=2.0, \text{time\_scale}=2.0$). Đọc `Free Energy`, `Interface Length`, `Domain Count`, `Mean Composition`; thử đổi `View` sang `Chemical potential` ($\mu$) để thấy nêm áp suất ổn định ở biên pha.
**Đáp án:** Dòng khuếch tán $\partial_t c = M\nabla^2\mu$ có dạng bảo toàn (tích phân $\nabla^2\mu$ trên biên tuần hoàn bằng 0) nên $\langle c\rangle$ giữ nguyên (kiểm tra bằng cách đổi `Mean composition` lên $0.25$). Ngược lại, năng lượng tự do $F=\int[\frac14(c^2-1)^2 + \frac{\kappa}{2}|\nabla c|^2]\,dA$ giảm đơn điệu do các giọt nhỏ hợp nhất (thô hóa) làm giảm `Interface Length` và `Domain Count`. Tăng $\kappa$ (như preset `coarsening`) phạt gradient mạnh hơn nên độ rộng biên pha rộng hơn và kích thước đô-miền lớn hơn.

---

## Mức 3 — Nâng cao & mở rộng suy luận

### Bài 9. Wolff Cluster so với Metropolis gần điểm tới hạn (Critical Slowing Down)
**Câu hỏi:** Tại $T=T_c=2.269$, vì sao động lực học Metropolis / Checkerboard bị kẹt trong các đô-miền lớn (từ hóa đổi chậm) còn thuật toán Wolff Cluster lại vượt qua được? Xung quanh $T_c$, thuật toán Kawasaki khác gì về bất biến vật lý?
**Gợi ý thao tác:** Trên **Ising Model** (`ising`), so sánh preset **Critical Point (Tc=2.269)** (Checkerboard) với **Wolff Critical** ($T=2.269$, `Dynamics = Wolff`): theo dõi tốc độ hội tụ của `Binder U4`, `Susceptibility chi`, `Acceptance` và sự đảo chiều của `Magnetization`. Sau đó chuyển `Dynamics` sang `Kawasaki` ở preset `critical` hoặc `ferromagnetic`.
**Đáp án:** Gần $T_c$, độ dài tương quan $\xi$ phình to, mỗi bước Metropolis chỉ lật 1 spin nên thời gian tự tương quan tăng mạnh (critical slowing down). Wolff chọn spin mầm rồi kết nạp cụm đồng hướng với xác suất $p_{\text{add}} = 1 - e^{-2J/T}$, lật cả cụm nên vượt rào thế hiệu quả, `Binder U4` và `chi` hội tụ nhanh hơn. Kawasaki chỉ hoán đổi cặp spin $+1 \leftrightarrow -1$ nên bảo toàn tổng từ hóa $\sum s_i$ (phù hợp mô hình hợp kim/dung dịch, không mô phỏng chuyển pha trật tự–hỗn loạn như Glauber/Wolff).

### Bài 10. Thủy tinh spin và vai trò của mất trật tự liên kết (Bond Disorder)
**Câu hỏi:** Khi bật `J Disorder` $\sigma=0.7$ ở nhiệt độ thấp $T=1.2$ (preset **Spin Glass (Random J)**), vì sao `|Magnetization|` thấp và hệ có vô số trạng thái siêu bền thay vì trật tự ferromagnetic sạch? Thử tăng `External Field` $h$ thì sao?
**Gợi ý thao tác:** Trên **Ising Model** (`ising`), chạy **Spin Glass (Random J)** ($T=1.2, \sigma=0.7, \text{Metropolis}$), đọc `|Magnetization|`, `Energy / spin`, `Domain walls`, `Acceptance`. Sau đó tăng dần `External Field` lên $h=0.5$ và $h=1.0$ rồi reset.
**Đáp án:** Với $J_{ij} = J(1+\delta_{ij})$, $\delta_{ij}\in[-\sigma,\sigma]$ ngẫu nhiên từng liên kết, các vòng kín xuất hiện liên kết sắt từ và phản sắt từ mâu thuẫn nhau (frustration). Không tồn tại cấu hình nào thỏa mãn mọi liên kết cùng lúc nên hệ bị đóng băng ở nhiều cực tiểu cục bộ, từ hóa tổng triệt tiêu lẫn nhau (`|M|` nhỏ, vách miền dày đặc). Khi đặt trường ngoài $h>0$ đủ mạnh, năng lượng Zeeman $-h\sum s_i$ phá vỡ đối xứng và kéo các spin thuận theo $h$, làm `|Magnetization|` tăng.

### Bài 11. Mô hình tinh thể nhánh cây (DLA) và bất đẳng hướng bề mặt
**Câu hỏi:** Vì sao tăng `Anisotropy` lên gần 0.9 (preset **Dendrite**) lại tạo ra các nhánh nhọn bốn cánh thay vì cụm tròn đẳng hướng? Hãy so sánh **Dendrite** ($A=0.9, n=4, D=0.15$) với **Sea Ice** ($A=0.15, n=\text{none}, D=0.2$) và **Hoarfrost** ($A=0.3, n=6, D=0.05$).
**Gợi ý thao tác:** Mở **Dendritic Crystal Growth** (`crystal_growth`), lần lượt chạy **Dendrite**, **Sea Ice**, **Hoarfrost**. Đọc `Crystal Fraction`, `Radius`, `Branches / Tips`, `Mean Symmetry`; bật `View = Supercooling` để xem trường nhiệt bị tiêu hao quanh đầu nhánh.
**Đáp án:** Tốc độ kết tinh phụ thuộc trọng số góc $(1-A) + A(\frac{1+\cos n\theta}{2})^3$ và độ siêu lạnh cục bộ $T$. Khi $A$ lớn (`dendrite`), các hướng mạng tinh thể được ưu tiên mạnh (4 trục chính) hút nhiệt nhanh ở mũi nhọn (hiệu ứng đầu nhọn Mullins–Sekerka), tạo nhánh dài và `Branches / Tips` tăng cao trong khi `Mean Symmetry` bảo toàn 4 hoặc 6 trục. Ở `sea_ice`, $A=0.15$ và `symmetry = none` nên mọc gần đẳng hướng, đặc và tròn hơn. Ở `hoarfrost`, khuếch tán $D=0.05$ thấp làm trường nhiệt khuếch tán chậm, hạt kết tinh dày đặc quanh mầm hơn so với khuếch tán nhanh.

### Bài 12. Giả tinh thể (Quasicrystal), đối xứng 5/7/8/10 cánh và nhiễu xạ FFT
**Câu hỏi:** Tinh thể tuần hoàn thông thường chỉ cho phép đối xứng quay bậc 1, 2, 3, 4, 6 (tịnh tiến tinh thể học). Vậy **Five-Fold** và **Ten-Fold** trong Aether tạo ra cấu trúc gì, và vì sao ảnh nhiễu xạ FFT (**Diffraction Peaks**) lại có các điểm sáng sắc nét thay vì tán xạ mờ như chất vô định hình?
**Gợi ý thao tác:** Mở **Quasicrystal & Diffraction** (`quasicrystal`), chạy **Five-Fold** ($n=5$, `Wave Number = 6.0`, chế độ `Real Space`), sau đó **Diffraction Peaks** ($n=5$, chế độ `Diffraction (FFT)`), và thử **Ten-Fold** ($n=10$, `Wave Number = 8.0`, `Amplitude Mod = 0.25`, `Phason Shift = 0.7`). Đọc `Peak Count`, `Contrast`, `Entropy`; kéo thanh `Phason Shift` để quan sát dịch chuyển phason.
**Đáp án:** Cấu trúc được dựng bằng tổng sóng phẳng $\psi(\mathbf{r}) = \sum_{i=1}^{n}\cos(\mathbf{k}_i\cdot\mathbf{r}+\phi_i)$ với $\mathbf{k}_i$ quay đều góc $2\pi/n$. Hàm này là tuần hoàn trong không gian chiều cao hơn nhưng chiếu xuống 2D tạo trật tự tầm xa không tuần hoàn — đối xứng 5 hoặc 10 cánh (giả tinh thể). Biến đổi Fourier rời rạc (FFT) cho chùm đỉnh Bragg sắc nét (`Peak Count` lớn, `Contrast` cao) phân bố theo vòng 5/10 cánh, khác hẳn vòng sáng liên tục của chất lỏng vô định hình. Dịch `Phason` làm thay đổi pha tương đối giữa các sóng thành phần, gây tái sắp xếp cục bộ các nguyên tử mà không phá vỡ đối xứng quay tầm xa (phason phát triển các mảng lật cục bộ).
