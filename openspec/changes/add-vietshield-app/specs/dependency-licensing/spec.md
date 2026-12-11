# Spec Delta

## Purpose

Bảo đảm mọi thư viện, phông, dữ liệu nhận diện và bộ luật đi kèm ứng dụng có license cho phép dùng và phân phối thương mại mà không buộc công bố mã nguồn của ứng dụng, đồng thời ghi công đầy đủ; và bảo đảm kho mã không chứa mã độc thật.

## ADDED Requirements

### Requirement: Chỉ dùng license cho phép dùng thương mại
Mọi thành phần bên thứ ba đi kèm bản phát hành (thư viện, phông, dữ liệu) SHALL có license nằm trong danh sách cho phép: MIT, BSD-2-Clause, BSD-3-Clause, Apache-2.0, ISC, Zlib, BSL-1.0, Unicode-3.0, OFL-1.1, CC0-1.0, MPL-2.0 (chỉ khi dùng nguyên vẹn, không sửa file). Thành phần GPL, AGPL, LGPL liên kết tĩnh, SSPL, hay license cấm dùng thương mại MUST không được đưa vào.

#### Scenario: Thư viện GPL
- **WHEN** một thay đổi thêm thư viện có license GPL-2.0 (ví dụ một crate bọc `libclamav`) vào phụ thuộc
- **THEN** bước kiểm tra license của CI thất bại và chỉ rõ tên thư viện cùng license của nó

#### Scenario: Thư viện cho phép
- **WHEN** một thay đổi thêm thư viện có license BSD-3-Clause
- **THEN** bước kiểm tra license của CI thành công

### Requirement: Kiểm tra cả phụ thuộc gián tiếp
Việc kiểm tra license SHALL áp dụng cho toàn bộ cây phụ thuộc, gồm phụ thuộc gián tiếp, thư viện native dựng kèm, và tài nguyên tải về lúc dựng. Thành phần không xác định được license MUST bị coi là không được phép.

#### Scenario: Phụ thuộc gián tiếp vi phạm
- **GIVEN** thư viện A (MIT) phụ thuộc vào thư viện B (GPL-3.0)
- **WHEN** thêm A vào dự án
- **THEN** CI thất bại và chỉ ra chuỗi phụ thuộc A → B

#### Scenario: Không rõ license
- **WHEN** một phụ thuộc không khai báo license
- **THEN** CI thất bại cho tới khi license được xác minh và ghi vào danh sách ngoại lệ đã duyệt

### Requirement: Dữ liệu nhận diện cũng phải có license cho phép
Mỗi nguồn dữ liệu nhận diện (danh sách mã băm, bộ luật YARA, danh sách đích LLM, mẫu khóa bí mật) SHALL được khai trong một file cấu hình của kho mã, kèm địa chỉ nguồn, license và phiên bản hoặc ngày lấy. Nguồn có license không cho phân phối lại, hoặc không rõ license, MUST không được đưa vào gói dữ liệu. Từng luật YARA MUST giữ thông tin tác giả và license trong siêu dữ liệu của luật.

#### Scenario: Bộ luật không rõ license
- **WHEN** một thay đổi thêm một bộ luật YARA mà không khai license
- **THEN** bước kiểm tra license của CI thất bại và nêu tên bộ luật

#### Scenario: Bộ luật có license ngoài danh sách
- **WHEN** một thay đổi thêm bộ luật dùng license ngoài danh sách cho phép mà chưa có ngoại lệ đã duyệt
- **THEN** CI thất bại cho tới khi ngoại lệ được ghi đủ lý do, người duyệt và ngày duyệt

### Requirement: Ngoại lệ phải được duyệt
Ngoại lệ (ví dụ thành phần có license kép, hoặc license thương mại đã mua) SHALL được ghi trong một file cấu hình nằm trong kho mã, kèm lý do, người duyệt và ngày duyệt. Ngoại lệ thiếu một trong các thông tin đó MUST làm CI thất bại.

#### Scenario: Ngoại lệ thiếu người duyệt
- **WHEN** file ngoại lệ có một mục không ghi người duyệt
- **THEN** bước kiểm tra license của CI thất bại

### Requirement: Ghi công và thông báo license
Bản phát hành SHALL kèm file `THIRD_PARTY_NOTICES` liệt kê từng thành phần, phiên bản, license và toàn văn license hoặc thông báo bản quyền theo yêu cầu, gồm cả các nguồn dữ liệu nhận diện. Ứng dụng MUST có mục "Giới thiệu → Giấy phép bên thứ ba" hiện nội dung đó, và CLI MUST có `vietshield --licenses`.

#### Scenario: Xem giấy phép trong ứng dụng
- **WHEN** người dùng mở Giới thiệu → Giấy phép bên thứ ba
- **THEN** danh sách hiện đủ các thành phần có trong bản phát hành, kèm license

#### Scenario: Danh sách khớp bản phát hành
- **WHEN** CI dựng bản phát hành
- **THEN** `THIRD_PARTY_NOTICES` được tạo tự động từ cây phụ thuộc thực tế và không thiếu thành phần nào

### Requirement: Danh mục thành phần phần mềm
Mỗi bản phát hành SHALL kèm một SBOM dạng CycloneDX hoặc SPDX, liệt kê mọi thành phần cùng phiên bản và license.

#### Scenario: Có SBOM
- **WHEN** xem tài sản của một bản phát hành
- **THEN** có file SBOM khớp với phiên bản đó

### Requirement: Không dùng tài sản của sản phẩm khác
Mã nguồn, biểu tượng, hình ảnh, tên gọi, văn bản giao diện và tên nhận diện mối nguy SHALL do dự án tự tạo hoặc lấy từ nguồn có license cho phép. Ứng dụng MUST không dùng tên, logo, tài sản thiết kế hay cơ sở dữ liệu nhận diện của các sản phẩm bảo mật thương mại.

#### Scenario: Rà soát tài sản trước phát hành
- **WHEN** rà soát các file biểu tượng, hình ảnh và dữ liệu trong bản phát hành
- **THEN** mỗi file đều ghi được nguồn gốc là do dự án tạo hoặc có license cho phép

### Requirement: Kho mã không chứa mã độc thật
Kho mã, dữ liệu kiểm thử và tài sản của CI MUST NOT chứa mẫu mã độc thật. Việc kiểm thử phát hiện SHALL chỉ dùng file thử chuẩn EICAR và file lành tính tự tạo khớp với luật thử. Chuỗi EICAR MUST NOT được lưu liền mạch trong một file của kho mã; test ghép chuỗi đó lúc chạy. Dữ liệu thử cho bộ nhận diện thông tin nhạy cảm MUST là giá trị giả, không của người thật.

#### Scenario: Trình diệt virus quét kho mã
- **WHEN** trình diệt virus của hệ điều hành quét toàn bộ kho mã sau khi lấy về
- **THEN** không file nào bị phát hiện

#### Scenario: Dữ liệu thử là giả
- **WHEN** rà soát dữ liệu thử của bộ nhận diện
- **THEN** mọi số CCCD, số thẻ, số tài khoản, mật khẩu và khóa API đều là giá trị tạo ra cho test
