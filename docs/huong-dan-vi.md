# Hướng dẫn sử dụng Aether (Tiếng Việt)

> Hướng dẫn thao tác nhanh cho studio vật lý tính toán **Aether** chạy trên trình duyệt và phần chơi chi tiết cho mô phỏng **Nấm nhầy *Physarum polycephalum*** (`slime_mold`).

---

## 1. Giới thiệu Aether

**Aether — Vật lý tính toán** là một studio tương tác chạy hoàn toàn trên trình duyệt (giao diện ES module thuần + Canvas2D, engine mô phỏng viết bằng Rust an toàn biên dịch sang WebAssembly). Bộ sưu tập hiện có **83 mô phỏng** thuộc nhiều lĩnh vực như Hấp dẫn, Chất lưu, Sóng, Hỗn loạn, Mẫu hình, Hóa học, Điện từ, Từ học, Plasma, Phân dạng, Lượng tử, Xác suất – Thống kê, Cơ học, Hệ phức hợp, Sinh thái, Sinh học, Quang học, Tăng trưởng, Địa vật lý, Âm học, Nhiệt động và Tương đối — trong đó có các mô phỏng tiêu biểu được bổ sung như `double_pendulum`, `bz_reaction`, `kelvin_helmholtz`, `turing`, `hopfield`, `rayleigh_benard` và `ising_3d`; mỗi mô phỏng đều có tài liệu tiếng Việt riêng trong thư mục `docs/sims-vi/`.

Mỗi mô phỏng đi kèm phương trình chủ đạo, các cấu hình mẫu (preset), thanh trượt tham số cập nhật trực tiếp, 12 bảng màu khoa học, đồ thị và bảng chỉ số đo lường, nút xuất dữ liệu (PNG/CSV/JSON), xuất/nhập trạng thái JSON (Export/Import State JSON), sổ thí nghiệm lưu cục bộ và bảng giải thích hiện tượng. Ứng dụng cũng đăng ký service worker để xem lại khi rảnh mạng.

Khi chạy kèm máy chủ cục bộ, máy chủ cung cấp các điểm cuối HTTP `/health` (kiểm tra tình trạng hoạt động) và `/api/sims` (trả về danh sách mô phỏng hiện có) cho studio và công cụ dòng lệnh.

---

## 2. Bố cục giao diện

Giao diện chia thành 3 vùng chính:

### 2.1. Thanh trên cùng (Topbar)
- **Logo Aether — Vật lý tính toán** ở góc trái.
- **Hộp chọn mô phỏng** kèm nhãn lĩnh vực và **nút gắn sao yêu thích** cho mô phỏng hiện tại.
- **Nút Mô phỏng / Điều khiển**: bật/tắt cột trái và cột phải trên màn hình nhỏ.
- **Chỉ báo FPS** và **Chỉ báo Credit** (hiển thị khi máy chủ cung cấp `/credit.json`).
- **Nút đổi ngôn ngữ VI/EN**, **nút Lệnh** (mở bảng lệnh nhanh, phím tắt `Ctrl+K` / `Cmd+K`), **nút Chia sẻ liên kết** (sao chép URL dạng `?sim=&preset=&lang=`) và **nút đổi giao diện** (chuyển giữa nền tối mặc định và nền giấy Archive Paper; lưu trong `localStorage`).
- **Nhóm điều khiển phát**: Bước một khung (`.`), Chạy / Tạm dừng (`Space`), Đặt lại (`R`), Toàn màn hình (`F`).

### 2.2. Cột trái — Lĩnh vực & Khám phá
- **Ô tìm kiếm mô phỏng**: lọc theo tên, lĩnh vực hoặc mã mô phỏng (nhấn `/` để trỏ nhanh).
- **Nút chỉ hiện Yêu thích**: bật/tắt lọc danh sách chỉ gồm các mô phỏng đã đánh dấu sao.
- **Danh sách nhóm**: **Gần đây** (tối đa 6 mô phỏng mở gần nhất), **Yêu thích**, và toàn bộ mô phỏng theo từng **Lĩnh vực**.
- **Chân cột**: nhắc nhanh các phím tắt chính (`Space`, `R`, `.`, `F`).

### 2.3. Khung mô phỏng ở giữa
- **Vùng canvas (`#sim-canvas`)**: nơi hiển thị và tương tác trực tiếp với mô phỏng.
- **Dải dưới khung mô phỏng**: hiển thị **phương trình chủ đạo** và các thẻ **chỉ số trực tiếp** (`metric-strip`).

