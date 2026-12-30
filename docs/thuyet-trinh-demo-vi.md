# Kịch bản thuyết trình & demo Aether (10 phút)

> Đối tượng: giảng viên, sinh viên vật lý tính toán, kỹ sư phần mềm.
> Chuẩn bị: `powershell -NoProfile -File tools/build-wasm.ps1` → `cargo build --release -p aether-cli -p aether-server` → `.\target\release\aether-server.exe 4173 web` → mở `http://127.0.0.1:4173/?lang=vi`.
> Phím tắt nhớ nhanh: `Space` chạy/dừng · `R` đặt lại · `.` bước 1 khung · `F` toàn màn hình · `T` đổi giao diện · `S` yêu thích · `?` trợ giúp · `[`/`]` chuyển preset.

## Khung thời gian

| Thời lượng | Nội dung |
| --- | --- |
| 0:00–0:45 | Slide 1: Vấn đề & mục tiêu |
| 0:45–1:45 | Slide 2: Kiến trúc hệ thống |
| 1:45–4:15 | Demo 1: `slime_mold` — mê cung & dòng chảy con thoi |
| 4:15–5:45 | Demo 2: `double_pendulum` & `lorenz` — hỗn loạn |
| 5:45–7:15 | Demo 3: `quantum_walk` & `fpu_chain` — lượng tử & hồi phục Fermi |
| 7:15–8:15 | Slide 3: Tính năng studio & xuất dữ liệu |
| 8:15–9:00 | Slide 4: Kiểm chứng & độ tin cậy số |
| 9:00–9:30 | Slide 5: Hệ sinh thái tài liệu |
| 9:30–10:00 | Q&A ngắn |

## Slide 1 — Vấn đề (0:00–0:45)
- Mô phỏng vật lý thường rời rạc: script Python rải rác, khó tương tác, khó kiểm chứng, khó tiếp cận người học.
- Mục tiêu Aether: một studio vật lý tính toán chạy **native và trình duyệt**, không phụ thuộc bên ngoài, 89 mô phỏng / 23 lĩnh vực, song ngữ Việt–Anh.
- Câu chốt: "Từ phương trình đến hiện tượng — chạy, chạm, đo và kiểm chứng trong vài giây."

## Slide 2 — Kiến trúc (0:45–1:45)
- Rust an toàn (`aether-core`) + ABI C thủ công sang `wasm32-unknown-unknown` (không `wasm-bindgen`); client ES module thuần + Canvas2D + Service Worker PWA.
- Bốn crate: `aether-core` (engine, 89 sims, test), `aether-wasm`, `aether-cli` (headless, benchmark, fuzz), `aether-server` (HTTP zero-dep).
- Hai đường render: lưới RGBA qua 12 bảng màu khoa học + `DrawList` f32 cho hạt/vector.
- Không crate ngoài, không bước build frontend → dễ audit, biên dịch nhanh, chạy offline.

## Demo 1 — Nấm nhầy Physarum: tối ưu mạng không cần não (1:45–4:15)
- **Mở:** tìm `slime_mold` trong cột trái (hoặc `/` rồi gõ `slime_mold`) → *Nấm nhầy Physarum polycephalum* (lĩnh vực Sinh học).
- **Bước 1 — Mạng kiếm ăn:** chọn preset **Mạng kiếm ăn** → quan sát mạng mạch tự tổ chức; kéo **chuột trái** thả thêm thức ăn, **chuột phải** vẽ vùng muối/ánh sáng xua. Đổi preset **Hóa hướng động & Né tránh** để thấy dải xua dọc.
- **Bước 2 — Giải mê cung:** chọn preset **Đường ngắn nhất trong mê cung** (chế độ `Giải mê cung (Tero)`). Giải thích: lưới 48×32, 30 vòng SOR, Poiseuille `Q=(D/L)Δp`, `dD/dt=|Q|^γ−μD`; ngõ cụt khô dần, đường ngắn được củng cố.
  - Kéo thanh **Độ phi tuyến dòng chảy γ** lên ~2.0 → hội tụ nhanh hơn; theo dõi chỉ số đường đi ngắn nhất và mạch hoạt động.
- **Bước 3 — Dòng chảy con thoi:** chọn preset **Dòng chảy con thoi** (chế độ `Dòng chảy con thoi`). Giải thích: đồ thị 16×12 / 356 cạnh, bán kính theo ứng suất cắt `|Q|/r³`, dao động Kuramoto `K=0.8`.
  - Chỉ vào **Lịch sử chỉ số**: dòng chảy trung bình đảo chiều tuần hoàn; **độ đồng bộ pha** tiến gần 1.
