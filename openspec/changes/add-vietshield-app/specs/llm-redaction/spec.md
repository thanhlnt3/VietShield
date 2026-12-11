# Spec Delta

## Purpose

Thay thông tin nhạy cảm bằng nhãn giả trước khi nội dung tới LLM, sao cho LLM vẫn hiểu và trả lời được, rồi đưa giá trị thật trở lại câu trả lời ngay trên máy của người dùng.

## ADDED Requirements

### Requirement: Che bằng nhãn có kiểu và số thứ tự
Khi che, ứng dụng SHALL thay mỗi phát hiện bằng một nhãn dạng `[LOẠI_N]`, trong đó `LOẠI` là mã loại viết bằng chữ ASCII in hoa và gạch dưới, `N` là số thứ tự bắt đầu từ 1 trong từng loại. Mã loại MUST gồm ít nhất: `CCCD`, `CMND`, `HO_CHIEU`, `MST`, `BHXH`, `THE`, `TAI_KHOAN`, `CVV`, `OTP`, `MAT_KHAU`, `KHOA_API`, `KHOA_RIENG`, `SDT`, `EMAIL`, `TEN`, `DIA_CHI`, `RIENG`.

#### Scenario: Che một câu
- **WHEN** che văn bản "CCCD 001090012345, thẻ 4111 1111 1111 1111"
- **THEN** kết quả là "CCCD [CCCD_1], thẻ [THE_1]"

#### Scenario: Hai giá trị cùng loại
- **WHEN** che văn bản có hai số điện thoại khác nhau
- **THEN** số thứ nhất thành `[SDT_1]` và số thứ hai thành `[SDT_2]`

### Requirement: Nhất quán trong một phiên
Trong một phiên che, cùng một giá trị SHALL luôn nhận cùng một nhãn, và hai giá trị khác nhau MUST nhận hai nhãn khác nhau. Hai cách viết của cùng một giá trị (khác dấu ngăn, khác hoa thường với email) MUST được coi là một; khi khôi phục, mọi chỗ mang nhãn đó MUST nhận lại cách viết gặp đầu tiên trong phiên. Phiên MUST giữ được qua nhiều lần che liên tiếp, để một cuộc trò chuyện nhiều lượt dùng chung một bảng nhãn.

#### Scenario: Giá trị lặp lại
- **WHEN** che văn bản "STK 0123456789 … chuyển lại vào tài khoản 0123456789"
- **THEN** cả hai chỗ đều thành `[TAI_KHOAN_1]`

#### Scenario: Cùng số thẻ, khác cách viết
- **WHEN** che văn bản có `4111 1111 1111 1111` và `4111-1111-1111-1111`
- **THEN** cả hai thành `[THE_1]`
- **AND** khi khôi phục, cả hai chỗ đều thành `4111 1111 1111 1111`, cách viết gặp đầu tiên

#### Scenario: Lượt thứ hai của cuộc trò chuyện
- **GIVEN** lượt một đã che `0912345678` thành `[SDT_1]`
- **WHEN** lượt hai của cùng phiên có `0912345678` và một số mới `0987654321`
- **THEN** số cũ vẫn là `[SDT_1]` và số mới là `[SDT_2]`

### Requirement: Giữ nguyên phần còn lại của văn bản
Ngoài các đoạn bị thay, văn bản đã che SHALL giống hệt văn bản gốc từng ký tự: xuống dòng, thụt lề, khối mã, dấu câu, và chữ có dấu. Văn bản vốn đã chứa một chuỗi trông như nhãn (ví dụ `[CCCD_1]` do người dùng tự gõ) MUST được xử lý để không bị khôi phục nhầm.

#### Scenario: Khối mã
- **WHEN** che một đoạn mã YAML có dòng `password: Hoa@Sen2026` thụt lề 4 dấu cách
- **THEN** kết quả có dòng `password: [MAT_KHAU_1]` với đúng 4 dấu cách thụt lề, các dòng khác không đổi

#### Scenario: Văn bản gốc đã có chuỗi giống nhãn
- **GIVEN** văn bản gốc có sẵn chuỗi `[CCCD_1]` do người dùng gõ và một số CCCD thật
- **WHEN** che rồi khôi phục
- **THEN** chuỗi `[CCCD_1]` người dùng gõ vẫn là `[CCCD_1]` sau khi khôi phục, và số CCCD thật được khôi phục đúng

### Requirement: Xem trước và chỉnh trước khi dùng
Trước khi người dùng lấy văn bản đã che, ứng dụng SHALL hiện danh sách phát hiện (loại, giá trị, nhãn) và văn bản đã che có tô sáng các nhãn. Người dùng MUST bỏ che được từng phát hiện, và che thêm được một đoạn do mình bôi chọn. Thay đổi MUST áp dụng cho mọi chỗ xuất hiện của cùng giá trị trong phiên.

