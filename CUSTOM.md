# Thay đổi so với bản gốc

Gốc: https://github.com/fursonek/smooth, v0.7.1. Đọc file này trước khi gộp bản mới.

## Tắt tự cập nhật, vẫn thông báo bản mới

- **Vì sao:** bấm *Update now* sẽ ghi đè bản custom bằng bản chính thức.
- **Ở đâu:** `SELF_INSTALL = false` trong `crates/shell/src/views/update.rs` ẩn nút *Update now*.
- **Vẫn giữ:** việc hỏi GitHub, thông báo, ghi chú phát hành và nút *All changes*.
- **Khi gộp:** nếu tác giả thêm đường cập nhật khác gọi `Act::Update` hoặc `update::fetch`, phải tắt cả đường đó.
