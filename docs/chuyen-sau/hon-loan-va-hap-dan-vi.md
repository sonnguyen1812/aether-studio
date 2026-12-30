# Hỗn loạn và Hấp dẫn: Từ Điểm Bất Động đến Hấp Dẫn Kỳ Lạ

Trong cơ học cổ điển, hệ phương trình vi phân tất định (deterministic) có vẻ chỉ có hai số phận: hoặc tiến về một trạng thái cân bằng đứng yên, hoặc dao động tuần hoàn. **Hỗn loạn (chaos)** phá vỡ nhị nguyên đó: một hệ hoàn toàn không ngẫu nhiên, không có yếu tố xác suất, lại sinh ra quỹ đạo vừa bị giam trong miền hữu hạn, vừa không bao giờ lặp lại chính xác, và vô cùng nhạy cảm với sai số ban đầu. Tài liệu này đi từ nền tảng lý thuyết đến sáu mô phỏng thực tế trong Aether để soi chiếu cùng một hiện tượng qua nhiều lăng kính.

## 1. Điểm bất động và Tiêu chuẩn ổn định tuyến tính

Xét hệ động lực liên tục $\dot{\mathbf{x}} = \mathbf{f}(\mathbf{x})$ với $\mathbf{x} \in \mathbb{R}^n$. **Điểm bất động (cân bằng)** $\mathbf{x}^*$ thỏa $\mathbf{f}(\mathbf{x}^*) = \mathbf{0}$. Tuyến tính hóa quanh $\mathbf{x}^*$ bằng ma trận Jacobian $J(\mathbf{x}^*) = \partial \mathbf{f} / \partial \mathbf{x}$ cho $\delta\dot{\mathbf{x}} = J\,\delta\mathbf{x}$, với nghiệm $\delta\mathbf{x}(t) = \sum_k c_k \mathbf{v}_k e^{\lambda_k t}$.

- $\operatorname{Re}(\lambda_k) < 0$ với mọi $k$: điểm bất động **ổn định tiệm cận** (hút — attractor). Lân cận bị co lại theo hàm mũ.
- Tồn tại $\operatorname{Re}(\lambda_k) > 0$: điểm bất động **không ổn định**. Đây là điều kiện cần cho dao động tự duy trì và hỗn loạn.
- Định lý vết (divergence): $\nabla \cdot \mathbf{f} = \operatorname{tr}(J) = \sum_k \lambda_k$ đo tốc độ co giãn thể tích pha $dV/dt = (\nabla \cdot \mathbf{f})\,V$.

Ví dụ ngay trong Aether: hệ **Lorenz** $\dot{x}=\sigma(y-x),\ \dot{y}=x(\rho-z)-y,\ \dot{z}=xy-\beta z$ có điểm bất động gốc $(0,0,0)$ và cặp điểm đối xứng $(\pm\sqrt{\beta(\rho-1)}, \pm\sqrt{\beta(\rho-1)}, \rho-1)$ khi $\rho>1$. Với bộ tham số kinh điển $\sigma=10,\ \rho=28,\ \beta=8/3$, điểm gốc không ổn định ($\lambda_1>0$) và hai điểm đối xứng cũng không ổn định (tồn tại cặp trị riêng phức có phần thực dương). Hơn nữa, $\nabla\cdot\mathbf{f} = -\sigma - 1 - \beta = -41/3 \approx -13.67 < 0$ là hằng số khắp không gian: mọi thể tích pha co lại cực nhanh, nên hấp dẫn bắt buộc phải có số chiều Hausdorff nhỏ hơn 3.

## 2. Phụ thuộc nhạy cảm và Số mũ Lyapunov

Hai quỹ đạo lân cận $\mathbf{x}(t)$ và $\mathbf{x}(t)+\delta\mathbf{x}(t)$ phân tách trung bình theo hàm mũ:

$$\|\delta\mathbf{x}(t)\| \approx \|\delta\mathbf{x}(0)\|\, e^{\lambda_{\max} t}, \qquad \lambda_{\max} = \lim_{t\to\infty}\frac{1}{t}\ln\frac{\|\delta\mathbf{x}(t)\|}{\|\delta\mathbf{x}(0)\|}.$$

Số mũ Lyapunov $\lambda$ (Lyapunov exponent) là thước đo định lượng của hỗn loạn:
- $\lambda_{\max} < 0$: quỹ đạo hội tụ về điểm bất động hoặc chu trình giới hạn ổn định.
- $\lambda_{\max} = 0$: chuyển tiếp hoặc chuyển động trung tính (như họ chuyển động trên mặt cầu năng lượng bảo toàn).
- $\lambda_{\max} > 0$: quỹ đạo gần nhau tách xa theo hàm mũ — **hỗn loạn**. Thời gian Lyapunov $\tau_L = 1/\lambda_{\max}$ là mốc để dự báo mất độ chính xác.

