# Spec Delta

## Purpose

Xác định cách VietShield kết luận một file là sạch, nghi ngờ hay độc hại: các lớp phát hiện, cách phân loại, và các bảo đảm an toàn khi đọc file không tin cậy.

## ADDED Requirements

### Requirement: Kết quả có ba mức và nêu rõ căn cứ
Với mỗi file đã quét, bộ máy phát hiện SHALL trả về một trong ba mức: "Sạch", "Nghi ngờ" hoặc "Độc hại". Kết quả khác "Sạch" MUST kèm: loại mối nguy (virus, trojan, ransomware, sâu, phần mềm gián điệp, phần mềm quảng cáo, phần mềm không mong muốn, hoặc khác), tên nhận diện, và lớp đã phát hiện (mã băm, luật, phân tích tĩnh, AMSI).

#### Scenario: Xem căn cứ của một phát hiện
- **WHEN** người dùng mở chi tiết một phát hiện
- **THEN** ứng dụng hiện mức, loại mối nguy, tên nhận diện, lớp phát hiện và SHA-256 của file

#### Scenario: File sạch
- **WHEN** một file không khớp lớp nào
- **THEN** kết quả là "Sạch" và file không xuất hiện trong danh sách phát hiện

### Requirement: Lớp mã băm
Bộ máy SHALL tính SHA-256 của file và so với danh sách mã băm của mã độc đã biết. File khớp MUST được kết luận "Độc hại". Việc tính mã băm MUST đọc file theo luồng, không nạp cả file vào bộ nhớ.

#### Scenario: Khớp mã băm
- **GIVEN** danh sách mã băm chứa SHA-256 của file thử EICAR
- **WHEN** quét một file có đúng nội dung EICAR
- **THEN** kết quả là "Độc hại", lớp phát hiện là "mã băm"

#### Scenario: File 4 GB
- **WHEN** quét một file 4 GB
- **THEN** mã băm được tính xong và bộ nhớ của ứng dụng không tăng quá 50 MB vì file này

### Requirement: Lớp luật YARA
Bộ máy SHALL khớp nội dung file với bộ luật YARA trong dữ liệu nhận diện. Mỗi luật MUST khai mức kết luận ("Độc hại" hoặc "Nghi ngờ") và loại mối nguy trong siêu dữ liệu của luật. Luật có lỗi cú pháp MUST bị bỏ qua và ghi vào nhật ký, không làm hỏng các luật khác.

#### Scenario: Khớp luật
- **GIVEN** bộ luật thử có một luật khớp chuỗi `VIETSHIELD-TEST-RULE` với mức "Độc hại"
- **WHEN** quét một file văn bản chứa chuỗi đó
- **THEN** kết quả là "Độc hại", lớp phát hiện là "luật", tên nhận diện là tên luật

#### Scenario: Luật hỏng
- **GIVEN** gói dữ liệu có 100 luật, trong đó 1 luật sai cú pháp
- **WHEN** VietShield nạp bộ luật
- **THEN** 99 luật còn lại hoạt động và nhật ký ghi tên luật bị bỏ qua

### Requirement: Lớp phân tích tĩnh chỉ kết luận "Nghi ngờ"
Bộ máy SHALL phân tích cấu trúc file mà không chạy file, và nhận ra ít nhất các dấu hiệu: tệp chạy có đuôi kép (`hoa-don.pdf.exe`), tệp chạy PE có section entropy cao bất thường, script chứa lệnh đã mã hóa hoặc tải rồi chạy, tài liệu Office có macro tự chạy, và lối tắt `.lnk` trỏ tới trình thông dịch lệnh. Lớp này MUST chỉ kết luận tới mức "Nghi ngờ", và MUST nêu dấu hiệu cụ thể.

#### Scenario: Đuôi kép
- **WHEN** quét file `hoa-don.pdf.exe` là một tệp chạy PE
- **THEN** kết quả là "Nghi ngờ" với lý do "tệp chạy giả dạng tài liệu (đuôi kép)"

