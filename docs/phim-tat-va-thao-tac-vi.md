# Aether — Phím tắt và thao tác (Tiếng Việt)

> Tài liệu tham chiếu đầy đủ về bàn phím, chuột/khung vẽ, thanh công cụ, đo lường, chia sẻ liên kết, bảng lệnh, xuất/nhập dữ liệu và sổ thí nghiệm của Aether — studio vật lý tính toán Rust + WebAssembly (89 mô phỏng). Mọi phím đều được đối chiếu trực tiếp với `web/app.js` và `web/index.html`.

## 1. Phím tắt bàn phím

Phím tắt toàn cục được xử lý ở `window` (`keydown`). Khi con trỏ đang ở `INPUT`, `SELECT` hoặc `TEXTAREA`, hoặc khi giữ `Ctrl` / `Meta` / `Alt`, các phím tắt thường bị bỏ qua. Hai ngoại lệ: `Ctrl+K` / `Cmd+K` luôn mở bảng lệnh, và `Esc` vẫn đóng hộp thoại Trợ giúp.

| Phím | Hành động |
|---|---|
| `Space` | Chạy / tạm dừng mô phỏng (`#btn-play`) |
| `R` | Đặt lại mô phỏng (xóa lịch sử đồ thị và lịch sử chỉ số) |
| `.` | Tiến một bước cố định `1/60 s` rồi vẽ lại và cập nhật chỉ số |
| `F` | Bật / tắt toàn màn hình khung `#stage` |
| `T` | Đổi giao diện tối / giấy (`aether-theme`) |
| `S` | Bật / tắt yêu thích mô phỏng hiện tại (`aether-favorites-v1`) |
| `L` | Đổi ngôn ngữ giao diện Việt / Anh (`aether-lang`) |
| `1`–`9` | Chọn nhanh mô phỏng theo thứ tự `metaList` |
| `[` / `]` | Chuyển cấu hình mẫu trước / sau (vòng tròn) |
| `/` | Đưa con trỏ vào và bôi đen ô tìm kiếm `#sim-search` |
| `P` | Xuất ảnh PNG khung hình hiện tại |
| `C` | Chuyển bảng màu trường kế tiếp (12 bảng màu) |
| `?` | Mở / đóng hộp thoại Trợ giúp & Phím tắt |
| `Esc` | Đóng hộp thoại Trợ giúp (khi đang mở) |
| `Ctrl+K` / `Cmd+K` | Mở / đóng bảng lệnh |

**Điều hướng trong bảng lệnh** (khi đang mở): `↑` / `↓` di chuyển lựa chọn, `Enter` thực thi mục đang chọn, `Tab` / `Shift+Tab` giữ tiêu điểm trong hộp thoại, `Esc` hoặc bấm nền tối đóng bảng lệnh.

## 2. Chuột và khung vẽ (`#sim-canvas`)

Khung vẽ nhận sự kiện con trỏ và chuyển nguyên tọa độ `offsetX, offsetY` cùng trạng thái nút cho engine WASM qua `aether_pointer`:

| Sự kiện | Lời gọi WASM | Ý nghĩa |
|---|---|---|
| `pointerdown` | `aether_pointer(0, x, y, e.buttons)` | Bắt đầu kéo / nhấn |
| `pointermove` | `aether_pointer(1, x, y, e.buttons)` | Kéo liên tục |
| `pointerup` | `aether_pointer(2, x, y, e.buttons)` | Thả chuột |
| `wheel` | `aether_pointer(3, x, y, deltaY > 0 ? 1 : 0)` | Cuộn để thu phóng; chặn cuộn trang (`preventDefault`) |