Trong mô phỏng, Aether tính $\lambda$ bằng cách tích phân đồng thời quỹ đạo chính $\mathbf{x}(t)$ và vector tiếp tuyến biến phân $\delta\mathbf{x}(t)$ theo phương trình $\delta\dot{\mathbf{x}} = J(\mathbf{x})\,\delta\mathbf{x}$ bằng RK4, rồi chuẩn hóa lại $\delta\mathbf{x}$ sau mỗi bước (mô phỏng **Strange Attractors** dùng ma trận Jacobian chính xác `jac_vec`; **Chaos Maps** dùng sai phân $\varepsilon = 10^{-7}$ và tái chuẩn hóa mỗi vòng). Trong **Double Pendulum Chaos**, quỹ đạo bóng (shadow trajectory) lệch $\Delta\theta_1 = 10^{-6}$ được tích phân song song để ước lượng $\lambda$ theo thời gian thực.

Tổng các số mũ Lyapunov liên hệ với divergence: $\sum_k \lambda_k = \langle \nabla \cdot \mathbf{f} \rangle$. Với Lorenz cổ điển, bộ ba $\lambda \approx (+0.906, 0, -14.57)$ vừa có 1 hướng giãn ($\lambda>0$), 1 hướng trung tính theo dòng chảy ($\lambda=0$), và 1 hướng co mạnh ($\lambda<0$), tổng xấp xỉ $-13.67$.

## 3. Hấp dẫn kỳ lạ: Kéo giãn, Gấp nếp và Mặt cắt Poincaré

Để vừa có $\lambda>0$ (kéo giãn theo chiều dọc) vừa bị giam hữu hạn và có $\nabla\cdot\mathbf{f}<0$ (nén thể tích), hệ cần **cơ chế kéo giãn và gấp nếp (stretch-and-fold)**. Kết quả là **hấp dẫn kỳ lạ (strange attractor)**: tập bất biến phân dạng (fractal) có độ đo Lebesgue bằng 0, số chiều không nguyên, và cấu trúc tự đồng dạng ở mọi thang tỉ lệ.

- **Lorenz (đôi cánh bướm):** hai mảng xoắn ốc quanh hai điểm bất động không ổn định; quỹ đạo xoáy trên cánh này, bị đẩy sang cánh kia qua vùng nối giữa theo trình tự phi tuần hoàn. Đổi tham số trong Aether sang `lorenz_wide` ($\sigma=16,\ \rho=45.92,\ \beta=4$) cho dáng cánh rộng hơn; hệ Rössler trong cùng mô phỏng ($\dot{x}=-y-z,\ \dot{y}=x+ay,\ \dot{z}=b+z(x-c)$) có divergence $a+x-c$ biến thiên theo trạng thái.
- **Rössler Attractor (dải băng xoắn):** một xoáy ốc phẳng trong mặt phẳng $(x,y)$ và một cú bật nảy theo trục $z$ khi $x$ vượt ngưỡng $c$ tạo nên nếp gấp 3D rất gọn. Khi tăng $c$ lên $14$ (`funnel`), dải băng mở rộng thành phễu; với $c=4.0$ (`period_doubling`) hệ trải qua chuỗi nhân đôi chu kỳ rồi chuyển sang hỗn loạn.
- **Chua's Circuit (cuộn đôi):** mạch điện tử tự động phi tuyến với diode mảnh tuyến tính $f(x)=m_1 x+\frac{1}{2}(m_0-m_1)(|x+1|-|x-1|)$ tạo hai vùng độ dốc âm quanh $x=\pm 1$, sinh ra hai cuộn xoắn kết nối qua gốc tọa độ. Trong Aether, `double_scroll` ($\alpha=15.6,\ \beta=28,\ m_0=-1.143,\ m_1=-0.714$) là cuộn đôi kinh điển; `single_scroll`, `funnel`, `chaos_2` và `periodic` cho thấy chỉ một thay đổi nhỏ của $(\alpha,\beta,m_0,m_1)$ có thể chuyển hệ từ quỹ đạo tuần hoàn khép kín sang hỗn loạn.

