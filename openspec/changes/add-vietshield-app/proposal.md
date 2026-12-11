# Proposal

## Why

Người dùng F-Eco tại Việt Nam cần một app con làm hai việc mà hiện chưa app nào trong hệ sinh thái làm:

- **Bảo vệ máy tính**: phát hiện và cách ly virus, trojan, ransomware và các loại mã độc khác trong file tải về, USB, thư mục làm việc và các mục khởi động cùng máy.
- **Bảo vệ thông tin nhạy cảm trước khi gửi cho LLM**: người dùng ngày càng dán hợp đồng, email, mã nguồn, ảnh chụp màn hình vào ChatGPT, Claude, Gemini… Mật khẩu, khóa API, số tài khoản ngân hàng, số thẻ, căn cước công dân đi theo nội dung đó ra khỏi máy và không lấy lại được. Cần một lớp che thông tin ngay trên máy, trước khi nội dung rời máy.

Ứng dụng có tên **VietShield**, viết lại từ đầu theo phong cách các app con của F-Eco (Rust, native, giao diện đồng bộ F-Launcher, giấy phép MIT hoặc Apache-2.0). VietShield không dùng tên, logo, giao diện, mã nguồn hay cơ sở dữ liệu nhận diện của sản phẩm diệt virus thương mại nào.

## What Changes

- Tạo mới ứng dụng desktop **VietShield** (tệp chạy `vietshield-app`, CLI là `vietshield`), gồm:
  - **Nhóm Bảo vệ máy tính (BV)**:
    - quét theo yêu cầu: quét nhanh, quét toàn bộ, quét tùy chọn, quét từ menu chuột phải, quét bên trong file nén, quét theo lịch;
    - bộ máy phát hiện nhiều lớp: mã băm, luật YARA, phân tích tĩnh, phối hợp trình diệt virus của hệ điều hành qua AMSI;
    - bảo vệ thời gian thực: canh thư mục rủi ro, USB, mục khởi động cùng máy;
    - cách ly: vô hiệu hóa file, khôi phục, xóa, danh sách loại trừ;
    - cập nhật dữ liệu nhận diện có chữ ký, dùng được khi offline.
  - **Nhóm Lá chắn dữ liệu (LC)**:
    - nhận diện thông tin nhạy cảm: mật khẩu, khóa API, khóa riêng, số tài khoản, số thẻ, CCCD/CMND, hộ chiếu, mã số thuế, số BHXH, điện thoại, email, tên người, địa chỉ, và từ điển riêng của người dùng;
    - che bằng nhãn giả (`[CCCD_1]`, `[TAI_KHOAN_1]`…), nhất quán trong một phiên, và khôi phục lại giá trị thật trong câu trả lời của LLM ngay trên máy;
    - các kênh áp dụng: cửa sổ Làm sạch, phím tắt che clipboard, canh clipboard khi chuyển sang ứng dụng LLM, làm sạch file trước khi tải lên, cổng API cục bộ cho công cụ lập trình.
  - **Yêu cầu chung**:
    - chạy trên Windows 10 (từ bản 1909) và Windows 11 bản x64, song song với Microsoft Defender;
    - xử lý mọi nội dung ngay trên máy, không gửi file hay văn bản của người dùng đi đâu;
    - là app con của F-Eco: có manifest `f-app.toml`, cài và mở bằng F-Launcher, giao diện đồng bộ F-Launcher;
    - chỉ dùng thư viện và dữ liệu có license cho phép dùng thương mại;
    - mã nguồn, bản dựng và bản phát hành nằm trên ổ đĩa E (Enterprise), để ổ C không bị đầy.

Ánh xạ yêu cầu gốc sang capability:

| Yêu cầu gốc | Capability |
|---|---|
| BV1. Quét virus, trojan, malware theo yêu cầu và theo lịch | `malware-scanning` |
| BV2. Nhận diện mối nguy bằng nhiều lớp | `detection-engine` |
| BV3. Bảo vệ khi đang dùng máy (tải về, USB, khởi động) | `realtime-protection` |
| BV4. Cách ly, khôi phục, loại trừ | `quarantine` |
| BV5. Cập nhật dữ liệu nhận diện | `threat-updates` |
| LC1. Nhận ra mật khẩu, tài khoản ngân hàng, CCCD… | `sensitive-data-detection` |
| LC2. Che trước khi gửi LLM, khôi phục sau khi nhận | `llm-redaction` |
| LC3. Áp dụng đúng lúc nội dung sắp rời máy | `llm-guard-channels` |
| Chung 1. Màn hình trạng thái, lịch sử, cài đặt | `protection-dashboard` |
| Chung 2. Dùng trong script và hàng loạt | `batch-cli` |
| Chung 3. Phong cách app con của F-Eco | `feco-integration` |
| Chung 4. VietShield tự giữ kín dữ liệu của người dùng | `data-privacy` |
| Chung 5. Nền tảng | `platform-support` |
| Chung 6. Hiệu năng | `performance` |
| Chung 7. License | `dependency-licensing` |
| Chung 8. Mã nguồn, bản dựng, bản phát hành trên ổ E | `build-and-release` |

