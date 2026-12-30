# API JavaScript và Tự động hóa — `window.__aether`

Sau khi WASM khởi tạo xong trong `boot()`, `exposeDebugApi()` trong `web/app.js` gắn đối tượng `window.__aether` vào cửa sổ trình duyệt. Có thể gọi trực tiếp từ DevTools Console để chuyển mô phỏng, đổi ngôn ngữ, đọc tham số/metrics, quản lý sổ tay và xuất dữ liệu.

## Thuộc tính chỉ đọc (getter)

| Thuộc tính | Kiểu | Ý nghĩa |
| --- | --- | --- |
| `sim` | `string \| null` | ID mô phỏng hiện tại (`currentSim`). |
| `meta` | `object \| null` | Metadata hiện tại (`id`, `name`, `category`, `equation`, `controls`, `presets`...). |
| `running` | `boolean` | `true` khi vòng lặp mô phỏng đang chạy. |
| `fps` | `number` | Tốc độ khung hình làm mượt (EMA). |
| `lang` | `"vi" \| "en"` | Ngôn ngữ giao diện hiện tại (`getLang()`). |
| `recording` | `boolean` | Đang ghi telemetry hay không. |
| `favFilter` | `boolean` | Bộ lọc chỉ hiển thị mô phỏng yêu thích. |
| `commandPaletteOpen` | `boolean` | Command palette đang mở hay không. |

## Điều khiển mô phỏng và tham số

- `selectSim(id, opts = {}) → boolean` — Chọn mô phỏng theo `id`; `opts` hỗ trợ `{ colormap, preset }`. Trả về `true` nếu khởi tạo WASM thành công, ngược lại `false`.
- `stepOnce() → void` — Tiến một bước cố định `1/60` giây, vẽ lại canvas và cập nhật metrics.
- `resetSim() → void` — Đặt lại mô phỏng (`aether_reset`), xóa lịch sử plot/metric và cập nhật metrics.
- `togglePlay() → void` — Bật/tắt trạng thái chạy (`running`).
- `getParams() → object` — Bản sao nông các tham số hiện tại (`{ ...paramState }`).
- `randomizeSeed() → void` — Ngẫu nhiên hóa `seed` trong khoảng cho phép rồi đặt lại mô phỏng.
- `randomizeParams() → void` — Ngẫu nhiên hóa các control kiểu `range` (trừ `seed`), bỏ chọn preset và đặt lại mô phỏng.
- `cyclePreset(delta = 1) → void` — Xoay vòng preset hiện tại theo `delta` (+1 hoặc -1), áp dụng preset và cập nhật metrics.
- `serializeState() → string` — Chuỗi query state (`sim`, `colormap`, `preset`, `p.*`) của mô phỏng hiện tại.
- `applyHashState(rawHash = location.hash) → void` — Khôi phục trạng thái từ chuỗi hash (`#...`).
- `applyQueryState() → boolean` — Áp dụng `lang`, `sim`, `preset` từ `location.search`; trả về `true` nếu tìm thấy mô phỏng hợp lệ.
- `getExplanation() → string` — Nội dung giải thích hiện tại trong `#sim-explanation` (rỗng nếu chưa có).

## Metrics, lịch sử và xuất dữ liệu

- `getPlotHistory() → number[]` — Bản sao mảng giá trị chuỗi plot (tối đa 90 điểm).
- `getMetricHistory() → Array<{ step, metric, value }>` — Bản sao lịch sử metric (tối đa 300 điểm).
- `exportMetricHistoryCsv() → boolean` — Tải `metric-history-<sim>.csv`; trả về `false` nếu lịch sử rỗng.
- `exportPNG() → boolean` — Xuất canvas thành `aether-<sim>.png`; trả về `false` nếu chưa có mô phỏng hoặc lỗi.
- `copyURL() → Promise<boolean>` — Đồng bộ URL hiện tại và chép liên kết chia sẻ vào clipboard.
- `shareLink() → Promise<boolean>` — Gọi `copyURL()`, hiển thị toast và cập nhật nhãn nút chia sẻ.
- `copyMetricsCsv() → Promise<boolean>` — Cập nhật metrics và chép CSV `key,value` vào clipboard.
- `exportStateJson() → boolean` — Tải `aether-state-<sim>-<ts>.json` (sim, preset, colormap, seed, params, notebook).
- `importStateJson(file) → Promise<boolean>` — Nhận đối tượng `File` JSON và nạp trạng thái (trỏ tới `importStateFile`).

## Sổ tay, yêu thích và giao diện

- `getNotebook() → object[]` — Đọc danh sách snapshot từ `localStorage` (`aether-notebook-v1`, tối đa 40 mục).
- `saveSnapshot() → void` — Lưu snapshot hiện tại (sim, preset, colormap, params, plot, metrics).
- `restoreSnapshot(item) → void` — Khôi phục mô phỏng và tham số từ một snapshot.
- `exportNotebook() → boolean` — Tải `aether-notebook.json`.
- `importNotebook(file) → Promise<boolean>` — Gộp snapshot từ `File` JSON vào sổ tay.
- `getFavorites() → string[]` — Bản sao danh sách ID yêu thích.
- `getRecents() → string[]` — Bản sao 6 ID mô phỏng xem gần đây.
- `toggleFavorite(id = currentSim) → void` — Bật/tắt yêu thích cho `id`.
- `setFavFilter(active) → void` / `toggleFavFilter() → void` — Đặt hoặc đảo bộ lọc chỉ hiện yêu thích.
- `toggleRecording() → void` — Bắt đầu/dừng ghi telemetry (mẫu mỗi 200 ms; dừng sẽ tải `aether-recording-<sim>-<ts>.csv`).
- `toggleTheme() → void` — Đảo giao diện `dark` ↔ `paper` và lưu vào `aether-theme`.
- `toggleHelp(force?) → void` — Mở/đóng bảng trợ giúp phím tắt (có thể truyền `true`/`false`).
- `toggleRail(targetId) → void` — Thu gọn/mở rộng thanh rail (`rail-left`, `rail-right`) và tính lại kích thước canvas.
- `openCommandPalette() → void`, `closeCommandPalette(restoreFocus = true) → void`, `toggleCommandPalette(force?) → void` — Điều khiển command palette.

## Ngôn ngữ (i18n)

- `setLang(lang) → void` — Đặt ngôn ngữ (`"vi"` hoặc `"en"`, giá trị khác sẽ về `"vi"`), lưu `aether-lang` và gọi `applyLanguage()` để dịch lại toàn bộ giao diện cùng URL.
- `toggleLang() → void` — Đảo `vi` ↔ `en` rồi gọi `applyLanguage()`.

## Ví dụ từ DevTools Console

```js
// Chuyển sang mô phỏng slime_mold với preset đầu tiên và ngôn ngữ tiếng Anh
__aether.selectSim("slime_mold", { colormap: "viridis", preset: "foraging_network" });
__aether.setLang("en");

// Đọc tham số, lịch sử plot và giải thích hiện tại
console.log(__aether.getParams());
console.log(__aether.getPlotHistory().at(-1));
console.log(__aether.getExplanation().slice(0, 120));

// Tạm dừng, tiến một bước, rồi đổi lại tiếng Việt
__aether.togglePlay();
__aether.stepOnce();
__aether.toggleLang();
```
