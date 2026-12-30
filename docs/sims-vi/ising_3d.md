# Mô Hình Ising 3D

Mô hình Ising cổ điển trên mạng lập phương 3 chiều tuần hoàn, cập nhật bằng thuật toán Monte Carlo Metropolis. Mô phỏng cho thấy từ hóa tự phát, vách đô-men và chuyển pha sắt từ–thuận từ quanh \(T_c \approx 4{,}51\,J\).

## 1. Hiện tượng quan sát được trên màn hình

- Mạng gồm \(L^3 = 10^3 = 1000\) spin \(s_i = \pm 1\) trên lưới lập phương \(10 \times 10 \times 10\) có điều kiện biên tuần hoàn, được vẽ dưới dạng 1000 chấm màu trong phép chiếu 3D có phối cảnh, sắp xếp theo độ sâu và tự xoay quanh trục đứng.
- Spin hướng lên (\(+1\)) màu đồng cam; spin hướng xuống (\(-1\)) màu xanh lam. Chấm gần mắt hơn lớn hơn và đậm hơn.
- Ở nhiệt độ thấp (\(T < T_c \approx 4{,}51\,J\), với \(J = 1\)): gần như toàn khối cùng màu, từ hóa tự phát \(|M| \approx 1\), hiếm khi thấy vách đô-men.
- Gần điểm tới hạn (\(T \approx 4{,}5\,J\)): xuất hiện các đám spin cùng chiều đủ kích thước, liên tục co giãn và nhảy múa trên mọi thang đo.
- Ở nhiệt độ cao (\(T > T_c\)): hai màu trộn lẫn ở thang vi mô, từ hóa trung bình gần 0 (trạng thái thuận từ).
- Khi bấm chuột vào khối 3D, chương trình lật một cột tiết diện \(3 \times 3\) xuyên qua toàn bộ 10 lớp \(z\) (tức \(3 \times 3 \times 10 = 90\) spin) quanh vị trí \(x, y\) vừa bấm.

## 2. Cơ chế vật lý và toán học

- Hamiltonian (từ `META`):
  \[
  H = -J \sum_{\langle ij \rangle} s_i s_j - h \sum_i s_i
  \]
  trong đó \(J\) là hằng số liên kết, \(h\) là từ trường ngoài, tổng \(\langle ij \rangle\) chạy qua các cặp láng giềng gần nhất (mỗi spin có 6 láng giềng: \(\pm x, \pm y, \pm z\)).
- Khi thử lật spin \(s_i \to -s_i\), độ biến thiên năng lượng là
  \[
  \Delta E = 2 s_i \left( J \sum_{j \in \text{nn}(i)} s_j + h \right).
  \]
  Xác suất chấp nhận lật: \(P = 1\) nếu \(\Delta E \le 0\), ngược lại \(P = \exp(-\Delta E / (k_B T))\), với \(k_B = 1\) và nhiệt độ đo theo đơn vị \(J/k_B\).
- Mỗi khung hình (`step`):
  1. `dt` được giới hạn trong \([0, 0{,}1]\) (nếu không hợp lệ thì dùng \(1/60\)).
  2. Tính \(\beta = 1/\max(T, 0{,}05)\) và dựng bảng tra `exp_tab` cho \(s \in \{-1, +1\}\) và tổng láng giềng \(\sum_\text{nn} s_j \in [-6, 6]\).
  3. Lặp `sweeps` lượt quét; mỗi lượt thực hiện \(N^3 = 1000\) lần thử: chọn ngẫu nhiên một chỉ số ô `idx = rng % 1000` (có hoàn lại), giải mã \(x, y, z\), tính tổng 6 láng giềng (tuần hoàn qua `% L`), rồi lật spin nếu `rng < p`.
  4. Cập nhật góc xoay camera (`angle += 0.012 · dt · time_scale`), gọi `compute()` và tăng `steps` thêm `sweeps · 1000`.
- Năng lượng trên mỗi spin được tính có hệ số \(1/2\) để tránh đếm cặp hai lần:
  \[
  e = \frac{1}{N^3} \sum_i \left( -\frac{J}{2} s_i \sum_{j \in \text{nn}(i)} s_j - h s_i \right), \qquad m = \frac{1}{N^3} \sum_i s_i.
  \]
- Thống kê chạy: mỗi lần `compute()` cộng \(m, m^2, e, e^2\) vào các bộ tích lũy từ lần reset gần nhất, rồi tính
  \[
  \chi = \frac{N^3 \,\mathrm{Var}(m)}{T}, \qquad C_v = \frac{N^3 \,\mathrm{Var}(e)}{T^2}.
  \]
