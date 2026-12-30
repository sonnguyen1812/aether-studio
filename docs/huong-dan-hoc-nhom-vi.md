# Aether — Hướng dẫn học nhóm (2–4 người)

> Hướng dẫn tổ chức buổi học nhóm 45 phút trên studio vật lý tính toán **Aether**. Mỗi buổi xoay quanh một mô phỏng/preset, đi theo vòng lặp **Dự đoán → Chạy → Đo → Giải thích → Suy ngẫm**, luân phiên vai trò và dùng chung liên kết, CSV, Sổ thí nghiệm để cả nhóm cùng ghi chép và đối chiếu.

---

## 1. Chuẩn bị chung cho nhóm

- **Nhóm 2–4 người, 1 màn hình chung (hoặc 1 người chia sẻ màn hình)**; nhóm 3–4 người đủ 4 vai, nhóm 2 người kiêm nhiệm.
- Mở Aether, chọn ngôn ngữ **VI** (phím `L`), bật **Hiện tượng & Giải thích** ở cột phải và thanh **chỉ số trực tiếp** dưới canvas.
- Quy tắc vàng: mỗi lần chỉ đổi **một tham số**, ghi lại giá trị `Seed` (mặc định `1337`), `time_scale` (mặc định `1.0`) và nhấn `R` (Đặt lại) sau khi đổi tham số làm đặt lại trạng thái/bộ tích lũy thống kê.
- Điều khiển chuột: kéo chuột trái thường tác động vật lý (kéo quả lắc, vẽ hạt giống/điện tích); chuột phải là công cụ phụ (vẽ vùng xua ở `slime_mold`, vật cản ở `maxwell_2d`); cuộn chuột tinh chỉnh tham số nhanh.

## 2. Định dạng buổi học 45 phút

| Bước | Thời lượng | Việc cả nhóm làm |
|---|---|---|
| **1. Dự đoán** | 5 phút | Đọc câu hỏi của hoạt động, mỗi người viết dự đoán định tính + con số kỳ vọng trước khi bấm Chạy. |
| **2. Chạy** | 8 phút | Nạp preset (`[` / `]` hoặc bảng **Cấu hình mẫu**), chạy 10–20 giây (`Space`), quan sát hình thái và đồ thị chính. |
| **3. Đo** | 10 phút | Người ghi chép đọc bảng chỉ số, xuất CSV hoặc bấm **Lưu ảnh chụp** vào Sổ thí nghiệm; ghi lại giá trị tham số. |
| **4. Giải thích** | 12 phút | Đổi **một** tham số theo gợi ý, so sánh với dự đoán, đối chiếu panel **Hiện tượng & Giải thích** và phương trình dưới canvas. |
| **5. Suy ngẫm** | 10 phút | Trả lời câu hỏi tổng kết, ghi 1 bài học vật lý + 1 nguồn sai số số học (bước thời gian, lưới, biên). |

## 3. Luân chuyển vai trò

| Vai trò | Nhiệm vụ chính | Sản phẩm cuối buổi |
|---|---|---|
| **Điều phối viên (Facilitator)** | Giữ đồng hồ 5 bước, chọn preset, thao tác chuột/bàn phím, chốt tham số cần quét. | Cấu hình + liên kết chia sẻ của buổi. |
| **Người ghi chép (Recorder)** | Chép chỉ số, xuất CSV, lưu ảnh chụp vào Sổ thí nghiệm, ghi `Seed`/`time_scale`. | Tệp CSV + mục trong Sổ thí nghiệm. |
| **Người phản biện (Skeptic)** | Chất vấn dự đoán, kiểm tra điều kiện biên, sai số năng lượng, đặt lại `R` trước khi đo. | Ghi chú sai số và câu hỏi phản biện. |
| **Người trình bày (Presenter)** | Tóm tắt cơ chế vật lý bằng 3–5 câu và báo cáo trước nhóm/lớp. | Đoạn tóm tắt giải thích. |

- Nhóm 4 người: mỗi người một vai, đổi vai sau mỗi hoạt động.
- Nhóm 3 người: gộp Người trình bày vào Điều phối viên, luân phiên giữa các buổi.
- Nhóm 2 người: A làm Điều phối + Trình bày, B làm Ghi chép + Phản biện; đổi vai giữa buổi.

---

## 4. Sáu hoạt động nhóm 45 phút có sẵn

