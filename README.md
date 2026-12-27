# BilTube

Ứng dụng BilTube dành cho Windows 10/11 x64 — phát triển từ Stream Tube (MIT), giữ nguyên ghi công tác giả gốc.

**Phiên bản mã nguồn: 1.2.7.**

- Giao diện tùy chỉnh màu và RGB, xem video, tài khoản, lịch sử, danh sách phát.
- Thống kê sử dụng tùy chọn: chỉ gửi khi người dùng đồng ý; có thể bật/tắt trong Cài đặt.
- Auto Update: kiểm tra kênh Release chính thức của kho này, xác thực SHA-256 và cập nhật khi ứng dụng rảnh.

## Cài đặt

Xem các bộ cài tại [GitHub Releases](https://github.com/bilnapi/BilTube/releases). Bản 1.2.7 tinh gọn Cài đặt, đổi tên hiển thị thành BilTube và thêm nút Cập nhật trên thanh công cụ cạnh bảng màu. Cần kiểm thử trên Windows trước khi phát hành.

## Biên dịch

1. Cài Visual Studio 2022 Build Tools (C++ và Windows SDK), Rust stable x64 MSVC, và NSIS 3.x.
2. Bổ sung runtime DLL theo [hướng dẫn runtime](third_party/RUNTIME.md). Hai tệp DLL không được lưu trong Git.
3. Chạy `BUILD_BILTUBE.cmd`. Bộ cài nằm tại `dist/BilTube_Aurora_1.2.7_Setup.exe`.

Xem [DOC_TRUOC.txt](DOC_TRUOC.txt) để đọc hướng dẫn đầy đủ. Mã nguồn gốc và ghi công: [README_UPSTREAM.md](README_UPSTREAM.md), [LICENSE](LICENSE), [notices](installer/notices/). Tài liệu upstream là tham chiếu lịch sử; ảnh minh họa cũ không được sao chép vào repo này.

## Phát hành / Auto Update

Sau khi đã kiểm thử, tạo Release chính thức `v1.2.7` và đính kèm `BilTube_Aurora_1.2.7_Setup.exe`. Các bản sau cũng cần tên tệp đúng với tag. Giữ mẫu tên file BilTube_Aurora_* để tương thích với các phiên bản đã cài. Auto Update bỏ qua pre-release, draft, tệp không đúng tên, và tệp không có SHA-256 hợp lệ do GitHub cung cấp. Người dùng bản cũ cần cài thủ công 1.2.5 lần đầu.

Không đưa token đăng nhập, dữ liệu người dùng, thư mục target/dist, hoặc runtime lớn vào lịch sử Git.
