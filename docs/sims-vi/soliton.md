# Soliton KdV (KdV Solitons)

> **Mã mô phỏng:** `soliton` · **Nhóm:** Sóng (Waves) · **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Màn hình hiển thị **đồ thị không–thời gian (kymograph)** cuộn lên trên: trục ngang là không gian 1D gồm $N = 256$ điểm trên miền tuần hoàn dài $L = 64$ ($\Delta x = 0{,}25$), trục dọc là 192 hàng lịch sử gần nhất (hàng dưới cùng là thời điểm hiện tại, thời gian trôi lên trên).

- Mỗi soliton là một dải sáng màu (`copper`) hình `sech²`, để lại vệt chéo ổn định trên nền tối.
- Khi hai soliton gặp nhau, chúng chồng chập tạo đỉnh sáng cao hơn trong thời gian ngắn rồi **tách ra, giữ nguyên hình dạng và biên độ** (va chạm đàn hồi). Soliton cao hơn chạy nhanh hơn nên đuổi kịp và vượt soliton thấp.
- Ở các kịch bản phức tạp (`soliton_train`, `kdv_turbulence`, `wave_breaking`), nhiều vệt sóng đan nhau hoặc một bậc thềm sóng vỡ thành chùm soliton và các gợn tán sắc lan tỏa.
- Nhấn hoặc kéo chuột trên đồ thị để **tiêm một gói sóng Gaussian** mới vào trường sóng ngay tại vị trí con trỏ.

## 2. Cơ chế vật lý / toán học

Phương trình trong `META` là phương trình **Korteweg–de Vries (KdV) 1D** trên miền tuần hoàn:

$$\frac{\partial u}{\partial t} + 6\cdot\text{nl}\cdot u\frac{\partial u}{\partial x} + \text{disp}\cdot\frac{\partial^3 u}{\partial x^3} = 0$$

Nghiệm soliton lý tưởng:

$$u(x,t) = \frac{2\kappa^2}{\text{nl}}\,\operatorname{sech}^2\!\bigl(\kappa(x - 2\cdot\text{disp}\cdot\text{nl}\cdot A\,t)\bigr)$$

trong đó $A$ là biên độ đỉnh, tốc độ lan truyền $c = 2\cdot\text{disp}\cdot\text{nl}\cdot A$ tỉ lệ thuận với biên độ; $\text{disp}$ gây tán sắc bậc ba, còn số hạng phi tuyến $6\cdot\text{nl}\cdot u u_x$ làm dốc mặt trước sóng — cân bằng giữa hai hiệu ứng tạo nên soliton bền vững.

**Thuật toán tích phân** — tách toán tử Strang kết hợp FFT và RK4:

1. **Nửa bước tuyến tính** `linear_half(hs)`: biến đổi Fourier $u \to \hat{u}$, nhân mỗi mode $k_i = m_i \cdot 2\pi/L$ với pha chính xác $\exp\!\bigl(i\cdot\text{disp}\cdot\frac{hs}{2}\cdot k_i^3\bigr)$, rồi FFT nghịch đảo.
2. **Bước phi tuyến** `nonlinear_step(hs)`: tích phân $\partial_t u = -3\cdot\text{nl}\cdot(u^2)_x$ bằng **RK4**, sai phân trung tâm tuần hoàn:
   $$(u^2)_x\big|_i \approx \frac{u_{i+1}^2 - u_{i-1}^2}{2\Delta x},\qquad c = -\frac{3\cdot\text{nl}}{2\Delta x}$$
3. Lặp đối xứng `linear_half(hs) → nonlinear_step(hs) → linear_half(hs)`; nếu `damping > 0`, nhân toàn bộ trường với $\exp(-\text{damping}\cdot hs)$.
4. **Chia bước thích nghi** trong `substep(h)`: với $u_{\max} = \max_i |u_i| \ge 0{,}5$,
   $$h_{\max} = \frac{2{,}4\,\Delta x}{6\pi\cdot\max(\text{nl}, 0{,}05)\cdot u_{\max}},\qquad n = \operatorname{clamp}\!\bigl(\lceil h/h_{\max}\rceil, 1, 16\bigr)$$
   rồi thực hiện $n$ bước Strang nhỏ $h_s = h/n$.
5. Mỗi khung hình `step(dt)` chạy $n_{\text{sub}} = \operatorname{clamp}(\text{round}(dt\cdot 60\cdot\text{time\_scale}), 1, 16)$ lần `substep(dt)`.

**Khởi tạo soliton** `add_soliton(x0, A)`: cộng $A\,\operatorname{sech}^2(\kappa(x-x_0))$ với khoảng cách tuần hoàn và $\kappa = \sqrt{\max(\text{nl}\cdot A/2,\;10^{-6})}$.