### Hoạt động 1 — Hỗn loạn con lắc kép (`double_pendulum`)
- **Preset:** `periodic_small` → `chaotic` → `near_separatrix` (đặt `damping = 0`).
- **Dự đoán:** `chaotic` có `Lyapunov Estimate > 0` còn `periodic_small` gần 0? Sai khác `1°` ở `theta1` làm lệch thời điểm lật bao lâu?
- **Đo:** `Energy`, `Max Angle`, `Tip Speed`, `Lyapunov Estimate`; lưu ảnh chụp mặt phẳng pha `(theta1, w1)`.
- **Giải thích:** Vì sao `Energy ≈ 1.000` khi `damping = 0` dù quỹ đạo hỗn loạn? Thử `damping = 0.2` để thấy năng lượng giảm dần.

### Hoạt động 2 — Giao thoa sóng & mode đứng (`wave`)
- **Preset:** `double_slit` (biên hấp thụ, `c = 150`, `f = 1.4`, `γ = 0.22`) → `standing_modes` (biên phản xạ).
- **Dự đoán:** Tăng `frequency` gấp đôi thì `Wavelength` và khoảng cách vân thay đổi thế nào theo `λ = c/f`?
- **Đo:** `Wavelength`, `Peak |u|`, `Wave Energy` tại `f = 0.7, 1.4, 2.1, 2.8 Hz`; thử `wave_speed = 80, 150, 240`.
- **Giải thích:** Vì sao đổi `double_slit` sang biên `reflective` làm vân sạch mờ đi? So sánh tốc độ tắt `Wave Energy` của `standing_modes` với `γ = 0` và `0.10`.

### Hoạt động 3 — Chuyển pha Ising 2D (`ising`)
- **Preset:** `ferromagnetic` (`T = 1.2`) → `critical` (`T = 2.269`) → `paramagnetic` (`T = 4.5`) → `wolff_critical`.
- **Dự đoán:** `|Magnetization|` và `Domain walls` biến đổi ra sao khi `T` đi qua `Tc ≈ 2.269`? Vì sao `wolff_critical` hội tụ nhanh hơn?
- **Đo:** `|Magnetization|`, `Energy / spin`, `Domain walls` (%), `Cv`, `chi`, `Binder U4`; nhớ Reset sau mỗi lần đổi `T`.
- **Giải thích:** Vì sao `Cv` và `chi` đạt đỉnh tại `Tc`? Tại sao `Binder U4 → 0.667` dưới `Tc` và `→ 0` trên `Tc`?

### Hoạt động 4 — Nấm nhầy giải mê cung & dòng con thoi (`slime_mold`)
- **Preset:** `maze` (Tero–Nakagaki) → `shuttle` (dòng chảy con thoi).
- **Dự đoán:** Ở `maze`, `flow_gamma = 1.0` so với `2.5` thì `Active Veins` và `Path Length` khác nhau thế nào? Ở `shuttle`, `Flow Reversal` đảo dấu ra sao?
- **Đo:** `Active Veins`, `Path Length`, `Trail Mass` ở `Steps = 40, 80, 120`; với `shuttle` ghi `Flow Reversal`, `Sync Order` ở `Steps = 30, 120, 300, 600`.
- **Giải thích:** Vì sao `flow_gamma > 1` dọn nhánh thừa mà vẫn giữ đường ngắn nhất? `Sync Order` tăng trước hay sau khi dòng đảo chiều đều?

### Hoạt động 5 — Ngưỡng đối lưu Rayleigh–Bénard (`rayleigh_benard`)
- **Preset:** `conduction` (`Ra = 1000`) → `onset` (`Ra = 1800`) → `rolls` (`Ra = 8000`).
- **Dự đoán:** Khi nào `Nusselt Number` vượt `1.05` và `Kinetic Energy > 0`? Đổi `prandtl` làm plume sắc lên hay nhòe đi?
- **Đo:** `Nusselt Number`, `Max Speed`, `Kinetic Energy`; quét `rayleigh = 1500, 2000, 4000` và `prandtl = 0.2, 1.0, 5.0, 10.0`; đổi `view_mode` qua `temp`, `vorticity`, `speed`.
- **Giải thích:** Vì sao dưới ngưỡng `Nu ≈ 1.0`? Dòng phun mạnh nằm ở biên plume nóng hay lạnh?

