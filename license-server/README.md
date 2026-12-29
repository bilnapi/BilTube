# BTube — bản quyền online (tương thích BilTube)

Giữ nguyên Worker, D1, namespace ký, khóa và thư mục khóa cũ. Builder nhận tên biến BTUBE mới hoặc tên BILTUBE cũ.


Nhánh thử nghiệm được xây từ mã nguồn 1.2.14 trên GitHub và khôi phục trải nghiệm của 1.2.16 (tự vào dùng thử, bộ đếm HH:MM:SS, nhãn VIP). Chưa phải bản phát hành. Không đổi khóa xác thực VIP Ed25519 gốc.

## Cơ chế
- Cloudflare D1 lưu mốc bắt đầu dùng thử không đổi sau lần xác thực đầu theo mã máy đã băm SHA-256. Cài lại app không bắt đầu lại nếu mã máy không đổi và D1 được giữ nguyên. Mốc từ các bản cũ được chuyển tiếp theo trạng thái còn lưu khi xác thực online lần đầu; nếu trạng thái cũ đã bị mất thì không thể khôi phục chính xác mốc trước đây.
- Worker xác minh key VIP gốc bằng khóa công khai. VIP vĩnh viễn không mất hạn chỉ vì phải làm mới chứng nhận xác thực.
- Chứng nhận Ed25519 do Worker ký gắn với mã máy, mã yêu cầu ngẫu nhiên và SHA-256 của file EXE ứng dụng đã được phê duyệt. Ứng dụng xác minh chữ ký, thời hạn và nội dung; không tin phản hồi JSON chưa ký.
- Kiểm tra online mỗi 15 phút; khi dịch vụ gián đoạn, retry ngắn hơn. VIP dùng chứng nhận đã xác thực tối đa 24 giờ tính từ lần xác thực thành công; dùng thử tối đa 1 giờ và không vượt 72 giờ kể từ mốc bắt đầu. Lần đầu/đổi bản build cần có Internet.
- Giữ trạng thái DPAPI ở ba nơi trên Windows và giữ mốc thời gian trong phiên đang chạy. Đến hạn dừng phát rồi yêu cầu xác thực/kích hoạt.
- Máy chủ nhận mã máy, key (nếu có), mốc thử và SHA-256 của EXE qua HTTPS; không lưu key thô hoặc mã máy thô trong D1. Thông báo chính sách này cho khách trước khi phát hành. Không bật log chi tiết body.
- Không thể đảm bảo không crack: phần mềm phía máy khách vẫn có thể bị sửa; SHA-256 và chứng nhận giúp phát hiện sai lệch trên client chính thức, không phải chứng minh remote attestation. Mã máy có thể thay đổi khi thay Windows/phần cứng. Các bản cũ chưa cập nhật không bị ép xác thực qua Worker.

## Triển khai (Windows, PowerShell)
Cần tài khoản Cloudflare, Node.js và môi trường build BilTube Windows như README chính. Tải nhánh này về máy riêng của Bil. Không chia sẻ khóa bí mật.

Tại thư mục gốc repo:
1. Chạy: node license-server/generate-lease-key.mjs
   - Nó tạo cặp key cấp chứng nhận online mới bên ngoài repo, trong thư mục người dùng .biltube-license.
   - Ghi lại hai giá trị công khai VIP_PUBLIC_KEY và BTUBE_LEASE_PUBLIC_KEY. Không chạy lại để ghi đè key đã dùng; sao lưu khóa bí mật an toàn.
2. Vào thư mục license-server, đăng nhập và tạo D1:
   - cd license-server
   - npx wrangler login
   - npx wrangler d1 create biltube-license
   - Copy-Item wrangler.example.toml wrangler.toml
   - Sửa wrangler.toml: database_id lấy từ kết quả tạo D1; VIP_PUBLIC_KEY là giá trị công khai in ở bước 1; ban đầu APP_SHA256 = "" (chưa chấp nhận bất kỳ build nào).
   - npx wrangler d1 execute DB --remote --file schema.sql
   - npx wrangler deploy
   - Get-Content -Raw "$HOME\.biltube-license\lease-signing-private.txt" | npx wrangler secret put LEASE_PRIVATE_KEY
   - Ghi lại URL HTTPS Worker được Cloudflare cấp. Cấu hình rate limit phù hợp trước khi mở public; bật sao lưu D1, không xóa dữ liệu entitlement khi update Worker.
3. Quay về thư mục repo, khai báo:
   - $env:BTUBE_LICENSE_URL = "https://<worker-cua-Bil>/v1/check"
   - $env:BTUBE_LEASE_PUBLIC_KEY = "<gia-tri-cong-khai-o-buoc-1>"
   - Bổ sung 2 DLL đúng SHA-256 như third_party/RUNTIME.md.
   - cmd /c BUILD_BTUBE.cmd
4. Sau khi build thành công, lấy SHA-256 của EXE thực tế (KHÔNG phải file Setup.exe):
   - (Get-FileHash .\dist\stage-biltube\BTube.exe -Algorithm SHA256).Hash.ToLowerInvariant()
   - Sửa APP_SHA256 trong license-server/wrangler.toml thành giá trị này. Có thể thêm các EXE build chính thức khác, phân cách dấu phẩy. Nếu ký Authenticode, lấy hash sau ký, đảm bảo installer đóng gói đúng byte đã duyệt.
   - cd license-server; npx wrangler deploy
5. Kiểm thử thực tế trên Windows trước khi tạo Release v1.2.17. Không đổi main hoặc Latest khi chưa xác nhận. Worker phải chạy và duyệt đúng hash trước khi đưa installer lên Release.

## Kiểm thử
- node --test license-server/worker.test.mjs (từ thư mục repo, Node.js 22+ có node:sqlite).
- Từ máy Windows chạy cargo test --locked --target x86_64-pc-windows-msvc license.
- Lần chạy đầu, hết hạn, đổi ngày giờ, cài lại cùng mã máy, key VIP cũ đúng/sai mã, mất mạng trong/vượt thời gian grace, nâng cấp tại chỗ, kiểm tra người dùng VIP đã mua không mất key.
- Kiểm tra Worker thực trên D1, xác thực thành công bằng installer đã build, cập nhật bằng bản thử nghiệm, bảo toàn dữ liệu. Chỉ sau đó mới phát hành.
- Nếu Worker lỗi hoặc chưa cấu hình đúng, không phát hành: client sẽ không cho sử dụng nếu chưa có chứng nhận hợp lệ.

Lệnh và cấu hình tham khảo: https://developers.cloudflare.com/d1/cli-commands/ và https://developers.cloudflare.com/workers/runtime-apis/web-crypto/.