- **Tùy chọn:** preset **Quen hóa & Trí nhớ** — chu kỳ 6 bật / 2 tắt, xem quen hóa và dự đoán kích thích bị bỏ qua.
- **Thông điệp:** tính toán hình thái (morphological computation) — quy tắc cục bộ đơn giản giải bài toán tối ưu toàn cục (Nakagaki 2000; Tero–Kobayashi–Nakagaki 2007).

## Demo 2 — Hỗn loạn: nhạy cảm điều kiện đầu (4:15–5:45)
- **Con lắc kép:** tìm `double_pendulum` (*Con Lắc Kép Hỗn Loạn*, Cơ học) → preset **Hỗn loạn** → nhấn `Space`.
  - Kéo **chuột** trên canvas để truyền xung vận tốc (chuột phải xung ngược); thử **Dao động nhỏ** rồi **Lật vòng**.
  - Tăng **Độ dài vệt quỹ đạo** ~400, đặt **Độ tắt dần** = 0 → năng lượng ≈ 1.000 (bảo toàn RK4) trong khi Lyapunov dương và góc cực đại tăng vọt khi lật vòng.
- **Lorenz:** tìm `lorenz` (*Hấp dẫn lạ*, Hỗn loạn) → preset **Cánh bướm Lorenz**.
  - Kéo chuột xoay 3D, cuộn thu phóng, bật **Tự động xoay**; tăng **Độ dài vệt quỹ đạo** ~3500 để thấy cả hai cánh.
  - Giảm **ρ / c / d** từ 28 xuống ~14 → quỹ đạo dần về điểm cố định; λ Lyapunov từ dương chuyển gần 0/âm; đổi **Hấp dẫn lạ** sang Rössler/Aizawa/Thomas.
- **Thông điệp:** hệ tất định vẫn bất khả đoán — nền tảng giới hạn dự báo thời tiết; cùng engine RK4 tái sử dụng cho nhiều hệ.

## Demo 3 — Lượng tử & nhiều hạt: lan tỏa đạn đạo và hồi phục Fermi (5:45–7:15)
- **Bước ngẫu nhiên lượng tử:** tìm `quantum_walk` (*Bước Ngẫu Nhiên Lượng Tử Rời Rạc*, Lượng tử) → preset **Hadamard đạn đạo**.
  - Quan sát `Spread (σ)` tăng tuyến tính (∝ t) và **Norm ≈ 1.0000**; nhấn canvas để dời tâm gói sóng.
  - Đổi **Chế độ hiển thị** sang **Pha** để thấy cấu trúc pha; chuyển preset **Mất kết hợp / Kiểu cổ điển** (chậm lại ∝ √t) và **Khu trú (kiểu Zeno)**.
- **Chuỗi FPU:** tìm `fpu_chain` (*Chuỗi Phi Tuyến FPU*, Cơ học) → preset **Hồi phục Fermi**.
  - Theo dõi chỉ số hồi phục tăng trở lại gần 1; đổi **Chế độ hiển thị** sang **Mật độ năng lượng** để thấy năng lượng lan ra rồi quay về mode ban đầu.
  - So sánh **Chuỗi Alpha FPU** (bậc hai) và **Chuỗi Beta FPU** (bậc bốn), chỉnh **β**; **Energy Drift** ≈ 0% (Velocity Verlet).
- **Thông điệp:** giao thoa lượng tử tạo tăng tốc bậc hai; FPU là cú sốc lịch sử mở đường cho soliton và hệ gần khả tích.

## Slide 3 — Tính năng studio (7:15–8:15)
- **Điều hướng:** `Ctrl+K` mở bảng lệnh tìm 89 mô phỏng + hành động; `/` tìm trong sidebar; `S` gắn sao yêu thích; `?` bảng phím tắt; `T` đổi giao diện đồng oxy hóa / giấy Archive; `C` đổi 12 bảng màu.
- **Đo lường & xuất:** metric pills, đồ thị chính, **Lịch sử chỉ số** (90 mẫu) + **Xuất CSV**, sao chép CSV, ghi CSV nền 200 ms, **Xuất PNG** (`P`), xuất/nhập JSON trạng thái, **Sổ thí nghiệm** (`localStorage`, tối đa 40 ảnh chụp).
- **Chia sẻ & học:** URL hash `#sim=...&colormap=...&preset=...&p.<key>=...` + nút **Chia sẻ liên kết**; panel **Hiện tượng & Giải thích**, thanh phương trình; song ngữ Việt/Anh (`?lang=vi|en`, phím `L`); PWA offline (`aether-v3`).