- Giá trị \(T_c \approx 4{,}51\,J\) là nhiệt độ tới hạn của mạng lập phương 3D vô hạn; với \(L = 10\), chuyển pha bị làm trơn do hiệu ứng kích thước hữu hạn.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn hiển thị | Ý nghĩa | Miền / bước | Mặc định |
|---|---|---|---|---|
| `temperature` | Nhiệt độ | Nhiệt độ \(T\) theo đơn vị \(J/k_B\) | \(0{,}5\)–\(8{,}0\), bước \(0{,}05\) | Khai báo `ParamSpec`: \(4{,}5\); preset Sắt từ đặt \(2{,}0\) khi khởi tạo/reset |
| `coupling` | Hằng số liên kết J | Độ mạnh tương tác \(J\) | \(0{,}2\)–\(3{,}0\), bước \(0{,}05\) | \(1{,}0\) |
| `field` | Từ trường ngoài | Từ trường ngoài \(h\); dương thiên về spin \(+1\) | \(-2{,}0\)–\(2{,}0\), bước \(0{,}05\) | \(0{,}0\) |
| `sweeps` | Số lượt quét mỗi khung | Số lượt Metropolis mỗi khung hình (mỗi lượt 1000 lần thử lật) | \(1\)–\(10\), bước \(1\) | \(4\) |
| `time_scale` | Tốc độ thời gian | Tỉ lệ tốc độ xoay camera và tốc độ làm nguội của preset Quench; không làm thay đổi số lượt quét mỗi khung | \(0{,}1\)–\(3{,}0\), bước \(0{,}1\) | \(1{,}0\) |
| `seed` | Hạt giống | Hạt giống bộ sinh số ngẫu nhiên; đổi giá trị sẽ gọi `reset()` | \(1\)–\(9999\), bước \(1\) | \(1337\) |

- Đổi `coupling` hoặc `field` gọi `compute()` ngay lập tức (thêm một mẫu vào thống kê); đổi `seed` gọi `reset()`.
- Bấm chuột vào khối 3D: lật cột \(3 \times 3 \times 10 = 90\) spin quanh ô được chọn rồi gọi `compute()`.

**Các preset mẫu** (`apply_preset` đặt lại spin, RNG, `steps` và bộ tích lũy; giữ nguyên `coupling`, `field`, `sweeps`, `time_scale`, `seed`):

- `ferromagnetic` — *Trật tự sắt từ*: tất cả spin \(= +1\), \(T = 2{,}0\).
- `critical` — *Gần điểm tới hạn*: spin ngẫu nhiên \(\pm 1\) (xác suất 1/2), \(T = 4{,}5\).
- `paramagnetic` — *Thuận từ*: spin ngẫu nhiên \(\pm 1\), \(T = 7{,}0\).
- `domain_wall` — *Vách đô-men*: spin \(= +1\) khi \(x < 5\), \(= -1\) khi \(x \ge 5\) (vách phẳng tại \(x = 5\)), \(T = 2{,}5\).
- `quench` — *Quench nhiệt*: spin ngẫu nhiên \(\pm 1\), bắt đầu \(T = 7{,}0\); trong 240 khung đầu (`QUENCH_FRAMES = 240`) nhiệt độ giảm trơn từ \(7{,}0\) xuống \(1{,}5\) theo \(T = 7{,}0 - 5{,}5 f^2(3 - 2f)\) với \(f = \mathrm{clamp}(\text{quench\_t}/240, 0, 1)\) và `quench_t` tăng mỗi khung thêm `dt · 60 · time_scale` (ở 60 fps, `time_scale = 1`: khoảng 4 giây).

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Định nghĩa trong code | Cách đọc |
|---|---|---|
| Magnetization | \(m = \frac{1}{N^3}\sum_i s_i\), in dạng có dấu 3 chữ số thập phân; là chỉ số chính | \(|m| \approx 1\): trật tự sắt từ; \(m \approx 0\): thuận từ; đổi dấu đột ngột cho thấy đô-men đảo chiều |
| Energy per Spin | \(e = E/N^3\), 3 chữ số thập phân | Âm khi trật tự với \(J > 0\); tăng dần về 0 khi \(T\) tăng hoặc khi mạng mất trật tự |
| Susceptibility | \(\chi = N^3 \mathrm{Var}(m)/T\), lấy từ mẫu tích lũy từ lần reset cuối | Tăng vọt quanh \(T_c\) (độ cảm từ); giá trị lớn cho thấy biến động từ hóa mạnh |
| Heat Capacity | \(C_v = N^3 \mathrm{Var}(e)/T^2\), tích lũy từ lần reset cuối | Có đỉnh quanh \(T_c\) (nhiệt dung); phản ánh biến động năng lượng |
| Steps | Tổng số lần thử lật spin đã thực hiện, cộng `sweeps · 1000` mỗi khung | Dùng để so sánh tổng công tính toán; không phải số lần lật được chấp nhận |

