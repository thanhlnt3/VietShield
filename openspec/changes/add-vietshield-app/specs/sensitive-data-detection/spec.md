# Spec Delta

## Purpose

Nhận ra thông tin nhạy cảm trong văn bản của người dùng (mật khẩu, tài khoản ngân hàng, căn cước công dân và các loại khác), đủ chính xác để che trước khi gửi cho LLM mà không làm hỏng phần còn lại của nội dung.

## ADDED Requirements

### Requirement: Giấy tờ định danh Việt Nam
Bộ nhận diện SHALL nhận ra số căn cước công dân 12 số bằng cách kiểm cấu trúc: 3 số đầu là mã tỉnh hợp lệ, số thứ tư là mã thế kỷ và giới tính, 2 số kế là năm sinh. Bộ nhận diện SHALL nhận ra số CMND 9 số, số hộ chiếu, và số bảo hiểm xã hội khi có từ khóa ngữ cảnh ở gần; và mã số thuế 10 số (hoặc dạng 10-3) khi đúng số kiểm tra.

#### Scenario: CCCD hợp lệ
- **WHEN** văn bản có "Số CCCD của tôi là 001090012345"
- **THEN** `001090012345` được nhận là loại CCCD với độ tin cậy cao

#### Scenario: Dãy 12 số không phải CCCD
- **WHEN** văn bản có "Mã đơn hàng 999912345678"
- **THEN** dãy số đó không được nhận là CCCD, vì `999` không phải mã tỉnh

#### Scenario: CMND cần ngữ cảnh
- **WHEN** văn bản có "CMND: 012345678" và ở chỗ khác có "tổng cộng 123456789 đồng"
- **THEN** `012345678` được nhận là CMND, còn `123456789` thì không

#### Scenario: Mã số thuế
- **WHEN** văn bản có "MST 0123456787"
- **THEN** `0123456787` được nhận là mã số thuế, vì đúng số kiểm tra

### Requirement: Thông tin tài chính
Bộ nhận diện SHALL nhận ra số thẻ ngân hàng 13–19 số đúng thuật toán Luhn, kể cả khi viết cách nhóm bằng dấu cách hoặc gạch ngang. Bộ nhận diện SHALL nhận ra số tài khoản ngân hàng, mã CVV và mã OTP khi có từ khóa ngữ cảnh ở gần (ví dụ "STK", "số tài khoản", "tài khoản", tên ngân hàng, "CVV", "OTP").

#### Scenario: Số thẻ viết cách nhóm
- **WHEN** văn bản có "thẻ 4111 1111 1111 1111 hết hạn 12/28"
- **THEN** `4111 1111 1111 1111` được nhận là một số thẻ

#### Scenario: Dãy 16 số sai Luhn
- **WHEN** văn bản có "mã vận đơn 1234567812345678"
- **THEN** dãy số đó không được nhận là số thẻ

#### Scenario: Số tài khoản theo ngữ cảnh
- **WHEN** văn bản có "Chuyển khoản vào STK 0123456789 Vietcombank, chủ TK Nguyen Van A"
- **THEN** `0123456789` được nhận là số tài khoản ngân hàng

#### Scenario: Dãy số không có ngữ cảnh
- **WHEN** văn bản có "Kho còn 0123456789 sản phẩm"
- **THEN** dãy số đó không được nhận là số tài khoản

### Requirement: Mật khẩu và khóa bí mật
Bộ nhận diện SHALL nhận ra: giá trị đi sau phép gán mật khẩu (`password=`, `pwd:`, "mật khẩu:", "mat khau là"…), khóa API theo tiền tố của nhà cung cấp phổ biến, JWT, khối khóa riêng PEM, và mật khẩu nằm trong chuỗi kết nối hoặc URL (`scheme://user:mật-khẩu@host`). Chỉ phần giá trị bí mật MUST được đánh dấu, không gồm từ khóa đứng trước.

#### Scenario: Gán mật khẩu tiếng Việt
- **WHEN** văn bản có "mật khẩu: Hoa@Sen2026"
- **THEN** `Hoa@Sen2026` được nhận là mật khẩu, còn chữ "mật khẩu:" thì không

#### Scenario: Khóa API theo tiền tố
- **WHEN** văn bản có một chuỗi bắt đầu bằng `sk-` theo sau bởi 40 ký tự chữ và số
- **THEN** cả chuỗi được nhận là khóa API

#### Scenario: Khóa riêng PEM
- **WHEN** văn bản có một khối từ `-----BEGIN PRIVATE KEY-----` tới `-----END PRIVATE KEY-----`
- **THEN** cả khối được nhận là một khóa riêng

#### Scenario: Mật khẩu trong chuỗi kết nối
- **WHEN** văn bản có `postgres://admin:S3cret!@db.noi-bo:5432/kho`
- **THEN** `S3cret!` được nhận là mật khẩu, phần còn lại của URL giữ nguyên

### Requirement: Mật khẩu có từ chen giữa từ khóa và dấu gán
Phép gán mật khẩu SHALL được nhận cả khi có tối đa bốn từ chen giữa từ khóa và dấu gán trên cùng một dòng ("mật khẩu wifi:", "mật khẩu đăng nhập của tôi là"). Trong trường hợp này giá trị MUST chỉ được nhận khi dài từ 6 ký tự và có chữ số hoặc ký hiệu, với độ tin cậy trung bình, để câu nói về mật khẩu không bị nhận nhầm.

#### Scenario: Có từ chen giữa từ khóa và dấu gán
- **WHEN** văn bản có "Mật khẩu wifi: Hoa@Sen2024"
- **THEN** `Hoa@Sen2024` được nhận là mật khẩu

