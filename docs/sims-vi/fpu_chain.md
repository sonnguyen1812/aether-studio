# Chuỗi Phi Tuyến FPU (`fpu_chain`)

## Tổng quan

`fpu_chain` (FPU Nonlinear Chain) mô phỏng một mạng tinh thể một chiều gồm **128 hạt khối lượng đơn vị** nối với nhau bằng các lò xo phi tuyến bậc hai ($\alpha$) và bậc bốn ($\beta$), với hai đầu cố định tại $i = 0$ và $i = 127$. Đây là mô hình kinh điển **Fermi–Pasta–Ulam–Tsingou (FPU, 1955)** dùng để nghiên cứu cách năng lượng lan truyền giữa các mode dao động trong hệ phi tuyến: thay vì nhiệt hóa ngay lập tức, với phi tuyến yếu hệ có thể gần như **quay trở lại** trạng thái ban đầu (hiện tượng tái diễn Fermi — *Fermi recurrence*).

Phương trình chuyển động của hạt bên trong $i = 1,\dots,N-2$:

$$\ddot{q}_i = (q_{i+1} - 2q_i + q_{i-1}) + \alpha\left[(q_{i+1}-q_i)^2 - (q_i-q_{i-1})^2\right] + \beta\left[(q_{i+1}-q_i)^3 - (q_i-q_{i-1})^3\right]$$

với điều kiện biên cố định $q_0 = q_{N-1} = 0$, $v_0 = v_{N-1} = 0$. Thế năng trên mỗi liên kết có độ giãn $dr = q_{i+1} - q_i$ là $V(dr) = \frac{1}{2}dr^2 + \frac{\alpha}{3}dr^3 + \frac{\beta}{4}dr^4$. Danh mục trong studio là **Mechanics**.

## Cơ chế vật lý

- **Lò xo bậc hai ($\alpha > 0$)**: phá vỡ đối xứng $q \mapsto -q$ (bất đối xứng nén/giãn), tạo ra các hài bậc chẵn và cho phép lan truyền sóng phi tuyến mạnh.
- **Lò xo bậc bốn ($\beta > 0$)**: đối xứng theo $q \mapsto -q$, tạo hài bậc lẻ; ở biên độ lớn có xu hướng tự khu trú và tạo gói sóng/soliton.
- **Tái diễn so với nhiệt hóa**: khi $\alpha, \beta$ nhỏ, hệ gần với chuỗi điều hòa và năng lượng ban đầu đưa vào một mode (thường là mode cơ bản $\sin(\pi i / (N-1))$) sẽ chảy sang các mode khác rồi hội tụ trở lại gần trạng thái đầu. Khi phi tuyến mạnh hơn hoặc điều kiện đầu trộn nhiều mode, năng lượng phân bố đều hơn (xu hướng nhiệt hóa/equipartition).
- **Tích phân số**: bước nhảy symplectic (Velocity Verlet) có chia bước con tự động để $h \le 0.015$, bảo toàn năng lượng tốt khi `damping = 0`.

## Điều khiển

| Khóa | Nhãn hiển thị | Kiểu | Miền / bước | Mặc định | Tác dụng |
|---|---|---|---|---|---|
| `alpha` | Quadratic Nonlinearity | Range | $0.0$ – $1.0$, bước $0.01$ | `0.25` | Hệ số phi tuyến bậc hai $\alpha$ |
| `beta` | Quartic Nonlinearity | Range | $0.0$ – $1.0$, bước $0.01$ | `0.0` | Hệ số phi tuyến bậc bốn $\beta$ |
| `damping` | Damping | Range | $0.0$ – $0.05$, bước $0.001$ | `0.0` | Hệ số giảm chấn vận tốc (nhân $(1 - \text{damping}\cdot h)$ mỗi bước con) |
| `time_scale` | Time Scale | Range | $0.1$ – $3.0$, bước $0.1$ | `1.0` | Hệ số nhân bước thời gian mỗi khung hình |
| `view_mode` | View Mode | Select | `displacement`, `velocity`, `energy` | `displacement` | Chế độ tô màu chuỗi |
| `seed` | Seed | Range | $1$ – $9999$, bước $1$ | `1337` | Hạt giống ngẫu nhiên (đổi giá trị sẽ reset mô phỏng) |

Chế độ `view_mode`:
- **Displacement** (`displacement`): tô màu theo độ lệch $q_i$ (chuẩn hóa theo biên độ vẽ, từ xanh lam lạnh đến cam/vàng ấm).
- **Velocity** (`velocity`): tô màu theo vận tốc $v_i$ qua ánh xạ $(1.2 v_i + 0.5)$ cắt trong $[0, 1]$.
- **Energy Density** (`energy`): tô màu theo mật độ năng lượng cục bộ xấp xỉ $2.2\,dr^2 + 0.6\,v_i^2$ (cắt trong $[0, 1]$).

## 5 Preset

Mỗi preset đặt lại trạng thái $q, v$ (và gán lại $\alpha, \beta$ theo preset) rồi tính lại năng lượng ban đầu $E_0$; các tham số `damping`, `time_scale`, `view_mode`, `seed` được giữ nguyên.

