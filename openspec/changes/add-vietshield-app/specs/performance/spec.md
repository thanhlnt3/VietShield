# Spec Delta

## Purpose

Đặt ngưỡng đo được cho tốc độ quét, tải khi chạy nền và tốc độ che văn bản, để VietShield chạy suốt ngày trên máy văn phòng phổ thông 8 GB RAM mà người dùng không thấy máy chậm đi.

## ADDED Requirements

### Requirement: Máy và dữ liệu tham chiếu
Mọi ngưỡng hiệu năng SHALL được đo trên máy tham chiếu: 8 GB RAM, CPU 4 nhân (ví dụ Intel Core i5 thế hệ 8), ổ SSD; và trên bộ dữ liệu tham chiếu tạo bằng công cụ của dự án, gồm: một cây thư mục 10.000 file tổng 2 GB (tệp chạy, tài liệu, ảnh, file nén, không có mã độc thật), và một văn bản tiếng Việt 100.000 ký tự có 200 thông tin nhạy cảm giả.

#### Scenario: Bộ dữ liệu tham chiếu tạo lại được
- **WHEN** chạy công cụ tạo dữ liệu tham chiếu hai lần
- **THEN** hai lần cho ra cùng tập file với cùng mã băm

### Requirement: Tốc độ quét
Trên máy tham chiếu, quét lần đầu cây thư mục tham chiếu SHALL xong dưới 3 phút. Quét lại cây đó khi không file nào đổi và dữ liệu nhận diện không đổi SHALL xong dưới 20 giây. Quét nhanh trên máy có 2.000 file trong các thư mục rủi ro SHALL xong dưới 1 phút.

#### Scenario: Quét lần đầu
- **WHEN** quét cây thư mục tham chiếu lần đầu
- **THEN** lượt quét xong dưới 3 phút

#### Scenario: Quét lại
- **WHEN** quét lại cây thư mục tham chiếu ngay sau đó
- **THEN** lượt quét xong dưới 20 giây

### Requirement: Chạy nền nhẹ
Khi chạy nền và không có file nào cần quét, mọi tiến trình VietShield cộng lại SHALL dùng CPU trung bình dưới 1% (đo trong 10 phút) và bộ nhớ dưới 150 MB (private working set). Khi quét nền, VietShield MUST chạy ở mức ưu tiên thấp và dùng không quá một nửa số nhân CPU.

#### Scenario: Nghỉ
- **GIVEN** bảo vệ thời gian thực và canh clipboard đang bật, không có hoạt động file
- **WHEN** đo trong 10 phút
- **THEN** CPU trung bình dưới 1% và bộ nhớ dưới 150 MB

#### Scenario: Quét nền khi người dùng đang làm việc
- **GIVEN** lượt quét theo lịch đang chạy
- **WHEN** người dùng gõ văn bản trong một ứng dụng khác
- **THEN** VietShield dùng không quá một nửa số nhân CPU

### Requirement: Bộ nhớ khi quét
Trong suốt một lượt quét toàn bộ, bộ nhớ của VietShield SHALL dưới 500 MB, bất kể kích thước file lớn nhất và số file. Việc quét file nén MUST tôn trọng ngưỡng này nhờ các giới hạn giải nén (xem `malware-scanning`).

#### Scenario: File rất lớn
- **WHEN** quét một file 8 GB
- **THEN** bộ nhớ tối đa của VietShield dưới 500 MB

#### Scenario: Rất nhiều file
- **WHEN** quét một ổ đĩa có 1 triệu file
- **THEN** bộ nhớ tối đa của VietShield dưới 500 MB

### Requirement: Tốc độ che văn bản
Trên máy tham chiếu, nhận diện và che văn bản tham chiếu 100.000 ký tự SHALL xong dưới 200 ms. Khôi phục một câu trả lời 100.000 ký tự SHALL xong dưới 100 ms. Từ lúc người dùng nhấn phím tắt che clipboard tới lúc clipboard được thay, với văn bản 10.000 ký tự, SHALL dưới 300 ms.

#### Scenario: Che văn bản tham chiếu
- **WHEN** che văn bản tham chiếu 100.000 ký tự
- **THEN** việc che xong dưới 200 ms và tìm đủ 200 thông tin nhạy cảm giả

#### Scenario: Gõ trong cửa sổ Làm sạch
- **GIVEN** ô văn bản gốc đang có 50.000 ký tự
- **WHEN** người dùng gõ thêm một ký tự
- **THEN** vùng xem trước cập nhật mà không làm việc gõ bị khựng quá 100 ms

### Requirement: Cổng API cục bộ không làm chậm đáng kể
Cổng API cục bộ SHALL thêm không quá 50 ms vào thời gian tới mảnh phản hồi đầu tiên cho một yêu cầu có nội dung 20.000 ký tự, không tính thời gian của máy chủ thật.

#### Scenario: Đo độ trễ của cổng
- **GIVEN** một máy chủ giả trả lời ngay lập tức
- **WHEN** gửi 100 yêu cầu 20.000 ký tự qua cổng
- **THEN** độ trễ thêm vào ở phân vị 95 dưới 50 ms

### Requirement: Giao diện luôn phản hồi
Giao diện SHALL phản hồi thao tác (bấm, gõ, cuộn) trong vòng 100 ms kể cả khi đang quét, cập nhật hay che file lớn. Những việc kéo dài hơn 1 giây MUST chạy nền, có tiến độ và hủy được. Ứng dụng SHALL hiện cửa sổ trong vòng 2 giây kể từ lúc được mở.

#### Scenario: Cuộn danh sách trong lúc quét
- **GIVEN** lượt quét toàn bộ đang chạy
- **WHEN** người dùng cuộn danh sách lịch sử 10.000 dòng
- **THEN** việc cuộn vẫn mượt, không bị khựng quá 100 ms

#### Scenario: Khởi động
- **WHEN** người dùng mở VietShield trên máy tham chiếu
- **THEN** cửa sổ hiện màn hình tổng quan trong vòng 2 giây

### Requirement: Kiểm tra hiệu năng tự động
Mỗi lần dựng bản phát hành, CI SHALL chạy bộ đo tốc độ quét, bộ nhớ và tốc độ che trên dữ liệu tham chiếu. Bản phát hành MUST bị chặn nếu vượt ngưỡng.

#### Scenario: Vượt ngưỡng
- **WHEN** một thay đổi làm thời gian che văn bản tham chiếu lên 260 ms
- **THEN** bước kiểm tra hiệu năng của CI thất bại và bản phát hành không được tạo
