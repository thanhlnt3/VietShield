# Spec Delta

## Purpose

Giữ dữ liệu nhận diện (danh sách mã băm, luật YARA, danh sách đích LLM, mẫu khóa bí mật) luôn mới, mà kênh cập nhật không trở thành đường đưa mã độc vào máy.

## ADDED Requirements

### Requirement: Dữ liệu cập nhật phải có chữ ký hợp lệ
Ứng dụng SHALL chỉ dùng dữ liệu nhận diện đã kiểm được chữ ký theo chuẩn TUF, với khóa gốc đi kèm bản cài. Dữ liệu sai chữ ký, hết hạn, hoặc có phiên bản thấp hơn bản đang dùng (quay lui) MUST bị từ chối.

#### Scenario: Gói bị sửa
- **GIVEN** một gói cập nhật bị đổi một byte sau khi ký
- **WHEN** VietShield tải gói đó
- **THEN** gói bị từ chối, dữ liệu đang dùng không đổi, và lịch sử ghi "cập nhật thất bại: sai chữ ký"

#### Scenario: Tấn công quay lui
- **GIVEN** VietShield đang dùng dữ liệu phiên bản 120
- **WHEN** máy chủ trả về siêu dữ liệu hợp lệ của phiên bản 100
- **THEN** VietShield từ chối và giữ phiên bản 120

#### Scenario: Siêu dữ liệu hết hạn
- **WHEN** máy chủ trả về siêu dữ liệu đã quá hạn hiệu lực
- **THEN** VietShield từ chối và báo "máy chủ cập nhật trả dữ liệu đã hết hạn"

### Requirement: Cập nhật tự động và thủ công
Ứng dụng SHALL kiểm tra dữ liệu mới theo chu kỳ (mặc định mỗi 4 giờ khi có mạng) và cho người dùng bấm "Cập nhật ngay". Người dùng MUST tắt được cập nhật tự động. Việc cập nhật MUST chạy nền và không chặn giao diện hay lượt quét đang chạy.

#### Scenario: Cập nhật ngay
- **WHEN** người dùng bấm "Cập nhật ngay" và có bản mới
- **THEN** dữ liệu mới được tải, kiểm và áp dụng; màn hình hiện phiên bản và thời điểm mới

#### Scenario: Đã là bản mới nhất
- **WHEN** người dùng bấm "Cập nhật ngay" và không có bản mới
- **THEN** ứng dụng hiện "Dữ liệu nhận diện đã là bản mới nhất"

#### Scenario: Cập nhật khi đang quét
- **GIVEN** một lượt quét toàn bộ đang chạy
- **WHEN** dữ liệu mới được áp dụng
- **THEN** lượt quét chạy tiếp tới hết bằng dữ liệu cũ, và lượt quét sau dùng dữ liệu mới

### Requirement: Dùng được khi offline
Bản cài SHALL kèm một bộ dữ liệu nhận diện nền, để VietShield quét được ngay cả khi chưa từng có mạng. Ứng dụng SHALL cho nhập một gói cập nhật từ file (`.fsdata`) cho máy không có mạng, và MUST kiểm chữ ký gói đó như khi tải qua mạng.

#### Scenario: Máy chưa từng có mạng
- **GIVEN** VietShield vừa cài trên máy không có mạng
- **WHEN** người dùng chạy Quét nhanh
- **THEN** lượt quét chạy bằng dữ liệu nền và nhận diện được file thử EICAR

#### Scenario: Nhập gói từ USB
- **WHEN** người dùng chọn "Nhập gói cập nhật" và chỉ tới một file `.fsdata` hợp lệ
- **THEN** dữ liệu được cập nhật và màn hình hiện phiên bản mới

#### Scenario: Gói nhập bị hỏng
- **WHEN** người dùng nhập một file `.fsdata` sai chữ ký
- **THEN** gói bị từ chối và dữ liệu đang dùng không đổi

### Requirement: Cập nhật là nguyên tử
Ứng dụng SHALL áp dụng dữ liệu mới theo kiểu thay thế toàn bộ sau khi đã kiểm xong. Cập nhật thất bại hoặc bị ngắt giữa chừng MUST để nguyên dữ liệu đang dùng.

#### Scenario: Mất mạng giữa lúc tải
- **WHEN** mạng bị ngắt khi đang tải dữ liệu mới
- **THEN** VietShield tiếp tục dùng dữ liệu cũ, không có file dữ liệu dở dang nào được nạp, và lần kiểm tra kế tiếp thử lại

### Requirement: Hiện phiên bản và tuổi của dữ liệu
Ứng dụng SHALL hiện phiên bản và thời điểm phát hành của dữ liệu nhận diện đang dùng. Khi dữ liệu cũ hơn 7 ngày, màn hình tổng quan MUST chuyển sang "Cần chú ý" và nêu lý do.

#### Scenario: Dữ liệu cũ
- **GIVEN** dữ liệu nhận diện phát hành cách đây 8 ngày
- **WHEN** người dùng mở VietShield
- **THEN** màn hình tổng quan hiện "Cần chú ý: dữ liệu nhận diện đã 8 ngày chưa cập nhật" kèm nút "Cập nhật ngay"

### Requirement: Gói cập nhật chỉ chứa dữ liệu
Gói cập nhật dữ liệu nhận diện MUST NOT chứa mã thực thi, và ứng dụng MUST NOT chạy hay nạp bất kỳ thành phần nào trong gói như mã. Luật YARA SHALL được nhận ở dạng mã nguồn luật và biên dịch trên máy người dùng. Bản mới của chính ứng dụng đi qua F-Launcher (xem `feco-integration`), không qua kênh này.

#### Scenario: Gói có tệp chạy
- **GIVEN** một gói dữ liệu có chữ ký hợp lệ nhưng chứa thêm một file `.dll`
- **WHEN** VietShield áp dụng gói
- **THEN** file `.dll` bị bỏ qua, không được ghi vào thư mục dữ liệu, và lịch sử ghi cảnh báo

### Requirement: Mạng chỉ dùng cho việc tải dữ liệu
Khi cập nhật, ứng dụng SHALL chỉ tải siêu dữ liệu và file dữ liệu từ máy chủ cập nhật đã cấu hình, qua HTTPS. Yêu cầu cập nhật MUST NOT kèm tên máy, tên người dùng, danh sách file hay kết quả quét.

#### Scenario: Kiểm tra lưu lượng cập nhật
- **WHEN** bộ kiểm thử ghi lại các yêu cầu mạng trong một lần cập nhật
- **THEN** chỉ có yêu cầu GET tới máy chủ cập nhật, không có thân yêu cầu và không có tham số chứa thông tin của máy
