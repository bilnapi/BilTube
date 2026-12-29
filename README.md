<p align="center"><img src="assets/logo.png" alt="BTube" width="108"></p>
<h1 align="center">BTube</h1>
<p align="center">Trình phát video cho Windows · Tiếng Việt · Tự động cập nhật</p>

<p align="center"><a href="https://github.com/bilnapi/BilTube/releases/latest">Tải bản phát hành mới nhất cho Windows 10/11 x64</a> · <a href="https://zalo.me/g/tjqre6y4zhpftuk0lnmm">Nhóm Zalo hỗ trợ BTube</a></p>

## Tính năng

- Xem video, Shorts, toàn màn hình, trình phát thu nhỏ.
- Điều khiển âm lượng bằng chuột, tùy chỉnh giao diện và RGB.
- Quản lý kênh đăng ký, lịch sử, danh sách phát và tài khoản.
- Tự cập nhật, xác thực SHA-256 bộ cài.
- Thống kê sử dụng tùy chọn, có thể tắt trong Cài đặt.

### Icon theo màu giao diện

<p align="center"><img src="assets/accent/ff0033.png" alt="#ff0033" width="54"> <img src="assets/accent/f0307e.png" alt="#f0307e" width="54"> <img src="assets/accent/8b50ef.png" alt="#8b50ef" width="54"> <img src="assets/accent/3ea6ff.png" alt="#3ea6ff" width="54"> <img src="assets/accent/00bfa5.png" alt="#00bfa5" width="54"> <img src="assets/accent/2ba640.png" alt="#2ba640" width="54"> <img src="assets/accent/ffa000.png" alt="#ffa000" width="54"> <img src="assets/accent/ab47bc.png" alt="#ab47bc" width="54"></p>

## Cài đặt

Bản đang chuẩn bị: **BTube 1.2.20** (đổi tên và icon). Khi có release chính thức, tải `BTube_1.2.20_Setup.exe` hoặc bản mới hơn từ [Releases](https://github.com/bilnapi/BilTube/releases/latest).
Bản trước đó vẫn có thể tải tại [v1.2.19](https://github.com/bilnapi/BilTube/releases/tag/v1.2.19).

Không cần gỡ ứng dụng cũ trước khi nâng cấp. Thoát hẳn ứng dụng trước khi cài thủ công.

## Bản quyền VIP và hỗ trợ

- Dùng thử 72 giờ.
- VIP vĩnh viễn theo mã máy: 200.000đ.
- Cần Internet để xác thực định kỳ. Key đang dùng tiếp tục được hỗ trợ.
- [Nhóm Zalo BTube Hỗ Trợ](https://zalo.me/g/tjqre6y4zhpftuk0lnmm).

<p align="center"><img src="assets/zalo-support.png" alt="QR nhóm Zalo hỗ trợ" width="180"></p>

## Ủng hộ BTube

Ủng hộ tự nguyện tách biệt với việc mua key VIP. Kiểm tra tên và số tiền trước khi chuyển khoản.

<p><img src="assets/support.jpg" alt="VietQR ủng hộ Tuấn Bil" width="230"></p>

## Build và phát hành

1. Cài Rust stable x64 MSVC, Visual Studio Build Tools (C++ và SDK) và NSIS.
2. Bổ sung DLL theo [hướng dẫn runtime](third_party/RUNTIME.md).
3. Cấu hình `BTUBE_LICENSE_URL` và `BTUBE_LEASE_PUBLIC_KEY` (giữ nguyên Worker và khóa công khai hiện tại).
4. Chạy `BUILD_BTUBE.cmd`.
5. Kết quả: `dist/BTube_1.2.20_Setup.exe` và bản sao tương thích `dist/BilTube_1.2.20_Setup.exe` (cùng SHA-256).
6. Thêm SHA-256 của `dist/stage-btube/BTube.exe` vào allowlist của Worker, giữ các hash trước. Kiểm thử mới và nâng cấp tự động từ 1.2.19, VIP, dữ liệu và nút hỗ trợ trước khi phát hành.
7. Release `v1.2.20` cần cả hai tên bộ cài để các máy đang dùng bản cũ nhận bản đổi tên. Các bản sau có thể dùng tên BTube; giữ release cầu nối. Repo, khóa, namespace bản quyền, các hồ sơ cũ và các định danh tương thích được giữ nguyên.

Xem [DOC_TRUOC.txt](DOC_TRUOC.txt) và [hướng dẫn VietQR](license-server/VIETQR.md).

## Giấy phép và ghi công

BTube được phát triển từ **Stream Tube** theo giấy phép MIT. Giữ nguyên ghi công tác giả gốc và giấy phép bên thứ ba.

- [Giấy phép MIT](LICENSE)
- [Mã nguồn gốc và ghi công](README_UPSTREAM.md)
- [Thông báo bên thứ ba](installer/notices/)

**BTube · Phát triển bởi Tuấn Bil**
