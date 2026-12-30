# Ghi chú toán học và vật lý: Chuỗi phi tuyến FPU

Tài liệu này trình bày nền tảng lý thuyết đằng sau mô phỏng `fpu_chain`: mô hình Hamilton, các mode chuẩn, nghịch lý và hiện tượng tái diễn của Fermi–Pasta–Ulam–Tsingou (FPU), giới hạn nhiệt động lực học, mối liên hệ với phương trình KdV/soliton và quá trình nhiệt hóa.

## 1. Mô hình Hamilton rời rạc

Xét chuỗi gồm $N = 128$ hạt khối lượng $m = 1$, tọa độ lệch $q_i$ quanh vị trí cân bằng, với điều kiện biên Dirichlet cố định:

$$q_0 = q_{N-1} = 0, \qquad \dot{q}_0 = \dot{q}_{N-1} = 0.$$

Các hạt bên trong $i = 1, \dots, N-2$ (126 hạt) chịu tương tác lò xo với độ giãn liên kết $r_i = q_{i+1} - q_i$. Thế năng lò xo được khai triển đến bậc bốn:

$$V(r) = \frac{1}{2} r^2 + \frac{\alpha}{3} r^3 + \frac{\beta}{4} r^4.$$

Hamiltonian toàn phần của hệ là:

$$H = K + U = \sum_{i=1}^{N-2} \frac{p_i^2}{2} + \sum_{i=0}^{N-2} \left[\frac{1}{2}(q_{i+1}-q_i)^2 + \frac{\alpha}{3}(q_{i+1}-q_i)^3 + \frac{\beta}{4}(q_{i+1}-q_i)^4\right],$$

với $p_i = v_i$. Từ $\dot{q}_i = \partial H / \partial p_i$ và $\dot{p}_i = -\partial H / \partial q_i$ thu được phương trình chuyển động:

$$\ddot{q}_i = (q_{i+1} - 2q_i + q_{i-1}) + \alpha\left[(q_{i+1}-q_i)^2 - (q_i-q_{i-1})^2\right] + \beta\left[(q_{i+1}-q_i)^3 - (q_i-q_{i-1})^3\right].$$

Khi $\alpha = \beta = 0$, đây là chuỗi lò xo điều hòa tuyến tính. Khi $\alpha = \beta = 0$ và `damping = 0`, động lượng và năng lượng bảo toàn tuyệt đối trong mô hình liên tục; trong mô phỏng có thể thêm hệ số tắt dần vận tốc nhân $(1 - \gamma h)$ mỗi bước con với $\gamma = \text{damping}$.

## 2. Mode chuẩn của chuỗi tuyến tính

Với $\alpha = \beta = 0$, chéo hóa ma trận độ cứng cho $N-2$ mode chuẩn dạng sóng đứng:

$$\phi_k(i) = \sqrt{\frac{2}{N-1}} \sin\!\left(\frac{\pi k i}{N-1}\right), \qquad k = 1, \dots, N-2,$$

với trị riêng (tần số góc):

$$\omega_k = 2 \sin\!\left(\frac{\pi k}{2(N-1)}\right).$$

Phổ tần số bị chặn trên: $\omega_k \le \omega_{\max} < 2$, tương ứng bước sóng ngắn nhất cỡ khoảng cách mạng. Khai triển $q_i(t) = \sum_k Q_k(t)\phi_k(i)$ cho các dao động điều hòa độc lập $Q_k(t) = A_k \cos(\omega_k t + \varphi_k)$.

Nếu chỉ kích thích một mode chuẩn (ví dụ mode cơ bản $k = 1$ với $q_i \propto \sin(\pi i/(N-1))$) trong hệ tuyến tính, năng lượng giữ nguyên mãi mãi trong mode đó: $E_k = \text{const}$ với mọi $k$, không có trao đổi năng lượng giữa các mode. Đó là lý do cần phi tuyến $\alpha, \beta \ne 0$ để tạo tương tác mode.

## 3. Thí nghiệm FPU (1955) và hiện tượng tái diễn

Năm 1955, Enrico Fermi, John Pasta, Stanislaw Ulam và Mary Tsingou (khi đó chưa được ghi tên trên bài báo năm 1955) chạy mô phỏng trên máy MANIAC I với chuỗi 64 hạt và kỳ vọng rằng phi tuyến sẽ làm hệ **nhiệt hóa**: năng lượng phân bố đều theo định lý equipartition

$$\langle E_k \rangle \approx \frac{E}{N-2}.$$

Tuy nhiên, với phi tuyến yếu, họ quan sát thấy năng lượng chỉ lan ra một vài mode đầu rồi **tái tập trung gần như hoàn toàn** về mode ban đầu sau một thời gian hữu hạn $T_R$ — gọi là **hiện tượng tái diễn FPU** (*Fermi recurrence*).