- `e.buttons` là bitmask: nút trái = `1`, nút phải = `2`. Mỗi mô phỏng tự diễn giải công cụ theo bitmask; ví dụ ở `slime_mold`, kéo trái thả thức ăn còn kéo phải thả chất xua (bỏ qua ở chế độ `maze` và `streaming`).
- Cuộn xuống (`deltaY > 0`) gửi mã `1`, cuộn lên gửi mã `0`; mô phỏng nào không hỗ trợ thu phóng sẽ bỏ qua tín hiệu này.
- Canvas có `tabindex="0"`, `role="img"`; kích thước được vẽ lại theo `devicePixelRatio` (tối đa 2) và kích thước `#stage` mỗi khi đổi kích thước cửa sổ hoặc bật/tắt cột.

## 3. Thanh trên cùng và điều hướng

- **Chọn mô phỏng**: hộp chọn `#sim-select` (kèm nhãn lĩnh vực `#sim-category`), nút gắn sao `#fav-toggle-btn` ngay cạnh.
- **Cột di động**: `#btn-toggle-sims` bật/tắt cột trái `#rail-left`; `#btn-toggle-controls` bật/tắt cột phải `#rail-right` (trạng thái nút qua `aria-expanded`).
- **Chỉ báo**: `#fps-badge` (`#fps-val`) cập nhật FPS mỗi 500 ms; `#credit-badge` (`#credit-text`) đọc `/credit.json` khi khởi động và mỗi 15 giây.
- **Giao diện & ngôn ngữ**: `#lang-toggle-btn` hiển thị ngôn ngữ đích (`EN` khi đang ở `vi`, `VI` khi đang ở `en`); `#theme-toggle-btn` (biểu tượng mặt trời / trăng) chuyển nền tối / nền giấy; `#command-palette-btn` mở bảng lệnh.
- **Chia sẻ & xuất**: `#share-link-btn` sao chép liên kết chia sẻ kèm toast; `#toolbar-export-png-btn` xuất PNG kèm vùng trạng thái `#export-png-status`.
- **Điều khiển phát**: `#btn-step` (tiến một bước), `#btn-play` (chạy / tạm dừng, đổi biểu tượng `#icon-pause` / `#icon-play`), `#btn-reset` (đặt lại), `#btn-fullscreen` (toàn màn hình khung `#stage`).
- **Cột trái `#rail-left`**: ô tìm kiếm `#sim-search` lọc theo tên, lĩnh vực, mã mô phỏng (không phân biệt hoa thường); nút `#fav-filter-btn` chỉ hiện mục yêu thích; danh sách nhóm **Gần đây** (tối đa 6 mục, `aether-recent-v1`), **Yêu thích** (tối đa 64 mục, `aether-favorites-v1`) và theo lĩnh vực; chân cột nhắc `Space`, `R`, `.`, `F`.

## 4. Cột điều khiển bên phải

- **Cấu hình mẫu (`#preset-list`)**: chọn preset sẽ áp dụng preset, xóa lịch sử đồ thị / lịch sử chỉ số, nạp lại tham số mặc định.
- **Tham số (`#controls-list`)**: thanh trượt (`range`), công tắc (`toggle`) và hộp chọn (`select`) cập nhật engine ngay lập tức; thay đổi thủ công sẽ bỏ chọn preset hiện tại và hẹn đồng bộ URL sau 120 ms.
- **Bảng màu (`#colormap-select`)**: 12 bảng màu `viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`.
- **Đo lường**: dải phương trình `#equation` và chỉ số trực tiếp `#metric-strip` dưới khung vẽ; `#plot-header`, đồ thị `#plot-canvas` (90 mẫu gần nhất), nút **Sao chép số liệu** `#copy-metrics-btn` chép bảng chỉ số hiện tại dạng CSV `key,value` vào bộ nhớ tạm, bảng `#metrics-table`.
- **Mô tả & giải thích**: `#sim-description` và `#explanation-panel` (`#sim-explanation`) trình bày hiện tượng và mô hình vật lý.
- **Lịch sử chỉ số (`#metric-history-panel`)**: canvas `#metric-history-canvas` vẽ tối đa **300 mẫu** của chỉ số chính (`plotKey`); thông báo `#metric-history-empty` hiện khi chưa có mẫu; nút `#metric-history-csv-btn` tải `metric-history-<id>.csv` (`step,metric,value`) hoặc báo toast nếu chưa có mẫu.
- **Xuất (`#export-panel`)** và **Sổ thí nghiệm (`#notebook-panel`)**: các nút thao tác dữ liệu mô tả ở mục 7–8.

