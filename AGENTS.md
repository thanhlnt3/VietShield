# AGENTS.md

Nguồn yêu cầu duy nhất của dự án là OpenSpec trong `openspec/`.

- Đọc `openspec/changes/add-vietshield-app/proposal.md`, `design.md`, rồi từng file `specs/*/spec.md`.
- Mỗi `### Requirement` là yêu cầu bắt buộc (SHALL/MUST); mỗi `#### Scenario` là một tiêu chí chấp nhận và cần có test tương ứng.
- Làm theo thứ tự trong `tasks.md`, đánh dấu `- [x]` khi task đã được xác minh, kèm một dòng "Đã xác minh: ...". Task làm dở thì để `- [ ]` và ghi "Trạng thái: ...".
- Chỗ nào spec chưa rõ thì ghi câu hỏi vào `QUESTIONS.md`, không tự đoán.

## Nơi lưu mã nguồn và bản dựng

- Kho mã nằm ở `E:\F-Eco\VietShield` (ổ E, nhãn Enterprise). Bản dựng nằm ở `target/`, bản phát hành ở `dist/<phiên bản>/`, cả hai trong kho mã.
- Không đặt `CARGO_TARGET_DIR`, thư mục tạm của test hay đầu ra đóng gói sang ổ C. Chạy `scripts/check-drive.ps1` để kiểm tra.
- Muốn bộ đệm tải về của cargo cũng nằm trên ổ E thì nạp `. scripts/dev-env.ps1` trước khi dựng.

## Giấy phép

- Chỉ dùng thư viện có giấy phép trong danh sách của `specs/dependency-licensing/spec.md` (kiểm tra bằng `cargo deny check licenses`).
- Không dùng ClamAV, libclamav hay bất kỳ thành phần GPL/AGPL nào. Không dùng phông mặc định của egui.
- Dữ liệu mối nguy (mã băm, luật YARA) cũng phải có giấy phép cho phép phân phối lại; ghi nguồn trong `third_party/native.toml`.

## An toàn khi phát triển

- Không đưa mã độc thật vào kho mã, vào test hay vào CI. Test phát hiện chỉ dùng file thử EICAR, và chuỗi EICAR được ghép lúc chạy (`vietshield_engine::eicar_test_content`), không nằm nguyên vẹn trong file nào của kho mã.
- Không đưa bí mật thật (mật khẩu, khóa API, số thẻ, số căn cước của người thật) vào test. Dữ liệu thử được ghép lúc chạy hoặc dùng giá trị công khai dành cho kiểm thử.
- VietShield không tắt, không gỡ và không giả làm Microsoft Defender; không cài driver nhân; không chặn bắt TLS.
- Văn bản người dùng dán vào, bảng nhãn và kết quả quét không được ghi log và không rời khỏi máy (`specs/data-privacy/spec.md`).

## Tên và hình ảnh

- Không dùng tên, logo, biểu tượng hay văn bản giao diện của sản phẩm bảo mật thương mại nào.
- Giao diện theo F-Launcher: màu nhấn `#0f6b5c`, phông hệ thống, thẻ trắng viền mảnh (`src/theme.rs`).

## Lệnh thường dùng

```powershell
cargo build --workspace
cargo test --workspace
cargo run                      # ứng dụng desktop
cargo run -p vietshield-cli -- status
openspec validate add-vietshield-app --strict
```
