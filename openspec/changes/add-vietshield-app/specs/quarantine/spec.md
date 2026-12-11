# Spec Delta

## Purpose

Vô hiệu hóa file nguy hiểm mà không làm mất nó: người dùng luôn khôi phục được khi VietShield báo nhầm, và tự quyết định khi nào xóa hẳn.

## ADDED Requirements

### Requirement: Cách ly vô hiệu hóa file
Khi cách ly một file, ứng dụng SHALL chuyển nội dung file vào kho cách ly ở dạng đã mã hóa và gỡ file khỏi vị trí gốc. File trong kho MUST không chạy được và không mở được bằng cách nhấp đúp. Mỗi mục cách ly MUST lưu: đường dẫn gốc, SHA-256, kích thước, mức và tên nhận diện, lớp phát hiện, thời điểm cách ly.

#### Scenario: Cách ly một file
- **WHEN** VietShield cách ly `C:\Users\A\Downloads\setup.exe`
- **THEN** file không còn ở Downloads, màn hình Cách ly có một mục mới ghi đủ đường dẫn gốc, tên nhận diện và thời điểm

#### Scenario: File trong kho không bị quét ra lần nữa
- **GIVEN** một file thử EICAR đã bị cách ly
- **WHEN** trình diệt virus của hệ điều hành quét thư mục dữ liệu của VietShield
- **THEN** nó không phát hiện gì, vì nội dung trong kho đã được mã hóa

### Requirement: Khôi phục
Người dùng SHALL khôi phục được một mục cách ly về đúng đường dẫn gốc với đúng nội dung gốc, sau khi xác nhận. Nếu đường dẫn gốc đã có file khác, ứng dụng MUST hỏi ghi đè, đổi tên hay hủy. Khi khôi phục, người dùng MUST chọn được có thêm file vào danh sách loại trừ không.

#### Scenario: Khôi phục file báo nhầm
- **WHEN** người dùng chọn một mục cách ly, bấm "Khôi phục", xác nhận, và chọn "Thêm vào loại trừ"
- **THEN** file trở lại đường dẫn gốc với SHA-256 như trước, và lượt quét sau không báo file đó nữa

#### Scenario: Thư mục gốc không còn
- **GIVEN** thư mục gốc của file đã bị xóa
- **WHEN** người dùng khôi phục file
- **THEN** ứng dụng hỏi nơi lưu khác, không tự tạo lại cây thư mục mà không hỏi

#### Scenario: Trùng tên
- **GIVEN** đường dẫn gốc đã có một file khác cùng tên
- **WHEN** người dùng khôi phục
- **THEN** ứng dụng hỏi ghi đè, đổi tên hay hủy, và không ghi đè khi chưa được chọn

### Requirement: Xóa vĩnh viễn và tự xóa theo hạn
Người dùng SHALL xóa vĩnh viễn được từng mục hoặc toàn bộ kho cách ly, sau khi xác nhận. Mục cách ly quá 30 ngày SHALL bị tự xóa; người dùng MUST đổi được số ngày và tắt được việc tự xóa.

#### Scenario: Xóa một mục
- **WHEN** người dùng chọn một mục, bấm "Xóa vĩnh viễn" và xác nhận
- **THEN** mục biến mất khỏi danh sách và file mã hóa của nó không còn trên đĩa

#### Scenario: Tự xóa sau 30 ngày
- **GIVEN** một mục đã cách ly 31 ngày và việc tự xóa đang bật với hạn 30 ngày
- **WHEN** VietShield khởi động
- **THEN** mục đó bị xóa vĩnh viễn và lịch sử ghi một dòng về việc này

#### Scenario: Tắt tự xóa
- **GIVEN** người dùng đã tắt tự xóa
- **WHEN** một mục đã cách ly 90 ngày
- **THEN** mục vẫn còn trong kho

### Requirement: Danh sách loại trừ
Ứng dụng SHALL có danh sách loại trừ theo đường dẫn (file hoặc thư mục) và theo SHA-256. Mỗi mục loại trừ MUST ghi thời điểm thêm. Người dùng MUST xem, thêm và gỡ được từng mục. Loại trừ theo thư mục MUST áp dụng cho mọi file bên trong, kể cả thư mục con.

#### Scenario: Loại trừ một thư mục
- **WHEN** người dùng thêm `E:\Nghiên cứu\Mẫu` vào danh sách loại trừ
- **THEN** quét theo yêu cầu và bảo vệ thời gian thực đều bỏ qua file trong thư mục đó

#### Scenario: Gỡ loại trừ
- **WHEN** người dùng gỡ một mục khỏi danh sách loại trừ
- **THEN** lượt quét sau kiểm tra lại các file trước đây được bỏ qua

### Requirement: File không cách ly được
Khi không cách ly được một file (đang bị tiến trình khác khóa, không đủ quyền, ổ chỉ đọc), ứng dụng SHALL báo rõ lý do và file vẫn nằm trong danh sách phát hiện với trạng thái "chưa xử lý". Ứng dụng MUST NOT tự kết thúc tiến trình khác để lấy file.

#### Scenario: File đang chạy
- **GIVEN** file bị phát hiện đang được một tiến trình mở độc quyền
- **WHEN** VietShield thử cách ly
- **THEN** ứng dụng báo "Không cách ly được: file đang được dùng", và mục phát hiện ghi "chưa xử lý"

#### Scenario: Ổ chỉ đọc
- **WHEN** file bị phát hiện nằm trên đĩa chỉ đọc
- **THEN** ứng dụng báo không gỡ được file gốc và không tạo mục cách ly dở dang

### Requirement: Cách ly là nguyên tử
Việc cách ly và khôi phục SHALL hoặc hoàn tất, hoặc không đổi gì. Nếu ứng dụng dừng đột ngột giữa chừng, lần khởi động sau MUST không để lại tình trạng file vừa mất ở vị trí gốc vừa không có trong kho.

#### Scenario: Mất điện giữa lúc cách ly
- **WHEN** tiến trình VietShield bị dừng giữa lúc đang cách ly một file
- **THEN** sau khi mở lại, file hoặc còn nguyên ở vị trí gốc, hoặc nằm trọn trong kho cách ly và khôi phục được