#### Scenario: Câu nói về mật khẩu không phải phép gán
- **WHEN** văn bản có "Mật khẩu wifi là gì?" và "password is required: yes"
- **THEN** không có phát hiện mật khẩu nào

### Requirement: Thông tin liên hệ và danh tính
Bộ nhận diện SHALL nhận ra số điện thoại Việt Nam (bắt đầu bằng `0`, `84` hoặc `+84`, đầu số di động hợp lệ, có hoặc không có dấu ngăn) và địa chỉ email. Tên người và địa chỉ nhà SHALL được nhận theo luật (danh xưng, họ phổ biến, từ khóa địa chỉ) với độ tin cậy thấp, và MUST được trình bày là gợi ý để người dùng duyệt.

#### Scenario: Điện thoại có dấu ngăn
- **WHEN** văn bản có "gọi 0912 345 678 hoặc +84 912 345 678"
- **THEN** cả hai được nhận là số điện thoại

#### Scenario: Email
- **WHEN** văn bản có "gửi về lan.nguyen@congty.example"
- **THEN** địa chỉ đó được nhận là email

#### Scenario: Tên người là gợi ý
- **WHEN** văn bản có "ông Nguyễn Văn An ký hợp đồng"
- **THEN** "Nguyễn Văn An" được đề xuất là tên người với độ tin cậy thấp, và không bị che nếu người dùng chưa bật loại "Tên người"

### Requirement: Từ điển riêng của người dùng
Người dùng SHALL khai được các chuỗi cần luôn che (tên mình, tên công ty, mã dự án, địa chỉ nhà), mỗi chuỗi gắn với một loại. Việc so khớp MUST không phân biệt hoa thường và không phân biệt dấu tiếng Việt, và MUST chỉ khớp nguyên từ.

#### Scenario: Khớp không dấu
- **GIVEN** từ điển riêng có "Trần Thị Bích" thuộc loại Tên người
- **WHEN** văn bản có "tran thi bich đã duyệt"
- **THEN** "tran thi bich" được nhận là tên người với độ tin cậy cao

#### Scenario: Khớp nguyên từ
- **GIVEN** từ điển riêng có "An"
- **WHEN** văn bản có "Bạn An sẽ tới, còn Anh ấy thì không"
- **THEN** chữ "An" đứng riêng thành một từ được khớp, còn "An" nằm trong từ "Anh" thì không

### Requirement: Chịu được cách trình bày khác nhau
Bộ nhận diện SHALL chuẩn hóa văn bản về NFC trước khi so khớp, SHALL nhận từ khóa ngữ cảnh ở cả dạng có dấu và không dấu, không phân biệt hoa thường, và SHALL coi chữ số ngăn bởi dấu cách, dấu chấm hoặc gạch ngang là một dãy khi mẫu của loại đó cho phép.

#### Scenario: Từ khóa không dấu
- **WHEN** văn bản có "so tai khoan 0123456789 ngan hang BIDV"
- **THEN** `0123456789` được nhận là số tài khoản ngân hàng

#### Scenario: Chữ có dấu dạng tổ hợp
- **GIVEN** chữ "mật khẩu" trong văn bản được lưu ở dạng tổ hợp (NFD)
- **WHEN** văn bản có "mật khẩu: abc12345"
- **THEN** `abc12345` vẫn được nhận là mật khẩu

### Requirement: Mỗi phát hiện có vị trí, loại và độ tin cậy
Mỗi phát hiện SHALL gồm vị trí bắt đầu và kết thúc trong văn bản gốc, loại, và độ tin cậy (cao, trung bình, thấp). Các phát hiện MUST không chồng lên nhau: khi hai phát hiện chồng nhau, giữ phát hiện có độ tin cậy cao hơn, bằng nhau thì giữ phát hiện dài hơn. Vị trí MUST luôn rơi vào ranh giới ký tự, kể cả với chữ có dấu.

#### Scenario: Hai mẫu cùng khớp
- **GIVEN** dãy `001090012345` khớp cả mẫu CCCD và nằm sau chữ "STK"
- **WHEN** nhận diện văn bản "STK 001090012345"
- **THEN** chỉ có một phát hiện cho dãy đó

#### Scenario: Vị trí với chữ có dấu
- **WHEN** nhận diện văn bản "Số điện thoại của chị Hằng là 0912345678"
- **THEN** cắt văn bản theo vị trí của phát hiện cho ra đúng `0912345678`

### Requirement: Bật, tắt từng loại
Người dùng SHALL bật và tắt được từng loại thông tin nhạy cảm. Mặc định, mọi loại có độ tin cậy cao và trung bình MUST được bật; loại chỉ có độ tin cậy thấp (tên người, địa chỉ) MUST tắt cho tới khi người dùng bật.

#### Scenario: Tắt loại email
- **GIVEN** người dùng đã tắt loại Email
- **WHEN** nhận diện văn bản có một địa chỉ email và một số CCCD
- **THEN** chỉ số CCCD được báo

### Requirement: Văn bản dài và ký tự lạ
Bộ nhận diện SHALL xử lý được văn bản tới 10 triệu ký tự, văn bản không phải tiếng Việt, và văn bản có ký tự điều khiển hoặc emoji, mà không dừng, không treo. Thời gian xử lý MUST tăng tuyến tính theo độ dài văn bản.

#### Scenario: Văn bản bất kỳ
- **WHEN** bộ kiểm thử đưa vào 10.000 chuỗi Unicode ngẫu nhiên
- **THEN** không lần nào làm bộ nhận diện dừng, và mọi vị trí trả về đều nằm trong văn bản và trên ranh giới ký tự
