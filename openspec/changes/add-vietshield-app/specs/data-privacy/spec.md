# Spec Delta

## Purpose

VietShield đọc được mọi file trên máy và mọi thứ người dùng sắp gửi cho LLM. Capability này bảo đảm chính VietShield không trở thành nơi làm lộ dữ liệu đó.

## ADDED Requirements

### Requirement: Xử lý trên máy
Mọi việc quét file, nhận diện và che thông tin nhạy cảm SHALL chạy hoàn toàn trên máy của người dùng. Ứng dụng MUST NOT gửi nội dung file, đường dẫn file, mã băm file, nội dung clipboard, văn bản cần che hay bảng nhãn ra khỏi máy.

#### Scenario: Che khi không có mạng
- **GIVEN** máy đã ngắt mọi kết nối mạng
- **WHEN** người dùng che một văn bản và quét một thư mục
- **THEN** cả hai việc chạy xong với kết quả như khi có mạng

#### Scenario: Kiểm tra lưu lượng mạng
- **WHEN** bộ kiểm thử chạy quét, che, cách ly và khôi phục trong khi ghi lại mọi kết nối mạng của VietShield
- **THEN** không có kết nối nào được mở

### Requirement: Mạng chỉ dùng cho hai việc đã nêu
Ứng dụng SHALL chỉ mở kết nối mạng cho: (1) tải dữ liệu nhận diện từ máy chủ cập nhật (xem `threat-updates`), và (2) chuyển tiếp yêu cầu của cổng API cục bộ tới máy chủ LLM người dùng đã cấu hình (xem `llm-guard-channels`). Cả hai MUST tắt được. Ứng dụng MUST NOT có đo lường từ xa, báo lỗi tự động hay quảng cáo.

#### Scenario: Tắt cập nhật và cổng API
- **GIVEN** người dùng tắt cập nhật tự động và không bật cổng API
- **WHEN** VietShield chạy 24 giờ
- **THEN** VietShield không mở kết nối mạng nào

### Requirement: Nhật ký và lịch sử không chứa giá trị nhạy cảm
Nhật ký, lịch sử, thông báo và báo cáo lỗi SHALL chỉ ghi loại và số lượng thông tin nhạy cảm đã phát hiện. Chúng MUST NOT chứa giá trị của thông tin nhạy cảm, mã băm của giá trị đó, nội dung clipboard, văn bản người dùng đưa vào, hay header xác thực đi qua cổng API.

#### Scenario: Quét nhật ký tìm giá trị
- **GIVEN** bộ kiểm thử che một văn bản chứa một số CCCD, một mật khẩu và một khóa API đã biết trước
- **WHEN** quét toàn bộ thư mục dữ liệu của VietShield (trừ file lưu phiên đã mã hóa) tìm ba giá trị đó
- **THEN** không tìm thấy giá trị nào

#### Scenario: Báo lỗi khi bộ nhận diện gặp sự cố
- **WHEN** bộ nhận diện gặp lỗi khi xử lý một văn bản
- **THEN** thông báo lỗi ghi loại lỗi và độ dài văn bản, không ghi nội dung văn bản

### Requirement: Mã hóa dữ liệu nhạy cảm lưu trên đĩa
Bảng nhãn của phiên được lưu, từ điển riêng của người dùng và khóa của kho cách ly SHALL được lưu ở dạng mã hóa, với khóa được bảo vệ bằng cơ chế của hệ điều hành gắn với tài khoản người dùng (DPAPI trên Windows). Ứng dụng MUST dùng thư viện mật mã đã được kiểm định, không tự viết thuật toán.

#### Scenario: Tài khoản khác trên cùng máy
- **GIVEN** người dùng A có từ điển riêng và một phiên đã lưu
- **WHEN** người dùng B trên cùng máy sao chép thư mục dữ liệu của A rồi mở bằng VietShield
- **THEN** VietShield của B không đọc được từ điển riêng và phiên của A

#### Scenario: Từ điển riêng trên đĩa
- **GIVEN** từ điển riêng có chuỗi "Trần Thị Bích"
- **WHEN** tìm chuỗi đó trong mọi file của thư mục dữ liệu
- **THEN** không tìm thấy ở dạng đọc được

### Requirement: Giá trị bí mật không nằm lâu trong bộ nhớ
Sau khi một phiên che đóng, ứng dụng SHALL ghi đè vùng nhớ chứa bảng nhãn trước khi giải phóng. Văn bản gốc đã dán vào cửa sổ Làm sạch MUST bị xóa khỏi bộ nhớ khi người dùng đóng phiên hoặc bấm "Xóa".

#### Scenario: Đóng phiên
- **WHEN** người dùng bấm "Xóa" ở cửa sổ Làm sạch
- **THEN** ô văn bản gốc, vùng xem trước và danh sách phát hiện đều trống, và bảng nhãn không còn dùng để khôi phục được

### Requirement: Quyền tối thiểu
Ứng dụng SHALL chạy bằng quyền người dùng thường. Ứng dụng MUST chỉ xin nâng quyền khi người dùng yêu cầu một việc cần quyền đó, MUST nêu lý do trước khi xin, và MUST trở lại chạy quyền thường sau khi xong việc. Mọi đăng ký với hệ điều hành (menu chuột phải, khởi động cùng Windows, phím tắt toàn cục) MUST chỉ được tạo khi người dùng bật.

#### Scenario: Khởi động bình thường
- **WHEN** người dùng mở VietShield
- **THEN** không có hộp thoại xin quyền quản trị

#### Scenario: Việc cần quyền quản trị
- **WHEN** người dùng yêu cầu quét thư mục của một tài khoản khác
- **THEN** VietShield giải thích vì sao cần quyền quản trị rồi mới xin, và nếu người dùng từ chối thì việc đó được bỏ qua, các việc khác vẫn chạy

### Requirement: Người dùng xóa được mọi dữ liệu
Ứng dụng SHALL có lệnh "Xóa mọi dữ liệu của VietShield" xóa lịch sử, bộ nhớ đệm kết quả quét, các phiên đã lưu, từ điển riêng và cài đặt, sau khi xác nhận. Kho cách ly MUST được hỏi riêng. Ứng dụng SHALL có trang "Dữ liệu VietShield lưu" liệt kê từng loại dữ liệu, nơi lưu và thời hạn giữ.

#### Scenario: Xóa mọi dữ liệu
- **WHEN** người dùng chạy "Xóa mọi dữ liệu của VietShield", xác nhận, và chọn giữ kho cách ly
- **THEN** thư mục dữ liệu chỉ còn kho cách ly và dữ liệu nhận diện; lịch sử, phiên đã lưu và từ điển riêng không còn

#### Scenario: Xem dữ liệu đang lưu
- **WHEN** người dùng mở trang "Dữ liệu VietShield lưu"
- **THEN** trang liệt kê từng loại dữ liệu kèm đường dẫn thư mục và thời hạn giữ