## Capabilities

### New Capabilities

- `malware-scanning`: Quét nhanh, toàn bộ, tùy chọn, từ menu chuột phải, bên trong file nén, theo lịch; tiến độ, tạm dừng, hủy.
- `detection-engine`: Các lớp phát hiện (mã băm, luật YARA, phân tích tĩnh, AMSI), cách phân loại kết quả và mức tin cậy.
- `realtime-protection`: Canh thư mục rủi ro, ổ rời, mục khởi động cùng máy; tạm dừng có thời hạn.
- `quarantine`: Cách ly, khôi phục, xóa vĩnh viễn, tự xóa theo hạn, danh sách loại trừ.
- `threat-updates`: Cập nhật dữ liệu nhận diện có chữ ký, chống quay lui, nhập gói offline.
- `sensitive-data-detection`: Nhận diện giấy tờ định danh Việt Nam, thông tin tài chính, mật khẩu và khóa bí mật, thông tin liên hệ, từ điển riêng.
- `llm-redaction`: Che bằng nhãn có kiểu, nhất quán trong phiên, xem trước và chỉnh, khôi phục câu trả lời, kho ánh xạ mã hóa trên máy.
- `llm-guard-channels`: Cửa sổ Làm sạch, phím tắt, canh clipboard theo ứng dụng LLM, làm sạch file, cổng API cục bộ.
- `protection-dashboard`: Tổng quan trạng thái, lịch sử sự kiện, thông báo, khay hệ thống, cài đặt.
- `batch-cli`: Lệnh `vietshield` cho quét, che, khôi phục, cách ly, cập nhật; đầu ra JSON, mã thoát ổn định.
- `feco-integration`: Manifest `f-app.toml`, vòng đời trong F-Launcher, giao diện đồng bộ F-Launcher, quét của F-Eco trước khi vào F-Store.
- `data-privacy`: Xử lý trên máy, không telemetry, nhật ký không chứa giá trị nhạy cảm, mã hóa dữ liệu lưu, quyền tối thiểu.
- `platform-support`: Hệ điều hành, kiến trúc CPU, chạy song song với trình diệt virus khác, ngôn ngữ giao diện.
- `performance`: Ngưỡng tốc độ quét, tải khi chạy nền, tốc độ che văn bản.
- `dependency-licensing`: License của thư viện, dữ liệu nhận diện và luật; ghi công; không chứa mã độc thật trong kho mã.
- `build-and-release`: Vị trí mã nguồn, bản dựng, bản phát hành trên ổ E; bố cục bản phát hành; ký mã.

### Modified Capabilities

(Không có. Đây là dự án mới.)

## Impact

- **Mã nguồn**: dự án mới tại `E:\F-Eco\VietShield`, gồm lõi dùng chung, ứng dụng desktop và CLI cùng dùng lõi đó (xem `design.md`).
- **Phụ thuộc**: engine luật YARA-X, thư viện đọc PE và file nén, thư viện mật mã đã được kiểm định (AEAD, SHA-256), `tough` (TUF) cho cập nhật, `regex` cho nhận diện mẫu. Tất cả phải qua kiểm tra license theo `dependency-licensing`.
- **Dữ liệu**: danh sách mã băm và bộ luật YARA lấy từ nguồn mở có license cho phép phân phối lại; đóng gói và ký riêng cho VietShield.
- **F-Eco**: sau khi có bản phát hành đầu, cần một thay đổi riêng trong kho `f-ecosystem` (`vietshield-integration`) để quét, dựng và đưa VietShield vào F-Store, giống `vpdf-integration`. Thay đổi này không sửa mã của `feco-server` hay F-Launcher.
- **Ngoài phạm vi phiên bản đầu**:
  - driver nhân (minifilter) để chặn file trước khi chạy;
  - đăng ký làm trình diệt virus chính với Windows Security Center;
  - tường lửa, lọc web, VPN, quản lý mật khẩu;
  - chặn bắt TLS của trình duyệt (không cài chứng thư gốc);
  - tiện ích trình duyệt;
  - nhận diện chữ trong ảnh (OCR) và giọng nói;
  - mô hình học máy cho nhận diện tên người, địa chỉ;
  - macOS, Linux, di động;
  - quản trị tập trung cho doanh nghiệp.
