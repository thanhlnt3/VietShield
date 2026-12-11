# Spec Delta

## Purpose

Phát hiện mối nguy ngay khi nó xuất hiện trên máy (file tải về, USB, mục khởi động cùng máy) mà người dùng không phải tự bấm quét, và nói rõ giới hạn của cách bảo vệ này.

## ADDED Requirements

### Requirement: Canh thư mục rủi ro
Khi bảo vệ thời gian thực đang bật, ứng dụng SHALL theo dõi các thư mục rủi ro và quét mỗi file mới hoặc vừa đổi nội dung trong vòng 5 giây kể từ khi file ngừng được ghi. Danh sách mặc định MUST gồm Downloads, Desktop, Documents, thư mục tạm của người dùng và các thư mục Startup; người dùng MUST thêm và bớt được thư mục.

#### Scenario: File tải về bị phát hiện
- **GIVEN** bảo vệ thời gian thực đang bật
- **WHEN** một file thử EICAR được lưu vào Downloads
- **THEN** trong vòng 5 giây, VietShield cách ly file và hiện thông báo nêu tên file cùng tên nhận diện

#### Scenario: File đang tải dở
- **GIVEN** trình duyệt đang ghi một file 500 MB vào Downloads
- **WHEN** file chưa ghi xong
- **THEN** VietShield chưa quét, và chỉ quét một lần sau khi file ngừng được ghi

#### Scenario: Thêm thư mục canh
- **WHEN** người dùng thêm `E:\Nhận file` vào danh sách canh
- **THEN** file mới trong thư mục đó được quét như file trong Downloads

### Requirement: Ổ đĩa rời
Khi một ổ đĩa rời được cắm vào, ứng dụng SHALL hỏi người dùng có quét không, hoặc tự quét nhanh ổ đó nếu người dùng đã chọn "Luôn quét ổ rời". File `autorun.inf` trỏ tới một tệp chạy MUST được cảnh báo.

#### Scenario: Cắm USB
- **GIVEN** người dùng chưa chọn "Luôn quét ổ rời"
- **WHEN** người dùng cắm một USB
- **THEN** VietShield hiện thông báo có nút "Quét ngay" và "Bỏ qua"

#### Scenario: USB có autorun
- **GIVEN** USB có file `autorun.inf` với dòng `open=` trỏ tới một file `.exe`
- **WHEN** USB được quét
- **THEN** kết quả có cảnh báo "ổ rời tự chạy tệp" kèm tên tệp đích, và tệp đích được quét

### Requirement: Mục khởi động cùng máy
Ứng dụng SHALL theo dõi các mục khởi động cùng máy (khóa `Run` và `RunOnce` của người dùng và của máy, thư mục Startup, Scheduled Tasks). Khi có mục mới hoặc mục bị đổi tệp đích, ứng dụng MUST thông báo cho người dùng và quét tệp đích.

#### Scenario: Chương trình tự thêm vào khởi động
- **WHEN** một chương trình thêm một mục mới vào khóa `Run` của người dùng
- **THEN** VietShield thông báo tên mục, lệnh sẽ chạy và kết quả quét của tệp đích

#### Scenario: Mục khởi động trỏ tới file nghi ngờ
- **GIVEN** mục khởi động mới trỏ tới một tệp chạy trong thư mục tạm
- **WHEN** VietShield quét tệp đích và kết quả là "Nghi ngờ"
- **THEN** thông báo đề nghị tắt mục khởi động đó, và chỉ tắt khi người dùng đồng ý

### Requirement: Bật, tắt và tạm dừng có thời hạn
Người dùng SHALL bật và tắt được bảo vệ thời gian thực, và tạm dừng nó trong 15 phút, 1 giờ, hoặc tới lần khởi động kế tiếp. Hết thời hạn tạm dừng, bảo vệ MUST tự bật lại. Khi bảo vệ đang tắt hoặc tạm dừng, màn hình tổng quan và biểu tượng khay MUST thể hiện rõ.

#### Scenario: Hết thời hạn tạm dừng
- **GIVEN** người dùng tạm dừng bảo vệ 15 phút
- **WHEN** 15 phút trôi qua
- **THEN** bảo vệ tự bật lại và trạng thái trên màn hình tổng quan trở về "Đang bảo vệ"

#### Scenario: Đang tắt
- **WHEN** người dùng tắt bảo vệ thời gian thực
- **THEN** màn hình tổng quan hiện "Cần chú ý: bảo vệ thời gian thực đang tắt"

### Requirement: Nói rõ giới hạn
Ứng dụng SHALL ghi rõ ở màn hình Bảo vệ thời gian thực rằng VietShield phát hiện file sau khi file được ghi lên đĩa, không chặn file trước khi hệ điều hành chạy nó, và rằng VietShield bổ sung cho trình diệt virus của hệ điều hành chứ không thay thế. Ứng dụng MUST NOT dùng lời lẽ khẳng định bảo vệ tuyệt đối.

#### Scenario: Xem giải thích
- **WHEN** người dùng mở màn hình Bảo vệ thời gian thực
- **THEN** màn hình có đoạn giải thích giới hạn nói trên và trạng thái của Microsoft Defender

### Requirement: Chạy nền nhẹ
Khi không có file nào cần quét, bảo vệ thời gian thực SHALL không dùng CPU đáng kể và không làm chậm thao tác của người dùng (ngưỡng cụ thể ở `performance`). Việc quét nền MUST chạy ở mức ưu tiên thấp.

#### Scenario: Giải nén nhiều file vào thư mục đang canh
- **WHEN** người dùng giải nén 5.000 file vào Downloads
- **THEN** các file được xếp hàng và quét dần ở mức ưu tiên thấp, giao diện của các ứng dụng khác không bị khựng