Để đo mức độ tái diễn trong mô phỏng, hệ tính độ tương đồng cosine giữa vector lệch hiện tại $q$ và vector ban đầu $q_0$:

$$R(t) = \frac{\langle q(t), q_0 \rangle}{\|q(t)\|\,\|q_0\|} = \frac{\sum_i q_i(t) q_i(0)}{\sqrt{\sum_i q_i(t)^2}\sqrt{\sum_i q_i(0)^2}}.$$

Ban đầu $R(0) = 1$; khi năng lượng phân tán vào nhiều mode, pha các mode lệch nhau nên $R(t)$ giảm mạnh (có thể về $0$ hoặc âm); khi pha hội tụ lại, $R(t)$ tăng gần về $1$.

### Vai trò của $\alpha$ và $\beta$

- **Hệ $\alpha$ (bậc hai)**: thế năng $V(r)$ bất đối xứng dưới $r \mapsto -r$. Khai triển $r^2 + \alpha r^3 + \beta r^4$ sinh các tương tác bậc ba giữa các mode ($k_1 \pm k_2 \pm k_3 = 0$ hoặc chuẩn $2(N-1)$), tạo hài bậc chẵn và làm lệch tần số phi tuyến. Với hệ chỉ có $\alpha$, có thể dùng phép biến đổi chuẩn tắc phi tuyến (tương tự biến đổi Fermi–Pasta–Ulam / Toda) để khử bậc ba ở gần đúng bậc thấp, đẩy hiệu ứng phi tuyến lên bậc bốn hiệu dụng.
- **Hệ $\beta$ (bậc bốn)**: đối xứng $q \mapsto -q$, chỉ sinh hài bậc lẻ và tương tác bốn sóng. Không có cộng hưởng ba sóng nên tốc độ trộn mode khác bản chất; ở biên độ lớn, cạnh tranh giữa tương tác bốn sóng và hiệu ứng khu trú tạo ra các gói sóng bền (breathers / discrete solitons).

Thời gian tái diễn phụ thuộc vào độ lớn phi tuyến hiệu dụng $\varepsilon \sim \max(\alpha A, \beta A^2)$: khi $\varepsilon \to 0$, $T_R$ tăng theo lũy thừa ($T_R \sim \varepsilon^{-p}$, với $p \approx 1$ hoặc lớn hơn tùy chế độ), vì thời gian tách pha giữa các mode tỉ lệ nghịch với độ dịch tần số phi tuyến $\Delta\omega \propto \varepsilon$.

## 4. Tái diễn, lý thuyết KAM và nhiệt hóa

Nghịch lý FPU đặt câu hỏi: tại sao hệ phi tuyến nhiều bậc tự do không nhiệt hóa nhanh? Các hướng giải thích hiện đại gồm:

1. **Gần khả tích và lý thuyết KAM (Kolmogorov–Arnold–Moser)**: ở phi tuyến nhỏ, phần lớn các mặt xuyến bất biến của hệ điều hòa bị biến dạng nhưng không phá hủy ngay; quỹ đạo bị giam gần các xuyến này, ngăn dòng năng lượng khuếch tán tới các mode tần số cao. Hiện tượng tái diễn là hệ quả của chuyển động gần tuần hoàn trên các xuyến đó.
2. **Cộng hưởng và phá vỡ xuyến**: khi biên độ tăng hoặc ở gần các tần số cộng hưởng $\omega_{k_1} + \omega_{k_2} \approx \omega_{k_3}$ (đặc biệt với các mode dài), các xuyến bị phá và xuất hiện hỗn độn cục bộ (*chaos*), mở đường cho khuếch tán năng lượng giữa các mode.
3. **Phân bố dừng không cân bằng**: ngay cả khi đã "nhiệt hóa", hệ vi mô hữu hạn vẫn bảo toàn năng lượng và có thể trải qua các trạng thái dừng không tuân theo equipartition cổ điển ngay lập tức — ví dụ hiện tượng *β-condensation* hoặc khu trú năng lượng ở mode dài do cấu trúc phổ tần số bị chặn trên $\omega_k \le 2$ (không có vận tốc âm thanh tuyến tính $\omega \propto k$ ở mode ngắn; hệ rời rạc có bất đối xứng phổ).

## 5. Giới hạn nhiệt động lực học

Để bàn về nhiệt hóa thực sự, cần lấy giới hạn nhiệt động lực học $N \to \infty$ với mật độ năng lượng cố định $\varepsilon = E/N$. Các đặc trưng cần phân biệt:

- **Thời gian tái diễn $T_R(N)$**: tăng theo kích thước hệ và nghịch biến theo phi tuyến; với hệ hữu hạn luôn tồn tại tái diễn theo định lý Poincaré, nhưng có thể vượt xa mọi thang thời gian vật lý.
- **Thang nhiệt hóa $T_{\text{th}}$ và số mũ Lyapunov $\lambda_{\max}$**: trong chuỗi FPU, $\lambda_{\max}$ tăng theo mật độ năng lượng; khi $N$ lớn, chuyển giao từ trạng thái gần khả tích sang trạng thái trộn được điều khiển bởi tỉ số giữa độ dịch phổ phi tuyến và khoảng cách mode $\Delta\omega \sim 1/N$.
- **Chuẩn tắc vi mô**: trong giới hạn nhiệt hóa hoàn toàn, mật độ xác suất trong tập vi mô $H = E$ tiến tới phân bố Gibbs $\rho \propto \delta(H - E)$, và năng lượng trung bình mỗi mode tuân theo equipartition. Trên chuỗi hữu hạn 128 hạt của mô phỏng, ta quan sát trực tiếp sự chuyển tiếp giữa chế độ gần khả tích (tái diễn) và chế độ trộn mạnh (nhiệt hóa).

## 6. Liên hệ với KdV, soliton và biên độ yếu

Trong giới hạn biên độ nhỏ, bước sóng dài (liên tục hóa), đặt độ giãn liên kết $r_i = q_{i+1} - q_i \approx u(x, t)\Delta x$ với $x = i \Delta x$. Khai triển sai phân hữu hạn cho phương trình sóng phi tuyến:

$$\partial_t^2 u = \partial_x^2 u + \frac{1}{12}\partial_x^4 u + \alpha \partial_x(u \partial_x u) + \beta \partial_x\left(u^2 \partial_x u\right) + \dots$$

Với sóng truyền một chiều chậm, đặt $\xi = x - t$, $\tau = \varepsilon^3 t$ (giả sử phi tuyến bậc hai yếu $\alpha u \sim \varepsilon^2$ và tán sắc $\partial_x^4 \sim \varepsilon^2$), thu được phương trình **Korteweg–de Vries (KdV)** cho $u$:

$$u_\tau + \alpha u u_\xi + \frac{1}{12} u_{\xi\xi\xi} = 0.$$

Năm 1965, Zabusky và Kruskal khi mô phỏng lại chuỗi FPU với lò xo bậc hai–bậc bốn đã phát hiện các xung khu trú lan truyền không biến dạng, va chạm đàn hồi như hạt — họ gọi là **soliton**. Đây là cầu nối trực tiếp giữa chuỗi FPU rời rạc và lý thuyết tích phân KdV.

- Nếu $\alpha \ne 0$, cân bằng giữa phi tuyến bậc hai và tán rời rạc tạo **soliton KdV** (dương hoặc âm tùy dấu $\alpha$). Preset `localized_packet` trong mô phỏng cho thấy chính hiệu ứng này: gói sóng Gauss khu trú lan sang phải và tách thành các xung bền.
- Nếu $\alpha = 0, \beta > 0$, không có KdV thuần túy ở bậc đầu; ở bậc tiếp theo xuất hiện phương trình **modified KdV (mKdV)** hoặc phương trình Schrödinger phi tuyến rời rạc (DNLS), nơi soliton đổi dấu và tương tác bốn sóng chi phối.
- Khi biên độ tăng hoặc mạng trở nên rời rạc hơn (bước sóng tiến gần hằng số mạng), tính khả tích của KdV bị phá vỡ bởi hiệu ứng Peierls–Nabarro (tán rời rạc cản soliton), dẫn tới bức xạ sóng và dần dần chuyển sang chế độ nhiệt hóa/chaos.

## 7. Ghi chú về sơ đồ tích phân trong mô phỏng

Mô phỏng dùng sơ đồ **Velocity Verlet** chia bước con:

1. Tổng bước thời gian $h_{\text{tot}} = \Delta t \cdot \text{time\_scale}$; số bước con $n_{\text{sub}} = \operatorname{clamp}(\lceil h_{\text{tot}} / 0.015 \rceil, 1, 16)$; bước con $h = h_{\text{tot}} / n_{\text{sub}}$.
2. Mỗi bước con: cập nhật vận tốc nửa bước có nhân tắt dần $\gamma_{\text{step}} = \operatorname{clamp}(1 - \text{damping}\cdot h, 0, 1)$, cập nhật vị trí $q_i \leftarrow q_i + h v_i$, tính lại lực, rồi cập nhật vận tốc nửa bước còn lại.

Sơ đồ này đối xứng thời gian khi `damping = 0` và bảo toàn năng lượng gần như chính xác (sai lệch `Energy Drift` nhỏ, dao động biên độ $O(h^2)$ thay vì trôi tuyến tính). Khi `damping > 0`, năng lượng suy giảm theo thang thời gian $\sim 1/\text{damping}$, và hệ tiến về trạng thái cân bằng $q_i = v_i = 0$. Bậc tự do rời rạc $N = 128$ đủ nhỏ để tính nhanh trên CPU/WASM nhưng đủ lớn để tái hiện cả ba hiện tượng cốt lõi: tái diễn Fermi, khu trú/soliton và nhiệt hóa.
