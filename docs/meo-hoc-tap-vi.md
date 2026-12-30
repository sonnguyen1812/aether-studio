# Mẹo học vật lý tính toán hiệu quả với Aether (Tiếng Việt)

> Những thói quen thực hành giúp biến 89 mô phỏng Rust → WebAssembly của **Aether** thành phòng thí nghiệm tính toán cá nhân thay vì chỉ xem hiệu ứng đẹp mắt. Các mẹo dưới đây bám sát giao diện studio và bộ tài liệu tiếng Việt hiện có.

---

## 1. Dự đoán trước khi chạy (Active prediction)

Trước khi nhấn `Space`, hãy dừng lại vài giây và trả lời bằng lời (hoặc ghi nhanh):

- Đọc **phương trình chủ đạo** ở dải dưới khung mô phỏng và đoạn **Hiện tượng & Giải thích** ở cột phải.
- Dự đoán điều gì sẽ xảy ra khi tăng/giảm một tham số: chiều thay đổi, xu hướng bão hòa hay ngưỡng chuyển pha, và chỉ số nào sẽ nhạy nhất.
- Chạy mô phỏng rồi so sánh với dự đoán. Phần chênh lệch giữa dự đoán và quan sát mới là nơi kiến thức thực sự được hình thành.

Ví dụ, trước khi hạ `ρ` trong `lorenz` từ 28 xuống 14, hãy dự đoán `Lyapunov λ` sẽ đổi dấu ra sao; trước khi đổi `slit_width` trong `fourier_optics`, hãy dự đoán bề rộng vân trung tâm tăng hay giảm.

## 2. Đổi một tham số mỗi lần (One variable at a time)

- Nạp **Cấu hình mẫu** bằng `[` / `]` hoặc bấm trong panel **Cấu hình mẫu**. Lưu ý rằng chỉnh bất kỳ tham số nào sẽ bỏ đánh dấu preset đang chọn.
- Chỉ kéo **một** thanh trượt hoặc đổi **một** hộp chọn giữa hai lần đo; giữ nguyên các tham số còn lại để quy kết đúng nguyên nhân.
- Nhấn `R` để đặt lại mô phỏng về trạng thái đầu sạch sau mỗi lần thay đổi, đặc biệt với các mô phỏng tích lũy trạng thái như `ising` khi quét nhiệt độ hay `chaos_map`.
- Với mô phỏng ngẫu nhiên, cố định `seed` khi so sánh tham số; chỉ đổi `seed` ở bước kiểm tra độ ổn định kết quả.
- Khi cần lưu mốc đối chứng, dùng **Xuất trạng thái JSON** để giữ bản gốc trước khi thử nghiệm.

## 3. Đọc chỉ số, đừng chỉ nhìn hình

Hình ảnh trên canvas giúp tạo trực giác nhưng có thể gây hiểu nhầm nếu đổi **Bảng màu** (`P`) hoặc **View Mode**. Luôn đối chiếu với con số:

- Theo dõi dải chỉ số trực tiếp (`metric-strip`) ngay dưới canvas và **Bảng chỉ số** ở cột phải.
- Quan sát **Lịch sử chỉ số** (lưu tối đa 300 mẫu gần nhất) để thấy xu hướng dài hạn thay vì một khung hình đơn lẻ.
- Kiểm tra các đại lượng bảo toàn hoặc sai số số học trước khi tin vào kết quả: `Norm` gần `1.000000` ở `quantum` / `quantum_walk`, `Energy` ổn định khi `damping = 0`, `div B residual` ở `maxwell_2d`, `Solver Residual` ở `electrostatic`.
- Dùng **Ghi lại** (ghi mẫu mỗi 200 ms), **CSV** (`aether-<id>-telemetry.csv`), **Lịch sử chỉ số → Xuất CSV** (`metric-history-<id>.csv`) hoặc **Sao chép CSV chỉ số** khi cần số liệu chính xác để so sánh và vẽ đồ thị bên ngoài.