### 2.4. Cột phải — Cấu hình, Đo lường & Giải thích
Từ trên xuống dưới gồm:
1. **Cấu hình mẫu**: các điểm khởi đầu đã lưu; bấm để nạp (đặt lại lịch sử đồ thị) hoặc chuyển bằng `[` / `]`; chỉnh bất kỳ tham số nào sẽ bỏ đánh dấu cấu hình mẫu đang chọn.
2. **Tham số**: thanh trượt, hộp chọn và công tắc cập nhật trực tiếp vào engine.
3. **Bảng màu**: đổi bảng màu hiển thị trường (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`).
4. **Đo lường & Lịch sử chỉ số**:
   - **Đồ thị đo lường**: đường diễn biến chỉ số chính (mặc định giữ 90 mẫu gần nhất) kèm giá trị hiện tại.
   - **Nút sao chép CSV chỉ số**: chép bảng chỉ số hiện tại vào bộ nhớ tạm dạng CSV.
   - **Bảng chỉ số**: giá trị đo lường chi tiết của mô phỏng đang chọn.
   - **Lịch sử chỉ số**: đồ thị lịch sử riêng cho chỉ số chính (lưu tối đa 300 mẫu gần nhất) kèm nút **Xuất CSV** tải tệp `metric-history-<id>.csv` gồm các cột `step,metric,value`.
5. **Xuất & Dữ liệu**:
   - **PNG**: tải ảnh khung hình hiện tại (`aether-<id>.png`).
   - **CSV**: tải lịch sử đo lường của đồ thị chính (`aether-<id>-telemetry.csv`, gồm các cột `timestamp_ms,iso_timestamp,<chỉ-số-chính>`).
   - **Xuất trạng thái JSON (Export State JSON)**: tải tệp `aether-state-<id>-<thời-gian>.json` chứa mô phỏng, preset, bảng màu, seed, tham số và toàn bộ sổ thí nghiệm.
   - **Nhập trạng thái JSON (Import State JSON)**: khôi phục trạng thái từ tệp JSON (kiểm tra mã mô phỏng và tùy chọn hợp lệ, kẹp tham số trong miền cho phép và gộp sổ thí nghiệm theo `id`, tối đa 40 mục).
   - **Ghi lại**: ghi mẫu đo lường mỗi 200 ms (cả chỉ số chính lẫn toàn bộ chỉ số hiện tại) rồi tải tệp `aether-recording-<id>-<thời-gian>.csv` (`time_s, metric_key, value`) khi bấm dừng.
   - **Chia sẻ liên kết / Sao chép URL**: nút **Chia sẻ liên kết** trên thanh trên cùng hoặc **Sao chép URL** trong bảng Xuất sẽ sao chép liên kết chia sẻ dạng `?sim=<id>&preset=<preset>&lang=<vi|en>` kèm thông báo nổi (toast). Ngoài ra, mọi thay đổi về mô phỏng, bảng màu, cấu hình mẫu và tham số cũng tự đồng bộ trực tiếp vào hash URL `#sim=...&colormap=...&preset=...&p.<khóa>=...`. Khi mở trang, tham số query (`?sim=`, `?preset=`, `?lang=`) được áp dụng trước, sau đó hash (nếu có) sẽ ghi đè.
   - **Ngẫu nhiên hóa hạt giống / tham số**: đổi seed kèm đặt lại, hoặc ngẫu nhiên các thanh trượt (trừ `seed`) rồi đặt lại.
   - **Cấu hình mẫu tiếp theo**: chuyển vòng qua danh sách preset.
6. **Sổ thí nghiệm (Lab Notebook)**:
   - **Lưu ảnh chụp**: lưu mô phỏng, preset, bảng màu, tham số, 12 mẫu cuối của đồ thị và chỉ số hiện tại vào `localStorage` (khóa `aether-notebook-v1`, tối đa 40 ảnh chụp).
   - **Xuất / Nhập / Xóa**: tải hoặc nhập tệp `aether-notebook.json` (khi nhập sẽ gộp theo `id` và chấp nhận mảng hoặc `{ snapshots }` / `{ items }`), xóa từng mục hoặc xóa toàn bộ; mỗi mục có nút **Khôi phục** (áp dụng lại cấu hình và đặt lại mô phỏng) và **Xóa**.
7. **Mô tả**: đoạn giới thiệu ngắn về mô phỏng đang chọn.
8. **Hiện tượng & Giải thích**: giải thích cơ chế vật lý của hiện tượng quan sát được và các chỉ số chính của mô phỏng, tự cập nhật theo mô phỏng và ngôn ngữ đang chọn.

### 2.5. Bảng lệnh nhanh (Command Palette — `Ctrl+K`)
- Nhấn **`Ctrl+K`** (hoặc **`Cmd+K`** trên macOS) — hay bấm nút **Lệnh** trên thanh trên cùng — để mở bảng lệnh nhanh; phím tắt này hoạt động ngay cả khi đang gõ trong ô nhập liệu.
- Gõ từ khóa để tìm kiếm trên toàn bộ mô phỏng (tên, lĩnh vực, mã, mô tả, từ khóa tiếng Việt/Anh) và chạy nhanh các hành động: đổi ngôn ngữ, xuất trạng thái JSON, sao chép liên kết chia sẻ, đặt lại mô phỏng, đổi giao diện, mở trợ giúp, bật/tắt hiển thị đồ thị đo lường và chạy/tạm dừng.
- Dùng `↑` / `↓` để chọn, `Enter` để thực thi, `Tab` để di chuyển tiêu điểm trong hộp thoại và `Esc` để đóng.

---

## 3. Đổi ngôn ngữ (VI / EN)

- Giao diện mặc định dùng **tiếng Việt (`vi`)**.
- Bấm nút **VI/EN** trên thanh trên cùng hoặc nhấn phím tắt **`L`** để chuyển qua lại (nút hiển thị ngôn ngữ đích: `EN` khi đang ở tiếng Việt, `VI` khi đang ở tiếng Anh).
- Lựa chọn ngôn ngữ được lưu vào `localStorage` với khóa `aether-lang` và cập nhật thuộc tính `lang` của trang; nhãn giao diện, tên mô phỏng, mô tả, giải thích hiện tượng, tham số và chỉ số đều được dịch tương ứng.
- Có thể mở thẳng bằng tham số URL `?lang=en` hoặc `?lang=vi`; tham số URL được ưu tiên hơn giá trị đã lưu khi tải trang.
- Chi tiết về quy ước dịch và hệ thống đa ngôn ngữ xem trong `docs/i18n-vi.md`.

---

## 4. Phím tắt bàn phím

Phím tắt bị bỏ qua khi đang gõ trong ô nhập liệu (`input`, `select`, `textarea`) hoặc khi giữ phím điều hợp (`Ctrl` / `Meta` / `Alt`).

| Phím | Chức năng |
|---|---|
| `Space` | Chạy / tạm dừng mô phỏng |
| `R` | Đặt lại mô phỏng |
| `.` | Tiến một khung (single step) |
| `F` | Bật / tắt toàn màn hình khung mô phỏng |
| `T` | Đổi giao diện (nền tối / nền giấy) |
| `L` | Đổi ngôn ngữ giao diện (Tiếng Việt / English) |
| `S` | Bật / tắt yêu thích mô phỏng hiện tại |
| `1`–`9` | Chọn nhanh mô phỏng theo thứ tự 1–9 trong danh sách đăng ký |
| `[` / `]` | Chuyển sang cấu hình mẫu trước / sau |
| `/` | Đưa con trỏ vào ô tìm kiếm mô phỏng |
| `P` | Chuyển sang bảng màu trường tiếp theo |
| `?` | Mở / đóng hộp thoại Trợ giúp & Phím tắt |
| `Ctrl+K` / `Cmd+K` | Mở / đóng bảng lệnh nhanh (hoạt động cả khi đang gõ trong ô nhập) |
| `↑` / `↓`, `Enter` | Di chuyển và chạy lệnh đang chọn trong bảng lệnh nhanh |
| `Esc` | Đóng bảng lệnh nhanh hoặc hộp thoại trợ giúp |

---

## 5. Tương tác chuột trên khung mô phỏng

- **Kéo chuột** trên canvas sẽ gửi sự kiện con trỏ kèm trạng thái nút chuột xuống engine để tương tác trực tiếp (vẽ trường, kéo vật thể, thả nguồn tác động... tùy mô phỏng; nút chuột trái và phải được phân biệt).
- **Cuộn chuột (wheel)**: gửi tín hiệu thu phóng hoặc cuộn cho các mô phỏng có hỗ trợ điều hướng.
- Ngoài ra, **Sổ thí nghiệm** và **Xuất/Nhập trạng thái JSON (Export/Import State JSON)** giúp lưu lại và khôi phục cấu hình thí nghiệm để tái lập hoặc nộp kèm báo cáo.

---

## 6. Hướng dẫn chơi mô phỏng Nấm nhầy *Physarum polycephalum* (`slime_mold`)

Mô phỏng mô phỏng thể plasmodium đa nhân không có hệ thần kinh của loài nấm nhầy *Physarum polycephalum* trên lưới toroidal `160 × 120` (bảng màu mặc định `copper`), gồm các trường vết (`trail`), thức ăn (`food`), chất xua (`repel`) và đàn tác nhân.

### 6.1. Thao tác chuột để thả thức ăn / muối
- **Giữ chuột trái và kéo**: thả / thêm nguồn **thức ăn** (`food`, bán kính 8 ô, biên độ 1.0) — nấm nhầy bị thu hút (hóa hướng dương).
- **Giữ chuột phải và kéo**: vẽ vùng **muối / chất xua** (`repel`, bán kính 8 ô, biên độ 1.0) — nấm nhầy né tránh (hóa hướng âm).

### 6.2. Bốn chế độ hành vi (`Chế độ hành vi` — `behavior_mode`)
1. **Mạng kiếm ăn (`foraging` — Jones 2010)**:
   - Mỗi tác nhân cảm nhận 3 điểm phía trước (thẳng, trái, phải), bẻ hướng về nơi có nồng độ chất dẫn dụ cao hơn rồi tiết thêm chất dẫn dụ (stigmergy). Chất dẫn dụ khuếch tán và phân rã nên nhánh ít dùng mờ đi, tuyến trục dày lên.
   - **Quan sát**: mạng mạch tự tổ chức nối các nguồn thức ăn, quá trình cắt tỉa nhánh thừa; theo dõi `Trail Mass` (chỉ số chính), `Food Reached` và `Active Veins`.
2. **Giải mê cung (`maze` — Tero–Nakagaki)**:
   - Mô hình mạng dòng thích nghi thỏa định luật Poiseuille `Q = (D/L)Δp` và bảo toàn Kirchhoff; độ dẫn cạnh cập nhật theo `dD/dt = |Q|^γ − μD` (`flow_gamma` γ và `mortality` μ).
   - **Quan sát**: lưu lượng lớn củng cố đường ngắn nhất, các vòng dài và ngõ cụt teo dần và biến mất; thử tăng `flow_gamma` lên khoảng `2.0` để hội tụ nhanh hơn; theo dõi `path_length`, `active_veins`.
3. **Dòng chảy con thoi (`streaming`)**:
   - Mô phỏng sóng co bóp nhu động actomyosin (chu kỳ thực tế ~90 giây, vận tốc đỉnh ~1 mm/s), khóa pha kiểu Kuramoto giữa các đoạn mạch và thích nghi bán kính mạch theo ứng suất cắt.
   - **Quan sát**: chuyển động đảo chiều con thoi trong mạch (`mean_flow`) và mức đồng bộ pha (`sync_order` tiến gần 1 khi các đoạn mạch cùng nhịp).
4. **Trí nhớ & Quen hóa (`memory`)**:
   - Tái hiện quen hóa với rào cản vô hại lặp lại (và phục hồi sau khi ngừng kích thích) cùng khả năng dự đoán nhịp kích thích đều đặn (`stimulus_period`).
   - **Quan sát**: phản ứng né tránh giảm dần (`habituation`) và xu hướng chủ động hướng tới trước chu kỳ (`anticipation`).

### 6.3. Năm cấu hình mẫu (Presets)
Có thể chọn trong khung **Cấu hình mẫu** hoặc chuyển nhanh bằng `[` / `]`:
1. **Mạng kiếm ăn (`foraging_network`)**: chế độ `foraging`, 3 nguồn thức ăn bán kính 7 tại `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`, đàn tác nhân phóng xoắn ốc từ giữa.
2. **Hóa hướng động & Né tránh (`chemotaxis`)**: chế độ `foraging`, thêm tường đẩy `repel = 1.0` dọc dải giữa `x ∈ [W/2−3, W/2+3]` chia đôi lưới.
3. **Đường ngắn nhất trong mê cung (`maze`)**: chế độ `maze` (bộ giải Tero–Nakagaki).
4. **Dòng chảy con thoi (`shuttle`)**: chế độ `streaming`.
5. **Quen hóa & Trí nhớ (`habituation`)**: chế độ `memory`.

### 6.4. Tham số chính cần thử
- `agents` (500–8000, mặc định 3500): số tác nhân plasmodium.
- `sensor_angle_deg` (5–90°, mặc định 22.5°), `sensor_offset` (2–30, mặc định 9), `turn_angle_deg` (5–90°, mặc định 45°): hình học và độ xoay của cảm biến.
- `diffusion` (0–1, mặc định 0.35) và `decay` (0.005–0.15, mặc định 0.04): mức khuếch tán và phân rã đường mòn.
- `flow_gamma` (1.0–2.5, mặc định 1.8), `mortality` (0.05–1.0, mặc định 0.35): độ phi tuyến dòng chảy và tốc độ teo mạch.
- `stimulus_period` (10–120, mặc định 30), `time_scale` (0.1–4.0, mặc định 1.0), `seed` (1–9999, mặc định 1337).

### 6.5. Năm thí nghiệm gợi ý
1. **Mạng kiếm ăn cơ bản (`foraging_network`)**: giữ `agents = 3500`, `decay = 0.04`, `diffusion = 0.35`; theo dõi `Trail Mass` và `Food Reached` tăng rồi bão hòa khi mạng nối đủ 3 nguồn thức ăn; thử kéo chuột trái thêm nguồn thức ăn ở vùng trống.
2. **Hiệu ứng khuếch tán – phân rã**: cố định các tham số khác, quét `decay` từ 0.01 đến 0.15 và `diffusion` từ 0.05 đến 0.8; quan sát `decay` thấp cho mạng dày, còn `decay` cao tạo mạch mảnh và làm `Food Reached` giảm.
3. **Hóa hướng âm (`chemotaxis` so với `foraging_network`)**: so sánh khi có và không có tường `repel` ở `x ≈ W/2`; quan sát cách tác nhân vòng qua hoặc dừng trước tường đẩy và đánh đổi ở `Food Reached`. Thử tự vẽ thêm vùng muối bằng chuột phải.
4. **Thay đổi độ nhạy cảm biến**: cố định `agents` và `turn_angle_deg = 45°`, lần lượt thử `sensor_angle_deg` = 10°, 22.5°, 60° với `sensor_offset` = 3, 9, 20; quan sát sự chuyển đổi giữa mạng nhánh mịn và cụm vón cục (lưu ảnh PNG hoặc ảnh chụp vào Sổ thí nghiệm để so sánh).
5. **Kích thích định kỳ & quen hóa**: dùng preset `habituation` (cài `stimulus_period = 30`) hoặc tự đặt nguồn thức ăn (chuột trái) / rào chắn muối (chuột phải) lặp lại theo chu kỳ; quan sát phản ứng né tránh giảm dần (`habituation`), mức dự đoán trước kích thích (`anticipation`) tăng lên, rồi nhấn `R` để xem phục hồi tự phát.

---

## 7. Tài liệu tham khảo thêm

- `docs/sims-vi/`: tài liệu tiếng Việt cho từng mô phỏng (phương trình, tham số, cấu hình mẫu và giải thích hiện tượng).
- `docs/thuat-ngu-vi.md`: bảng thuật ngữ vật lý – tính toán (Anh–Việt) dùng trong Aether.
- `docs/faq-vi.md`: câu hỏi thường gặp chung về Aether, giao diện, dữ liệu và máy chủ.
- `docs/i18n-vi.md`: hướng dẫn hệ thống đa ngôn ngữ VI/EN, khóa dịch và phím tắt `L`.
- `docs/experiments-vi.md`: hướng dẫn thiết kế thí nghiệm, ghi chép và dùng Sổ thí nghiệm / xuất – nhập trạng thái JSON.
- `docs/slime-mold-vi.md`: cơ sở sinh học, ba mô hình toán học (Jones 2010, Tero–Nakagaki, shuttle streaming), bảng tham số, chỉ số và tài liệu tham khảo đầy đủ.
- `docs/slime-mold-faq-vi.md`: câu hỏi thường gặp riêng về mô phỏng Nấm nhầy *Physarum polycephalum* (`slime_mold`).
- `docs/lo-trinh-vi.md`: lộ trình phát triển và định hướng các mô phỏng, tính năng tiếp theo.
- `docs/lich-su-phien-ban-vi.md`: lịch sử phiên bản và các mốc thay đổi đáng chú ý.
- `docs/user-guide.md`: hướng dẫn studio, dòng lệnh và các điểm cuối máy chủ (`/health`, `/api/sims`) đầy đủ.
- `README.md`: danh sách 83 mô phỏng, kiến trúc và cách chạy cục bộ.