**Tương tác chuột** `pointer`: cộng gói Gaussian $\exp\!\bigl(-\tfrac{1}{2}(d/2{,}2)^2\bigr)$ với biên độ `amplitude1 × 0.9` khi nhấn và `amplitude1 × 0.4` khi kéo, rồi cập nhật chỉ số và ghi lịch sử.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn giao diện | Ý nghĩa | Miền giá trị (bước) | Mặc định | Ghi chú |
|---|---|---|---|---|---|
| `amplitude1` | Biên độ xung 1 | Biên độ soliton thứ nhất / nguồn xung chuột | 0,1 – 2,5 (0,05) | 1,4 | Đổi giá trị → `reset()` |
| `amplitude2` | Biên độ xung 2 | Biên độ soliton thứ hai (hoặc gò phụ ở `wave_breaking`) | 0,0 – 2,5 (0,05) | 0,7 | Đổi giá trị → `reset()` |
| `dispersion` | Độ tán sắc (`disp`) | Hệ số tán sắc bậc ba $\partial^3u/\partial x^3$ | 0,2 – 2,0 (0,05) | 1,0 | Áp dụng trực tiếp, không reset |
| `nonlinearity` | Độ phi tuyến (`nl`) | Hệ số phi tuyến $6\,u u_x$ | 0,1 – 2,0 (0,05) | 1,0 | Áp dụng trực tiếp, không reset |
| `damping` | Độ tắt dần | Hệ số suy giảm đều $\exp(-\text{damping}\cdot h_s)$ | 0,0 – 0,2 (0,005) | 0,0 | Không reset |
| `dt` | Bước thời gian | Bước thời gian mỗi lần gọi `substep` | 0,002 – 0,03 (0,001) | 0,02 | Không reset |
| `time_scale` | Tốc độ thời gian | Hệ số nhân số bước con mỗi khung hình | 0,1 – 3,0 (0,1) | 1,0 | Không reset |
| `seed` | Hạt giống | Hạt giống RNG cho `kdv_turbulence` (và RNG nội bộ) | 1 – 9999 (1) | 42 | Đổi giá trị → `reset()` |

### Cấu hình mẫu (Presets)

Khi chọn preset, các tham số được đưa về mặc định (`amplitude1=1.4`, `amplitude2=0.7`, `dispersion=1.0`, `nonlinearity=1.0`, `damping=0.0`, `dt=0.02`, `time_scale=1.0`) rồi ghi đè theo preset và gọi `reset()` (`seed` giữ nguyên). Preset không hợp lệ quay về `two_soliton`.

| Preset id | Tên (VI / EN) | Tham số ghi đè | Cấu hình ban đầu |
|---|---|---|---|
| `two_soliton` | Va chạm hai soliton / Two-Soliton Collision | Mặc định (1,4; 0,7) | Hai soliton tại $x=0{,}22L$ ($A_1=1{,}4$) và $x=0{,}46L$ ($A_2=0{,}7$) |
| `single_soliton` | Một soliton đơn / Single Soliton | `amplitude1=1.2`, `amplitude2=0.0` | Một soliton tại $x=0{,}30L$ ($A=1{,}2$) |
| `soliton_train` | Chuỗi soliton / Soliton Train | `amplitude1=1.1`, `amplitude2=0.6` | 5 soliton tại $x=L(0{,}12+0{,}19k)$, biên độ $a,\;0{,}82a,\;0{,}68a,\;0{,}55a,\;0{,}42a$ |
| `kdv_turbulence` | Nhiễu động KdV / KdV Turbulence | `amplitude1=1.0`, `amplitude2=0.0` | Tổng 10 mode Fourier $m=1..10$ ngẫu nhiên có pha ngẫu nhiên (theo `seed`), trọng số $A\cdot(0{,}55/\sqrt{m})(0{,}5+r)$ |
| `wave_breaking` | Sóng vỡ / Wave Breaking | `amplitude1=1.6`, `amplitude2=0.8` | Bậc thềm $0{,}5a(1-\tanh((x-0{,}42L)/1{,}4))$ cộng gò $0{,}35a_2\operatorname{sech}^2((x-0{,}62L)/2{,}2)$ |

## 4. Chỉ số đo lường (Metrics) và cách đọc