## 5. Liên kết chia sẻ và tham số URL

- **Nút chia sẻ** `#share-link-btn` (thanh trên) và `#copy-url-btn` (nhóm Xuất): đồng bộ URL hiện tại rồi sao chép `<origin><pathname>?sim=<id>&preset=<preset>&lang=<vi|en>`. Liên kết chia sẻ chỉ gồm query `sim`, `preset` (nếu có) và `lang`, không kèm hash tham số.
- **Tham số truy vấn** (`applyQueryState`, chạy khi tải trang): `?sim=<id>` chọn mô phỏng; `?preset=<id>` chỉ áp dụng khi tồn tại trong `meta.presets`; `?lang=vi|en` (không phân biệt hoa thường) ghi đè ngôn ngữ.
- **Tham số hash** (`applyHashState`, chạy khi tải trang và mỗi sự kiện `hashchange`): `#sim=<id>&colormap=<tên>&preset=<id>&p.<khóa>=<giá trị>`; chấp nhận bí danh `cm=` cho `colormap` và khóa trần không có tiền tố `p.`. Giá trị `range` bị kẹp trong `[min, max]`; `toggle` nhận `true`/`1`/`on`; `select` chỉ nhận tùy chọn hợp lệ; nếu có tham số ghi đè cùng `preset` thì bỏ chọn preset.
- **Đồng bộ tự động**: mọi thay đổi mô phỏng / preset / bảng màu / tham số / ngôn ngữ được gom và ghi lại sau 120 ms qua `history.replaceState` thành `?sim=...&preset=...&lang=...#sim=...&colormap=...&p.<khóa>=...` (`serializeState` bỏ các tham số trùng mặc định khi đang có preset).
- **Thứ tự tải**: `applyQueryState()` chạy trước; nếu `location.hash.length > 1` hoặc query không chọn được mô phỏng thì mới gọi `applyHashState(location.hash)`.

## 6. Bảng lệnh (Command Palette)

- Mở bằng nút `#command-palette-btn` hoặc `Ctrl+K` / `Cmd+K`; đóng bằng `Esc`, nút `×`, hoặc bấm ra ngoài hộp thoại. Tiêu điểm được trả về phần tử trước đó khi đóng.
- Gõ để lọc theo nhiều từ khóa (AND): danh sách **Mô phỏng** (mã, tên, lĩnh vực, mô tả) và **Thao tác nhanh** (Xuất PNG, Đổi ngôn ngữ, Xuất trạng thái JSON, Sao chép liên kết chia sẻ, Đặt lại mô phỏng, Đổi giao diện, Bật/tắt trợ giúp, Bật/tắt đồ thị chỉ số, Chạy / tạm dừng).
- `↑`/`↓` đổi mục đang chọn (cuộn tới mục), `Enter` hoặc bấm chuột thực thi rồi đóng bảng lệnh; `Tab` / `Shift+Tab` giữ tiêu điểm bên trong hộp thoại. Thao tác **Bật/tắt đồ thị chỉ số** ẩn / hiện cả `#plot-canvas` và `#metric-history-canvas`.

## 7. Xuất ảnh, dữ liệu và trạng thái

