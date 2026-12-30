# Aether — Bộ bài tập thực hành (Tiếng Việt)

Bộ bài tập vật lý thực hành dành cho studio mô phỏng **Aether** (89 mô phỏng, engine Rust → WebAssembly). Mỗi tệp chủ đề gồm các bài tập chia theo 3 mức độ (Mức 1 — Khái niệm cơ bản, Mức 2 — Vận dụng với preset và tham số cụ thể, Mức 3 — Mở rộng/nghiên cứu), bám sát tên preset, thanh trượt và chỉ số trên HUD.

Tài liệu liên quan:
- [Hướng dẫn sử dụng Aether (Tiếng Việt)](../huong-dan-vi.md) — giao diện, phím tắt, đo lường, xuất/nhập dữ liệu và Sổ thí nghiệm.
- [Hướng dẫn nhập môn theo chủ đề (Tutorials VI)](../tutorials-vi/README.md) — đi qua từng nhóm mô phỏng trước khi làm bài tập.
- [Danh mục hướng dẫn mô phỏng (Sims VI)](../sims-vi/README.md) — phương trình chủ đạo, tham số, chỉ số và thí nghiệm gợi ý cho từng mô phỏng.
- [Chuyên đề chuỗi phi tuyến FPU](../fpu-chain-vi.md) — nền tảng lý thuyết cho mô phỏng `fpu_chain`.
- [Chuyên đề bước đi lượng tử](../quantum-walk-vi.md) — nền tảng lý thuyết cho mô phỏng `quantum_walk`.
- [Chuyên đề Nấm nhầy *Physarum polycephalum*](../slime-mold-vi.md) — nền tảng lý thuyết cho mô phỏng `slime_mold`.

---

## Danh sách tệp bài tập

| Tệp | Chủ đề | Mô phỏng liên quan chính |
|---|---|---|
| [co_hoc.md](co_hoc.md) | Cơ học cổ điển, vật rắn & chuỗi FPU | `pendulum`, `double_pendulum`, `coupled_pendulums`, `elastic_beam`, `cloth`, `rigid_body`, `fpu_chain` |
| [hon_loan.md](hon_loan.md) | Hỗn loạn & động lực phi tuyến | `double_pendulum`, `chaos_map`, `lorenz`, `billiards`, `magnetic_pendulum`, `chua_circuit`, `fractal` |
| [song.md](song.md) | Sóng, quang học & soliton | `wave`, `chladni`, `rayoptics`, `fourier_optics`, `soliton`, `sine_gordon`, `seismic` |
| [luong_tu.md](luong_tu.md) | Vật lý lượng tử, bước đi lượng tử & nguyên tử | `quantum`, `quantum_walk`, `hydrogen`, `gpe`, `bloch` |
| [chat_long.md](chat_long.md) | Chất lưu & khí động học | `fluid`, `sph`, `airfoil`, `vortex`, `kelvin_helmholtz`, `ocean_wave`, `shock_tube`, `rayleigh_benard`, `porous_flow` |
| [dien_tu.md](dien_tu.md) | Điện từ, plasma & quang học trường | `electrostatic`, `em_wave`, `plasma`, `plasma_pic`, `mhd`, `spin_wave` |
| [thong_ke.md](thong_ke.md) | Vật lý thống kê, nhiệt động & vật liệu | `ising`, `ising_3d`, `molecular_dynamics`, `hard_disks`, `percolation`, `brownian`, `heat_flow`, `heat_engine`, `phonon_lattice`, `sandpile`, `galton`, `stochastic_resonance` |
| [sinh_hoc.md](sinh_hoc.md) | Sinh học, hoa văn & hệ phức hợp | `reaction`, `turing`, `bz_reaction`, `fitzhugh_nagumo`, `izhikevich_network`, `hopfield`, `boids`, `lenia`, `kuramoto`, `lotka_volterra`, `epidemic`, `dla`, `physarum`, `slime_mold` |
| [thien_van.md](thien_van.md) | Thiên văn, hấp dẫn & tương đối | `nbody`, `three_body`, `orbital3d`, `precession`, `blackhole`, `grav_wave`, `relativity`, `spiral_galaxy` |
| [toan_vat_ly.md](toan_vat_ly.md) | Toán vật lý, tự động ô bào & địa vật lý | `celauto`, `traffic`, `erosion`, `wildfire`, `falling_sand`, `fractal`, `mandelbulb`, `raymarch3d`, `quasicrystal` |
| [mo-phong-moi.md](mo-phong-moi.md) | Sáu mô phỏng mới nhất: chuỗi FPU, bước đi lượng tử, Maxwell 2D, cộng hưởng quỹ đạo, Rayleigh–Taylor & mạng Izhikevich | `fpu_chain`, `quantum_walk`, `maxwell_2d`, `orbital_resonance`, `rayleigh_taylor`, `izhikevich_network` |
| [slime_mold.md](slime_mold.md) | Chuyên đề Nấm nhầy *Physarum polycephalum* | `slime_mold` |

---

## Gợi ý cách dùng

### Học sinh phổ thông
- Bắt đầu với các bài **Mức 1** để làm quen hiện tượng trực quan (con lắc, sóng, giao thoa, quang hình học, đàn chim, lan truyền dịch bệnh).
- Mở mô phỏng theo liên kết `sims-vi`, chọn preset gợi ý trong bài, quan sát chuyển động rồi mới đọc đáp án.
- Sau mỗi bài, thử đổi đúng một thanh trượt và dự đoán điều gì sẽ xảy ra trước khi chạy lại.

### Sinh viên đại học & kỹ thuật
- Làm tuần tự từ **Mức 1** lên **Mức 2–3**, đối chiếu phương trình trong `sims-vi` với kết quả đo trên HUD.
- Dùng đồ thị đo lường, xuất CSV/PNG hoặc lưu ảnh chụp vào **Sổ thí nghiệm** để so sánh nhiều bộ tham số và kiểm chứng định luật tỉ lệ, bảo toàn năng lượng hay chuyển pha.
- Với các bài hỗn loạn và ngẫu nhiên, lặp lại nhiều lần với seed khác nhau để phân biệt xu hướng thống kê và thăng giáng.

### Giáo viên & giảng viên
- Dùng từng tệp chủ đề làm phiếu thực hành hoặc bài tập nhóm; gắn trực tiếp link `sims-vi/<id>.md` và link bài tập cho buổi học.
- Khi giao bài kiểm tra khám phá, có thể che phần **Đáp án** trong tệp để học sinh tự rút kết luận từ mô phỏng.
- Yêu cầu học sinh nộp kèm ảnh chụp màn hình/CSV hoặc tệp trạng thái JSON từ Aether để đánh giá quá trình thao tác và phân tích chỉ số.

---

## Quy ước chung
- Mỗi bài trong các tệp chủ đề gồm: **Câu hỏi**, **Gợi ý thao tác** (tên mô phỏng, mã ID, preset, thanh trượt, chỉ số HUD) và **Đáp án** (giải thích vật lý và kết quả kỳ vọng).
- Các mã mô phỏng trong bảng trỏ tới trang chi tiết tại [docs/sims-vi/README.md](../sims-vi/README.md); nếu mới bắt đầu, nên xem trước [Hướng dẫn sử dụng](../huong-dan-vi.md) và [Tutorials VI](../tutorials-vi/README.md).
