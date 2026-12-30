# Vật lý lượng tử — Bộ bài tập thực hành trên Aether

Bộ bài tập gồm 12 bài chia 3 mức độ, bám sát các mô phỏng `quantum`, `hydrogen`, `bloch`, `gpe`, `spin_wave` và `quasicrystal` của Aether. Mỗi bài nêu rõ preset/tham số thật trong mã nguồn, chỉ số cần đọc trên bảng metrics và giải thích cơ chế vật lý. Lưu ý: `spin_wave` nằm ở mục **Magnetism**, `quasicrystal` ở mục **Patterns**, còn 4 mô phỏng còn lại thuộc mục **Quantum**.

---

## Mức 1 — Khái niệm

### Bài 1.1 — Bảo toàn chuẩn trong tiến hóa Schrödinger
- **Câu hỏi:** Vì sao chỉ số `Norm ⟨ψ|ψ⟩` trong *Quantum Wave Packet* gần như đứng yên ở 1.000000 dù gói sóng tán xạ, giao thoa hay xuyên hầm?
- **Gợi ý thao tác:** Mở `quantum`, chọn preset **Barrier Tunneling**, chạy vài giây, quan sát `Norm ⟨ψ|ψ⟩` cạnh `Transmitted`.
- **Đáp án:** Toán tử tiến hóa trong phương trình $i\hbar\,\partial\psi/\partial t = [-\frac{\hbar^2}{2m}\nabla^2 + V]\psi$ là unita, nên chuẩn $|\psi|^2$ bảo toàn. Mô phỏng dùng split-step Fourier: pha thế năng $e^{-iV\Delta t/\hbar}$ và pha động năng $e^{-i\hbar k^2\Delta t/(2m)}` đều có mô-đun bằng 1, nên chỉ dịch chuyển xác suất giữa các vùng (ví dụ qua `Transmitted`), tổng chuẩn không đổi.

### Bài 1.2 — Số nút và quỹ đạo hydro
- **Câu hỏi:** Vì sao chỉ số `Nodes` của *Hydrogen Atom Orbitals* luôn bằng $n-1$ bất kể $l$, và nút góc nằm ở đâu với orbital 2p ($m=0$) trên mặt cắt XZ?
- **Gợi ý thao tác:** Mở `hydrogen`, lần lượt chọn preset **1s**, **2s**, **2p**, **3d**, **4f**, đọc hàng `Nodes` và `Energy Eₙ`.
- **Đáp án:** Tổng số nút (hướng tâm + góc) của hàm sóng hydro là $n-1$: số nút hướng tâm là $n-l-1$, số nút góc là $l$, cộng lại bằng $n-1$. Với 2p $m=0$, $Y_{10}\propto\cos\theta = z/r$, trên mặt cắt XZ (mặt phẳng $z=0$ nằm ngang giữa ảnh) biên độ triệt tiêu → nút góc là đường ngang qua hạt nhân, hai múi sóng nằm dọc trục đứng (trục $z$).

### Bài 1.3 — Dao động Bloch và thang Wannier–Stark
- **Câu hỏi:** Trong *Bloch Oscillations*, thêm lực không đổi $F$ lên mạng tuần hoàn gây dao động tuần hoàn của tâm gói sóng. Chu kỳ lý thuyết là gì và đổi thế nào khi tăng $F$?
- **Gợi ý thao tác:** Mở `bloch`, so sánh **Bloch Oscillation** ($F=0.35$) với **Wannier-Stark Ladder** ($F=0.8$); để ý `Position` và `Group Velocity`.
- **Đáp án:** Trong xấp xỉ khối, vận tốc nhóm $v_g = \partial E/\partial(\hbar k)$ tuần hoàn theo $\pi/a$, còn lực làm trôi $\hbar k$ tuyến tính theo $t$: $\hbar k(t)=\hbar k_0 - Ft$. Do đó gói sóng dao động với chu kỳ Bloch
  $$T_B = \frac{2\pi}{F}.$$
  Với $F=0.35$ thì $T_B \approx 17.95$; với $F=0.8$ thì $T_B \approx 7.85$ (nhanh hơn ~2.3 lần). Khi $F$ lớn, phổ tách thành thang Wannier–Stark và gói sóng bị giữ cục bộ hơn.

### Bài 1.4 — Vortex và đối xứng quay bậc 5
- **Câu hỏi:** Dấu hiệu nào cho thấy một xoáy lượng tử (vortex) trong *Bose-Einstein Condensate* và vì sao đối xứng bậc 5 của *Quasicrystal* không phải tinh thể thường?
- **Gợi ý thao tác:** Mở `gpe` (preset **Vortex Lattice**), đổi `View Mode` sang `Phase arg(ψ)`; mở `quasicrystal` với preset **Five-Fold**, xem metric `Rotational Order`.
- **Đáp án:** Tại lõi vortex, mật độ $|\psi|^2 \to 0$ còn pha quấn $2\pi q$ quanh lõi (`phase` hiện điểm kỳ dị pha, charge $q=\pm1$). Còn tinh thể tuần hoàn chỉ cho phép đối xứng quay bậc 1, 2, 3, 4, 6 (định lý hạn chế tinh thể học); bậc 5 (hay 7, 8, 10) là **tựa tuần hoàn** — trật tự xa nhưng không tuần hoàn dịch chuyển, nên gọi là quasiperiodic/quasicrystal.

---

## Mức 2 — Vận dụng trên Aether

### Bài 2.1 — Xuyên hầm qua rào đơn
- **Câu hỏi:** Tăng chiều cao rào $V_0$ hoặc bề dày rào ảnh hưởng thế nào đến hệ số truyền qua `Transmitted`?
- **Gợi ý thao tác:** `quantum` → preset **Barrier Tunneling** ($V_0=3.0$, rào rộng $0.5$, $\hbar=0.5$, $m=1.0$, $k_0=3.2$). Chạy đủ lâu để gói sóng tới rào, ghi `Transmitted`; rồi tăng `Barrier Height V₀` lên 6–8 và/hoặc `Barrier Width` lên 0.8, chạy lại cùng thời gian và so sánh.
- **Chỉ số cần đọc:** `Transmitted`, `Energy ⟨H⟩`, `Centroid`.
- **Đáp án:** Trong xấp xỉ WKB, hệ số truyền qua rào cao/rộng $d$ tỉ lệ mũ $T \sim e^{-2\kappa d}$ với $\kappa=\sqrt{2m(V_0-E)}/\hbar$. Tăng $V_0$ làm $\kappa$ lớn → `Transmitted` giảm mạnh; tăng bề dày $d$ cũng giảm theo hàm mũ. Năng lượng $E$ của gói sóng không đổi (vì chỉ pha thế năng thay đổi), chỉ phần xác suất vượt rào thay đổi; phần phản xạ ở lại phía trước rào.

### Bài 2.2 — Cộng hưởng xuyên hầm hai rào
- **Câu hỏi:** Với preset **Resonant Double Barrier** ($V_0=6.0$, hai rào tại $x\approx\pm0.7$, cùng bề dày 0.5), vì sao có thể có `Transmitted` lớn hơn hẳn so với rào đơn cùng chiều cao?
- **Gợi ý thao tác:** `quantum` → **Resonant Double Barrier**, chạy, đọc `Transmitted`; so với **Barrier Tunneling** khi đặt `Barrier Height V₀ = 6.0`. Quét nhẹ `Barrier Height V₀` quanh 4–8 hoặc `Barrier Width` để tìm đỉnh truyền qua.
- **Đáp án:** Giếng lượng tử giữa hai rào có các mức năng lượng gián đoạn. Khi năng lượng gói sóng khớp mức cộng hưởng trong giếng, hai rào trở nên trong suốt (resonant tunneling): sóng phản xạ từ rào sau giao thoa triệt tiêu với sóng phản xạ từ rào trước → $T \to 1$ lý tưởng. Lệch khỏi điều kiện đó (thay $V_0$ hoặc bề dày) sẽ làm `Transmitted` tụt nhanh.

### Bài 2.3 — Orbital hydro: năng lượng, bán kính trung bình và chồng chập
- **Câu hỏi:** Kiểm chứng công thức $E_n=-13.6/n^2$ eV và $\langle r\rangle=\tfrac{1}{2}[3n^2-l(l+1)]a_0$; hiện tượng gì xảy ra khi bật `Hybrid Superposition`?
- **Gợi ý thao tác:** `hydrogen` → đọc metrics cho preset **1s**, **2s**, **3d**, **4f**; sau đó chọn **Hybrid Superposition** (n=2, l=1, m=0, `superposition=true`, zoom 24; đối tác là 2s với hệ số $\pm0.8$ theo `Seed` chẵn/lẻ), bật/tắt `Hybrid Superposition` và đổi `Seed` 1337 ↔ 1338.
- **Chỉ số cần đọc:** `Energy Eₙ`, `Mean Radius ⟨r⟩`, `Max Density |ψ|²`, `Nodes`.
- **Đáp án:** 1s: $-13.6$ eV, $\langle r\rangle=1.5\,a_0$; 2s: $-3.4$ eV, $6\,a_0$; 3d: $-1.511$ eV, $10.5\,a_0$; 4f: $-0.85$ eV, $18\,a_0$. Bật chồng chập trộn 2p với 2s: mật độ mất đối xứng (xuất hiện giao thoa dương/âm, `phase_mix` tô hai màu đỏ/xanh theo dấu biên độ, đường trắng là nút); đổi `Seed` đổi dấu hệ số $\pm0.8$ nên vân sáng/tối đảo chỗ, còn năng lượng vẫn $-3.4$ eV vì hai trạng thái cùng $n=2$ suy biến.

### Bài 2.4 — Ba chế độ dao động Bloch
- **Câu hỏi:** Phân biệt `Bloch Oscillation`, `Band Transport` và `Breathing Packet` qua các chỉ số và hình ảnh kiểu kymograph.
- **Gợi ý thao tác:** `bloch` → lần lượt chạy 3 preset và đọc `Position`, `Group Velocity`, `Energy`, `Norm`; quan sát vùng ảnh thời gian–không gian phía trên đường cong mật độ.
- **Đáp án:** **Bloch Oscillation** ($F=0.35, V_0=2.0, a=8$): tâm gói sóng chạy qua lại tuần hoàn chu kỳ $2\pi/F\approx17.95$, vận tốc nhóm đổi dấu. **Band Transport** ($F=0.15, V_0=0.8, a=12$): lực nhỏ, rào nông → chu kỳ rất dài $T_B\approx41.9$, gói sóng lan gần như hạt tự do trong thời gian chạy. **Breathing Packet** ($F=0$, $V_0=2.5$): không có trôi, gói sóng co giãn tuần hoàn (breather mở rộng rồi tái tụ vì cấu trúc dải của mạng). Ở cả ba, `Norm` và `Energy` giữ nguyên do tiến hóa unita.

### Bài 2.5 — Ngưng tụ Bose–Einstein: mạng xoáy và nhiễu loạn lượng tử
- **Câu hỏi:** Vì sao preset **Vortex Lattice** có `Vortices` ổn định còn **Quantum Turbulence** sinh cặp xoáy liên tục? Điều gì xảy ra khi bật `Dissipation γ`?
- **Gợi ý thao tác:** `gpe` → chạy **Vortex Lattice** ($g=80$, $V_{\text{trap}}=1.0$, $R=5$, `Vortices` khởi tạo 4), đọc `Vortices`, `Energy`, `Peak Density`; rồi chạy **Quantum Turbulence** ($g=120$, $R=5.5$, in 12 xoáy / 6 cặp lưỡng cực). Tăng `Nonlinearity g` 0 → 120 và thử `Dissipation γ = 0.2`. Có thể chuột phải để chèn cặp xoáy đối kháng, kéo chuột trái tạo rào thế Gaussian cao 6.
- **Đáp án:** Phương trình Gross–Pitaevskii $i\partial_t\psi=[-\tfrac12\nabla^2+g|\psi|^2+V]\psi$: với $g>0$ tương tác đẩy (repulsive), xoáy cùng dấu đẩy nhau và xếp thành mạng Abrikosov trong bẫy parabol; khi $g$ rất lớn và chèn nhiều cặp xoáy ngẫu nhiên, dòng pha rối loạn → `Vortices` lớn và biến đổi. `Dissipation γ` nhân $e^{-\gamma\,dt}$ vào mỗi bước thế năng (làm tắt dần năng lượng), khiến hệ trường về trạng thái nền/ít xoáy hơn, `Energy` giảm đơn điệu; $g=0$ thu về Schrödinger tuyến tính (không có lõi xoáy tương tác bền).

### Bài 2.6 — Sóng spin, cộng hưởng sắt từ và hồi phục
- **Câu hỏi:** Với preset **Ferromagnetic Resonance** ($J=0.4$, $B=1.0$, $K=0.1$, $\alpha=0.01$, `Drive Amp` $=0.35$, `Drive Freq` $=1.0$), tại sao biên độ tiến động tăng mạnh? Nếu bật `Damping α = 0.25` và tắt nguồn (`Drive Amp = 0`) thì `Mz magnetization` tiến về đâu?
- **Gợi ý thao tác:** `spin_wave` → **Ferromagnetic Resonance**, đọc `Precession amplitude`, `Mz magnetization`, `Total energy`; đặt `Drive Amp = 0`, chạy với `Damping α = 0.01` rồi `0.25`; thử **Domain Wall** ($J=1.0, B=0.05, K=0.35$) đọc `Domain wall width`; thử `Exchange J = 0, Field B = 1, K = 0, α = 0` để xem tiến động Larmor đều quanh trục $z$.
- **Đáp án:** Phương trình Landau–Lifshitz–Gilbert $\dot s_i=-s_i\times H_{\text{eff}}-\alpha\,s_i\times(s_i\times H_{\text{eff}})$; từ trường hiệu dụng gồm trao đổi $J(s_{i-1}+s_{i+1})$, Zeeman $B\hat z$, dị hướng $K$ và nguồn $h\sin(\omega t)\hat x$. Khi tần số nguồn $\omega\approx$ tần số Larmor/cộng hưởng (~$B$ hiệu dụng), năng lượng bơm vào khớp pha → `Precession amplitude` lớn. Hạng Gilbert $-\alpha s\times(s\times H)$ là mô-men hãm, kéo spin về song song trường hiệu dụng → `Mz` tăng dần tới $+1$ (đã kiểm bằng test: $\alpha=0.25$ cho $M_z>0.999$), `Total energy` giảm tới cực tiểu. Domain wall cân bằng giữa trao đổi ($J$) làm rộng tường và dị hướng ($K$) làm hẹp tường; kéo chuột trục twist spin, thả chuột lật spin góc $\pi$, lăn chuột đổi `Field B` $\pm0.1$.

### Bài 2.7 — Giản đồ nhiễu xạ tinh thể tựa tuần hoàn
- **Câu hỏi:** Vì sao ảnh nhiễu xạ của **Diffraction Peaks** có nhiều đỉnh sắc nét (Peak Count lớn) thay vì chỉ 5 vạch như 5 sóng phẳng?
- **Gợi ý thao tác:** `quasicrystal` → **Five-Fold** ($n=5$, `Wave Number` $k=6$, `Amplitude Mod` $=0$) rồi **Diffraction Peaks** ($n=5$, mode `diffraction`); đổi `Fold (n)` sang 7, 8, 10; kéo `Phason Shift` từ 0 lên ~1.5 rad; đọc `Rotational Order`, `Peak Count`, `Contrast`, `Entropy`.
- **Đáp án:** Hàm sóng $\psi(r)=\frac1n\sum_{i=0}^{n-1}\cos(\mathbf k_i\cdot\mathbf r+\phi_i)$ là tổng $n$ sóng phẳng với $\mathbf k_i$ cách nhau $2\pi/n$. Mỗi cặp sóng phẳng tạo các vectơ tổ hợp $\mathbf q=\mathbf k_i\pm\mathbf k_j$; với $n$ nguyên tố sinh ra đa tập hợp vectơ $\mathbf q$ phân bố dày đặc nhưng sắc nét (mạng Fourier projective), nên FFT $I(q)=\log(1+|\mathrm{FFT}\,\psi|^2)$ có hàng chục đỉnh quanh vòng, giữ nguyên đối xứng quay bậc $n$ (`Rotational Order` hiển thị `n-fold`). `Phason Shift` thêm pha $\phi_i=\phi(1+0.618\,i)$ (tỉ lệ vàng) → biến dạng cấu trúc/tách đỉnh mà không phá đối xứng quay; `Peak Count` và `Contrast`/`Entropy` thay đổi theo.

---

## Mức 3 — Nâng cao và mở rộng suy luận

### Bài 3.1 — Lan truyền gói sóng Gauss: bất định và pha kick
- **Câu hỏi:** Trong *Quantum Wave Packet*, thay đổi $\hbar$, $m$, `Packet Width σ` và `Phase Kick Δk` ảnh hưởng thế nào đến tốc độ loang `Width σ` và `Centroid`? Giải thích bằng cả nguyên lý bất định lẫn công thức tán sắc.
- **Gợi ý thao tác:** `quantum` → **Free Packet** ($\hbar=0.5$, $m=1$, $\sigma=0.7$, $\Delta k=0$). Lần lượt: $\hbar$ 0.5→2.0; $m$ 1.0→4.0; $\sigma$ 0.3→1.5; `Phase Kick Δk` 0→1.0. Chạy cùng thời gian, ghi `Width σ` và `Centroid`, và quan sát `Field View = Real Part Re ψ`.
- **Chỉ số cần đọc:** `Width σ`, `Centroid`, `Energy ⟨H⟩`, `Kinetic E`.
- **Đáp án:** Gói Gauss có $\sigma(t)=\sigma_0\sqrt{1+(\hbar t/(2m\sigma_0^2))^2}$. Tăng $\hbar$ hoặc giảm $m$ làm loang nhanh hơn (động năng $\langle K\rangle=\hbar^2/(8m\sigma_0^2)$ tăng); tăng $\sigma_0$ làm gói rộng ban đầu nhưng loang chậm tương đối. `Phase Kick Δk` nhân thêm $e^{i\Delta k\,x}$ → cấp vận tốc nhóm $v_g=\hbar\Delta k/m$ cho `Centroid` trôi theo $x$ (nếu có rào, tăng động năng và tăng xuyên hầm), đồng thời `Kinetic E` tăng vì phổ dịch $k\to k+\Delta k$.

### Bài 3.2 — Độ lớn xuyên hầm và thang tham số
- **Câu hỏi:** Với cùng rào trong **Barrier Tunneling** ($V_0=3.0$, rộng 0.5), nếu tăng $\hbar$ lên 2.0 và giảm $m$ xuống 0.2 thì xu hướng `Transmitted` và `Kinetic E` ra sao? Vì sao hiệu ứng ngược tự nhiên với việc tăng $V_0$?
- **Gợi ý thao tác:** Đặt `Barrier Height V₀ = 3.0`, `Barrier Width = 0.5`; chạy baseline ($\hbar=0.5, m=1.0$), sau đó thử ($\hbar=2.0, m=1.0$) và ($\hbar=0.5, m=0.2$); ghi `Transmitted`, `Kinetic E`, `Energy ⟨H⟩`.
- **Đáp án:** Bước sóng de Broglie $\lambda = h/p = 2\pi\hbar/p$ dài hơn khi $\hbar$ lớn hoặc $m$ nhỏ; bằng số, $\kappa=\sqrt{2m(V_0-E)}/\hbar$ giảm khi $\hbar$ tăng hoặc $m$ giảm → rào “mỏng” hơn theo đơn vị bước sóng → `Transmitted` tăng. Tuy nhiên `Energy ⟨H⟩` tỉ lệ $\hbar^2/(2m)$ với cùng phổ $k$, nên $\hbar$ tăng làm gói sóng có động năng lớn (dễ vượt rào — gần cổ điển hơn), còn giảm $m$ cùng $\hbar$ cũng tăng động năng. Ngược với tăng $V_0$: khi đó $\kappa$ tăng → `Transmitted` giảm. Đây là đối ngẫu của cùng một tham số $V_0/E$ và độ dày đo bằng $\lambda$.

### Bài 3.3 — Từ Bloch tới chuyển vận dải và cảm biến cục bộ
- **Câu hỏi:** Trong *Bloch Oscillations*, nếu kéo chuột ngang để cấp pha $k_{\text{shift}}=(x/W-0.5)\times6$ cho gói sóng, `Group Velocity` và biên độ dao động `Position` thay đổi thế nào? Liên hệ với khối lượng hiệu dụng $m^*$ và dự đoán điều gì xảy ra khi $F$ rất nhỏ?
- **Gợi ý thao tác:** `bloch` → **Bloch Oscillation**; kéo chuột từ giữa sang gần mép phải/trái khi đang chạy; đọc `Group Velocity`, `Position`, `Energy`; thử thêm **Landau-Zener** ($F=0.6$, $V_0=1.5$, $a=10$).
- **Đáp án:** Kéo chuột nhân thêm $e^{i\,k_{\text{shift}}x}$, đẩy trung tâm gói sóng trong không gian $k$ sang phải/trái → vận tốc nhóm $v_g=\hbar^{-1}\partial E/\partial k$ đổi dấu/độ lớn ngay sau cú kéo, nên lúc đầu `Position` trôi ngược hướng kéo. Biên độ dao động vẫn cỡ vùng Brillouin $\sim a/(2\pi)$ khi lực không quá lớn. Với $F$ rất nhỏ (như Band Transport $F=0.15$), $T_B=2\pi/F$ dài hơn nhiều thời gian mô phỏng nên trông như chuyển vận bình thường; khi $F$ đủ lớn để xuyên dải khe Landau–Zener, gói sóng không còn dao động Bloch thuần mà tách phần phản xạ/truyền qua khe dải như preset **Landau-Zener**. Trong mạng tuần hoàn, khối lượng hiệu dụng $m^* = \hbar^2/(\partial^2 E/\partial k^2)$ có thể âm hoặc đổi dấu gần biên vùng Brillouin — nguồn gốc đảo chiều vận tốc nhóm.

### Bài 3.4 — Vortex, tốc độ âm thanh và lưới xoáy trong BEC
- **Câu hỏi:** Trong *Bose-Einstein Condensate*, hãy dự đoán quy luật thay đổi kích thước lõi xoáy và số xoáy ổn định khi tăng $g$ từ 0 lên 120 (giữ trap và mẫu ban đầu), và khi tắt `Trap Strength` về 0.
- **Gợi ý thao tác:** `gpe` → **Dipole Oscillation** ($g=35$, `Trap Strength` 1.2, chuẩn ban đầu lệch tâm, tần số dipole $\sim\sqrt{V_{\text{trap}}}/R$ bậc 1) rồi **Vortex Lattice**; lần lượt đặt `Nonlinearity g` = 0, 40, 120; đọc `Vortices`, `Peak Density`, `Energy`; giảm `Trap Strength` 1.0→0; có thể dùng chuột phải chèn cặp xoáy vào **Quantum Turbulence** rồi tắt trap.
- **Đáp án:** Heals length $\xi = \hbar/\sqrt{2m g\,n_0}\propto 1/\sqrt{g\,n_0}$; lõi xoáy mở rộng cỡ $\xi$, nên tăng $g$ làm lõi mỏng/rõ hơn và mật độ đỉnh cao hơn do tương tác đẩy nén mạnh hơn trong bẫy cố định. Đồng thời năng lượng tương tác $\int \frac g2|\psi|^4$ tăng → `Energy` tăng (giữ gần bảo toàn khi $\gamma=0$). Khi $g=0$ không có lõi xoáy bền (vortex chỉ là vân pha tuyến tính và tản ra). Tắt `Trap Strength` = 0 → condensate tự bung nở (phase ảnh giãn theo $t$), các xoáy trôi ra xa vì không còn biên tròn; ở **Quantum Turbulence**, các cặp xoáy đối kháng có thể tái kết hợp (annihilate) làm `Vortices` giảm. Ngược lại `Dipole Oscillation` cho thấy chuẩn tắc lệch tâm dao động qua lại với tần số phụ thuộc độ cong bẫy — dấu hiệu năng lượng tập thể Kohn mode.

---

## Ghi chú chấm bài / tự kiểm
- Với mọi mô phỏng unita (`quantum`, `bloch`, `gpe` khi $\gamma=0$): kiểm tra `Norm` bảo toàn ~$10^{-5}$–$10^{-6}$; nếu `dt` quá lớn với $\hbar$ lớn có thể thấy sai số pha, khi đó giảm `dt`.
- Với `hydrogen`: kiểm tra chéo `Energy Eₙ` $=-13.6/n^2$ và `Mean Radius ⟨r⟩` $=\tfrac12[3n^2-l(l+1)]$.
- Với `spin_wave`: `|s| norm error` phải luôn $\sim10^{-6}$ nhờ phép chuẩn hóa sau mỗi bước; `Total energy` giảm khi $\alpha>0$ và không nguồn.
- Với `quasicrystal`: `Rotational Order` luôn hiển thị `n-fold` đúng bằng `Fold (n)`; ở mode diffraction `Peak Count` tăng vọt (hàng chục đỉnh) so với mode real.
