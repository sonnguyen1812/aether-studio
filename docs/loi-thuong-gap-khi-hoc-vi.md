# 12 lỗi thường gặp khi học vật lý bằng mô phỏng (Aether)

> Tài liệu ngắn dành cho người học dùng studio Aether: mỗi mục nêu một cái bẫy hay gặp khi quan sát mô phỏng và cách tránh cụ thể. Đọc kèm `docs/truc-giac-vat-ly-vi.md` và `docs/huong-dan-vi.md`.

---

### 1. Nhầm tỉ lệ hiển thị với đơn vị vật lý
Kéo giãn cửa sổ hay phóng to canvas làm hình to hơn nhưng không phải là thay đổi vật lý. Nhiều mô phỏng dùng lưới nội bộ cố định rồi phóng lên màn hình (ví dụ `slime_mold` chạy trên lưới `160×120`, `gpe` trên `64×64`), trong khi `seismic`, `wave`, `erosion`, `chladni` lại giải theo kích thước canvas — đổi kích thước ở nhóm này làm đổi cả độ phân giải số.
**Tránh:** đọc giá trị và đơn vị trên bảng chỉ số cùng phương trình chủ đạo thay vì ước lượng bằng mắt trên pixel; ghi rõ độ phân giải khi so sánh hai lần chạy.