## 4. Dùng cấu hình mẫu như thí nghiệm đối chứng

Mỗi preset là một trạng thái chuẩn bị sẵn đã cân bằng tham số, rất phù hợp làm nhóm đối chứng:

- Bắt đầu bằng cách chạy preset gốc đủ lâu để hệ ổn định hoặc đạt bão hòa, ghi lại chỉ số nền.
- Lưu ngay một ảnh chụp vào **Sổ thí nghiệm** trước khi chỉnh sửa bất kỳ tham số nào.
- So sánh các cặp preset đối lập để làm rõ cơ chế: `Conduction` và `Convection Rolls` ở `rayleigh_benard`, `landau` và `two_stream` ở `plasma_pic`, `foraging_network` và `chemotaxis` ở `slime_mold`.
- Dùng **Ngẫu nhiên hóa tham số** để khám phá vùng chưa biết, nhưng luôn quay lại preset chuẩn khi muốn kết luận có kiểm soát.

## 5. Gắn mô phỏng với phương trình và đại lượng không thứ nguyên

- Đọc phương trình chủ đạo ngay dưới khung mô phỏng rồi đối chiếu với trang chi tiết trong `docs/sims-vi/` để nối từng thanh trượt với một số hạng cụ thể.
- Học cách đọc các số không thứ nguyên và ngưỡng tới hạn thay vì nhớ rời rạc giá trị thanh trượt: số Reynolds `Re`, số Rayleigh `Ra` với `Ra_c ≈ 1708`, `Nusselt Number`, nhiệt độ tới hạn `Tc ≈ 2.269` ở `ising`, `flow_gamma` và `mortality` ở `slime_mold`.
- Thử các giới hạn lý thuyết để kiểm chứng mô hình: tắt `damping`, hạ biên độ về vùng tuyến tính, hoặc kiểm tra `Nu ≈ 1` ở chế độ dẫn nhiệt thuần.
- Dùng `docs/thuat-ngu-vi.md` để thống nhất thuật ngữ Anh–Việt khi đọc tài liệu tham khảo.

## 6. Ghi sổ thí nghiệm có kỷ luật

Công cụ **Sổ thí nghiệm** lưu mô phỏng, preset, bảng màu, tham số, 12 mẫu đồ thị gần nhất và chỉ số hiện tại vào trình duyệt (`aether-notebook-v1`, tối đa 40 ảnh chụp). Hãy dùng nó như một cuốn nhật ký có cấu trúc:

1. Ghi câu hỏi và dự đoán ban đầu.
2. Lưu ảnh chụp ở preset gốc, đặt tên dễ nhớ theo tham số vừa đổi.
3. Ghi chỉ số quan sát được sau khi chạy đủ thời gian.
4. Rút ra một câu giải thích nối với phương trình hoặc cơ chế vật lý.

Định kỳ dùng **Xuất** để sao lưu `aether-notebook.json`, hoặc **Xuất trạng thái JSON** để chia sẻ toàn bộ cấu hình thí nghiệm; dùng **Khôi phục** để chạy lại đúng thí nghiệm cũ.

## 7. Ôn tập ngắt quãng và tự kiểm tra

- Quay lại một mô phỏng sau 1 ngày, 3 ngày và 1 tuần thay vì học dồn một lần. Mỗi lần quay lại, chạy lại preset mà không xem đáp án trước.
- Bám theo [lộ trình 8 tuần](lo-trinh-hoc-tap-vi.md): mỗi tuần có 2–4 mô phỏng, bài tập trong [bộ bài tập](bai-tap-vi/README.md) và 3 câu hỏi kiểm tra cuối tuần.
- Gắn sao các mô phỏng hay quên bằng phím `S` để ôn nhanh trong mục **Yêu thích**, và dùng bảng lệnh nhanh `Ctrl+K` để chuyển mô phỏng không cần rời bàn phím.
- Tự giải thích lại bằng giọng của mình vì sao một hiện tượng xảy ra (ví dụ vì sao hệ hỗn loạn `λ > 0` vẫn bảo toàn năng lượng khi `damping = 0`). Nếu không diễn đạt được mà không nhìn ghi chú, hãy mở lại mô phỏng và kiểm tra.

