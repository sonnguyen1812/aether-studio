# Ánh xạ hỗn loạn & phân nhánh (`chaos_map`)

- **Danh mục**: Hỗn loạn
- **Mô tả ngắn**: Các ánh xạ rời rạc Logistic, Hénon, Standard và Tent với giản đồ phân nhánh, đường số mũ Lyapunov và biểu đồ mạng nhện (cobweb).
- **Phương trình (META)**: `x_{n+1} = r x_n (1 − x_n); Hénon: x' = 1 − a x² + y, y' = 0.3x; Standard: p' = p + K sin θ`
- **Bảng màu mặc định**: `copper`

## 1. Hiện tượng quan sát được trên màn hình

- **Giản đồ phân nhánh (`bifurcation`)**: Trên nền tối, các chấm màu đồng (`COPPER`) xếp thành các nhánh cong từ trái sang phải. Khi tham số điều khiển tăng dần, một nhánh tách đôi thành 2, 4, 8 nhánh rồi hòa vào dải điểm dày đặc thể hiện vùng hỗn loạn, xen kẽ những cửa sổ ổn định hẹp.
- **Đường số mũ Lyapunov (`lyapunov`)**: Một đường cong liên tục quét ngang màn hình, đổi màu tại đường tham chiếu `λ = 0` (màu xanh lá mờ): đoạn trên 0 màu đồng (`λ > 0`, hỗn loạn), đoạn dưới 0 màu xanh lam (`λ ≤ 0`, tuần hoàn/ổn định).
- **Biểu đồ mạng nhện (`cobweb`)**: Đường cong hàm ánh xạ màu xanh lam cắt đường chéo `y = x` màu xanh lá; từ điểm đầu `x0`, đường bậc thang màu đồng bước dọc tới đồ thị rồi ngang tới `y = x`, cuối cùng dừng ở chấm tròn màu kem (`PARCH`). Ở chế độ tuần hoàn, bậc thang khép kín thành đa giác; ở vùng hỗn loạn, bậc thang chạy rối khắp miền giá trị.
- **Tương tác chuột**: Kéo chuột trái ngang để quét tham số `r / a / K` (hoặc `x0` ở chế độ Cobweb); cuộn chuột chỉnh `r` từng bước `±0.05`.

## 2. Cơ chế vật lý / toán học

Đây là hệ động lực rời rạc 1 hoặc 2 chiều với bước lặp $n \to n+1$:

- **Logistic**: $x_{n+1} = r x_n (1 - x_n)$, miền $x \in [0, 1]$, $r \in [2.4, 4.0]$ (`eff_r` kẹp `[0, 4]`).
- **Tent (lều)**: $x_{n+1} = r \min(x_n, 1 - x_n)$ (tức $r x_n$ nếu $x_n < 0.5$, ngược lại $r(1 - x_n)$), miền $x \in [0, 1]$, $r \in [1.0, 2.0]$ (`eff_r` kẹp `[0, 2]`).
- **Hénon**: $x_{n+1} = 1 - a x_n^2 + y_n$, $y_{n+1} = 0.3 x_n$ (hệ số $b = 0.3$ cố định), miền $x \in [-1.5, 1.5]$, $a \in [0.8, 1.4]$ (`eff_r` kẹp `[0, 1.5]`).
- **Standard**: $p' = p + K \sin\theta$, $\theta' = \operatorname{wrap}_{[-\pi, \pi)}(\theta + p')$, với $K = r$, miền $\theta \in [-\pi, \pi]$, $K \in [0, 2\pi]$ (`eff_r` giữ nguyên `r`, slider kẹp `[0, 6.5]`).

**Thuật toán tính lại (`recompute`)** — không tiến hóa theo thời gian (`step()` rỗng), toàn bộ kết quả được tính ngay khi đổi tham số:
1. Khởi đầu từ $(x_0, 0)$ với $x_0$ kẹp trong `[0.001, 0.999]`, bỏ qua `transient` bước quá độ.
2. Lặp thêm `iterations` bước, lưu dãy `x` vào bộ đệm vòng tối đa 256 điểm gần nhất (tự đặt lại $x = x_0, y = 0$ nếu $|x| > 10^6$ hoặc không hữu hạn).
3. **Ước lượng số mũ Lyapunov**: chạy song song hai quỹ đạo lân cận lệch ban đầu $\varepsilon = 10^{-7}$; sau mỗi bước cộng $\ln(\|\delta_{n+1}\| / \varepsilon)$ và tái chuẩn hóa độ lệch về độ dài $\varepsilon$ dọc theo vectơ sai khác $(dx, dy)$.
4. **Phân loại chế độ**: đặt `chaotic = lyap > 0.01`; nếu không hỗn loạn, dò chu kỳ `p` từ 1 đến 32 trên tối đa 64 điểm cuối của bộ đệm với dung sai `1e-5` (mặc định `p = 1` nếu không khớp).
5. **Ba chế độ vẽ**: Bifurcation quét `clamp(w/2, 60, 380)` cột trên `r_range`, mỗi cột bỏ `min(transient, 100)`, chạy `min(iterations, 60)` rồi vẽ `clamp(2*resolution, 1, 8)` điểm; Lyapunov quét `clamp(w/2, 80, 420)` cột, tính `lyap_at` với `min(transient, 120)` và `min(iterations, 120)` trên trục tung `[-2.0, 1.2]`; Cobweb vẽ đường chéo `y = x`, đồ thị `180` đoạn trên `x_range` và bậc thang từ bộ đệm `orbit`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn giao diện | Ý nghĩa | Miền / tùy chọn | Mặc định |
|---|---|---|---|---|
| `map` | Map | Chọn ánh xạ rời rạc (đổi map sẽ tự đặt lại `r` về mặc định của map) | `logistic` (3.7), `henon` (1.4), `standard` (1.2), `tent` (1.9) | `logistic` |
| `r` | r / a / K | Tham số điều khiển $r$, $a$ hoặc $K$ | `0.0 – 6.5` (bước `0.001`) | `3.7` |
| `x0` | Initial x0 | Giá trị đầu của quỹ đạo $x$ (hoặc góc $\theta$ ở Cobweb) | `0.001 – 0.999` (bước `0.001`) | `0.4` |
| `iterations` | Iterations | Số bước lặp thu thập quỹ đạo sau quá độ | `10 – 1000` (bước `10`) | `120` |
| `transient` | Transient | Số bước quá độ bỏ đi trước khi ghi quỹ đạo | `0 – 1000` (bước `10`) | `200` |
| `view` | View | Chế độ hiển thị | `bifurcation`, `cobweb`, `lyapunov` | `bifurcation` |
| `resolution` | Resolution | Số mẫu vẽ mỗi cột ở Bifurcation (`2 × resolution` điểm) | `1 – 4` (bước `1`) | `2` |
| `seed` | Seed | Hạt giống lưu cấu hình (không ảnh hưởng quỹ đạo tất định) | `1 – 10000` (bước `1`) | `1337` |

**Cấu hình mẫu (`apply_preset`)** — mọi preset đặt nền `map = logistic`, `x0 = 0.4`, `iterations = 120`, `transient = 200`, `resolution = 2` rồi ghi đè các trường sau:

- `logistic_bifurcation` — **Phân nhánh Logistic**: `view = bifurcation`, `r = 3.7`.
- `period_doubling` — **Nhân đôi chu kỳ**: `view = cobweb`, `r = 3.2` (bậc thang khép thành chu kỳ 2).
- `chaos_windows` — **Hỗn loạn & cửa sổ ổn định**: `view = lyapunov`, `r = 3.9`, `iterations = 240`.
- `henon_attractor` — **Hấp dẫn Hénon**: `map = henon`, `view = cobweb`, `r = 1.4`, `x0 = 0.1`.
- `cobweb_plot` — **Biểu đồ mạng nhện**: `view = cobweb`, `r = 3.8`, `x0 = 0.2`.

## 4. Chỉ số đo lường và cách đọc

Chỉ số chính (`primary_metric`) là **`Lyapunov λ`**:

- **`Map`**: tên ánh xạ đang chạy (`Logistic`, `Hénon`, `Standard`, `Tent`).
- **`r / a / K`**: giá trị tham số hiện tại (4 chữ số thập phân).
- **`Lyapunov λ`**: số mũ Lyapunov ước lượng có dấu (`+`/`-`). Đọc nhanh: `λ > 0.01` biểu thị hai quỹ đạo lân cận tách xa theo cấp số nhân → hỗn loạn; `λ < 0` biểu thị co hút về chu kỳ ổn định; `λ ≈ 0` là biên chuyển pha (phân nhánh/tuần hoàn trung tính).
- **`Orbit Mean`**: trung bình cộng của `x` trên `iterations` bước (với Logistic `r = 4`, kỳ vọng tiến về `0.5`).
- **`Regime`**: `"Chaotic"` nếu `λ > 0.01`, ngược lại `"Period-p"` (ví dụ `Period-1` tại `r = 2.8`, `Period-2` tại `r = 3.2`).
- **`Points Plotted`**: tổng số hình học đã vẽ ở khung hình gần nhất (số chấm mẫu ở Bifurcation, số cột ở Lyapunov, số bước bậc thang cộng thêm ở Cobweb).

## 5. Thí nghiệm gợi ý

1. **Lộ trình nhân đôi chu kỳ**: chọn preset `logistic_bifurcation` để xem toàn cảnh, sau đó chuyển preset `period_doubling` (`r = 3.2`, Cobweb) và kéo chuột hoặc cuộn chuột tăng `r` qua `3.5`, `3.8`, `3.83`. *Quan sát*: bậc thang chuyển từ chu kỳ 2 → 4 → dải hỗn loạn; ở `r ≈ 3.83` xuất hiện cửa sổ chu kỳ 3. *Câu hỏi*: vì sao chỉ thay đổi nhỏ của `r` quanh `3.5` đã làm số nhánh tăng gấp đôi liên tiếp?
2. **Đọc đường Lyapunov và cửa sổ ổn định**: chọn preset `chaos_windows` (`view = lyapunov`, `iterations = 240`), quan sát các đoạn đồng (`λ > 0`) xen kẽ các vùng xanh lam tụt xuống dưới `λ = 0`. *Câu hỏi*: tại sao trong vùng hỗn loạn tổng thể của Logistic vẫn có những khoảng `λ < 0` hẹp (cửa sổ tuần hoàn)?
3. **So sánh ánh xạ 2D và độ nhạy `x0`**: chọn `henon_attractor` (`map = henon`, `r = 1.4`, `x0 = 0.1`) rồi đổi sang `map = standard` với `r = 1.2`, sau đó thử đổi `x0` giữa `0.2` và `0.2001` ở `logistic` với `r = 3.8` (`cobweb_plot`). *Quan sát*: `Orbit Mean` và `Lyapunov λ` thay đổi thế nào khi chỉ dịch `x0` rất nhỏ; đối chiếu đồ thị `f(x)` và đường `y = x` ở Cobweb. *Câu hỏi*: vì sao hai quỹ đạo gần như trùng nhau ban đầu lại tách hoàn toàn sau vài chục bước ở vùng hỗn loạn?

## 6. Hạn chế mô hình

- `seed` chỉ được lưu tham số, không gây nhiễu hay thay đổi quỹ đạo vì các ánh xạ hoàn toàn tất định từ `x0` và `r`.
- Ở Bifurcation và Lyapunov, `transient` và `iterations` bị giới hạn trần khi vẽ (tối đa `100`/`60` và `120`/`120`), nên các chu kỳ lớn hoặc quá độ chậm có thể chưa hội tụ hết; Bifurcation chỉ vẽ tối đa `8` điểm/cột.
- Với ánh xạ 2D (Hénon, Standard), Bifurcation chỉ chiếu lên `x` (hoặc `θ`), còn Cobweb vẽ lát cắt `y = 0` của `advance(r, x, 0)`, không biểu diễn đầy đủ không gian pha 2 chiều.
- `metrics()` hiển thị `self.r` gốc thay vì `eff_r` sau khi kẹp, nên kéo `r` vượt miền hiệu dụng (ví dụ Hénon `> 1.5`, Tent `> 2.0`) có thể khiến giá trị hiển thị khác tham số thực tính.
- Dò chu kỳ chỉ xét đuôi 64 điểm, chu kỳ tối đa 32 và tự mặc định `Period-1` khi không khớp; đổi `resolution` không kích hoạt tính lại metrics cho tới lần vẽ kế tiếp.