**Mặt cắt Poincaré (Poincaré section)** là cách hạ chiều trực quan: cắt quỹ đạo liên tục bằng một siêu phẳng xuyên ngang (ví dụ $x = x_0$ cùng chiều $\dot{x}>0$) và chỉ ghi lại các điểm giao. Chu trình giới hạn cho $k$ điểm rời rạc; hấp dẫn kỳ lạ cho tập điểm dày đặc nhưng vẫn giữ cấu trúc vân/lớp phân dạng, không bao giờ phủ kín thành vùng liền mạch. Trong Aether, các khung chèn 2D của **Rössler Attractor** ($x$-$y$) và **Chua's Circuit** ($x$-$y$) cho hình chiếu trực tiếp của mặt cắt này theo thời gian thực.

## 4. Nhân đôi chu kỳ, Hằng số Feigenbaum và Ánh xạ rời rạc

Với ánh xạ logistic $x_{n+1} = r x_n (1-x_n)$ trong mô phỏng **Chaos Maps & Bifurcation**:

1. $2.4 \le r < 3.0$: hội tụ về một điểm bất động $x^* = 1 - 1/r$ (ví dụ $r=2.8 \Rightarrow x^* \approx 0.6429$, Lyapunov $\lambda < 0$, chế độ `Period-1`).
2. $r_1 = 3.0$: điểm bất động mất ổn định qua phân nhánh dốc (flip bifurcation), tách thành chu trình chu kỳ 2 ($r=3.2$, preset `period_doubling`).
3. Các ngưỡng tiếp theo: $r_2 \approx 3.449$, $r_3 \approx 3.544$, $r_4 \approx 3.564$, tiến dần đến điểm tích tụ $r_\infty \approx 3.569946$. Tỉ số khoảng cách giữa các ngưỡng hội tụ về **hằng số Feigenbaum** $\delta \approx 4.6692016$ — một hằng số phổ quát độc lập với chi tiết hệ vật lý, chỉ phụ thuộc bậc cực trị của ánh xạ.
4. Vượt $r_\infty$: chu kỳ vô hạn và hỗn loạn ($\lambda > 0$), xen kẽ các **cửa sổ tuần hoàn** (ví dụ cửa sổ chu kỳ 3 quanh $r \approx 3.8284$). Tại $r=4.0$, nghiệm khả tích cho $\lambda = \ln 2 \approx 0.693$ và trung bình quỹ đạo $\langle x \rangle = 0.5$.

Ngoài logistic, **Chaos Maps** cung cấp ánh xạ **Hénon** 2D ($x' = 1 - a x^2 + y,\ y'=0.3x$, chuẩn $a=1.4$), **Tent** ($x' = r\min(x,1-x)$) và **Standard map** (mô hình xung rotor $\theta'=\theta+p',\ p'=p+K\sin\theta$). Chế độ `Cobweb` dựng đường $y=f(x)$ và đường chéo $y=x$ để nhìn trực tiếp bước nhảy bậc thang; chế độ `Lyapunov` vẽ $\lambda(r)$ với đoạn $\lambda>0$ tô màu cam đối chiếu các khoảng âm màu lam.

## 5. Cơ chế vật lý thực tế

Hỗn loạn không chỉ sống trong phương trình trừu tượng; nó xuất hiện khi ba yếu tố gặp nhau: **phi tuyến mạnh**, **số bậc tự do tối thiểu 3 (hoặc 2D cưỡng bức / rời rạc)**, và **trộn pha cục bộ**.

