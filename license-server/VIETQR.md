# BilTube 1.2.19 — Mua VIP và Hỗ trợ Zalo

Bản 1.2.19 là bản thử nghiệm; không thay đổi Worker hoặc phương thức thanh toán của 1.2.18.

- Bấm **Bản quyền → Mua VIP** để hiện VietQR riêng của máy, số tiền 200.000đ.
- QR nhóm Zalo và link [BilTube Hỗ Trợ](https://zalo.me/g/tjqre6y4zhpftuk0lnmm) được hiển thị riêng cạnh QR chuyển khoản. Không dùng QR nhóm để thanh toán.
- Nội dung chuyển khoản gồm `DKVIP` + khoảng trắng + 19 ký tự base36; đúng 25 ký tự. Không bỏ hoặc cắt ký tự.
- QR sinh cục bộ, không gọi dịch vụ QR ngoài. Người dùng kiểm tra MB Bank, STK và tên người nhận trên ứng dụng ngân hàng trước khi xác nhận.
- Sau khi nhận tiền, Tuấn Bil mở `GIAI_MA_DKVIP.cmd`, dán nội dung chuyển khoản để lấy mã máy BT đầy đủ, rồi dùng công cụ tạo key VIP cũ. Không tự xác nhận thanh toán hoặc tự cấp key.
- Giữ nguyên Worker, D1 và khóa hiện tại. Sau khi build, thêm SHA-256 EXE mới vào APP_SHA256 (phân cách dấu phẩy, giữ các hash cũ), kiểm tra QR bằng ứng dụng ngân hàng và test nâng cấp trước khi phát hành.

Chi tiết QR: https://vietqr.net/portal-service/download/documents/QR_Format_T%26C_v1.0_VN_092021.pdf