Lưu ý: \(\chi\) và \(C_v\) là phương sai tích lũy của *toàn bộ* các mẫu kể từ lần reset gần nhất (gồm cả mẫu lúc reset và các trạng thái quá độ), không phải giá trị cân bằng tức thời.

## 5. Gợi ý thí nghiệm

1. **Quét nhiệt độ qua \(T_c \approx 4{,}51\,J\)**: chọn preset `critical` (hoặc `ferromagnetic`) với \(J = 1\), \(h = 0\), `sweeps = 4`; chạy quan sát rồi lần lượt đặt `temperature` = \(1{,}0\), \(2{,}5\), \(4{,}0\), \(4{,}5\), \(5{,}5\), \(7{,}0\). Ghi lại \(m\), \(e\), \(\chi\), \(C_v\) sau khi mạng ổn định (hoặc reset lại từng preset rồi chỉnh \(T\)). Quan sát \(|m|\) giảm mạnh và \(\chi\), \(C_v\) đạt cực đại gần \(T \approx 4{,}5\,J\). *Câu hỏi*: Đỉnh quan sát được rộng và lệch bao nhiêu so với \(4{,}51\,J\)? Nếu tăng `coupling` lên \(2{,}0\) thì \(T_c\) dự kiến dịch tới đâu (khoảng \(9{,}0\,J\), vượt thang nhiệt độ tối đa \(8{,}0\))?
2. **Vách đô-men và từ trường ngoài**: chọn preset `domain_wall` (\(T = 2{,}5\), \(J = 1\), \(h = 0\)); quan sát hai nửa đồng/xanh ban đầu rồi theo dõi vách tại \(x = 5\) (có thể bấm chuột để tạo thêm vách). Sau đó đặt `field = +0{,}5` rồi `+1{,}0`, và thử đảo sang `-1{,}0`. *Câu hỏi*: Từ trường ngoài đẩy vách và làm \(m\) tiến về \(+1\) hay \(-1\) như thế nào? Vì sao cấu hình vách phẳng ban đầu chậm thay đổi hơn khi \(T = 2{,}5\) so với gần \(T_c\)?
3. **Quench nhiệt và tốc độ làm nguội**: chọn preset `quench`, chạy với `time_scale = 1{,}0` (nguội \(7{,}0 \to 1{,}5\) trong khoảng 4 giây), rồi so sánh `time_scale = 0{,}3` (nguội chậm ~13 giây) và `3{,}0` (nguội nhanh ~1,3 giây), thử thêm `sweeps = 10` hoặc đổi `seed`. *Câu hỏi*: Làm nguội chậm hơn có tạo ít vách đô-men và đô-men lớn hơn không? Vì sao kết quả cuối phụ thuộc vào `seed`?

## 6. Hạn chế mô hình

- Mạng hữu hạn \(10^3 = 1000\) spin với biên tuần hoàn: không có chuyển pha sắc nét thực sự; \(T_c\) hiệu dụng bị dịch và làm trơn do hiệu ứng kích thước hữu hạn.
- Metropolis lật từng spin một, chọn ô ngẫu nhiên có hoàn lại: có tương quan giữa các bước và chậm lại gần điểm tới hạn (critical slowing down); không có thuật toán cập nhật cụm như Wolff hay Swendsen–Wang.
- \(\chi\) và \(C_v\) dùng phương sai tích lũy từ lần reset cuối, gồm cả trạng thái quá độ, không loại bỏ giai đoạn cân bằng và không hiệu chỉnh tự tương quan; đổi `coupling`/`field` hoặc bấm chuột cũng thêm mẫu vào thống kê.
- Mô hình tĩnh, cổ điển (\(k_B = 1\)), không có động lực học thời gian thực, hiệu ứng lượng tử hay vận chuyển; nhiệt độ trong preset Quench tự động ghi đè giá trị `temperature` trong lúc làm nguội.
- Trực quan hóa là phép chiếu điểm có phối cảnh và sắp xếp theo độ sâu, không mô phỏng che khuất vật lý; bấm chuột lật cả cột \(3 \times 3 \times 10\) chứ không phải một cụm \(2 \times 2 \times 2\).
