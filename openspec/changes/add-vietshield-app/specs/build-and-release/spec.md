# Spec Delta

## Purpose

Quy định nơi đặt mã nguồn, bản dựng và bản phát hành của VietShield (ổ đĩa E, để ổ hệ thống C không bị đầy), bố cục của một bản phát hành, và các bước bắt buộc trước khi phát hành.

## ADDED Requirements

### Requirement: Mã nguồn, bản dựng và bản phát hành nằm trên ổ E
Trên máy phát triển, kho mã VietShield SHALL nằm ở `E:\F-Eco\VietShield`. Thư mục bản dựng (`target/`) và thư mục bản phát hành (`dist/`) SHALL nằm trong kho mã, nên cùng ổ đĩa với nó. Cấu hình dựng trong kho mã MUST ghi rõ thư mục bản dựng, để không phụ thuộc cấu hình riêng của từng máy. Ổ đĩa được phép MUST đổi được bằng biến môi trường `VIETSHIELD_BUILD_DRIVE` (mặc định `E`), để CI và máy khác vẫn dựng được.

#### Scenario: Dựng trên máy phát triển
- **WHEN** chạy `cargo build` trong `E:\F-Eco\VietShield`
- **THEN** mọi file sinh ra nằm dưới `E:\F-Eco\VietShield\target`

