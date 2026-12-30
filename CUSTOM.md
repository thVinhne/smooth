# Thay đổi so với bản gốc

Gốc: https://github.com/fursonek/smooth, v0.7.1. Đọc file này trước khi gộp bản mới.

## Tắt tự cập nhật, vẫn thông báo bản mới

- **Vì sao:** bấm *Update now* sẽ ghi đè bản custom bằng bản chính thức.
- **Ở đâu:** `SELF_INSTALL = false` trong `crates/shell/src/views/update.rs` ẩn nút *Update now*.
- **Vẫn giữ:** việc hỏi GitHub, thông báo, ghi chú phát hành và nút *All changes*.
- **Khi gộp:** nếu tác giả thêm đường cập nhật khác gọi `Act::Update` hoặc `update::fetch`, phải tắt cả đường đó.

## Ô *Cài đặt* trên thanh

- **Vì sao:** mở cửa sổ Cài đặt bằng một cú nhấp.
- **Ở đâu:** `Island::Settings` trong `crates/core/src/config.rs`; vẽ và bấm trong `crates/shell/src/views/bar.rs`; tên trong `views/settings.rs`.
- **Bật:** mặc định tắt. *Cài đặt → Tiện ích*, mục *Cài đặt*, chọn vị trí.
- **Khi gộp:** nếu tác giả thêm ô mới vào `Island`, giữ cả hai. Nếu tác giả cũng làm ô Cài đặt, chọn một.

## Ẩn cả thông báo Windows đầu tiên

- **Vì sao:** khi `ShellExperienceHost` vừa mở, khung thông báo được hiện lúc còn rộng 0, nên Smooth bỏ sót.
- **Ở đâu:** `may_be_banner` và `of_banners` trong `crates/platform/src/wins.rs`.
- **Khi gộp:** nếu tác giả đã sửa lỗi này, bỏ phần của mình.

## W A S D trong Alt+Tab

- **Vì sao:** chọn cửa sổ mà không phải rời tay sang phím mũi tên.
- **Ở đâu:** `wasd` trong `crates/shell/src/input.rs`; `Switcher::wasd` trong `crates/core/src/config.rs`; công tắc trong `views/settings.rs`; 2 dòng cuối mỗi tệp `crates/core/src/lang/*.txt` trừ `en.txt` (ngoài tiếng Việt vẫn để tiếng Anh).
- **Bật:** mặc định tắt. *Cài đặt*, trang phím tắt, *W A S D trong Alt+Tab*.
- **Cách chạy:** chỉ di chuyển khi ô tìm còn trống; đã gõ chữ khác thì là chữ thường.
- **Khi gộp:** nếu xung đột ở cuối tệp ngôn ngữ, giữ cả hai.

## Widget trên desktop và cụm nút

- **Vì sao:** xem lịch và nhạc ngay trên desktop, bật tắt bằng một nút.
- **Ở đâu:** `Widgets` trong `crates/core/src/config.rs`; `crates/core/src/desk.rs`; `crates/shell/src/desk.rs` và `views/desk.rs`; cụm nút trong `views/widgets.rs`.
- **Bật:** mặc định tắt. *Cài đặt → Bảng chính*, mục *Widget trên desktop*.
- **Khi gộp:** nếu tác giả thêm phần mới vào `Config`, giữ cả hai.

## Viên thuốc ở cạnh trên

- **Vì sao:** muốn Dynamic Island kiểu PixelPerch ở trên, thanh vẫn ở dưới.
- **Ở đâu:** `Bar::pill_top` trong `crates/core/src/config.rs`; `top_of`, `is_top`, `real` trong `crates/shell/src/state.rs` (mỗi màn hình có thêm một "màn hình trên" với mã riêng); `at_the_top` trong `layout.rs`; rê chuột mở bảng là `at_the_top` trong `input.rs`.
- **Bật:** mặc định tắt. *Cài đặt → Thanh ứng dụng*, *Viên thuốc ở trên cùng*. Không có tác dụng khi thanh cũng ở trên. Ẩn hiện theo đúng cài đặt *Ẩn thanh*, nhưng khi đang ẩn chỉ gọi ra được ở đúng chỗ của nó (`pill_span` trong `overlay.rs`), không phải cả cạnh.
- **Khi gộp:** code mới đọc `cfg.bar.edge` mà biết màn hình thì đổi thành `State::edge(monitor)`; so mã màn hình với Windows thì bọc `real()`.

## Lọc mục đã lưu

- **Vì sao:** xem riêng ảnh, video, tệp trong tab *Mục đã lưu*. Không có *Tất cả*: chữ và link xem bằng *Hiển thị mọi thứ*.
- **Ở đâu:** `Kept`, `among`, `is_video` trong `crates/core/src/stash.rs`; hàng nút và `kept` trong `crates/shell/src/views/home.rs`; `Act::Kept`.
- **Khi gộp:** nếu tác giả thêm bộ lọc ở tab này, chọn một.

## Chia thông báo theo người gửi

- **Vì sao:** xem riêng thông báo của Windows, của app agent và của app khác.
- **Ở đâu:** `Family` trong `crates/core/src/toast.rs` (danh sách app agent và app Windows); `State::family`, `note_rows`; hàng nút trong `views/home.rs`.
- **Thêm app agent mới:** thêm tên vào `AGENTS` trong `Family::of`.
