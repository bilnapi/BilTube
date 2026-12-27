# BilTube

Ứng dụng BilTube dành cho Windows 10/11 x64 — phát triển từ Stream Tube (MIT), giữ nguyên ghi công tác giả gốc.

**Phiên bản mã nguồn: 1.2.10.**

- Giao diện tùy chỉnh màu và RGB, xem video, tài khoản, lịch sử, danh sách phát.
- Thống kê sử dụng tùy chọn: chỉ gửi khi người dùng đồng ý; có thể bật/tắt trong Cài đặt.
- Auto Update: kiểm tra kênh Release chính thức của kho này, xác thực SHA-256 và cập nhật khi ứng dụng rảnh.

## Cài đặt

Xem các bộ cài tại [GitHub Releases](https://github.com/bilnapi/BilTube/releases). Bản 1.2.10 đồng bộ thương hiệu BilTube trong sao lưu, ảnh chụp, playlist ngoài, báo lỗi và bản dịch; giữ dữ liệu cũ, kênh Auto Update và giấy phép. Cần kiểm thử trên Windows trước khi phát hành.

## Biên dịch

1. Cài Visual Studio 2022 Build Tools (C++ và Windows SDK), Rust stable x64 MSVC, và NSIS 3.x.
2. Bổ sung runtime DLL theo [hướng dẫn runtime](third_party/RUNTIME.md). Hai tệp DLL không được lưu trong Git.
3. Chạy `BUILD_BILTUBE.cmd`. Bộ cài nằm tại `dist/BilTube_1.2.10_Setup.exe`.

Xem [DOC_TRUOC.txt](DOC_TRUOC.txt) để đọc hướng dẫn đầy đủ. Mã nguồn gốc và ghi công: [README_UPSTREAM.md](README_UPSTREAM.md), [LICENSE](LICENSE), [notices](installer/notices/). Tài liệu upstream là tham chiếu lịch sử; ảnh minh họa cũ không được sao chép vào repo này.

## Phát hành / Auto Update

Sau khi đã kiểm thử, tạo Release chính thức `v1.2.10` và đính kèm `BilTube_1.2.10_Setup.exe`. Giữ Release v1.2.8 cùng **bản sao cùng byte** `BilTube_Aurora_1.2.8_Setup.exe` để máy 1.2.5–1.2.7 nâng cấp tự động. Từ v1.2.9 chỉ cần mẫu tên mới. Máy bản cũ sẽ nâng cấp qua v1.2.8 trước; giữ Release v1.2.8 và bản sao tương thích. Auto Update bỏ qua pre-release, draft, tệp không đúng tên, và tệp không có SHA-256 hợp lệ do GitHub cung cấp. Người dùng bản cũ cần cài thủ công 1.2.5 lần đầu.

Không đưa token đăng nhập, dữ liệu người dùng, thư mục target/dist, hoặc runtime lớn vào lịch sử Git.
