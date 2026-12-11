# Spec Delta

## Purpose

Đưa việc che thông tin tới đúng những lúc nội dung sắp rời máy để tới một LLM: khi dán vào ứng dụng trò chuyện, khi tải file lên, và khi công cụ lập trình gọi API.

## ADDED Requirements

### Requirement: Cửa sổ Làm sạch
Ứng dụng SHALL có màn hình Làm sạch gồm: ô dán văn bản gốc, vùng xem trước văn bản đã che, danh sách phát hiện, nút "Sao chép bản đã che", và ô dán câu trả lời để khôi phục. Việc che MUST chạy ngay khi người dùng dán hoặc gõ, không cần bấm nút. Màn hình này MUST dùng được khi không có mạng. Màn hình SHALL có nút mở một file văn bản UTF-8 (tối đa 5 MB) vào ô văn bản gốc; file gốc MUST không bị sửa, và file không phải văn bản UTF-8 MUST bị từ chối kèm lý do.

#### Scenario: Dán, che, sao chép
- **WHEN** người dùng dán một đoạn có số CCCD vào ô văn bản gốc rồi bấm "Sao chép bản đã che"
- **THEN** clipboard chứa văn bản với `[CCCD_1]` thay cho số CCCD

#### Scenario: Khôi phục câu trả lời
- **GIVEN** phiên vừa che một đoạn có `[TAI_KHOAN_1]`
- **WHEN** người dùng dán câu trả lời của LLM có `[TAI_KHOAN_1]` vào ô khôi phục
- **THEN** ứng dụng hiện câu trả lời với số tài khoản thật và có nút sao chép

#### Scenario: Mở file văn bản
- **WHEN** người dùng bấm "Mở file văn bản..." và chọn `thu.txt`, hoặc mở ứng dụng bằng `vietshield-app --sanitize thu.txt`
- **THEN** nội dung file hiện ở ô văn bản gốc, bản đã che hiện ở bên cạnh, và `thu.txt` không đổi

#### Scenario: File không phải văn bản
- **WHEN** người dùng chọn một file nhị phân
- **THEN** ứng dụng báo file không phải văn bản UTF-8 và giữ nguyên nội dung đang có

### Requirement: Phím tắt che clipboard
Ứng dụng SHALL có một phím tắt toàn cục (người dùng đổi được) để thay văn bản trong clipboard bằng bản đã che. Sau khi thay, ứng dụng MUST thông báo số thông tin đã che theo loại. Nếu clipboard không có văn bản hoặc không có gì để che, clipboard MUST được giữ nguyên.

#### Scenario: Che clipboard
- **GIVEN** clipboard có đoạn văn chứa một mật khẩu và một số thẻ
- **WHEN** người dùng nhấn phím tắt
- **THEN** clipboard chứa bản đã che và thông báo ghi "Đã che 1 mật khẩu, 1 số thẻ"

#### Scenario: Clipboard là ảnh
- **WHEN** người dùng nhấn phím tắt khi clipboard đang chứa ảnh
- **THEN** clipboard không đổi và thông báo ghi "Clipboard không có văn bản"

### Requirement: Canh clipboard khi chuyển sang ứng dụng LLM
Khi tính năng canh clipboard đang bật, ứng dụng SHALL kiểm tra văn bản vừa được sao chép. Khi clipboard có thông tin nhạy cảm độ tin cậy cao và cửa sổ người dùng chuyển tới là một đích LLM, ứng dụng MUST hiện thông báo nêu loại và số lượng, kèm nút "Che rồi dán". Tính năng này MUST tắt được, và MUST NOT ghi nội dung clipboard ra đĩa.

#### Scenario: Sắp dán số tài khoản vào ứng dụng LLM
- **GIVEN** canh clipboard đang bật và người dùng vừa sao chép một đoạn có số tài khoản
- **WHEN** người dùng chuyển sang cửa sổ một ứng dụng LLM
- **THEN** VietShield hiện thông báo "Clipboard có 1 số tài khoản" với nút "Che rồi dán"

#### Scenario: Chuyển sang ứng dụng không phải LLM
- **GIVEN** clipboard có một số tài khoản
- **WHEN** người dùng chuyển sang cửa sổ ứng dụng ngân hàng hoặc trình soạn thảo
- **THEN** VietShield không hiện thông báo và không đổi clipboard

#### Scenario: Bấm "Che rồi dán"
- **WHEN** người dùng bấm "Che rồi dán" trên thông báo
- **THEN** clipboard được thay bằng bản đã che, và bảng nhãn nằm trong phiên hiện tại để khôi phục sau

### Requirement: Chế độ nghiêm ngặt
Người dùng SHALL bật được chế độ nghiêm ngặt. Ở chế độ này, khi cửa sổ đích LLM được chọn và clipboard có thông tin nhạy cảm, ứng dụng MUST tự thay clipboard bằng bản đã che mà không hỏi, và MUST trả lại văn bản gốc vào clipboard khi người dùng rời cửa sổ đó. Chế độ này MUST mặc định tắt.

#### Scenario: Tự che khi vào cửa sổ LLM
- **GIVEN** chế độ nghiêm ngặt đang bật và clipboard có một số CCCD
- **WHEN** người dùng chuyển sang cửa sổ đích LLM và dán
- **THEN** nội dung được dán là bản đã che

#### Scenario: Trả lại bản gốc
- **GIVEN** VietShield vừa thay clipboard bằng bản đã che ở cửa sổ đích LLM
- **WHEN** người dùng chuyển sang một ứng dụng khác và dán
- **THEN** nội dung được dán là văn bản gốc

