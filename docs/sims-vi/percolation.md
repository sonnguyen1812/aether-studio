# Thấm & cụm liên kết (Percolation & Clusters)

Mô phỏng thấm nút (site) và thấm cạnh (bond) hai chiều trên lưới vuông, minh họa chuyển pha hình học tại ngưỡng tới hạn `p_c ≈ 0.5927` và sự hình thành cụm xuyên mạng (spanning cluster). Mã nguồn: `crates/aether-core/src/sims/percolation.rs`.

## 1. Hiện tượng quan sát được

- Lưới vuông cố định `96 × 96` (tổng `N = 9216` nút), mỗi nút chiếm giữ được vẽ thành chấm tròn (bán kính `max(0.4·cell_size, 1 px)`), các nút liên thông kề 4 hướng được nối bằng đoạn thẳng mảnh.
- Mỗi cụm liên thông nhận một sắc độ riêng theo tỉ lệ vàng (`hsv((id·0.618) mod 1, 0.65, 0.55 + 0.35·√(size/largest))`); cụm xuyên mạng tô vàng `[1.0, 0.88, 0.25]` (khi bật *Show Spanning*), cụm lớn nhất tô xanh lam ngọc `[0.25, 0.92, 1.0]` (khi bật *Highlight Largest*).
- Dưới ngưỡng `p_c`, màn hình đầy các đảo nhỏ rời rạc. Vượt `p_c`, một cụm khổng lồ nối hai biên đối diện xuất hiện đột ngột (chuyển pha liên thông).
- Thanh ngang phía dưới lưới hiển thị `p` hiện tại (vạch xanh lá) so với `p_c = 0.5927` (vạch đỏ).
- Nhấp hoặc kéo chuột trên lưới để bật/tắt từng ô (thao tác sẽ tính lại nhãn cụm).

## 2. Cơ chế vật lý / toán học

- **Phương trình trong META:** `p_c(site, square) = 0.592746; P_inf = S_max / N`.
- **Ngưỡng tới hạn** dùng hằng số `PC = 0.5927` (giá trị chính xác của thấm nút trên mạng vuông là `0.592746…`, code làm tròn 4 chữ số).
- **Sinh trạng thái** (mỗi lần `generate()`): RNG xorshift64 khởi tạo với `seed.max(1) ^ 0x9e3779b97f4a7c15`; sinh trước bảng `weights[i] ∈ [0, 1)` cho toàn bộ `N` ô rồi mới sinh `occ`/`bonds`:
  - `site`: mỗi nút có `occ[i] = 1` với xác suất `p`.
  - `bond`: mỗi ô `i` có một cạnh sang phải (bit 1) và một cạnh xuống dưới (bit 2), mỗi cạnh được mở độc lập với xác suất `p`; nút được đánh dấu chiếm giữ nếu có ít nhất một cạnh nối tới nó. Liên thông chỉ được tính qua các cạnh đã mở.
  - `invasion`: bắt đầu với duy nhất nút `0` (góc trên-trái) được chiếm; các ô kề chưa chiếm vào `frontier`; mỗi bước `invade_one()` chiếm ô trong `frontier` có `weights[idx]` nhỏ nhất (thấm xâm lấn kiểu lấp đầy ưu tiên/priority-flood). Không có bẫy khí (trapping).
  - `sweep`: sinh lại lưới mỗi khi bộ tích lũy đạt 1, thay đổi `p` theo bước `±0.02`, đảo chiều tại `0` và `1`, giữ nguyên `p` và hướng quét sau khi `generate()`.