- **Con lắc đôi (Double Pendulum Chaos):** hệ Hamilton 4 chiều $(\theta_1,\theta_2,\omega_1,\omega_2)$ với $m_1=m_2=1,\ l_1=l_2=1,\ g=9.81,\ \text{damping}=0$. Khi không tắt dần, năng lượng được bảo toàn tới sai số RK4 (<1e-4 tương đối), nên $\sum \lambda_k = 0$: không thể có co thể tích; hỗn loạn ở đây là cấu trúc trên tập năng lượng 3 chiều (như Lorenz, vừa có hướng giãn vừa có hướng co bù trừ, kèm hướng dọc dòng năng lượng $\lambda=0$). Preset `periodic_small` ($\theta_1=0.25,\ \theta_2=-0.1$) ở gần đáy thế năng cho dao động gần điều hòa; `chaotic` ($\theta_1=120^\circ,\ \theta_2=0^\circ$), `flip`, `high_energy` và `near_separatrix` kích hoạt các vùng chuyển đổi giữa lắc và lộn vòng. Tắt `damping = 0` giữ hằng số `Energy` ≈ 1.000, nhưng vẫn có `Lyapunov Estimate` dương vì quỹ đạo bóng tách xa trong cùng tập năng lượng.
- **Con lắc từ (Magnetic Pendulum Chaos):** bi 2D chịu kéo bởi 3 nam châm bố trí trên đỉnh tam giác bán kính $r_m$ qua lực lõi mềm $s(\mathbf{m}_i-\mathbf{r})/(|\mathbf{m}_i-\mathbf{r}|^2+\varepsilon^2)^{3/2}$ với $\varepsilon=0.015$, cộng lực đàn hồi về tâm `gravity_pull` và cản `damping`. Khi cản nhỏ (`fractal_basins`: $s=5.0,\ r_m=0.7,\ \text{damping}=0.02,\ \text{pull}=0.3$), bi dao động qua lại giữa các giếng thế năng trước khi rơi vào một nam châm. Biên giới giữa các **lưu vực hấp dẫn (basins of attraction)** không phải đường trơn mà là một fractal mảnh như bụi (các điểm ban đầu lân cận nhau tùy tiện rơi vào `M1`, `M2` hoặc `M3`). Bật `Show Basins` vẽ bản đồ 24×18 = 432 điểm lưới. Preset `driven_swirl` thêm thành phần cưỡng bức vuông góc $0.9\sin(1.8t)$ biến hệ thành dao động không tự trị có thể hỗn loạn ngay khi cản dương.

## 6. Thí nghiệm thực hành trong Aether

Mỗi bài thí nghiệm dưới đây dùng đúng các preset, thanh trượt và chỉ số hiển thị trong ứng dụng.

1. **Quan sát điểm bất động mất ổn định (Strange Attractors — Lorenz)**
   - Chọn preset `Lorenz Butterfly` ($\sigma=10,\ \rho=28,\ \beta=2.6667,\ dt=0.004$).
   - Theo dõi chỉ số `Divergence` luôn bằng $-13.67$ và `Lyapunov λ` dao động dương quanh $\approx +0.9$ (hội tụ dần sau vài nghìn bước).
   - Giảm `rho` xuống khoảng $13$–$20$: hai cánh co lại, `Lyapunov λ` tiến sát $0$ rồi âm; ở dưới $\rho \approx 24.74$, điểm bất động đối xứng chuyển sang ổn định và quỹ đạo xoắn ốc vào đó thay vì chuyển cánh. Kéo chuột để xoay góc nhìn 3D và lăn chuột để thu phóng (`zoom`).
2. **Chuỗi nhân đôi chu kỳ và cửa sổ hỗn loạn (Chaos Maps & Bifurcation)**
   - Chọn `Logistic`, `View = Bifurcation`, preset `Logistic Bifurcation`: quan sát rõ vùng 1 nhánh, 2 nhánh, 4 nhánh rồi dày đặc và các khe trắng (cửa sổ tuần hoàn).
   - Chuyển preset `Period Doubling` (`View = Cobweb`, $r=3.2$): thấy bàn nhện khép kín thành chu trình 2 điểm; chỉ số `Regime` hiện `Period-2`, `Lyapunov λ` âm.
   - Chuyển preset `Chaos & Windows` (`View = Lyapunov`, $r=3.9$): đường $\lambda$ nằm trên trục 0 màu cam tại vùng hỗn loạn và lún xuống dưới 0 màu lam tại cửa sổ tuần hoàn. Kéo trực tiếp chuột trên đồ thị để quét $r$; cuộn chuột nhảy từng nấc $0.05$.
   - Kéo `r` lên $4.0$ ở `Cobweb` và tăng `Iterations`: `Orbit Mean` tiến về $0.5000$, `Lyapunov λ` đạt $\approx +0.693$.