- **PNG** (`#export-png-btn`, `#toolbar-export-png-btn`, phím `P`, bảng lệnh): vẽ lại khung hình hiện tại nếu engine sẵn sàng rồi tải `aether-<id>.png` (ưu tiên `canvas.toBlob`, dự phòng `toDataURL`). Hiện trạng thái ở `#export-png-status` và toast trong ~2,2 giây; báo lỗi nếu chưa chọn mô phỏng.
- **CSV đo lường** (`#export-csv-btn`): tải `aether-<id>-telemetry.csv` gồm 90 mẫu gần nhất, cột `timestamp_ms,iso_timestamp,<plotKey>`.
- **Ghi lại** (`#record-telemetry-btn`): lấy mẫu mỗi 200 ms (chỉ số chính và toàn bộ bảng chỉ số); bấm lần nữa để dừng và tải `aether-recording-<id>-<thời-điểm>.csv` với cột `time_s,metric_key,value`.
- **Xuất trạng thái JSON** (`#export-state-btn`): tải `aether-state-<id>-<thời-điểm>.json` gồm `sim`, `preset`, `colormap`, `seed`, `params` và `notebook`.
- **Nhập trạng thái JSON** (`#import-state-btn` mở hộp chọn tệp `#state-import-file`, nhận `.json`): kiểm tra mã mô phỏng tồn tại, nạp bảng màu / preset hợp lệ, kẹp tham số `range`, kiểm tra `toggle` / `select`, đếm số tham số không hợp lệ để báo toast, gộp `notebook` theo `id` (tối đa 40), sau đó đặt lại mô phỏng và đồng bộ URL.
- **Ngẫu nhiên hóa**: `#random-seed-btn` chọn seed ngẫu nhiên 1–9999 (kẹp theo miền điều khiển `seed`), cập nhật thanh trượt, bỏ chọn preset và đặt lại; `#random-params-btn` ngẫu nhiên mọi thanh trượt `range` trừ `seed` rồi đặt lại; `#next-preset-btn` chuyển sang preset kế tiếp.

## 8. Sổ thí nghiệm (`#notebook-panel`)

- Lưu cục bộ trong `localStorage` khóa `aether-notebook-v1`, tối đa **40 ảnh chụp**.
- **Lưu ảnh chụp** (`#notebook-save-btn`): ghi mô phỏng, preset, bảng màu, tham số, bảng chỉ số và tóm tắt đồ thị (12 mẫu cuối: khóa, số mẫu, giá trị mới nhất, min, max, mảng `tail`).
- **Xuất sổ** (`#notebook-export-btn`): tải `aether-notebook.json` (mảng ảnh chụp); **Nhập sổ** (`#notebook-import-btn` → `#notebook-import-file`) nhận mảng hoặc `{ snapshots }` / `{ items }`, gộp theo `id`, sắp xếp mới nhất trước và cắt còn 40; **Xóa hết** (`#notebook-clear-btn`) xóa toàn bộ sổ.
- Danh sách `#notebook-list`: mỗi mục có nút **Khôi phục** (chọn lại mô phỏng, bảng màu, preset, gán lại tham số và đặt lại) và **Xóa** từng ảnh chụp.

## 9. Trợ giúp và lưu trữ cục bộ

- Hộp thoại Trợ giúp (`?`, nút đóng, `Esc` hoặc bấm nền) hiển thị bảng phím tắt rút gọn `HELP_SHORTCUTS`, hướng dẫn điều khiển và ghi chú vật lý (phương trình + mô tả mô phỏng hiện tại).
- Khóa lưu trữ: `aether-theme` (giao diện), `aether-lang` (ngôn ngữ), `aether-favorites-v1` (yêu thích), `aether-recent-v1` (gần đây), `aether-notebook-v1` (sổ thí nghiệm).
- API gỡ lỗi `window.__aether` cung cấp các hàm thao tác nhanh như `selectSim`, `stepOnce`, `resetSim`, `togglePlay`, `exportPNG`, `exportMetricHistoryCsv`, `copyURL`, `shareLink`, `toggleHelp`, `openCommandPalette`… phục vụ kiểm thử tự động.