- **Gán nhãn cụm:** Union-Find (nén đường đi) duyệt từng ô chiếm giữ theo thứ tự hàng-cột, gộp với hai láng giềng trái `i-1` và trên `i-G` nếu `connected()`. Mỗi gốc tập nhận `cluster_id` mới; kích thước cụm và các cờ chạm biên (trái/phải/trên/dưới) được tích lũy.
- **Phát hiện cụm xuyên mạng:** cụm chạm **cả biên trái lẫn phải** HOẶC **cả biên trên lẫn dưới** thì được đánh dấu `spans = true`.
- **Thời gian mô phỏng:** `dt_eff = min(dt, 0.1) · time_scale`; nếu `dt_eff ≤ 0` thì dừng bước cập nhật.
  - `invasion`: `acc += dt_eff · growth_rate`, mỗi khung hình chiếm tối đa `n = min(⌊acc⌋, 256)` ô, cộng dồn vào `steps`, rồi `relabel()`.
  - `sweep`: `acc += dt_eff · growth_rate · 0.05`; cứ mỗi lần `acc ≥ 1.0` thì tăng/giảm `p` 0.02 và sinh lại lưới.
  - `site`/`bond`: tĩnh theo thời gian, chỉ thay đổi khi người dùng đổi tham số hoặc vẽ tay.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa control | Nhãn (VI) | Kiểu | Miền / bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `occupancy` | Mật độ chiếm giữ p | range | `0.0 – 1.0`, bước `0.005` | `0.5927` (`PC`) | Xác suất chiếm nút/cạnh; đổi giá trị sẽ sinh lại lưới ngay. |
| `seed` | Hạt giống | range | `1 – 9999`, bước `1` | `1337` | Khóa RNG; đổi sẽ sinh lại lưới. |
| `cell_size` | Kích thước ô | range | `2 – 12`, bước `1` | `6` | Kích thước pixel mỗi ô mạng khi vẽ (không sinh lại). |
| `show_spanning` | Hiển thị cụm xuyên mạng | toggle | `bool` | `true` | Tô vàng cụm xuyên mạng. |
| `mode` | Chế độ | select | `site`, `bond`, `invasion`, `sweep` | `site` | Kiểu thấm / chế độ tiến trình; đổi sẽ sinh lại lưới. |
| `growth_rate` | Tốc độ mọc | range | `0.1 – 20.0`, bước `0.1` | `2.0` | Tốc độ chiếm ô ở chế độ `invasion` / tốc độ quét `p` ở `sweep`. |
| `highlight_largest` | Làm nổi cụm lớn nhất | toggle | `bool` | `true` | Tô xanh lam ngọc cụm lớn nhất. |
| `time_scale` | Tốc độ thời gian | range | `0.0 – 4.0`, bước `0.05` | `1.0` | Hệ số nhân `dt_eff` (đặt `0` để tạm dừng tiến trình). |
| `reset` | Reset (nút bấm) | button | — | — | Gọi `generate()` với seed và tham số hiện tại. |

**Preset mặc định (`PRESETS`):**

| id | Tên | Thiết lập trong code |
|---|---|---|
| `random_site` | Nút ngẫu nhiên | `p = PC`, chế độ `site`, bật `show_spanning` và `highlight_largest`. |
| `spanning` | Cụm xuyên mạng | `p = 0.68`, chế độ `site`, bật `show_spanning` và `highlight_largest` (gần chắc chắn có cụm xuyên mạng). |
| `threshold` | Gần ngưỡng tới hạn | Trong code xử lý chung nhánh với `random_site`: đặt `p = PC`, chế độ `site` (cùng tham số, khác seed người dùng đang dùng). |
| `invasion` | Mọc xâm lấn | `p = 0.55`, chế độ `invasion`, `growth_rate = 4.0`, bật `show_spanning`; chạy sẵn 80 bước xâm lấn trước khi vẽ. |
| `lattice` | Các cụm mạng tinh thể | `p = 0.5`, chế độ `bond`, bật `show_spanning` và `highlight_largest`. |

## 4. Chỉ số đo lường (metrics) và cách đọc

