# BTube 1.2.21 — Performance & UI (test)

- AMOLED, giữ màu chủ đề và RGB khi chế độ máy yếu tắt.
- Chế độ máy yếu: tạm ngừng RGB, ambient, preview, preload Shorts, biểu đồ xem lại, cuộn mượt, render nguyên kích thước và chọn bitrate nâng cao; không thay đổi các lựa chọn đã lưu và không ép giảm chất lượng video.
- Hẹn giờ 5/15/30/60/90/120 phút, hủy/đặt lại, tạm dừng mọi tab đang phát, không tắt Windows. Không lưu timer khi tắt ứng dụng.
- Cài đặt > Phím tắt: K/P, M/U, T/W, I/O, không ảnh hưởng Ctrl/Shift.
- Thống kê thời gian xem phiên hiện tại (ước tính, không lưu, không gửi mạng, bỏ qua ẩn danh/tắt lịch sử; mở Quyền riêng tư để xem và làm mới).
- Mini Player nổi trên các ứng dụng khác và tự mở khi thu nhỏ đang phát được bật mặc định, kể cả khi nâng cấp (di chuyển một lần; có thể tắt lại). Giữ Cinema Mode / RGB, hệ thống cấp phép, D1 và VietQR.

## Kiểm thử trước release

1. Build bằng BUILD_BTUBE.cmd với Worker và public key cũ.
2. Kiểm tra hash ứng dụng dist/stage-btube/BTube.exe rồi thêm vào allowlist, không xóa hash cũ.
3. Test nâng cấp từ 1.2.20, dữ liệu, VIP và trial. Test bật/tắt chế độ máy yếu, AMOLED và RGB, hover, Shorts, thanh công cụ và PIP; đảm bảo các thiết lập khôi phục. Test hẹn giờ, hủy, thay thế và hết hạn trong lúc phát/đang tải/đã pause, nhiều tab. Test phím tắt trong app và PIP, Shift+P, Ctrl+W, Ctrl+T, ô tìm kiếm.
4. Chỉ tạo release v1.2.21 sau khi test; đính kèm hai tệp BTube/BilTube 1.2.21 giống hệt nhau.

Chưa triển khai xác nhận chuyển khoản tự động, đồng bộ cloud cấu hình hay thống kê thời gian xem lâu dài; cần thiết kế riêng và cấu hình phù hợp.