### Requirement: Danh sách đích LLM
Ứng dụng SHALL nhận ra đích LLM bằng tên tiến trình và tiêu đề cửa sổ, theo một danh sách đi kèm dữ liệu nhận diện (cập nhật được, xem `threat-updates`). Người dùng MUST thêm, bớt và tắt được từng đích. Ứng dụng SHALL ghi rõ rằng việc nhận ra trang web trong trình duyệt dựa trên tiêu đề cửa sổ và có thể sai.

#### Scenario: Thêm đích riêng
- **WHEN** người dùng thêm một đích với tiêu đề cửa sổ chứa "Trợ lý nội bộ"
- **THEN** cửa sổ có tiêu đề đó được coi là đích LLM

#### Scenario: Tắt một đích
- **GIVEN** người dùng tắt một đích trong danh sách
- **WHEN** người dùng chuyển sang cửa sổ của đích đó với clipboard có số thẻ
- **THEN** VietShield không hiện thông báo

### Requirement: Làm sạch file
Ứng dụng SHALL tạo được bản sao đã che của file văn bản thuần (`.txt`, `.md`, `.csv`, `.json`, `.log`, file mã nguồn) và file `.docx`. Bản sao MUST được lưu cạnh file gốc với tên có hậu tố `.da-che`, và file gốc MUST không bị sửa. File `.docx` đã che MUST vẫn mở được bằng trình soạn thảo văn bản và giữ định dạng. Loại file không hỗ trợ MUST bị từ chối kèm lý do.

#### Scenario: Làm sạch file CSV
- **WHEN** người dùng kéo `khach-hang.csv` vào màn hình Làm sạch file
- **THEN** VietShield tạo `khach-hang.da-che.csv` cùng số dòng, số cột, với các số điện thoại và email đã thành nhãn; file gốc không đổi

#### Scenario: File DOCX
- **WHEN** làm sạch một file `.docx` có số CCCD trong một bảng
- **THEN** file kết quả mở được bằng trình soạn thảo, bảng giữ nguyên, số CCCD thành `[CCCD_1]`

#### Scenario: Loại file không hỗ trợ
- **WHEN** người dùng kéo một file ảnh `.png` vào màn hình Làm sạch file
- **THEN** ứng dụng báo "Chưa hỗ trợ che thông tin trong ảnh" và không tạo file nào

### Requirement: Cổng API cục bộ
Ứng dụng SHALL có một cổng API cục bộ, mặc định tắt. Khi bật, cổng MUST chỉ lắng nghe trên địa chỉ loopback, nhận yêu cầu theo dạng OpenAI Chat Completions và Anthropic Messages, che nội dung tin nhắn trước khi chuyển tiếp tới máy chủ thật qua HTTPS, và khôi phục nhãn trong phản hồi trước khi trả cho ứng dụng gọi. Phản hồi truyền theo luồng MUST được khôi phục đúng kể cả khi một nhãn bị chia qua hai mảnh.

#### Scenario: Yêu cầu qua cổng
- **GIVEN** cổng đang bật và một công cụ lập trình trỏ địa chỉ API về cổng
- **WHEN** công cụ gửi tin nhắn có một khóa API và một mật khẩu
- **THEN** máy chủ thật nhận tin nhắn với `[KHOA_API_1]` và `[MAT_KHAU_1]`, và công cụ nhận câu trả lời với giá trị thật

#### Scenario: Nhãn bị chia khi truyền theo luồng
- **GIVEN** máy chủ thật trả về `[CCC` ở mảnh thứ nhất và `D_1]` ở mảnh thứ hai
- **WHEN** cổng chuyển phản hồi cho ứng dụng gọi
- **THEN** ứng dụng gọi nhận đúng giá trị thật, không nhận mảnh nhãn dở dang

#### Scenario: Kết nối từ máy khác
- **WHEN** một máy khác trong mạng thử kết nối tới cổng
- **THEN** kết nối không thành, vì cổng không lắng nghe trên địa chỉ mạng

### Requirement: Cổng API không giữ khóa của người dùng
Cổng API cục bộ SHALL chuyển tiếp header xác thực của ứng dụng gọi tới máy chủ thật, và MUST NOT lưu, ghi nhật ký hay hiển thị giá trị của header đó. Cổng MUST kiểm chứng thư TLS của máy chủ thật, và MUST chỉ chuyển tiếp tới các máy chủ người dùng đã cấu hình.

#### Scenario: Nhật ký của cổng
- **WHEN** bộ kiểm thử gửi một yêu cầu có header xác thực qua cổng rồi quét toàn bộ nhật ký và thư mục dữ liệu
- **THEN** không tìm thấy giá trị của header đó ở đâu

#### Scenario: Máy chủ không được cấu hình
- **WHEN** một yêu cầu đòi chuyển tiếp tới máy chủ không nằm trong danh sách đã cấu hình
- **THEN** cổng từ chối và không mở kết nối ra ngoài

### Requirement: Không chặn bắt kết nối mã hóa
Ứng dụng MUST NOT cài chứng thư gốc vào kho tin cậy của hệ điều hành hay trình duyệt, MUST NOT đặt mình làm proxy hệ thống, và MUST NOT giải mã kết nối TLS của ứng dụng khác.

#### Scenario: Kiểm tra sau khi cài
- **WHEN** so sánh kho chứng thư gốc và cấu hình proxy của hệ thống trước và sau khi cài, bật mọi tính năng của VietShield
- **THEN** không có chứng thư gốc nào được thêm và cấu hình proxy không đổi
