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