#### Scenario: Bỏ che phát hiện sai
- **GIVEN** VietShield che nhầm một mã đơn hàng thành `[TAI_KHOAN_1]`
- **WHEN** người dùng bỏ dấu chọn ở phát hiện đó
- **THEN** mã đơn hàng hiện lại nguyên văn ở mọi chỗ, và các nhãn khác không đổi số thứ tự

#### Scenario: Che thêm bằng tay
- **WHEN** người dùng bôi chọn "Dự án Sao Mai" và chọn "Che đoạn này"
- **THEN** mọi chỗ có "Dự án Sao Mai" thành `[RIENG_1]`

### Requirement: Khôi phục câu trả lời
Ứng dụng SHALL thay các nhãn trong câu trả lời của LLM về giá trị thật bằng bảng nhãn của phiên, ngay trên máy. Nhãn bị LLM đổi nhẹ cách viết (thêm dấu cách trong ngoặc, đổi hoa thường) SHALL vẫn được khôi phục. Nhãn không có trong bảng MUST được giữ nguyên và báo cho người dùng.

#### Scenario: Khôi phục
- **GIVEN** phiên có `[CCCD_1]` = `001090012345`
- **WHEN** khôi phục câu "Số [CCCD_1] thuộc Hà Nội"
- **THEN** kết quả là "Số 001090012345 thuộc Hà Nội"

#### Scenario: LLM đổi cách viết nhãn
- **WHEN** khôi phục câu có `[ cccd_1 ]`
- **THEN** nhãn đó được thay bằng giá trị của `[CCCD_1]`

#### Scenario: Nhãn lạ
- **WHEN** câu trả lời có `[CCCD_7]` mà phiên chỉ có tới `[CCCD_2]`
- **THEN** `[CCCD_7]` được giữ nguyên và ứng dụng báo "1 nhãn không khôi phục được"

### Requirement: Kiểu che theo từng loại
Người dùng SHALL chọn được kiểu che cho từng loại: thay bằng nhãn (mặc định, khôi phục được), che một phần (giữ vài ký tự đầu và cuối, ví dụ `0791******23`, không khôi phục được), hoặc xóa hẳn. Với kiểu che một phần và xóa hẳn, ứng dụng MUST NOT lưu giá trị gốc vào bảng nhãn.

#### Scenario: Che một phần số điện thoại
- **GIVEN** loại Điện thoại đặt kiểu "che một phần"
- **WHEN** che văn bản có `0912345678`
- **THEN** kết quả có `091*****78` và bảng nhãn của phiên không chứa số gốc

### Requirement: Bảng nhãn chỉ nằm trên máy và có hạn
Bảng nhãn của phiên SHALL mặc định chỉ nằm trong bộ nhớ và bị xóa khi phiên đóng. Khi người dùng chọn giữ phiên để khôi phục sau, bảng nhãn MUST được lưu ở dạng mã hóa (xem `data-privacy`), có hạn tối đa 24 giờ, và bị xóa khi hết hạn. Người dùng MUST xóa được mọi phiên đã lưu bằng một lệnh. Bảng nhãn MUST NOT rời máy.

#### Scenario: Đóng phiên
- **GIVEN** người dùng không chọn giữ phiên
- **WHEN** người dùng đóng cửa sổ Làm sạch
- **THEN** bảng nhãn bị xóa khỏi bộ nhớ và không có gì được ghi ra đĩa

#### Scenario: Phiên hết hạn
- **GIVEN** một phiên đã lưu cách đây 25 giờ
- **WHEN** VietShield khởi động
- **THEN** phiên đó bị xóa và không còn khôi phục được

#### Scenario: Đọc file lưu phiên
- **WHEN** mở file lưu phiên bằng trình soạn thảo văn bản
- **THEN** không thấy giá trị gốc nào ở dạng đọc được

### Requirement: Nói rõ giới hạn
Ở nơi người dùng lấy văn bản đã che, ứng dụng SHALL ghi rõ rằng việc nhận diện tự động có thể bỏ sót và người dùng nên đọc lại trước khi gửi. Ứng dụng MUST NOT khẳng định văn bản đã che là an toàn tuyệt đối.

#### Scenario: Không có phát hiện
- **WHEN** che một văn bản mà VietShield không tìm thấy gì
- **THEN** ứng dụng hiện "Không tìm thấy thông tin nhạy cảm. Hãy đọc lại trước khi gửi.", không hiện "Văn bản an toàn"