#### Scenario: Tạo bản phát hành
- **WHEN** chạy `scripts\release.ps1`
- **THEN** các file phát hành nằm dưới `E:\F-Eco\VietShield\dist\<phiên bản>\`

### Requirement: Từ chối dựng phát hành lên ổ hệ thống
Kho mã SHALL có script kiểm tra vị trí (`scripts/check-drive.ps1`), chạy trước mọi lần dựng phát hành. Script MUST dừng với thông báo rõ ràng khi kho mã, thư mục bản dựng (kể cả khi bị `CARGO_TARGET_DIR` trỏ đi nơi khác) hoặc thư mục `dist` không nằm trên ổ đĩa được phép. Script MUST báo dung lượng còn trống của ổ đĩa đó và cảnh báo khi dưới 10 GB.

#### Scenario: `CARGO_TARGET_DIR` trỏ về ổ C
- **GIVEN** biến môi trường `CARGO_TARGET_DIR` đặt là `C:\build`
- **WHEN** chạy `scripts\release.ps1`
- **THEN** script dừng trước khi dựng, với thông báo "thư mục bản dựng phải nằm trên ổ E"

#### Scenario: Kho mã bị sao chép sang ổ C
- **WHEN** chạy `scripts\check-drive.ps1` trong một bản sao kho mã đặt ở ổ C, không đặt `VIETSHIELD_BUILD_DRIVE`
- **THEN** script thoát với mã khác 0 và nêu đường dẫn sai

#### Scenario: Ổ đĩa sắp đầy
- **GIVEN** ổ E còn trống 6 GB
- **WHEN** chạy `scripts\check-drive.ps1`
- **THEN** script cảnh báo dung lượng thấp và gợi ý `cargo clean`

### Requirement: Chuyển bộ nhớ đệm phụ thuộc sang ổ E là tùy chọn
Kho mã SHALL có script (`scripts/dev-env.ps1`) đặt bộ nhớ đệm tải về của cargo (`CARGO_HOME`) và thư mục tạm của tiến trình dựng sang ổ đĩa được phép cho phiên terminal hiện tại. Script MUST NOT sửa biến môi trường của hệ thống hay của người dùng một cách lâu dài, và MUST NOT di chuyển hay xóa bộ nhớ đệm đang có.

#### Scenario: Dùng bộ nhớ đệm trên ổ E
- **WHEN** chạy `. scripts\dev-env.ps1` rồi `cargo build` trong cùng phiên terminal
- **THEN** các gói phụ thuộc được tải về dưới `E:\F-Eco\.cache`, không phải dưới thư mục người dùng ở ổ C

#### Scenario: Không chạy script
- **WHEN** chạy `cargo build` mà không chạy `scripts\dev-env.ps1`
- **THEN** việc dựng vẫn thành công, dùng bộ nhớ đệm mặc định của cargo

### Requirement: Bố cục một bản phát hành
Mỗi bản phát hành SHALL nằm trong `dist/<phiên bản>/` và gồm: thư mục gói `windows-x64/` (có `vietshield-app.exe`, `vietshield.exe`, dữ liệu nhận diện nền và `licenses/`), file nén `vietshield-<phiên bản>-windows-x64.zip` của thư mục đó, `SHA256SUMS.txt`, `THIRD_PARTY_NOTICES`, SBOM, và bản sao `f-app.toml`. Mã băm trong `SHA256SUMS.txt` MUST khớp với các file phát hành.

#### Scenario: Kiểm mã băm
- **WHEN** tính SHA-256 của file nén trong `dist/<phiên bản>/`
- **THEN** giá trị trùng với dòng tương ứng trong `SHA256SUMS.txt`

#### Scenario: Gói chạy được trên máy sạch
- **WHEN** giải nén file nén sang một máy Windows chưa cài công cụ phát triển và chạy `vietshield-app.exe`
- **THEN** ứng dụng mở được

### Requirement: Dựng lặp lại được và phiên bản thống nhất
Bản phát hành SHALL được dựng với `--locked` từ một commit đã gắn thẻ, ở chế độ release. Số phiên bản SemVer trong `Cargo.toml`, trong `f-app.toml`, trong đầu ra của `vietshield --version` và trong tên thư mục `dist/<phiên bản>/` MUST trùng nhau. Script phát hành MUST dừng khi cây làm việc còn thay đổi chưa commit, trừ khi được chạy với tùy chọn dựng thử.

#### Scenario: Phiên bản lệch nhau
- **GIVEN** `Cargo.toml` ghi 1.1.0 còn `f-app.toml` ghi 1.0.0
- **WHEN** chạy `scripts\release.ps1`
- **THEN** script dừng và nêu hai giá trị lệch nhau

#### Scenario: Dựng thử khi còn thay đổi chưa commit
- **GIVEN** cây làm việc có file đã sửa chưa commit
- **WHEN** chạy `scripts\release.ps1 -DryRun`
- **THEN** script dựng vào `dist/<phiên bản>-dev/` và ghi rõ đây không phải bản phát hành

### Requirement: Ký mã trước khi nộp vào F-Store
Các tệp chạy trong bản phát hành chính thức SHALL được ký Authenticode trước khi nộp vào F-Store. Khóa ký, mật khẩu của khóa và token của `f-dev` MUST NOT nằm trong kho mã, trong nhật ký dựng hay trong thư mục `dist`. Bản chưa ký MUST được đặt tên có hậu tố `-unsigned`.

#### Scenario: Bản chưa ký
- **WHEN** chạy `scripts\release.ps1` trên máy không có chứng thư ký
- **THEN** file nén có tên `vietshield-<phiên bản>-windows-x64-unsigned.zip` và script ghi rõ bản này chưa nộp được vào F-Store

#### Scenario: Không có bí mật trong kho mã
- **WHEN** công cụ quét bí mật quét kho mã và thư mục `dist`
- **THEN** không có khóa ký, mật khẩu hay token nào

### Requirement: CI dựng và kiểm thử mỗi thay đổi
Mỗi lần đẩy mã và mỗi pull request, CI SHALL chạy trên Windows x64: kiểm tra license, `cargo build --workspace --locked`, `cargo test --workspace`, và `openspec validate` cho các thay đổi đang mở. Thay đổi làm một bước thất bại MUST không được gộp.

#### Scenario: Test thất bại
- **WHEN** một pull request làm một test của bộ nhận diện thất bại
- **THEN** CI báo thất bại và chỉ ra test đó

#### Scenario: Spec sai cấu trúc
- **WHEN** một pull request sửa một file spec làm mất mục `#### Scenario` của một requirement
- **THEN** bước `openspec validate` của CI thất bại