| Chỉ số | Công thức / cách tính | Ý nghĩa và cách đọc |
|---|---|---|
| **Max Amplitude** (chỉ số chính) | $\max_i u_i$ | Biên độ đỉnh cao nhất hiện tại. Với soliton đơn lý tưởng gần như không đổi; tăng vọt ngắn hạn khi hai soliton chồng chập rồi trở lại sau va chạm. |
| **L2 Norm** | $\sqrt{\sum_i u_i^2\,\Delta x}$ | Chuẩn $L^2$ của trường. Gần như bảo toàn khi `damping=0` (sai lệch nhỏ do rời rạc hóa); giảm dần khi bật `damping` hoặc khi có phát xạ tán sắc. |
| **Mass** | $\sum_i u_i\,\Delta x$ | Khối lượng tích phân $\int u\,dx$. Bảo toàn với KdV không tắt dần; tăng ngay khi tiêm xung bằng chuột, giảm khi `damping > 0`. |
| **Peaks** | Số cực đại cục bộ $u_i > u_{i-1}$, $u_i \ge u_{i+1}$ và $u_i > 0{,}15\cdot\max(\text{max\_amp}, 10^{-6})$ | Số đỉnh sóng phân biệt trên 15% biên độ cực đại. Va chạm hai soliton có thể tạm thời gộp thành 1 đỉnh rồi tách lại 2; `soliton_train` tối đa 5; nhiễu động dao động linh hoạt. |
| **Steps** | Bộ đếm `steps` | Tổng số lần gọi `substep` kể từ lần reset gần nhất (không phải thời gian vật lý; mỗi `step(dt)` cộng tối đa 16). |

## 5. Thí nghiệm gợi ý

1. **Va chạm đàn hồi và các đại lượng bảo toàn** — Chọn preset `two_soliton` (hoặc `single_soliton` rồi đặt `amplitude1 = 1.4`, `amplitude2 = 0.7` không áp dụng cho preset đơn). Quan sát vệt chéo của soliton cao ($A_1=1{,}4$) đuổi kịp soliton thấp ($A_2=0{,}7$), ghi lại `Max Amplitude`, `L2 Norm`, `Mass`, `Peaks` trước – trong – sau va chạm. *Câu hỏi:* sau khi tách ra, `Peaks` có trở lại 2 và `Mass`, `L2 Norm` có giữ nguyên trong sai số nhỏ không? Thử tăng `amplitude2` lên 1,4 để so sánh va chạm đối xứng.
2. **Tốc độ soliton tỉ lệ biên độ và tán sắc** — Chọn `single_soliton`, lần lượt đặt `amplitude1 = 0.8` rồi `2.0`, hoặc chọn `soliton_train` ($A=1{,}1$ với 5 đỉnh giảm dần từ trái sang phải). Quan sát độ dốc vệt trên kymograph và đối chiếu công thức $c = 2\cdot\text{disp}\cdot\text{nl}\cdot A$. *Câu hỏi:* khi tăng `dispersion` hoặc `nonlinearity` lên gấp đôi, độ dốc vệt và khoảng cách giữa các lần vượt nhau thay đổi thế nào? Thử `damping = 0.02` để thấy biên độ và tốc độ suy giảm dần.
3. **Sóng vỡ và nhiễu động KdV** — Chọn `wave_breaking` ($A_1=1{,}6$, $A_2=0{,}8$) để xem bậc thềm tanh và gò `sech²` phân rã thành chùm soliton kèm các gợn tán sắc; sau đó chuyển sang `kdv_turbulence` ($A_1=1{,}0$) và thử đổi `seed` (ví dụ 7, 99, 1337). *Câu hỏi:* với cùng `amplitude1`, hạt giống nào tạo nhiều đỉnh ổn định (`Peaks`) lâu hơn, và khi bật `damping = 0.03` thì `Mass` cùng `L2 Norm` giảm theo quy luật nào?

## 6. Hạn chế của mô hình

- Miền 1D tuần hoàn cố định $N=256$, $L=64$ ($\Delta x=0{,}25$) chỉ hỗ trợ **soliton nén dương** ($u \ge 0$) của KdV; không có soliton tối, không có hiệu ứng đa chiều hay nhớt vật lý tạo sốc kỷ luật.
- Hàm khởi tạo `add_soliton` dùng $\kappa=\sqrt{\text{nl}\cdot A/2}$ **không chia cho `disp`**, nên khi `dispersion` lệch xa 1, xung `sech²` ban đầu không phải nghiệm chính xác và sẽ phát xạ sóng tán sắc nhỏ trong lúc tự hiệu chỉnh.
- Tách toán tử Strang kết hợp RK4 và sai phân trung tâm có giới hạn tối đa 16 bước con mỗi lần chia bước; các tham số `dispersion`, `nonlinearity`, `damping`, `dt`, `time_scale` đổi trực tiếp không reset, còn `amplitude1`, `amplitude2`, `seed` kích hoạt reset toàn bộ trường và lịch sử.
- `damping` chỉ là hệ số nhân suy giảm đồng nhất sau mỗi bước Strang, không phải mô hình ma sát/nhớt phân bố theo không gian; `Peaks` dùng ngưỡng tương đối 15% nên có thể bỏ sót gợn nhỏ hoặc gộp đỉnh khi chồng chập.
- Kymograph chỉ lưu 192 hàng gần nhất trong bộ đệm vòng và chuẩn hóa màu theo `peak = max(0.2, max(hist))` trên miền `[-0.35·peak, 1.05·peak]`; khi biên độ giảm mạnh do `damping` lớn, ảnh hiển thị có thể bị tối màu hơn thực tế.