#### Scenario: Tệp chạy bình thường
- **WHEN** quét một tệp chạy PE thông thường, có chữ ký số hợp lệ, không có dấu hiệu nào ở trên
- **THEN** lớp phân tích tĩnh không báo gì

#### Scenario: Không tự cách ly file nghi ngờ
- **WHEN** một file chỉ bị lớp phân tích tĩnh báo "Nghi ngờ"
- **THEN** ứng dụng hỏi người dùng muốn cách ly, bỏ qua hay loại trừ, và không tự cách ly

### Requirement: Phối hợp với trình diệt virus của hệ điều hành
Trên Windows, bộ máy SHALL gửi nội dung file cho trình diệt virus đang cài qua giao diện AMSI và coi kết quả "phát hiện" của nó là "Độc hại". Khi AMSI không có hoặc không có nhà cung cấp nào, lớp này MUST được bỏ qua mà không báo lỗi. VietShield MUST NOT tắt, gỡ hay đổi cấu hình trình diệt virus khác.

#### Scenario: Trình diệt virus của hệ điều hành phát hiện
- **GIVEN** Microsoft Defender đang bật
- **WHEN** VietShield quét một nội dung mà Defender nhận là mã độc nhưng các lớp của VietShield không khớp
- **THEN** kết quả là "Độc hại", lớp phát hiện là "AMSI"

#### Scenario: Không có nhà cung cấp AMSI
- **GIVEN** máy không có trình diệt virus nào đăng ký AMSI
- **WHEN** VietShield quét file
- **THEN** các lớp khác vẫn chạy và màn hình tổng quan ghi "AMSI: không có"

### Requirement: Nhận diện file thử chuẩn EICAR
Bộ máy SHALL kết luận file thử chuẩn EICAR là "Độc hại" với tên nhận diện có chữ "EICAR", để người dùng và bộ kiểm thử xác nhận được VietShield đang hoạt động mà không cần mã độc thật.

#### Scenario: Tự kiểm tra
- **WHEN** người dùng chạy "Tự kiểm tra" trong Cài đặt
- **THEN** VietShield tạo nội dung EICAR trong bộ nhớ, quét nó, và báo "Bộ máy phát hiện hoạt động"

### Requirement: An toàn khi đọc file không tin cậy
Bộ máy MUST NOT chạy, nạp hay diễn giải mã trong file đang quét (không chạy macro, script hay tệp chạy). Lỗi khi phân tích một file (kể cả lỗi nghiêm trọng của bộ phân tích) SHALL được cô lập: file đó được ghi "không quét được" và ứng dụng chạy tiếp.

#### Scenario: File PE hỏng cấu trúc
- **GIVEN** một file có phần đầu PE bị cắt cụt và các trường kích thước sai
- **WHEN** quét file đó
- **THEN** ứng dụng không dừng, lớp mã băm vẫn cho kết quả, và phân tích tĩnh ghi "không phân tích được"

#### Scenario: Bộ file hỏng ngẫu nhiên
- **WHEN** bộ kiểm thử quét 10.000 file có nội dung bị đảo bit ngẫu nhiên
- **THEN** không lần quét nào làm ứng dụng dừng hay treo quá 10 giây cho một file

### Requirement: Loại trừ được tôn trọng ở mọi lớp
File nằm trong danh sách loại trừ của người dùng (theo đường dẫn hoặc theo SHA-256, xem `quarantine`) SHALL được bỏ qua trước khi vào các lớp phát hiện, và được đếm riêng là "đã loại trừ" trong kết quả quét.

#### Scenario: File đã loại trừ
- **GIVEN** người dùng đã loại trừ thư mục `E:\Lab`
- **WHEN** quét ổ E
- **THEN** file trong `E:\Lab` không bị quét và kết quả ghi số file đã loại trừ
