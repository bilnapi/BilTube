<p align="center">
  <img src="docs/media/biltube-banner.webp" alt="BilTube — minh họa trình phát video và chỉnh âm lượng" width="100%">
</p>

<p align="center">
  <strong>Ứng dụng xem video dành cho Windows · Giao diện tiếng Việt · Tùy biến theo sở thích</strong>
</p>

<p align="center">
  <a href="https://github.com/bilnapi/BilTube/releases/latest"><img alt="Phiên bản mới nhất" src="https://img.shields.io/github/v/release/bilnapi/BilTube?style=flat-square&amp;color=8b50ef&amp;label=Phi%C3%AAn%20b%E1%BA%A3n"></a>
  <img alt="Windows 10 và 11 x64" src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-3ea6ff?style=flat-square">
  <a href="LICENSE"><img alt="Giấy phép MIT" src="https://img.shields.io/badge/License-MIT-2ba640?style=flat-square"></a>
</p>

<p align="center">
  <a href="https://github.com/bilnapi/BilTube/releases/latest"><img alt="Tải BilTube — phiên bản mới nhất" src="https://img.shields.io/badge/T%E1%BA%A2I%20BILTUBE-8b50ef?style=for-the-badge&amp;logo=github&amp;logoColor=white"></a>
</p>

<p align="center">
  <a href="#tính-năng">Tính năng</a> · <a href="#cài-đặt">Cài đặt</a> · <a href="#cập-nhật">Cập nhật</a> · <a href="https://github.com/bilnapi/BilTube/releases">Lịch sử phiên bản</a>
</p>

---

## Tính năng

| 🎬 Trình phát | 🎨 Giao diện |
| :--- | :--- |
| Xem video, Shorts, chế độ toàn màn hình và trình phát thu nhỏ. | Thay đổi màu chủ đề, chế độ RGB và giao diện tiếng Việt. |
| 🔊 **Điều khiển âm lượng** | 📚 **Thư viện cá nhân** |
| Lăn chuột trên video để tăng/giảm 5% mỗi nấc. Hiện phần trăm âm lượng ngay giữa video. | Quản lý tài khoản, lịch sử xem, kênh đăng ký và danh sách phát. |
| 🔄 **Auto Update** | 🔒 **Quyền riêng tư** |
| Nhận bản phát hành chính thức, xác thực SHA-256 và cập nhật khi ứng dụng rảnh. | Thống kê sử dụng chỉ gửi khi người dùng đồng ý; có thể bật/tắt trong Cài đặt. |

### Màu sắc theo sở thích

<p align="center">
  <img src="assets/accent/ff0033.png" alt="Đỏ" width="62">
  <img src="assets/accent/f0307e.png" alt="Hồng" width="62">
  <img src="assets/accent/8b50ef.png" alt="Tím" width="62">
  <img src="assets/accent/3ea6ff.png" alt="Xanh dương" width="62">
  <img src="assets/accent/00bfa5.png" alt="Xanh ngọc" width="62">
  <img src="assets/accent/2ba640.png" alt="Xanh lá" width="62">
  <img src="assets/accent/ffa000.png" alt="Cam" width="62">
  <img src="assets/accent/ab47bc.png" alt="Tím hồng" width="62">
</p>

<p align="center"><sub>Các biểu tượng màu của BilTube đang có trong ứng dụng. Hình trình phát trên banner là minh họa, không phải ảnh chụp giao diện thực tế.</sub></p>

## Cài đặt

**Yêu cầu:** Windows 10 hoặc Windows 11, 64-bit (x64).

1. Truy cập [trang tải phiên bản mới nhất](https://github.com/bilnapi/BilTube/releases/latest).
2. Trong mục **Assets**, tải tệp `BilTube_<phiên bản>_Setup.exe` (không cần tải Source code).
3. Chạy bộ cài, sau đó mở **BilTube** từ Desktop hoặc Start Menu.

## Cập nhật

Chọn **Kiểm tra cập nhật** cạnh nút đổi màu giao diện hoặc trong Cài đặt → Giới thiệu. Khi có bản mới, BilTube sẽ kiểm tra tệp cài đặt và có thể tự cập nhật lúc ứng dụng rảnh.

**Bản 1.2.12**

- Hiện số phần trăm âm lượng ngay giữa video khi lăn chuột, tự ẩn sau 1,2 giây.
- Tinh gọn Cài đặt: bỏ mục Nhập / xuất.
- Giữ dữ liệu cũ, giao diện đổi màu và Auto Update.

[Xem toàn bộ các bản phát hành](https://github.com/bilnapi/BilTube/releases).

---

## Dành cho nhà phát triển

<details>
<summary><strong>Biên dịch từ mã nguồn</strong></summary>

Phiên bản mã nguồn hiện tại: **1.2.12**.

1. Cài Visual Studio 2022 Build Tools (C++ và Windows SDK), Rust stable x64 MSVC và NSIS 3.x.
2. Bổ sung runtime DLL theo [hướng dẫn runtime](third_party/RUNTIME.md). Hai tệp DLL không được lưu trong Git.
3. Chạy `BUILD_BILTUBE.cmd`. Bộ cài nằm tại `dist/BilTube_1.2.12_Setup.exe`.
4. Kiểm thử trên Windows trước khi phát hành.

Xem [DOC_TRUOC.txt](DOC_TRUOC.txt) để đọc hướng dẫn đầy đủ.

</details>

<details>
<summary><strong>Quy trình phát hành và tương thích Auto Update</strong></summary>

- Sau khi kiểm thử, tạo Release chính thức `v1.2.12` và đính kèm `BilTube_1.2.12_Setup.exe`; các phiên bản tiếp theo sử dụng phiên bản tương ứng.
- Giữ Release **v1.2.8** cùng hai tệp có cùng byte: `BilTube_1.2.8_Setup.exe` và `BilTube_Aurora_1.2.8_Setup.exe` để máy 1.2.5–1.2.7 nâng cấp tự động qua bản cầu nối.
- Từ v1.2.9 chỉ cần tên bộ cài mới. Auto Update bỏ qua pre-release, draft, tệp không đúng tên và tệp không có SHA-256 hợp lệ do GitHub cung cấp.
- Người dùng bản cũ chưa có Auto Update cần cài thủ công bản hiện hành.
- Không đưa token đăng nhập, dữ liệu người dùng, thư mục target/dist hoặc runtime lớn vào lịch sử Git.

</details>

## Giấy phép và ghi công

BilTube được phát triển từ **Stream Tube** theo giấy phép MIT, giữ nguyên ghi công tác giả gốc và thông báo giấy phép của bên thứ ba.

- [Giấy phép MIT](LICENSE)
- [Mã nguồn gốc và ghi công](README_UPSTREAM.md)
- [Thông báo bên thứ ba](installer/notices/)

<p align="center">
  <img src="assets/logo.png" alt="BilTube" width="56">
</p>
<p align="center"><strong>BilTube</strong> · Phát triển bởi Tuấn Bil</p>