- **Occupied Fraction** (`occ / N`, 3 chữ số thập phân): tỉ lệ nút đang chiếm giữ; ở `site` xấp xỉ `p`, ở `bond` lớn hơn `p` do nút được kích hoạt khi có cạnh, ở `invasion` tăng dần theo quá trình mọc.
- **Cluster Count**: số cụm liên thông hiện có; thường đạt cực đại dưới hoặc gần ngưỡng rồi giảm mạnh khi các cụm nhập lại thành cụm khổng lồ.
- **Largest Cluster**: số nút của cụm lớn nhất (cũng là chỉ số chính `primary_metric`). Nhảy bậc rõ quanh `p_c`.
- **Spanning** (`1` nếu có cụm xuyên mạng, `0` nếu không): cờ nhị phân báo đã vượt ngưỡng hình học trên mạng hữu hạn.
- **Order Parameter** (`Largest / N`, 4 chữ số thập phân): tham số trật tự `P_inf = S_max / N`; `≈ 0` dưới ngưỡng, tăng liên tục lên `1` khi `p → 1`.
- **Steps**: số bước xâm lấn đã thực hiện (hoặc số lần quét `p`) kể từ lần sinh lưới gần nhất.

## 5. Thí nghiệm gợi ý

1. **Quét qua ngưỡng tới hạn (site):** chọn preset `random_site` (`p = PC`), chuyển sang chế độ `site`, đặt `time_scale = 0`, kéo `occupancy` lần lượt `0.55 → 0.58 → 0.5927 → 0.61 → 0.65` (có thể bấm `reset` sau mỗi bước để cùng seed). Quan sát `Largest Cluster`, `Spanning` và `Order Parameter`: nhánh xuyên mạng xuất hiện khi nào? Với lưới hữu hạn `96×96`, cụm xuyên xuất hiện ngay tại đúng `p = 0.5927` chưa, hay xác suất xuyên mạng biến đổi mềm quanh `p_c`? Thử đổi `seed` vài lần tại `p = 0.5927` để thấy dao động thống kê hữu hạn cỡ mẫu.
2. **So sánh thấm nút và thấm cạnh:** áp dụng preset `lattice` (`bond`, `p = 0.5` — gần ngưỡng lý thuyết của thấm cạnh mạng vuông) rồi bấm `reset` vài lần với `seed` khác nhau; sau đó đổi sang chế độ `site` với `p = 0.5` (KHÔNG đặt `p = 0.5927`). So sánh `Spanning` và `Order Parameter` giữa hai kiểu: tại sao `bond` ở `p = 0.5` thường xuyên xuyên mạng hơn `site` ở `p = 0.5`? Tăng `p` thêm từng bước 0.05 để ước lượng ngưỡng thực nghiệm của từng kiểu.
3. **Mọc xâm lấn và quét động:** áp dụng preset `invasion` (`growth_rate = 4.0`, đã chạy sẵn 80 bước). Quan sát cụm mọc lan từ góc trên-trái theo đường ưu tiên trọng số thấp, theo dõi `Steps`, `Largest Cluster` và thời điểm `Spanning = 1`; sau đó chuyển `mode` sang `sweep` với `growth_rate = 2.0` và `time_scale = 1.0`, xem `p` tự quét qua lại `0 ↔ 1` theo bước `0.02` (khoảng `0.1 s` mỗi bước quét ở tốc độ mặc định) và quan sát cụm xuyên mạng bật/tắt lặp lại mỗi chu kỳ.

## 6. Hạn chế mô hình

- Lưới nhỏ cố định `96 × 96` (không đổi kích thước theo cửa sổ hay tham số) nên chỉ là hiệu ứng hữu hạn: chuyển pha bị làm mượt, vị trí xuyên mạng dao động quanh `p_c` tùy seed (trên thực tế cần `p > p_c` ví dụ `0.68` mới gần như chắc chắn xuyên mạng).
- Biên cố định và lưới không tuần hoàn; kích thước cụm không có phân bố lũy thừa quy mô lớn do `N` hạn chế.
- Chế độ `invasion` không mô hình hóa bẫy khí (trapping): chất lưu chiếm trọn mọi ô tới khi lấp đầy toàn lưới, không dừng ở ngưỡng thấm.
- Tọa độ con trỏ cho thao tác vẽ tay được chuẩn hóa cố định `800 × 600`, có thể lệch nếu khung hiển thị khác đáng kể.
- Các preset không đặt lại `seed`, `cell_size`, `time_scale`; `random_site` và `threshold` dùng cùng tham số trong code.
- Màu cụm sinh theo trình tự gán ID khi quét lưới nên đổi seed có thể đổi phổ màu dù cấu trúc thống kê tương đương.