3. **Dải băng và chuyển pha trong Rössler & Chua (Rössler Attractor / Chua's Circuit)**
   - Trong **Rössler Attractor**, chạy `Classic Rössler` ($a=0.2,\ b=0.2,\ c=5.7$), quan sát khung chèn $x$-$y$ ở góc dưới phải như mặt cắt Poincaré; sau đó chọn `Period Doubling` ($c=4.0$) rồi `Funnel Chaos` ($a=0.1,\ b=0.1,\ c=14.0$). Có thể nhấn chuột vào vùng vẽ để đẩy trạng thái sang quỹ đạo mới (xóa đuôi cũ).
   - Trong **Chua's Circuit**, so sánh `Double Scroll` ($\alpha=15.6,\ \beta=28,\ m_0=-1.143,\ m_1=-0.714$) với `Periodic Orbit` ($\alpha=12,\ \beta=20,\ m_0=-1.0,\ m_1=-0.5$): ở `Periodic Orbit`, `x, y, z` tuần hoàn kín và khung chèn $x$-$y$ thu thành một nét mảnh; khi kéo `beta` lên $36$ (`Funnel`) hay `alpha` lên $14$ (`Alternate Chaos`), quỹ đạo chuyển từ một cuộn sang hai cuộn.
4. **Bất biến năng lượng và tách quỹ đạo (Double Pendulum Chaos)**
   - Giữ `Damping = 0.0`, chạy `Chaotic` ($\theta_1=120^\circ,\ \theta_2=0^\circ$): kiểm tra `Energy` duy trì gần $1.000$ trong khi `Lyapunov Estimate` tăng lên giá trị dương.
   - Đổi `theta1` thêm $0.1^\circ$ rồi bấm Reset và so sánh với lần chạy trước: sau vài giây hai quỹ đạo lệch hoàn toàn về pha lộn vòng.
   - Chọn `Small Oscillation` ($\theta_1=0.25,\ \theta_2=-0.1$): chuyển động tuần hoàn gần như đều, `Lyapunov Estimate` nhỏ hoặc âm. Nhấp chuột trái/phải vào canvas để truyền xung vận tốc góc $\omega_1,\omega_2$ đột ngột.
5. **Lưu vực fractal (Magnetic Pendulum Chaos)**
   - Chọn preset `Fractal Basins` (tự bật `Show Basins`): quan sát 432 chấm màu đỏ/xanh lá/xanh lam xen kẽ hỗn độn giữa 3 nam châm.
   - Kéo thả bi (`Initial X`, `Initial Y`) qua vùng rìa giữa các chấm khác màu: chỉ dịch vài phần trăm đơn vị tọa độ, `Nearest Magnet` cuối cùng có thể đổi từ `M1` sang `M2`/`M3`. Tăng `Damping` lên $0.4$–$0.8$ để biên lưu vực trơn lại và `Speed` về $0$.
   - Chọn `Driven Swirl` ($s=3.5,\ r_m=0.75,\ \text{damping}=0.06,\ \text{pull}=0.25$, cưỡng bức bật): quỹ đạo không còn dừng ở nam châm mà tiếp tục xoáy phi tuần hoàn.

## 7. Những hiểu nhầm thường gặp

- **"Hỗn loạn là ngẫu nhiên / nhiễu số học."** Sai. Hệ hỗn loạn hoàn toàn tất định và có thể mô phỏng chính xác trên thời gian ngắn bằng RK4 bước nhỏ (như `dt = 0.004` trong Lorenz). Cái ngẫu nhiên chỉ là *khả năng dự báo dài hạn* do $\lambda>0$ phóng đại sai số làm tròn.
- **"Có $\lambda>0$ nghĩa là quỹ đạo bay ra vô cực."** Sai. Hấp dẫn kỳ lạ vẫn bị chặn (bounded) nhờ cơ chế gấp nếp; Aether chủ động kiểm tra và reset nếu trạng thái vượt ngưỡng $10^8$ để tránh tràn số khi tham số bị đẩy ra ngoài vùng hấp dẫn.
- **"Hệ bảo toàn năng lượng không thể có hỗn loạn vì $\nabla\cdot\mathbf{f}=0$."** Sai. Định lý Liouville chỉ cấm *hấp dẫn* co thể tích, không cấm hỗn loạn trên tập mức năng lượng: con lắc đôi không tắt dần vẫn có $\lambda>0$ nhờ kéo giãn một hướng và nén hướng khác.
- **"Ngoài cửa sổ Feigenbaum là hỗn loạn hoàn toàn."** Sai. Đồ thị `Lyapunov` cho thấy hỗn loạn bị xuyên thủng bởi vô số cửa sổ tuần hoàn; ngay cả ở $r=3.83$ quỹ đạo có thể khóa vào chu kỳ 3.
- **"Mọi đường trong không gian pha đều là hấp dẫn kỳ lạ."** Sai. Cần phân biệt điểm bất động ổn định (0 chiều), chu trình giới hạn (1 chiều, như preset `periodic` của Chua hay `Periodic Orbit`), xuyến 2D (chu kỳ bán tuần hoàn), và hấp dẫn kỳ lạ (số chiều fractal, $\lambda_{\max}>0$). Trong **Chaos Maps**, khi `Lyapunov λ ≤ 0.01`, chỉ số `Regime` báo `Period-p` chứ không gắn nhãn `Chaotic`.