### Hoạt động 6 — Lan truyền đạn đạo của bước lượng tử (`quantum_walk`)
- **Preset:** `hadamard_ballistic` (`θ = π/4`, `decoherence = 0`) → `decoherent` (`decoherence = 0.12`).
- **Dự đoán:** `Spread (σ)` tăng tuyến tính theo bước (`σ ∝ t`) hay kiểu khuếch tán (`σ ∝ √t`)? Khi nào vân giao thoa trong `view_mode = phase` biến mất?
- **Đo:** `Spread (σ)`, `Peak Probability`, `Entropy`, `Norm` tại `Steps = 10, 20, 40`; quét `decoherence = 0.0, 0.02, 0.06, 0.12, 0.25`.
- **Giải thích:** Vì sao `Norm ≈ 1.0000` được giữ nguyên? Vì sao khử mạch pha làm `Peak Probability` giảm và `Entropy` tăng?

---

## 5. Cộng tác bằng liên kết chia sẻ, CSV và Sổ thí nghiệm

- **Chia sẻ liên kết:** bấm **Chia sẻ liên kết** trên thanh trên cùng (hoặc **Sao chép URL** trong bảng Xuất) để nhận URL dạng `?sim=<id>&preset=<preset>&lang=<vi|en>`. Mọi thay đổi về mô phỏng, bảng màu, preset và tham số cũng tự đồng bộ vào hash `#sim=...&colormap=...&preset=...&p.<khóa>=...`. Gửi liên kết này cho cả nhóm để mở đúng cấu hình đang thảo luận; lưu ý chỉnh tay một tham số sẽ bỏ đánh dấu preset nhưng giá trị vẫn nằm trong hash.
- **CSV khi đo:** dùng **Sao chép CSV chỉ số** để chép nhanh bảng chỉ số hiện tại; **Xuất CSV** để tải lịch sử chỉ số (`metric-history-<id>.csv`, cột `step,metric,value`); nút **CSV** tải telemetry đồ thị chính (`aether-<id>-telemetry.csv`); nút **Ghi lại** ghi mẫu mỗi 200 ms và tải `aether-recording-<id>-<thời-gian>.csv` (cột `time_s, metric_key, value`) khi bấm dừng. Người ghi chép xuất CSV sau mỗi lần chạy để nhóm vẽ bảng đối chiếu.
- **Sổ thí nghiệm:** bấm **Lưu ảnh chụp** để lưu mô phỏng, preset, bảng màu, tham số, 12 mẫu đồ thị cuối và chỉ số hiện tại (lưu cục bộ `localStorage`, tối đa 40 mục); dùng **Khôi phục** để chạy lại đúng trạng thái cũ và **Xóa** để dọn mục thừa. Cuối buổi, nhóm gộp sổ bằng **Xuất/Nhập** tệp `aether-notebook.json` (gộp theo `id`).
- **Nộp / lưu trạng thái:** dùng **Xuất trạng thái JSON** (`aether-state-<id>-<thời-gian>.json`) để lưu cả mô phỏng, preset, seed, tham số và Sổ thí nghiệm; **Nhập trạng thái JSON** khôi phục và gộp sổ thí nghiệm theo `id` (tối đa 40 mục).

## 6. Checklist kết thúc buổi & tài liệu liên quan

- [ ] Mỗi dự đoán ban đầu đã được đối chiếu với số đo thực tế.
- [ ] Có ít nhất 1 tệp CSV và 1 ảnh chụp trong Sổ thí nghiệm (hoặc `aether-notebook.json`).
- [ ] Ghi rõ `Seed`, `time_scale`, preset và tham số đã quét; đã nhấn `R` trước mỗi lần đo sạch.
- [ ] Người trình bày tóm tắt được cơ chế vật lý và 1 nguồn sai số số học.

- **Hướng dẫn sử dụng & phím tắt:** [huong-dan-vi.md](huong-dan-vi.md)
- **Lộ trình tự học 8 tuần:** [lo-trinh-hoc-tap-vi.md](lo-trinh-hoc-tap-vi.md)
- **Sổ tay 12 thí nghiệm có cấu trúc:** [so-tay-thi-nghiem-vi.md](so-tay-thi-nghiem-vi.md)
- **Giáo án lớp học (tiếng Anh):** [teaching-guide.md](teaching-guide.md)
