# Spec Delta

## Purpose

Bảo đảm VietShield là một app con đúng nghĩa của F-Eco: có manifest, được F-Launcher cài và mở, trông đồng bộ với F-Launcher, và qua được quy trình quét của F-Eco trước khi vào F-Store.

## ADDED Requirements

### Requirement: Manifest `f-app.toml`
Kho mã SHALL có manifest `f-app.toml` hợp lệ theo `f-dev validate`, với: `id = "vietshield"`, tên "VietShield", phiên bản SemVer trùng với phiên bản của tệp chạy, giấy phép, nhóm `system`, mô tả ngắn, danh sách tính năng, nền tảng `windows`/`x64` với `entry` là `vietshield-app.exe`, và mục `[permissions]` khai đúng những quyền ứng dụng thật sự dùng.

#### Scenario: Kiểm manifest
- **WHEN** chạy `f-dev validate --manifest f-app.toml`
- **THEN** lệnh không báo lỗi nào

#### Scenario: Phiên bản khớp nhau
- **WHEN** CI so `version` trong `f-app.toml` với đầu ra của `vietshield --version`
- **THEN** hai giá trị trùng nhau; nếu khác thì CI thất bại

### Requirement: Không đòi tài khoản F-Eco
VietShield SHALL chạy đủ mọi tính năng mà không cần đăng nhập. Manifest MUST NOT khai mục `[scopes]` nào ở phiên bản đầu, để F-Launcher mở ứng dụng mà không xin mã khởi chạy. Ứng dụng MUST NOT tự hỏi mật khẩu F-Eco.

#### Scenario: Mở từ F-Launcher
- **WHEN** người dùng bấm "Mở" VietShield trong F-Launcher
- **THEN** VietShield mở thẳng vào màn hình tổng quan, không có màn hình đồng ý chia sẻ dữ liệu nào

### Requirement: Vòng đời trong F-Launcher
VietShield SHALL được F-Launcher cài, mở, cập nhật và gỡ như mọi app con desktop. Khi được F-Launcher mở, ứng dụng MUST lưu dữ liệu của mình trong thư mục F-Launcher cấp qua `FECO_APP_DATA_DIR`. Khi chạy ngoài F-Launcher, ứng dụng MUST vẫn chạy được và dùng thư mục dữ liệu mặc định của mình.

#### Scenario: Cài và mở
- **GIVEN** VietShield đã được ký vào kho của F-Eco
- **WHEN** người dùng Windows chọn VietShield trong Cửa hàng của F-Launcher, bấm "Cài" rồi "Mở"
- **THEN** F-Launcher tải, kiểm tra và cài gói, rồi mở `vietshield-app.exe`

#### Scenario: Thư mục dữ liệu do launcher cấp
- **GIVEN** F-Launcher mở VietShield với `FECO_APP_DATA_DIR` trỏ tới một thư mục
- **WHEN** VietShield lưu cài đặt
- **THEN** file cài đặt nằm trong thư mục đó

#### Scenario: Chạy ngoài launcher
- **WHEN** người dùng chạy thẳng `vietshield-app.exe` mà không có biến môi trường nào của F-Eco
- **THEN** ứng dụng mở bình thường và dùng thư mục dữ liệu mặc định

### Requirement: Cập nhật và gỡ không làm mất bảo vệ hay để lại rác
Khi F-Launcher cập nhật VietShield, cài đặt, kho cách ly, lịch sử và dữ liệu nhận diện của người dùng SHALL được giữ nguyên. Trước khi bị gỡ, VietShield SHALL có lệnh dọn dẹp bỏ mọi đăng ký với hệ điều hành (menu chuột phải, khởi động cùng Windows, phím tắt), và MUST hỏi người dùng muốn giữ hay xóa kho cách ly.

#### Scenario: Cập nhật giữ dữ liệu
- **GIVEN** người dùng có 3 mục cách ly và cài đặt riêng
- **WHEN** F-Launcher cập nhật VietShield lên bản mới
- **THEN** 3 mục cách ly và cài đặt vẫn còn nguyên

#### Scenario: Dọn dẹp trước khi gỡ
- **GIVEN** người dùng đã bật menu chuột phải và khởi động cùng Windows
- **WHEN** chạy lệnh dọn dẹp của VietShield rồi gỡ app
- **THEN** menu chuột phải không còn mục của VietShield và không còn mục khởi động nào trỏ tới VietShield

### Requirement: Giao diện đồng bộ với F-Launcher
Giao diện VietShield SHALL dùng bảng màu và hình khối của F-Launcher: mặc định giao diện sáng, có giao diện tối, màu nhấn F-Eco `#0f6b5c`, nút chính tô màu nhấn với chữ trắng, bo góc lớn. Phông giao diện SHALL là phông hệ thống theo cùng danh sách với F-Launcher (Segoe UI, Arial, Tahoma trên Windows), chỉ nhận phông đọc được và đủ chữ tiếng Việt; không có thì dùng phông dự phòng đi kèm. Phông hỏng MUST bị bỏ qua, không làm ứng dụng dừng.

#### Scenario: Mở cạnh F-Launcher
- **WHEN** đặt cửa sổ VietShield cạnh cửa sổ F-Launcher ở giao diện sáng
- **THEN** hai cửa sổ cùng màu nền, cùng màu nhấn và cùng phông chữ

#### Scenario: Chữ tiếng Việt
- **WHEN** màn hình hiện các chữ "ả, ạ, ằ, ơ, ư, ự, đ" và mũi tên "→"
- **THEN** mọi chữ hiện đúng bằng cùng một phông, không có ô vuông

#### Scenario: Phông hệ thống hỏng
- **GIVEN** file phông hệ thống không đọc được
- **WHEN** VietShield khởi động
- **THEN** ứng dụng dùng phông dự phòng đi kèm và mở bình thường

### Requirement: Qua được quét của F-Eco
Mã nguồn VietShield tại commit phát hành SHALL qua được quét trước tích hợp của F-Eco (`feco-codescan`) với 0 phát hiện mức critical và 0 mức high. Gói MUST được dựng từ mã nguồn tại đúng commit đã quét, và MUST kèm giấy phép của VietShield cùng mọi thành phần bên thứ ba. Kho mã MUST NOT chứa khóa, token hay file `.env`.

#### Scenario: Quét trước tích hợp
- **WHEN** chạy `scripts/scan-integration.sh` của F-Eco trên commit phát hành của VietShield
- **THEN** báo cáo có 0 critical và 0 high

#### Scenario: Gói đủ giấy phép
- **WHEN** CI dựng gói phát hành
- **THEN** gói có `vietshield-app.exe`, `vietshield.exe`, `licenses/LICENSE-MIT`, `licenses/LICENSE-APACHE` và `licenses/THIRD_PARTY_NOTICES`

#### Scenario: Dữ liệu thử không bị coi là bí mật thật
- **WHEN** công cụ quét bí mật của F-Eco quét kho mã VietShield
- **THEN** không có phát hiện nào từ dữ liệu thử của bộ nhận diện khóa API
