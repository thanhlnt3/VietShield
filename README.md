# VietShield

App con của F-Eco, làm hai việc:

1. **Bảo vệ máy tính** khỏi virus, trojan và các loại mã độc khác.
2. **Lá chắn dữ liệu**: nhận diện và che thông tin nhạy cảm (mật khẩu, tài khoản ngân hàng, số thẻ, căn cước công dân, khóa API...) trong văn bản trước khi bạn gửi cho một LLM, rồi khôi phục giá trị thật trong câu trả lời.

Mọi việc diễn ra trên máy của bạn. VietShield không gửi văn bản, file hay kết quả quét ra ngoài.

Yêu cầu của dự án viết theo OpenSpec trong [openspec/changes/add-vietshield-app](openspec/changes/add-vietshield-app/proposal.md): `proposal.md`, `design.md`, 16 file `specs/*/spec.md` và `tasks.md`.

## Bản 1.0.0 làm được gì

1.0.0 là bản đầu tiên được công bố, chưa phải bản đủ tính năng: phần che thông tin nhạy cảm dùng được, còn phần chống mã độc mới có bộ khung. Kế hoạch các bản sau nằm ở mục "Migration Plan" của `design.md`.

| Tính năng | Trạng thái |
|---|---|
| Nhận diện CCCD, CMND, hộ chiếu, mã số thuế, BHXH, số thẻ, số tài khoản, CVV, OTP, mật khẩu, khóa API, khóa riêng, điện thoại, email, tên người, từ điển riêng; có số kiểm tra và từ khóa ngữ cảnh tiếng Việt | Có |
| Nhận diện địa chỉ nhà | Chưa có |
| Che bằng nhãn `[LOẠI_N]`, che một phần hoặc xóa; khôi phục từ bảng nhãn | Có |
| Màn hình Làm sạch trong ứng dụng desktop | Có |
| Dòng lệnh `vietshield redact`, `restore`, `scan`, `status` | Có |
| Quét file, thư mục theo yêu cầu, tạm dừng và hủy được | Có, chỉ lớp mã băm SHA-256 |
| Dữ liệu mối nguy | **Chỉ có mẫu thử EICAR.** Lượt quét chưa phát hiện được mã độc thật |
| Luật YARA, phân tích tĩnh, AMSI, quét file nén | Chưa có |
| Bảo vệ thời gian thực, cách ly, cập nhật dữ liệu mối nguy | Chưa có |
| Lưu cài đặt, lịch sử, bảng nhãn mã hóa | Chưa có; bảng nhãn chỉ nằm trong bộ nhớ của phiên |
| Canh clipboard, phím tắt, cổng API cục bộ | Chưa có |

VietShield bổ sung cho phần mềm diệt virus của máy, không thay thế nó. Hãy giữ Microsoft Defender bật.

Nhận diện tự động có thể bỏ sót. Hãy đọc lại bản đã che trước khi gửi.

## Dựng và chạy

Cần Rust 1.85 trở lên, Windows 10 (1909) trở lên.

```powershell
cargo build --workspace
cargo test --workspace
cargo run                              # ứng dụng desktop
cargo run -p vietshield-cli -- status     # dòng lệnh
```

Ví dụ dòng lệnh:

```powershell
vietshield redact thu.txt -o thu.masked.txt --map thu.fsmap.json
vietshield restore tra-loi.txt --map thu.fsmap.json -o tra-loi.that.txt
vietshield scan C:\Users\me\Downloads --json
```

Mã thoát: `0` không tìm thấy gì, `1` có mối nguy hoặc có thông tin nhạy cảm, `2` lỗi. File bảng nhãn (`--map`) chứa giá trị thật và chưa được mã hóa, hãy giữ kín và xóa khi xong.

Ứng dụng desktop nhận tham số: `vietshield-app [--screen overview|scan|sanitize] [--theme light|dark] [--sanitize FILE] [ĐƯỜNG_DẪN...]`. Đường dẫn được quét ngay khi mở.

## Mã nguồn và bản dựng nằm trên ổ E

Kho mã đặt ở `E:\F-Eco\VietShield`. Bản dựng nằm ở `target/` và bản phát hành ở `dist/<phiên bản>/`, cả hai trong kho mã, để ổ C không bị đầy.

```powershell
scripts\check-drive.ps1        # kiểm tra kho mã, target và dist đều nằm trên ổ E; báo dung lượng trống
. scripts\dev-env.ps1          # tùy chọn: đưa cả bộ đệm tải về của cargo và thư mục tạm sang E:\F-Eco\.cache
scripts\release.ps1 -DryRun    # dựng thử một bản phát hành vào dist\<phiên bản>-dev\
```

Trên máy khác hoặc trên CI, đổi ổ đĩa được phép bằng biến môi trường `VIETSHIELD_BUILD_DRIVE`.

## Cấu trúc

| Đường dẫn | Nội dung |
|---|---|
| `src/` | Ứng dụng desktop (egui): Tổng quan, Quét, Làm sạch |
| `crates/vietshield-privacy` | Nhận diện, che và khôi phục thông tin nhạy cảm |
| `crates/vietshield-engine` | Bộ máy phát hiện và điều phối lượt quét |
| `crates/vietshield-quarantine` | Kho cách ly (chỗ giữ chỗ) |
| `crates/vietshield-core` | Hằng số và đường dẫn dùng chung |
| `crates/vietshield-cli` | Dòng lệnh `vietshield` |
| `openspec/` | Yêu cầu, thiết kế và danh sách việc |
| `f-app.toml` | Manifest F-Eco |
| `QUESTIONS.md` | Câu hỏi còn mở |

## Giấy phép

MIT hoặc Apache-2.0, tùy bạn chọn. Phông Noto Sans đi kèm theo SIL Open Font License 1.1. Dự án chỉ dùng thư viện có giấy phép thoáng (xem `deny.toml`) và không dùng thành phần GPL/AGPL nào.
