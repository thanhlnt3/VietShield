# Spec Delta

## Purpose

Xác định hệ điều hành và kiến trúc CPU mà ứng dụng desktop cùng CLI `vietshield` phải hỗ trợ, và cách VietShield chung sống với phần mềm bảo mật khác trên máy.

## ADDED Requirements

### Requirement: Windows 10 và 11 x64
Ứng dụng và CLI SHALL chạy được trên Windows 10 (từ bản 1909, build 18363) và Windows 11 bản x64, không cần cài thêm runtime nào. Các tính năng dựa vào API chỉ có ở bản Windows mới hơn MUST tự tắt trên bản cũ kèm giải thích, không làm ứng dụng dừng.

#### Scenario: Chạy trên Windows 10 bản 1909
- **GIVEN** máy Windows 10 Pro bản 1909 x64, chưa cài thư viện nào thêm
- **WHEN** người dùng mở VietShield
- **THEN** ứng dụng mở, quét được một thư mục và che được một văn bản

#### Scenario: Chạy trên Windows 11
- **WHEN** chạy cùng bản phát hành trên Windows 11 x64
- **THEN** mọi tính năng hoạt động như trên Windows 10

#### Scenario: Màn hình độ phân giải cao
- **WHEN** chạy trên màn hình đặt tỉ lệ 150% hoặc 200%
- **THEN** giao diện hiển thị nét, không bị mờ do phóng ảnh

### Requirement: Chạy song song với trình diệt virus khác
VietShield SHALL chạy được cùng lúc với Microsoft Defender và trình diệt virus của bên thứ ba. VietShield MUST NOT tắt, gỡ, loại trừ hay đổi cấu hình của chúng, và MUST NOT đăng ký mình làm trình diệt virus chính của hệ thống. Khi trình diệt virus khác xử lý một file trước, VietShield MUST ghi nhận file đã không còn, không báo lỗi.

#### Scenario: Cả hai cùng phát hiện
- **GIVEN** Microsoft Defender đang bật
- **WHEN** một file thử EICAR được lưu vào Downloads và Defender xóa nó trước
- **THEN** VietShield ghi "file đã được trình diệt virus khác xử lý" và không báo lỗi

#### Scenario: Trạng thái Defender sau khi cài VietShield
- **WHEN** so sánh cài đặt của Microsoft Defender trước và sau khi cài, bật mọi tính năng của VietShield
- **THEN** Defender vẫn bật và danh sách loại trừ của Defender không đổi

### Requirement: Lõi không phụ thuộc nền tảng
Các crate lõi nhận diện và che thông tin, cùng các lệnh `vietshield redact` và `vietshield restore`, SHALL dựng và chạy được trên Windows, macOS và Linux. Mã chỉ dành cho Windows (AMSI, DPAPI, clipboard, khay hệ thống) MUST nằm sau một lớp trừu tượng nền tảng, để việc thêm nền tảng khác không đòi sửa lõi.

#### Scenario: Dựng lõi trên Linux
- **WHEN** CI chạy `cargo test -p vietshield-privacy -p vietshield-core` trên Linux
- **THEN** các crate dựng được và mọi test đạt

### Requirement: Đường dẫn và tên file tiếng Việt
Ứng dụng và CLI SHALL quét, cách ly, khôi phục và làm sạch được file có đường dẫn chứa ký tự tiếng Việt, dấu cách, và đường dẫn dài hơn 260 ký tự. Tên file MUST hiển thị đúng dấu ở mọi màn hình, trong lịch sử và trong đầu ra của CLI.

#### Scenario: Tên file có dấu
- **WHEN** người dùng quét `E:\Tài liệu\Hợp đồng thuê nhà.pdf.exe`
- **THEN** file được quét và tên hiển thị đúng dấu trong kết quả

#### Scenario: Đường dẫn dài
- **WHEN** quét một file có đường dẫn dài 300 ký tự
- **THEN** file được quét, và cách ly rồi khôi phục cho lại đúng đường dẫn đó

### Requirement: Giao diện tiếng Việt và tiếng Anh
Giao diện và thông điệp của CLI SHALL có tiếng Việt và tiếng Anh, mặc định theo ngôn ngữ của hệ điều hành, và đổi được trong Cài đặt mà không cần cài lại. Nhãn che (`[CCCD_1]`…) MUST giữ nguyên dù đổi ngôn ngữ giao diện.

#### Scenario: Đổi ngôn ngữ
- **WHEN** người dùng đổi ngôn ngữ giao diện từ tiếng Việt sang tiếng Anh trong Cài đặt
- **THEN** menu, màn hình và thông báo hiển thị tiếng Anh, còn văn bản đã che vẫn dùng nhãn `[CCCD_1]`

### Requirement: Hoạt động đúng chuẩn của hệ điều hành
Ứng dụng SHALL dùng hộp thoại file, thông báo, khay hệ thống, clipboard và phím tắt theo chuẩn của Windows. Ứng dụng MUST chỉ chạy một bản cho mỗi người dùng: mở lần thứ hai thì đưa cửa sổ đang chạy lên trước.

#### Scenario: Mở lần thứ hai
- **GIVEN** VietShield đang chạy nền với biểu tượng khay
- **WHEN** người dùng mở VietShield lần nữa từ F-Launcher
- **THEN** cửa sổ của bản đang chạy hiện lên, không có tiến trình thứ hai chạy song song
