# Spec Delta

## Purpose

Cho phép dùng VietShield trong script, tác vụ hàng loạt và CI qua lệnh `vietshield`, với cùng kết quả như ứng dụng desktop.

## ADDED Requirements

### Requirement: Lệnh quét
CLI SHALL có lệnh `vietshield scan <đường dẫn>…` quét file và thư mục, với tùy chọn `--quick` (phạm vi Quét nhanh, không cần đường dẫn) và `--action report|quarantine` (mặc định `report`: chỉ báo cáo, không đổi gì trên đĩa). Kết quả MUST giống kết quả của ứng dụng desktop với cùng file và cùng dữ liệu nhận diện.

#### Scenario: Quét một thư mục
- **WHEN** chạy `vietshield scan E:\Tải về` trên thư mục có một file thử EICAR
- **THEN** đầu ra liệt kê file đó với mức "Độc hại" và tên nhận diện, và mã thoát là `1`

#### Scenario: Mặc định không đổi gì
- **WHEN** chạy `vietshield scan` không có `--action` trên thư mục có mối nguy
- **THEN** không file nào bị di chuyển hay xóa

#### Scenario: Quét kèm cách ly
- **WHEN** chạy `vietshield scan --action quarantine E:\Tải về`
- **THEN** file "Độc hại" được cách ly và hiện trong `vietshield quarantine list`

### Requirement: Lệnh che và khôi phục
CLI SHALL có lệnh `vietshield redact [FILE|-]` đọc văn bản từ file hoặc từ đầu vào chuẩn và ghi bản đã che ra đầu ra chuẩn hoặc ra file (`-o`). Tùy chọn `--map <file>` SHALL ghi bảng nhãn ra file để dùng với `vietshield restore [FILE|-] --map <file>`, lệnh thay nhãn về giá trị thật. Tùy chọn `--types` SHALL giới hạn các loại cần che.

#### Scenario: Che qua đường ống
- **WHEN** chạy `type hop-dong.txt | vietshield redact -` với file có một số CCCD
- **THEN** đầu ra chuẩn là nội dung file với `[CCCD_1]` thay cho số CCCD

#### Scenario: Che rồi khôi phục
- **GIVEN** mỗi giá trị nhạy cảm trong `a.txt` chỉ có một cách viết
- **WHEN** chạy `vietshield redact a.txt -o b.txt --map m.json` rồi `vietshield restore b.txt --map m.json`
- **THEN** đầu ra của lệnh thứ hai giống hệt `a.txt` từng byte

#### Scenario: Không ghi bảng nhãn khi không yêu cầu
- **WHEN** chạy `vietshield redact a.txt` không có `--map`
- **THEN** không file nào chứa giá trị gốc được tạo ra

#### Scenario: Giới hạn loại
- **WHEN** chạy `vietshield redact --types CCCD,THE a.txt` trên file có số CCCD và email
- **THEN** số CCCD bị che, email giữ nguyên

### Requirement: Lệnh quản lý cách ly, cập nhật và trạng thái
CLI SHALL có `vietshield quarantine list|restore <id>|delete <id>`, `vietshield update [--from <file.fsdata>]` và `vietshield status` (trạng thái bảo vệ, phiên bản dữ liệu, số mục cách ly). Các lệnh đổi dữ liệu (`restore`, `delete`) MUST đòi `--yes` khi không chạy trong terminal tương tác.

#### Scenario: Xem trạng thái
- **WHEN** chạy `vietshield status`
- **THEN** đầu ra có phiên bản VietShield, phiên bản và tuổi dữ liệu nhận diện, và số mục đang cách ly

#### Scenario: Xóa trong script
- **WHEN** một script chạy `vietshield quarantine delete 3` không có `--yes`
- **THEN** lệnh không xóa gì, in hướng dẫn thêm `--yes`, và mã thoát là `2`

### Requirement: Đầu ra cho máy đọc
Mọi lệnh SHALL có tùy chọn `--json` ghi kết quả ra đầu ra chuẩn theo dạng JSON Lines (mỗi dòng một đối tượng JSON), mã hóa UTF-8. Khi có `--json`, thông điệp cho người đọc MUST đi ra đầu ra lỗi chuẩn. Đầu ra JSON của `redact` MUST NOT chứa giá trị gốc của thông tin nhạy cảm, trừ file `--map`.

#### Scenario: Phân tích kết quả quét
- **WHEN** chạy `vietshield scan --json E:\Tải về`
- **THEN** mỗi dòng đầu ra chuẩn là một đối tượng JSON hợp lệ, và dòng cuối là tổng kết có số file và số phát hiện

#### Scenario: JSON của lệnh che
- **WHEN** chạy `vietshield redact --json a.txt` trên file có một số thẻ
- **THEN** đầu ra có loại `THE`, vị trí và nhãn, nhưng không có số thẻ

### Requirement: Mã thoát ổn định
CLI SHALL trả mã thoát `0` khi chạy xong và không tìm thấy gì, `1` khi tìm thấy mối nguy (lệnh `scan`) hoặc thông tin nhạy cảm (lệnh `redact`), và `2` khi có lỗi (sai tham số, không đọc được đầu vào, dữ liệu nhận diện hỏng). Thông báo lỗi MUST đi ra đầu ra lỗi chuẩn và chỉ rõ nguyên nhân.

#### Scenario: Dùng trong CI
- **WHEN** một bước CI chạy `vietshield redact --json bao-cao.md` trên file không có thông tin nhạy cảm
- **THEN** mã thoát là `0`

#### Scenario: File không tồn tại
- **WHEN** chạy `vietshield scan E:\khong-co`
- **THEN** mã thoát là `2` và đầu ra lỗi chuẩn ghi đường dẫn không tồn tại

### Requirement: Thông tin phiên bản và giấy phép
CLI SHALL có `vietshield --version` (phiên bản VietShield và phiên bản dữ liệu nhận diện), `vietshield --help` cho từng lệnh bằng ngôn ngữ giao diện đang chọn, và `vietshield --licenses` in giấy phép của mọi thành phần bên thứ ba.

#### Scenario: Xem phiên bản
- **WHEN** chạy `vietshield --version`
- **THEN** đầu ra có tên "VietShield" và số phiên bản theo SemVer

### Requirement: Dùng chung dữ liệu với ứng dụng desktop
CLI SHALL dùng cùng thư mục dữ liệu, cùng dữ liệu nhận diện, cùng kho cách ly và cùng danh sách loại trừ với ứng dụng desktop. CLI MUST chạy được khi ứng dụng desktop đang chạy mà không làm hỏng dữ liệu chung.

#### Scenario: Cách ly bằng CLI, khôi phục bằng ứng dụng
- **GIVEN** một file được cách ly bằng `vietshield scan --action quarantine`
- **WHEN** người dùng mở màn hình Cách ly của ứng dụng desktop
- **THEN** mục đó có trong danh sách và khôi phục được