## 8. Gợi ý thói quen 20 phút mỗi ngày

- **0–3 phút — Khởi động:** xem lại 3 dòng ghi chú hôm trước, mở nhanh mô phỏng đang học bằng `Ctrl+K` hoặc danh sách **Gần đây**.
- **3–5 phút — Đặt câu hỏi:** chọn một mô phỏng hoặc một bài tập ngắn, đọc phương trình chủ đạo và **Hiện tượng & Giải thích**, viết dự đoán cho một tham số duy nhất.
- **5–12 phút — Thực nghiệm:** chạy preset gốc, lưu ảnh chụp vào **Sổ thí nghiệm**, đổi đúng một tham số, theo dõi chỉ số trên `metric-strip` và **Lịch sử chỉ số**.
- **12–16 phút — Đối chiếu:** nếu kết quả lệch dự đoán, kiểm tra thứ tự chạy đủ lâu chưa, có quên nhấn `R` không, chế độ xem và bảng màu có gây đánh lừa thị giác không, hoặc ảnh hưởng của `seed`.
- **16–20 phút — Chốt lại:** ghi 3 dòng (câu hỏi, số đo chính, điều rút ra) và dặn mình câu hỏi cho ngày mai.

Sau vài tuần, 20 phút đều đặn mỗi ngày sẽ tạo thành vòng lặp dự đoán → đo → giải thích tự nhiên hơn là chạy ngẫu nhiên nhiều mô phỏng trong một buổi.

## 9. Vài cạm bẫy thường gặp

- **Đổi nhiều tham số cùng lúc:** không thể biết chỉ số thay đổi vì nguyên nhân nào; hãy hoàn tác từng bước bằng `R` hoặc nạp lại preset.
- **Tin vào màu sắc thay vì số:** đổi bảng màu (`P`) chỉ đổi hiển thị trường, không đổi vật lý; hãy xác nhận bằng bảng chỉ số và đồ thị.
- **Kết luận quá sớm:** nhiều mô phỏng cần thời gian khởi động hoặc thô hóa miền trước khi chỉ số ổn định; chờ qua giai đoạn chuyển tiếp rồi mới đo.
- **Quên `R` sau khi đổi tham số:** ở mô phỏng có trạng thái, trạng thái cũ vẫn còn trong bộ nhớ cho đến khi đặt lại hoặc nạp lại preset.
- **Bỏ qua sai số số học:** luôn kiểm tra các chỉ số bảo toàn và sai số solver để biết kết quả mô phỏng đáng tin đến đâu.

---

## Tài liệu liên quan

- [Hướng dẫn sử dụng Aether (Tiếng Việt)](huong-dan-vi.md) — giao diện, phím tắt, Sổ thí nghiệm, xuất/nhập dữ liệu.
- [Lộ trình tự học 8 tuần](lo-trinh-hoc-tap-vi.md) — kế hoạch học theo tuần kèm tiểu dự án và câu hỏi kiểm tra.
- [Tutorials theo chủ đề](tutorials-vi/README.md) — thứ tự khám phá theo lĩnh vực và gợi ý cho người mới.
- [Danh mục hướng dẫn mô phỏng](sims-vi/README.md) — phương trình, tham số, chỉ số và thí nghiệm gợi ý cho từng mô phỏng.
- [Bộ bài tập](bai-tap-vi/README.md) · [Thí nghiệm gợi ý](experiments-vi.md) · [Thuật ngữ](thuat-ngu-vi.md) · [Câu hỏi thường gặp](faq-vi.md).