## Slide 4 — Kiểm chứng & độ tin cậy số (8:15–9:00)
- `cargo test --workspace`: bất biến vật lý, bảo toàn năng lượng/norm unita, chi tiết cân bằng, hội tụ RK4, trôi năng lượng symplectic, kiểm soát div B MHD, nhiễu xạ.
- CLI headless: `aether-cli check-all`, `validate`, `fuzz` (mọi sim, tham số & con trỏ, metric hữu hạn, buffer hợp lệ), `convergence`, `bench-suite`, `report`.
- `tests/wasm_abi.mjs` (Node 22+, zero-dep: xuất hàm, scratch buffer, metadata, preset, pointer, RGBA/DrawList, metric JSON) và `tests/ui_e2e.mjs` (smoke test trình duyệt trên `aether-server`, 0 lỗi console).
- Một lệnh duy nhất: `powershell -NoProfile -File tools/check-all.ps1 -Ui`.

## Slide 5 — Hệ sinh thái tài liệu (9:00–9:30)
- `README.md` / `README.vi.md` (danh mục 89 mô phỏng, CLI, quick start); `docs/architecture.md`; `docs/physics.md` & `docs/numerical-methods.md`.
- `docs/simulations.md`, `docs/simulations-extended.md`, `docs/slime-mold.md` / `docs/slime-mold-vi.md`, `docs/guided-tour.md` (12 điểm dừng), `docs/experiments.md`, `docs/design.md`.
- `docs/benchmarks.md`, `docs/performance.md`, `CHANGELOG.md`; hướng dẫn thêm mô phỏng: `docs/code-tour.md`, `docs/wasm-internals.md`.

## Chuẩn bị Q&A
- **Vì sao không dùng wasm-bindgen/framework?** Zero-dependency, ABI C tường minh, dễ audit, không bước build frontend; đổi lại phải tự quản lý view bộ nhớ sau khi WASM tăng bộ nhớ.
- **89 mô phỏng có mượt không?** Lưới vừa phải (160×120, 96×64, 128…), `DrawList` f32 và colormap RGBA; hiệu năng đo bằng `bench-suite`/`report`, không tuyên bố cứng.
- **Đảm bảo đúng vật lý bằng cách nào?** Test bất biến, hội tụ lưới/bước thời gian, `validate`/`fuzz` chặn NaN/Inf, so sánh tham chiếu và kiểm tra bảo toàn.
- **Khác gì Python/Jupyter?** Chạy ngay trình duyệt hoặc native, tương tác 60 FPS, không cài đặt, chia sẻ bằng URL; đổi lại không thay thế solver HPC quy mô lớn.
- **Nấm nhầy có "thông minh" không?** Không có hệ thần kinh; tối ưu nổi lên từ stigmergy và phản hồi dòng chảy (Tero–Nakagaki), giới hạn ở lưới 48×32 mô hình hóa hiện tượng.
- **Thêm mô phỏng mới thế nào?** Cài trait `Simulation` trong `aether-core`, đăng ký metadata/metrics, thêm bản dịch i18n và test; xem `docs/code-tour.md`.
- **Có chạy offline không?** Có — Service Worker `aether-v3` và manifest PWA; server HTTP zero-dep phục vụ tĩnh + `/api/sims` + `/health`.
- **Giới hạn hiện tại?** Trọng tâm 2D/minh họa & prototyping giáo dục; một số mô hình là hiện tượng luận, chưa tối ưu đa luồng/GPU.

## Checklist trước khi lên sân khấu
- [ ] Đã build WASM và chạy `aether-server.exe 4173 web`; mở sẵn `http://127.0.0.1:4173/?lang=vi` ở 100% zoom, tắt thông báo.
- [ ] Đã ghim yêu thích `slime_mold`, `double_pendulum`, `lorenz`, `quantum_walk`, `fpu_chain` để chuyển nhanh.
- [ ] Đã thử `Space`, `R`, `[`/`]`, `Ctrl+K` và `F` trước giờ G; có ảnh dự phòng nếu mạng/máy sự cố.
