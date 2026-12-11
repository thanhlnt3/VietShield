# Spec Delta

## Purpose

Cho người dùng thấy ngay máy đang được bảo vệ tới đâu, VietShield đã làm gì, và chỉnh được cách VietShield hoạt động.

## ADDED Requirements

### Requirement: Màn hình tổng quan
Ứng dụng SHALL mở ra màn hình tổng quan hiện một trong ba trạng thái: "Đang bảo vệ", "Cần chú ý" hoặc "Có mối nguy", kèm từng lý do và nút xử lý cho lý do đó. Màn hình MUST hiện: trạng thái bảo vệ thời gian thực, thời điểm quét gần nhất, phiên bản và tuổi của dữ liệu nhận diện, số mục đang cách ly, trạng thái lá chắn dữ liệu, và trạng thái trình diệt virus của hệ điều hành.

#### Scenario: Mọi thứ ổn
- **GIVEN** bảo vệ thời gian thực bật, dữ liệu mới cập nhật, không có phát hiện chưa xử lý
- **WHEN** người dùng mở VietShield
- **THEN** màn hình tổng quan hiện "Đang bảo vệ"

#### Scenario: Có phát hiện chưa xử lý
- **GIVEN** một file "Nghi ngờ" đang chờ người dùng quyết định
- **WHEN** người dùng mở VietShield
- **THEN** màn hình tổng quan hiện "Có mối nguy: 1 phát hiện chưa xử lý" kèm nút "Xem"

#### Scenario: Nhiều lý do
- **GIVEN** bảo vệ thời gian thực đang tắt và dữ liệu nhận diện đã cũ 10 ngày
- **WHEN** người dùng mở VietShield
- **THEN** màn hình hiện "Cần chú ý" với đủ hai lý do, mỗi lý do có nút xử lý riêng

### Requirement: Hai khu vực chức năng rõ ràng
Giao diện SHALL chia thành hai khu vực có tên rõ: "Bảo vệ máy tính" (quét, thời gian thực, cách ly, cập nhật) và "Lá chắn dữ liệu" (làm sạch, clipboard, file, cổng API), cùng các mục Lịch sử và Cài đặt. Mọi màn hình MUST tới được trong tối đa hai lần bấm từ màn hình tổng quan.

#### Scenario: Tới màn hình Làm sạch
- **WHEN** người dùng ở màn hình tổng quan bấm "Lá chắn dữ liệu" rồi "Làm sạch"
- **THEN** màn hình Làm sạch mở ra

### Requirement: Lịch sử sự kiện
Ứng dụng SHALL ghi lịch sử các sự kiện: lượt quét (thời điểm, phạm vi, số file, số phát hiện), phát hiện, cách ly, khôi phục, xóa, cập nhật dữ liệu, bật và tắt bảo vệ, và các lần che thông tin (kênh, loại, số lượng). Lịch sử MUST lọc được theo loại sự kiện và theo khoảng thời gian, và MUST xuất được ra file. Lịch sử MUST NOT chứa giá trị của thông tin nhạy cảm (xem `data-privacy`).

#### Scenario: Xem lại một lượt quét
- **WHEN** người dùng mở Lịch sử và chọn một lượt quét
- **THEN** ứng dụng hiện thời điểm, phạm vi, số file đã quét, số phát hiện và danh sách phát hiện của lượt đó

#### Scenario: Lịch sử che thông tin
- **GIVEN** người dùng vừa che một đoạn có 2 số CCCD qua phím tắt
- **WHEN** người dùng mở Lịch sử
- **THEN** có một dòng "Che clipboard: 2 CCCD" và không có số CCCD nào trong dòng đó

### Requirement: Thông báo
Ứng dụng SHALL hiện thông báo của hệ điều hành khi: phát hiện mối nguy, cách ly xong, lượt quét theo lịch xong có phát hiện, dữ liệu nhận diện quá cũ, và clipboard có thông tin nhạy cảm sắp dán vào đích LLM. Người dùng MUST tắt được từng loại thông báo. Thông báo MUST NOT hiện giá trị của thông tin nhạy cảm.