### 2. Đọc sai bảng màu (colormap)
Aether có 12 bảng màu (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`). Đổi bảng màu chỉ đổi cách tô màu, không đổi vật lý; màu sáng/tối không phải giá trị tuyệt đối, và bảng cầu vồng như `turbo` có độ sáng không đơn điệu nên dễ gây ngộ nhận về biên độ, dấu của trường.
**Tránh:** dùng bảng tuần tự (`viridis`, `inferno`) cho đại lượng một dấu và bảng phân kỳ (`coolwarm`) cho đại lượng có dấu; đối chiếu thêm bảng chỉ số và CSV thay vì chỉ nhìn màu.

### 3. Thay nhiều tham số cùng lúc
Vặn vài thanh trượt rồi thấy kết quả đổi thì không biết tham số nào gây ra hiệu ứng gì; đây là lỗi phổ biến nhất khi khám phá tự do.
**Tránh:** bắt đầu từ một preset, chỉ đổi **một** tham số mỗi lần, giữ `seed` cố định và ghi lại từng bước vào Sổ thí nghiệm hoặc xuất trạng thái JSON để tái lập.

### 4. Bỏ qua bất ổn định số
Bước thời gian quá lớn, `time_scale` quá cao, lưới quá thô hoặc tham số ngoài vùng ổn định có thể làm năng lượng trôi, xuất hiện dao động giả, `NaN`/`Inf` — trông như hiện tượng vật lý mới nhưng thực chất là lỗi rời rạc hóa.
**Tránh:** theo dõi chỉ số bảo toàn (năng lượng, khối lượng, `div B`...); giảm `time_scale`/bước thời gian hoặc tăng độ phân giải nếu mô phỏng cho phép; kiểm tra hội tụ bằng `aether-cli convergence` hoặc giảm nửa bước xem kết quả có giữ nguyên không.

### 5. Nghĩ hỗn loạn là ngẫu nhiên
Hệ hỗn loạn (`lorenz`, `double_pendulum`) vẫn hoàn toàn tất định, không có xúc xắc nào; cái khó là quỹ đạo nhạy cảm điều kiện đầu nên hai lần chạy lệch cực nhỏ sẽ tách theo hàm mũ (`Lyapunov λ > 0`). Ngược lại, một số mô phỏng mới thực sự dùng số ngẫu nhiên có `seed` (như `sandpile`, `percolation`).
**Tránh:** phân biệt rõ hai loại; với hệ hỗn loạn hãy chạy cùng `seed`, so sánh hai điều kiện đầu gần nhau (preset `sensitivity`) và theo dõi `Lyapunov Estimate` / `Max Divergence`.

### 6. Xem mô hình nấm nhầy là sinh vật thật đến từng chi tiết
`slime_mold` không phải bản sao tế bào của *Physarum polycephalum*: nó gồm 4 chế độ mô hình hóa riêng (`foraging` kiểu Jones 2010, `maze` Tero–Nakagaki, `streaming` kiểu Kuramoto, `memory` quen hóa), mỗi chế độ chỉ nắm một khía cạnh; bản `physarum` cũ còn đơn giản hơn (một chế độ PTS).
**Tránh:** đọc `docs/slime-mold-vi.md` để biết giả định và giới hạn của từng chế độ, chỉ so sánh với thực nghiệm ở mức hành vi định tính, không ngoại suy kết quả một chế độ sang toàn bộ sinh vật.

### 7. Tin tưởng một lần chạy duy nhất
Một lần chạy có thể rơi vào trạng thái chưa bão hòa, phụ thuộc `seed` hoặc chỉ là một mẫu may rủi; nhìn đúng một khung hình rồi kết luận là kết luận quá sớm.
**Tránh:** chạy nhiều `seed` và nhiều lần, để mô phỏng đủ lâu cho chỉ số ổn định, xuất CSV/lịch sử chỉ số (hoặc dùng nút Ghi lại) và nhìn xu hướng/phân bố thay vì một ảnh chụp.

### 8. Chỉ nhìn hình ảnh mà bỏ qua chỉ số và phương trình
Hình vẽ đẹp dễ đánh lừa; chỉ số đo lường và phương trình chủ đạo ở dải dưới khung mới là chỗ đối chiếu với lý thuyết.
**Tránh:** với mỗi preset, chọn trước một chỉ số chính (như `Trail Mass`, `Order φ`, `Nusselt Number`, `Energy`) để theo dõi và đọc phương trình đi kèm trước khi giải thích hiện tượng.

### 9. Nhầm thao tác đặt lại với tiếp tục thí nghiệm
Nhấn `R`, đổi preset hay thay đổi tham số sẽ bỏ đánh dấu preset đang chọn; nạp preset/đặt lại còn xóa lịch sử đồ thị, nên dễ mất mạch so sánh.
**Tránh:** hiểu rõ khác biệt giữa tạm dừng (`Space`), tiến một khung (`.`), đặt lại (`R`) và đổi preset; lưu ảnh chụp vào Sổ thí nghiệm trước khi thử nghiệm mới để có thể khôi phục.

### 10. Cho rằng tham số là biến liên tục vô hạn hoặc mọi chế độ dùng chung tương tác
Thanh trượt bị kẹp trong miền cho phép, và khi nhập trạng thái JSON các giá trị ngoài miền cũng bị kẹp lại (có báo qua toast). Ngoài ra một số tương tác không có tác dụng ở chế độ nhất định, ví dụ chuột phải vẽ chất đẩy bị bỏ qua ở `maze` và `streaming` của `slime_mold`.
**Tránh:** đọc miền giá trị và mô tả điều khiển của từng mô phỏng; thay đổi lớn phải thử từng bước để phát hiện ngưỡng chuyển chế độ thay vì giả định tuyến tính.

### 11. Mong đợi kết quả native và WebAssembly trùng khớp từng bit
Cùng `seed`, tham số và độ phân giải cho kết quả trùng khớp trên cùng nền tảng và cấu hình build, nhưng bản native `x86_64` và bản WASM có thể lệch nhau ở bit cuối do FMA và cách cài đặt hàm siêu việt.
**Tránh:** so sánh các bất biến vật lý và hành vi định tính thay vì đòi hỏi bit-exact; dùng `aether-cli metrics` để đối chiếu chỉ số một cách độc lập với giao diện.

### 12. Quên điều kiện biên và tính tuần hoàn của lưới
Nhiều mô phỏng dùng biên tuần hoàn kiểu hình xuyến (ví dụ `slime_mold` trên lưới toroidal `160×120`), còn `wave` lại cho chọn biên phản xạ hay hấp thụ (`boundary`, `damping`). Vật thể biến mất ở mép rồi hiện lại phía đối diện là do biên, không phải lỗi.
**Tránh:** đọc mô tả biên của mô phỏng trước khi diễn giải chuyển động; thử đổi điều kiện biên nếu có thanh trượt để thấy tác động rõ rệt lên năng lượng và hình dạng nghiệm.

---

*Mẹo chung: mỗi lần học một mô phỏng, hãy chọn một preset, đặt một câu hỏi "nếu tăng/giảm tham số X thì chỉ số Y đổi thế nào?", thay đổi đúng một thứ, ghi lại kết quả và giải thích bằng phương trình chủ đạo.*