| Preset | Tên | $\alpha$ | $\beta$ | Trạng thái ban đầu ($i = 1 \dots 126$) |
|---|---|---|---|---|
| `alpha_chain` | Alpha FPU | `0.25` | `0.0` | Mode cơ bản $q_i = 0.8\sin\left(\frac{\pi i}{127}\right)$, $v_i = 0$ |
| `beta_chain` | Beta FPU | `0.0` | `0.3` | Mode cơ bản $q_i = 0.6\sin\left(\frac{\pi i}{127}\right)$, $v_i = 0$ |
| `localized_packet` | Localized Wavepacket | `0.25` | `0.05` | Gói Gauss quanh $c = 64$: $g_i = e^{-(i-c)^2/40}$, $q_i = 0.35 g_i$, $v_i = 0.6 g_i$ |
| `thermal` | Thermalized Bath | `0.25` | `0.1` | Nhiễu ngẫu nhiên đều trong $[-0.5, 0.5]$ cho cả $q_i$ và $v_i$ (theo `seed`) |
| `recurrence` | Fermi Recurrence | `0.25` | `0.15` | Mode cơ bản $q_i = 0.8\sin\left(\frac{\pi i}{127}\right)$, $v_i = 0$ |

## Chỉ số và cách đọc

| Chỉ số | Công thức / ý nghĩa | Cách đọc |
|---|---|---|
| **Total Energy** | $E = K + U$ | Tổng năng lượng hiện tại; gần như hằng số khi `damping = 0`. |
| **Kinetic Energy** | $K = \sum_i \frac{1}{2} v_i^2$ | Động năng toàn chuỗi. |
| **Potential Energy** | $U = \sum_{i=0}^{N-2} V(q_{i+1}-q_i)$ | Thế năng của 127 lò xo. |
| **Energy Drift** | $(E - E_0)/E_0 \times 100\%$ | Sai lệch năng lượng tương đối so với lúc reset; dùng để kiểm tra bảo toàn năng lượng của bộ tích phân. |
| **Recurrence** *(chỉ số chính)* | $\dfrac{\langle q, q_0\rangle}{\|q\|\,\|q_0\|}$ | Độ tương đồng cosine giữa độ lệch hiện tại và ban đầu: bằng $1.0$ lúc đầu, giảm về gần $0$ (hoặc âm) khi phân tán, tăng trở lại gần $1.0$ khi tái diễn. |
| **Max Displacement** | $\max_i |q_i|$ | Biên độ lệch cực đại; đồng thời quyết định tỉ lệ co giãn theo chiều dọc của đồ thị (sàn $0.4$). |
| **Steps** | Số lần gọi `step()` | Số khung hình mô phỏng đã chạy. |

**Hiển thị trực quan**: chuỗi được vẽ quanh đường cơ sở ở $0.56$ chiều cao, các nút chẵn có bán kính phụ thuộc độ giãn $|dr|$, nối bằng đoạn thẳng. Thanh năng lượng dưới đáy ($0.9$ chiều cao) chia làm hai phần: **cam** = tỉ phần động năng, **xanh** = tỉ phần thế năng.

## Tương tác con trỏ

Tương tác chỉ kích hoạt khi **nhấn xuống** (`PointerKind::Down`; kéo/thả không tác dụng):
- Tọa độ ngang $x \in [0, \text{width}]$ ánh xạ tới vị trí hạt $i = \operatorname{round}\!\left(\frac{x}{\text{width}}(N-2)\right) + 1$, kẹp trong $[1, N-2]$.
- Tọa độ dọc cho xung vận tốc có dấu: $\text{kick} = \operatorname{clamp}(0.5 - y/\text{height}, -0.5, 0.5)\times 2 \in [-1, 1]$ (nửa trên đẩy $+$, nửa dưới đẩy $-$, giữa màn hình bằng $0$).
- Xung được cộng vào vận tốc của 5 hạt liên tiếp bắt đầu từ $i$ sang phải (`idx = min(i + j, N - 2)` với $j = 0 \dots 4$) với trọng số giảm dần $\text{kick}\cdot(1 - 0.15j)$ (từ $1.0$ xuống $0.40$).

## Thí nghiệm gợi ý

1. **Kiểm tra giới hạn tuyến tính**: chọn preset `alpha_chain`, kéo `alpha = 0` và `beta = 0`. Quan sát mode cơ bản dao động điều hòa vĩnh viễn, `Recurrence` dao động tuần hoàn quanh 1 và năng lượng không lan sang các mode khác.
2. **Khảo sát tái diễn Fermi**: bắt đầu từ `recurrence`, theo dõi `Recurrence` giảm sâu rồi quay lại gần $1.0$. Thử tăng/giảm `alpha` và `beta` (ví dụ `alpha = 0.1, 0.25, 0.5`) để xem chu kỳ tái diễn thay đổi thế nào.
3. **Đối xứng chẵn/lẻ của lò xo**: so sánh `alpha_chain` ($\beta = 0$) với `beta_chain` ($\alpha = 0$) ở cùng biên độ và chế độ `Displacement`. Chú ý `beta_chain` giữ đối xứng $q \mapsto -q$ trong khi `alpha_chain` tạo bất đối xứng nén/giãn rõ rệt.
4. **Soliton và gói sóng khu trú**: chọn `localized_packet`, bật `view_mode = energy`. Quan sát xung năng lượng lan sang phải, tách thành các gói khu trú nhỏ hơn và va chạm xuyên qua nhau mà không tiêu tán khi `damping = 0`.
5. **Nhiệt hóa và tắt dần**: chọn `thermal`, đổi `seed` vài lần và quan sát `view_mode = energy`. Sau đó tăng `damping` lên `0.005`–`0.02`: năng lượng giảm dần (xem thanh cam/xanh co ngắn) và chuỗi lắng về vị trí cân bằng; so sánh `Energy Drift` khi `damping = 0` với các mức `time_scale` khác nhau.