#### Scenario: Thông báo phát hiện
- **WHEN** bảo vệ thời gian thực cách ly một file
- **THEN** một thông báo hiện tên file và tên nhận diện; bấm vào thì mở màn hình Cách ly

#### Scenario: Tắt một loại thông báo
- **GIVEN** người dùng đã tắt thông báo "Lượt quét theo lịch"
- **WHEN** lượt quét theo lịch xong
- **THEN** không có thông báo, và kết quả vẫn có trong Lịch sử

### Requirement: Chạy nền và biểu tượng khay
Khi người dùng đóng cửa sổ, ứng dụng SHALL tiếp tục chạy nền với một biểu tượng ở khay hệ thống, nếu có ít nhất một tính năng nền đang bật. Biểu tượng MUST thể hiện ba trạng thái của màn hình tổng quan, và menu của nó MUST có: mở VietShield, quét nhanh, tạm dừng bảo vệ, che clipboard, và thoát. Ứng dụng MUST chỉ tự khởi động cùng Windows khi người dùng đồng ý.

#### Scenario: Đóng cửa sổ
- **GIVEN** bảo vệ thời gian thực đang bật
- **WHEN** người dùng đóng cửa sổ VietShield
- **THEN** biểu tượng khay vẫn còn và file mới trong Downloads vẫn được quét

#### Scenario: Thoát hẳn
- **WHEN** người dùng chọn "Thoát" ở menu khay
- **THEN** ứng dụng hỏi xác nhận vì bảo vệ sẽ dừng, rồi thoát khi người dùng đồng ý

#### Scenario: Chưa đồng ý khởi động cùng máy
- **GIVEN** VietShield vừa cài và người dùng chưa bật "Khởi động cùng Windows"
- **WHEN** máy khởi động lại
- **THEN** VietShield không tự chạy

### Requirement: Cài đặt
Ứng dụng SHALL có màn hình Cài đặt cho: bật và tắt từng lớp bảo vệ và từng kênh che thông tin, thư mục canh, lịch quét, loại trừ, hạn tự xóa cách ly, loại thông tin nhạy cảm và kiểu che, từ điển riêng, danh sách đích LLM, phím tắt, thông báo, ngôn ngữ và giao diện sáng hoặc tối. Thay đổi MUST có hiệu lực ngay, không cần khởi động lại. Cài đặt MUST có nút đưa về mặc định.

#### Scenario: Đổi giao diện
- **WHEN** người dùng chọn giao diện tối
- **THEN** giao diện đổi ngay và giữ nguyên ở lần mở sau

#### Scenario: File cài đặt hỏng
- **GIVEN** file cài đặt bị hỏng không đọc được
- **WHEN** VietShield khởi động
- **THEN** ứng dụng dùng cài đặt mặc định, giữ file hỏng dưới tên khác, và báo cho người dùng

### Requirement: Giao diện dùng được bằng bàn phím và trình đọc màn hình
Mọi chức năng SHALL dùng được chỉ bằng bàn phím, với thứ tự Tab hợp lý và phần tử đang chọn nhìn thấy rõ. Các điều khiển MUST có tên cho trình đọc màn hình. Trạng thái MUST NOT chỉ được thể hiện bằng màu: luôn kèm chữ hoặc biểu tượng.

#### Scenario: Quét nhanh bằng bàn phím
- **WHEN** người dùng chỉ dùng Tab và Enter từ màn hình tổng quan
- **THEN** người dùng chạy được Quét nhanh và đọc được kết quả

#### Scenario: Trạng thái không chỉ bằng màu
- **WHEN** xem màn hình tổng quan ở chế độ đen trắng
- **THEN** ba trạng thái vẫn phân biệt được nhờ chữ và biểu tượng
