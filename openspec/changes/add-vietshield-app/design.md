# Design

## Context

Dự án mới, chưa có mã nguồn (động lực: xem `proposal.md`, mục Why). Có năm ràng buộc chi phối thiết kế:

- **License**: chỉ dùng license cho phép dùng thương mại (`specs/dependency-licensing`). Điều này loại ClamAV (GPL-2.0) và cơ sở dữ liệu chữ ký của nó, là lựa chọn mã nguồn mở phổ biến nhất cho diệt virus.
- **Không tự viết phần nguy hiểm**: giống quy tắc của F-Eco ("không tự viết OAuth, mật mã"), VietShield không tự viết thuật toán mật mã, không tự viết engine khớp luật, và không tự tạo cơ sở dữ liệu mã độc từ đầu.
- **Quyền riêng tư**: VietShield đọc được mọi file và mọi thứ người dùng sắp dán cho LLM. Nội dung đó không được rời máy (`specs/data-privacy`).
- **Phong cách F-Eco**: Rust, native, một tệp chạy, giao diện đồng bộ F-Launcher, có manifest `f-app.toml` (`specs/feco-integration`).
- **Ổ đĩa**: mã nguồn, bản dựng, bản phát hành nằm trên ổ E (`specs/build-and-release`).

Máy phát triển hiện tại chạy Windows 10 Pro bản 1909 (build 18363), nên đây là bản Windows thấp nhất phải hỗ trợ.

## Goals / Non-Goals

**Goals:**
- Một lõi dùng chung cho ứng dụng desktop và CLI, để hai bên cho cùng kết quả (`specs/batch-cli`).
- Bộ máy phát hiện là một chuỗi lớp độc lập, thêm hay tắt từng lớp mà không sửa lớp khác.
- Lõi che dữ liệu (`vietshield-privacy`) không phụ thuộc Windows, không phụ thuộc giao diện, chạy được trong test và trên nền tảng khác.
- Mọi hành động với file của người dùng đều hoàn tác được: VietShield cách ly, không tự xóa.
- Nói thật về giới hạn: giao diện ghi rõ VietShield bổ sung cho Microsoft Defender, không thay thế; và việc che dữ liệu không bảo đảm bắt được 100%.

**Non-Goals:**
- Không viết driver nhân. Không chặn file trước khi hệ điều hành chạy nó.
- Không đăng ký với Windows Security Center, không tắt hay thay Microsoft Defender.
- Không cài chứng thư gốc, không chặn bắt TLS của trình duyệt.
- Không chạy thử file nghi ngờ (sandbox động).
- Không gửi file, mã băm hay văn bản lên dịch vụ đám mây ở phiên bản đầu.
- Không hỗ trợ macOS, Linux ở phiên bản đầu, dù kiến trúc không chặn việc này.

## Decisions

### D1. Ngôn ngữ và giao diện: Rust + egui
- **Chọn**: Rust cho toàn bộ dự án; giao diện dùng `egui`/`eframe` (MIT/Apache-2.0) với backend `wgpu`, giống VPdf và F-Builder.
- **Giao diện đồng bộ F-Launcher** (theo thay đổi `f-builder-feco-look` của F-Eco):
  - mặc định giao diện sáng, có giao diện tối;
  - màu nhấn F-Eco `#0f6b5c`, nút chính tô màu nhấn với chữ trắng, bo góc lớn;
  - phông giao diện là phông hệ thống (Segoe UI, Arial, Tahoma trên Windows), chỉ nhận phông đọc được và đủ chữ tiếng Việt; Noto Sans (OFL-1.1) đi kèm làm phông dự phòng. Không dùng phông mặc định của egui vì license của nó ngoài danh sách cho phép.
- **Phương án đã cân nhắc**: Tauri (web view, tốn RAM khi chạy nền suốt ngày); Qt (LGPL/thương mại); Slint (license riêng, ngoài danh sách).

### D2. Kiến trúc tiến trình: một tiến trình người dùng, không driver
- **Chọn**: phiên bản đầu chỉ có hai tệp chạy:
  - `vietshield-app.exe`: giao diện, biểu tượng khay, các luồng nền (canh thư mục, canh clipboard, lịch quét, cập nhật);
  - `vietshield.exe`: CLI.

  Cả hai chạy bằng quyền người dùng thường. VietShield chỉ xin nâng quyền khi người dùng yêu cầu một việc cần quyền đó (ví dụ quét thư mục của tài khoản khác), và nêu lý do.
- **Lý do**:
  - driver minifilter phải được Microsoft ký (chứng thư EV, attestation signing), dự án chưa có;
  - đăng ký với Windows Security Center cần là thành viên Microsoft Virus Initiative;
  - một tiến trình quyền thấp thì lỗi trong VietShield không thành lỗ hổng leo quyền.
- **Hệ quả**: bảo vệ thời gian thực là "phát hiện ngay sau khi file được ghi rồi cách ly", không phải "chặn trước khi chạy". Giao diện và tài liệu MUST nói rõ điều này (`specs/realtime-protection`). VietShield chạy song song với Microsoft Defender và MUST NOT tắt nó.
- **Hướng sau này**: dịch vụ Windows `vietshield-svc` và driver minifilter, khi có chứng thư ký. Kiến trúc lớp (D3) không đổi khi thêm.

### D3. Bộ máy phát hiện: chuỗi lớp từ rẻ đến đắt
Mỗi file đi qua các lớp theo thứ tự; lớp nào cho kết quả "Độc hại" thì dừng.

| Lớp | Việc | Thư viện | Kết quả cao nhất |
|---|---|---|---|
| 1. Loại trừ | Đường dẫn, mã băm người dùng đã loại trừ | — | bỏ qua |
| 2. Mã băm | SHA-256 của file so với danh sách mã độc đã biết | `sha2` (MIT/Apache-2.0) | Độc hại |
| 3. Luật | Khớp luật YARA | `yara-x` (BSD-3-Clause) | Độc hại hoặc Nghi ngờ, theo nhãn của luật |
| 4. Phân tích tĩnh | PE: entropy, section lạ, import đáng ngờ, đuôi kép (`.pdf.exe`); script: lệnh mã hóa, tải rồi chạy; Office: macro tự chạy; LNK: đích lạ | `goblin` (MIT), `zip` (MIT), `cfb` (MIT) | Nghi ngờ |
| 5. AMSI | Hỏi trình diệt virus đang cài trên máy (thường là Microsoft Defender) qua `AmsiScanBuffer` | `windows` (MIT/Apache-2.0) | Độc hại |

- **Lý do**:
  - mã băm rẻ và không có báo nhầm;
  - YARA là chuẩn chung của ngành, có nhiều bộ luật mở;
  - AMSI cho VietShield dùng nhận diện của Microsoft mà không phải phân phối lại dữ liệu của họ;
  - phân tích tĩnh chỉ được phép kết luận "Nghi ngờ", vì tỉ lệ báo nhầm cao.
- **Danh sách mã băm** lưu thành file nhị phân đã sắp xếp (mỗi mục 32 byte), tìm nhị phân trên file ánh xạ bộ nhớ. Một triệu mã băm chiếm 32 MB trên đĩa và gần như không tốn RAM.
- **Chữ ký số của file** (Authenticode) chỉ dùng để giảm điểm nghi ngờ ở lớp 4. File có chữ ký vẫn qua lớp 2, 3, 5.
- **Phương án đã cân nhắc**:
  - ClamAV (`libclamav`): GPL-2.0, vi phạm danh sách license;
  - tự viết engine chữ ký: không đủ nguồn lực để duy trì dữ liệu;
  - tra mã băm trên dịch vụ đám mây: gửi dữ liệu ra khỏi máy, để lại cho bản sau và phải do người dùng bật.

### D4. Điều phối quét
- **Chọn**: duyệt thư mục bằng `walkdir` (MIT/Unlicense), hàng đợi file và một nhóm luồng quét. Số luồng mặc định là `min(số nhân / 2, 4)`. Quét nền (thời gian thực, theo lịch) chạy ở mức ưu tiên thấp cho CPU và I/O.
- **Bộ nhớ đệm kết quả**: khóa là (định danh file của hệ thống file, kích thước, thời điểm sửa), giá trị là (kết quả, phiên bản dữ liệu nhận diện). File không đổi và dữ liệu không đổi thì không quét lại. Lưu bằng `redb` (MIT/Apache-2.0).
- **File nén**: `zip` (MIT), `sevenz-rust` (Apache-2.0), `tar` và `flate2` (MIT/Apache-2.0). Giới hạn để chống bom nén: sâu tối đa 3 lớp, tổng dung lượng giải nén 1 GB, tỉ lệ nén tối đa 100:1, tối đa 10.000 mục. Vượt giới hạn thì file được ghi là "không quét hết" kèm lý do.
- **RAR**: không giải nén, vì license của unrar ngoài danh sách cho phép. File `.rar` vẫn qua lớp mã băm và được ghi "không quét được bên trong".
- **File lớn**: lớp mã băm luôn chạy theo luồng dữ liệu. Lớp luật và phân tích tĩnh chỉ chạy với file tới 200 MB (cấu hình được).
- **An toàn khi đọc file xấu**: mọi bộ phân tích là mã Rust an toàn; mỗi file quét trong `catch_unwind`, lỗi của một file không dừng lượt quét. VietShield không bao giờ chạy hay nạp file đang quét.

### D5. Bảo vệ thời gian thực
- **Canh thư mục**: `notify` (CC0-1.0), dùng `ReadDirectoryChangesW`. Mặc định canh Downloads, Desktop, Documents, thư mục tạm của người dùng, và hai thư mục Startup. Người dùng thêm, bớt được. File được quét khi đã ngừng ghi 500 ms.
- **Ổ rời**: nhận `WM_DEVICECHANGE`. Khi có ổ mới, VietShield hỏi quét, hoặc tự quét nhanh nếu người dùng đã chọn. `autorun.inf` trỏ tới tệp chạy thì được cảnh báo.
- **Mục khởi động cùng máy**: theo dõi khóa `Run`/`RunOnce` của người dùng và máy, thư mục Startup, và Scheduled Tasks. Mục mới thì thông báo và quét tệp đích.
- **Phương án đã cân nhắc**: USN journal cho cả ổ đĩa (cần quyền quản trị, để lại cho bản có dịch vụ); hook API (không ổn định, dễ bị trình diệt virus khác coi là mã độc).

### D6. Cách ly
- **Chọn**: file bị cách ly được ghi vào kho `<dữ liệu>/quarantine/<id>.fsq`, mã hóa theo luồng bằng XChaCha20-Poly1305 (`chacha20poly1305`, MIT/Apache-2.0), rồi file gốc bị xóa. Khóa của kho sinh ngẫu nhiên và được bảo vệ bằng DPAPI theo tài khoản Windows.
- **Mục đích của mã hóa** là vô hiệu hóa file: không chạy được, và không bị trình diệt virus khác phát hiện lại trong kho. Không nhằm giấu file với chính người dùng.
- **Siêu dữ liệu** (đường dẫn gốc, SHA-256, kết quả, lớp phát hiện, thời điểm) lưu trong file JSON cạnh file `.fsq`.
- **Khôi phục** ghi lại đúng nội dung và đường dẫn gốc, sau khi người dùng xác nhận. Người dùng có thể thêm file vào danh sách loại trừ cùng lúc.
- **File đang bị khóa**: VietShield báo không cách ly được và nêu tiến trình đang giữ file. Không tự kết thúc tiến trình.
- **Tự xóa**: mục cách ly quá 30 ngày (cấu hình được, tắt được) bị xóa vĩnh viễn.

### D7. Cập nhật dữ liệu nhận diện
- **Chọn**: dữ liệu (danh sách mã băm, mã nguồn luật YARA, danh sách đích LLM, mẫu khóa bí mật) phát hành thành một kho TUF, đọc bằng `tough` (MIT/Apache-2.0), cùng thư viện F-Eco dùng cho gói app.
- **Lý do**: TUF đã giải quyết sẵn chữ ký, hết hạn, chống quay lui và thu hồi khóa. Không tự viết giao thức cập nhật.
- **Chỉ là dữ liệu**: gói cập nhật không chứa mã thực thi. Luật YARA được biên dịch trên máy người dùng từ mã nguồn luật, không nhận luật đã biên dịch.
- **Offline**: bộ cài kèm dữ liệu nền. Lệnh "Nhập gói cập nhật" nhận một file `.fsdata` (ảnh chụp kho TUF) cho máy không có mạng; chữ ký vẫn được kiểm.
- **Nguyên tử**: dữ liệu mới được tải vào thư mục tạm, kiểm xong mới đổi tên thay thư mục đang dùng.
- **Nơi đặt kho**: xem Open Questions.

### D8. Nhận diện thông tin nhạy cảm
- **Chọn**: một chuỗi bộ nhận diện, mỗi bộ trả về các đoạn (vị trí, loại, độ tin cậy). Có ba kiểu:
  1. **Mẫu kèm bộ kiểm**: mẫu chạy bằng `regex` (MIT/Apache-2.0, thời gian tuyến tính nên không bị ReDoS), rồi một hàm kiểm loại bỏ kết quả sai:
     - CCCD: 12 số, 3 số đầu là mã tỉnh hợp lệ, số thứ 4 là mã thế kỷ và giới tính, 2 số kế là năm sinh;
     - số thẻ: 13–19 số, đúng thuật toán Luhn;
     - mã số thuế: 10 số (hoặc 10-3), đúng số kiểm tra;
     - điện thoại Việt Nam: `0`, `84` hoặc `+84` rồi đầu số di động hợp lệ;
     - khóa API: theo tiền tố của nhà cung cấp (`sk-`, `AKIA`, `ghp_`, `xoxb-`, `AIza`…); JWT; khối khóa riêng PEM.
  2. **Mẫu kèm ngữ cảnh**: các dãy số mà tự thân không phân biệt được (số tài khoản ngân hàng, CMND 9 số, BHXH, hộ chiếu, CVV, OTP) chỉ được nhận khi có từ khóa ngữ cảnh ở gần ("STK", "số tài khoản", tên ngân hàng, "CMND", "mật khẩu"…). Từ khóa được so khớp cả dạng có dấu và không dấu.
  3. **Từ điển riêng**: chuỗi hoặc mẫu người dùng tự khai (tên, địa chỉ, tên công ty, mã dự án), khớp không phân biệt hoa thường và dấu.
- **Chuẩn hóa**: văn bản đưa về NFC; chữ số ngăn bởi dấu cách, chấm, gạch vẫn được nhận là một dãy.
- **Tên người và địa chỉ**: phiên bản đầu dùng luật (danh xưng, họ phổ biến, từ khóa địa chỉ) với độ tin cậy thấp và chỉ là gợi ý trong màn hình xem trước. Mô hình học máy để lại sau (Open Questions).
- **Đoạn chồng nhau**: giữ đoạn có độ tin cậy cao hơn; bằng nhau thì giữ đoạn dài hơn.
- **Phương án đã cân nhắc**: Microsoft Presidio (Python, cần runtime, không hợp một tệp chạy); mô hình NER qua ONNX Runtime (bộ cài nặng thêm hàng trăm MB, chậm trên máy văn phòng).

### D9. Che và khôi phục
- **Chọn**: mỗi đoạn nhạy cảm được thay bằng nhãn có kiểu và số thứ tự: `[CCCD_1]`, `[TAI_KHOAN_1]`, `[THE_1]`, `[MAT_KHAU_1]`, `[KHOA_API_1]`, `[SDT_1]`, `[EMAIL_1]`, `[TEN_1]`… Nhãn chỉ dùng chữ ASCII in hoa, số và gạch dưới để LLM lặp lại nguyên vẹn.
- **Nhất quán**: trong một phiên, cùng một giá trị (sau chuẩn hóa) luôn nhận cùng một nhãn, giá trị khác nhận nhãn khác. Nhờ vậy LLM vẫn suy luận được ("`[TAI_KHOAN_1]` chuyển cho `[TAI_KHOAN_2]`").
- **Khôi phục**: câu trả lời của LLM được thay nhãn về giá trị thật ngay trên máy, bằng bảng ánh xạ của phiên.
- **Kiểu che khác**: che một phần (`0791******23`, không khôi phục được) và xóa hẳn. Người dùng chọn theo từng loại.
- **Kho ánh xạ**: mặc định chỉ nằm trong bộ nhớ và mất khi đóng phiên. Người dùng có thể giữ lại tối đa 24 giờ để khôi phục câu trả lời tới muộn; khi đó bảng được mã hóa bằng XChaCha20-Poly1305 với khóa bảo vệ bằng DPAPI.
- **Xem trước**: người dùng thấy từng phát hiện, bỏ che phát hiện sai, và bôi chọn để che thêm phần VietShield bỏ sót.

### D10. Các kênh áp dụng
| Kênh | Cách làm | Ghi chú |
|---|---|---|
| Cửa sổ Làm sạch | Dán văn bản, xem trước, sao chép bản đã che; dán câu trả lời để khôi phục | Luôn có, không cần quyền gì |
| Phím tắt toàn cục | Thay nội dung clipboard bằng bản đã che | `RegisterHotKey` |
| Canh clipboard | `AddClipboardFormatListener`; khi clipboard có dữ liệu nhạy cảm và cửa sổ đang dùng là một đích LLM thì thông báo, kèm nút "Che rồi dán" | Nhận ra đích LLM qua tên tiến trình và tiêu đề cửa sổ |
| Chế độ nghiêm ngặt | Tự thay clipboard bằng bản đã che khi cửa sổ đích LLM được chọn, trả lại bản gốc khi rời đi | Người dùng bật |
| Làm sạch file | Tạo bản sao đã che của file `.txt`, `.md`, `.csv`, `.json`, `.log`, mã nguồn, `.docx` | Không sửa file gốc |
| Cổng API cục bộ | Máy chủ HTTP trên `127.0.0.1`, nhận yêu cầu kiểu OpenAI (`/v1/chat/completions`) và Anthropic (`/v1/messages`), che nội dung, chuyển tiếp qua TLS, khôi phục phản hồi kể cả khi truyền theo luồng | Cho công cụ lập trình đổi được địa chỉ API |

- **Nhận ra đích LLM qua tiêu đề cửa sổ** là phỏng đoán: trình duyệt không cho biết URL. Vì vậy thông báo chỉ là nhắc, không phải chặn. Nhận biết chính xác theo URL cần tiện ích trình duyệt, để lại sau.
- **Cổng API**:
  - chỉ lắng nghe trên loopback;
  - khóa API của người dùng đi qua trong header, không được lưu hay ghi nhật ký;
  - TLS tới máy chủ thật dùng `rustls` (MIT/Apache-2.0/ISC), kiểm chứng thư bằng kho của hệ điều hành;
  - khi truyền theo luồng, phần đuôi có thể là nửa nhãn (`[CCC`) được giữ lại tới khi đủ để khôi phục đúng.
- **Không chặn bắt TLS**: VietShield MUST NOT cài chứng thư gốc hay làm proxy cho trình duyệt.

### D11. Lưu dữ liệu
- **Thư mục dữ liệu**: `FECO_APP_DATA_DIR` khi được F-Launcher mở; nếu không thì `%LOCALAPPDATA%\F-Eco\VietShield`.
- **Nội dung**: `settings.json`, `history.jsonl` (xoay vòng theo dung lượng), `scan-cache.redb`, `quarantine/`, `data/` (dữ liệu nhận diện), `vault/` (kho ánh xạ và từ điển riêng, đã mã hóa).
- **Nhật ký và lịch sử** chỉ ghi loại và số lượng thông tin nhạy cảm, không ghi giá trị, cũng không ghi mã băm của giá trị (CCCD chỉ có 12 số nên mã băm dò ngược được).

### D12. CLI
- **Chọn**: `clap` (MIT/Apache-2.0). Các lệnh:
  - `vietshield scan <đường dẫn>…` với `--quick`, `--action report|quarantine`, `--json`;
  - `vietshield redact [FILE|-]` với `-o`, `--map`, `--types`, `--style`;
  - `vietshield restore [FILE|-] --map <file>`;
  - `vietshield quarantine list|restore|delete`;
  - `vietshield update [--from <file.fsdata>]`;
  - `vietshield status`, `vietshield --licenses`, `vietshield --version`.
- **Mã thoát**: `0` không có gì; `1` có mối nguy hoặc có thông tin nhạy cảm; `2` lỗi.
- **Đầu ra `--json`** theo dạng JSON Lines.

### D13. Kiểm tra license tự động
- **Chọn**:
  - `cargo-deny` với danh sách license cho phép (`deny.toml`) cho các crate Rust;
  - `third_party/native.toml` cho thư viện native, phông và **nguồn dữ liệu** (danh sách mã băm, bộ luật YARA), kiểm trong CI;
  - `cargo-about` để sinh `THIRD_PARTY_NOTICES`, `cargo-cyclonedx` để sinh SBOM.
- **Dữ liệu nhận diện cũng là thành phần bên thứ ba**: mỗi nguồn phải có license cho phép phân phối lại. Bộ luật có license ngoài danh sách (ví dụ Detection Rule License) cần ngoại lệ có người duyệt.

### D14. Bố cục phát triển trên ổ E
- **Chọn**:
  - kho mã ở `E:\F-Eco\VietShield`;
  - bản dựng ở `target/` trong kho mã, ghi rõ trong `.cargo/config.toml` (`[build] target-dir = "target"`), nên luôn nằm cùng ổ với kho mã;
  - bản phát hành ở `dist/<phiên bản>/`, do `scripts/release.ps1` tạo;
  - `scripts/check-drive.ps1` chạy trước khi dựng phát hành, dừng nếu kho mã, `CARGO_TARGET_DIR` hoặc thư mục `dist` nằm trên ổ hệ thống;
  - `scripts/dev-env.ps1` (tùy chọn) chuyển thêm bộ nhớ đệm tải về của cargo (`CARGO_HOME`) và thư mục tạm sang `E:\F-Eco\.cache`.
- **Lý do**: `target/` của một dự án egui chiếm vài GB tới hàng chục GB, là phần chính làm đầy ổ đĩa. Bộ nhớ đệm của cargo dùng chung với các dự án khác (VPdf, F-Eco) nên mặc định để nguyên, tránh tải lại.
- **Ổ đĩa được phép** đọc từ biến `VIETSHIELD_BUILD_DRIVE` (mặc định `E`), để CI và máy khác vẫn dựng được.

### D15. Đóng gói và phát hành
- **Gói cho F-Launcher**: thư mục `windows-x64/` gồm `vietshield-app.exe`, `vietshield.exe`, dữ liệu nền, `licenses/`; nén và kiểm bằng `f-dev pack`.
- **Ký mã**: Authenticode cho hai tệp chạy. Khóa ký không nằm trong kho mã.
- **CI**: GitHub Actions, runner `windows-latest`. Mỗi bản phát hành kèm `SHA256SUMS.txt`, `THIRD_PARTY_NOTICES` và SBOM.
- **Bộ cài MSI độc lập** (ngoài F-Launcher): để lại sau bản đầu.

### D16. Kiểm thử không dùng mã độc thật
- **Chọn**: kho mã và CI chỉ dùng file thử chuẩn EICAR và các file lành tính tự tạo khớp với luật thử. Chuỗi EICAR không được lưu liền trong mã nguồn (ghép lúc chạy), để trình diệt virus trên máy phát triển không cách ly file mã nguồn.
- **Lý do**: kho mã chứa mã độc thật là rủi ro cho người phát triển, và bị F-Eco từ chối khi quét trước tích hợp.
- **Dữ liệu thử cho che thông tin** đều là giá trị giả: số CCCD, số thẻ, khóa API tạo ra cho test, không của người thật. Khóa API giả cũng được ghép lúc chạy, để công cụ quét bí mật không báo nhầm.

## Risks / Trade-offs

- [Người dùng tưởng VietShield thay được trình diệt virus đầy đủ] → Màn hình tổng quan hiện trạng thái Microsoft Defender và ghi rõ VietShield là lớp bổ sung; không có chỗ nào đề nghị tắt Defender.
- [Báo nhầm làm mất file của người dùng] → Chỉ cách ly, không xóa; kết quả "Nghi ngờ" luôn hỏi người dùng; khôi phục một bước; tự xóa sau 30 ngày tắt được.
- [Che sót thông tin nhạy cảm] → Bước xem trước bắt buộc ở cửa sổ Làm sạch; từ điển riêng; giao diện ghi rõ không bảo đảm 100%; bộ test hồi quy cho từng loại.
- [Che nhầm làm hỏng nội dung gửi LLM] → Bộ kiểm (Luhn, mã tỉnh, số kiểm tra) và yêu cầu ngữ cảnh cho dãy số mơ hồ; người dùng bỏ che từng mục.
- [Nhận sai cửa sổ là đích LLM, hoặc bỏ sót] → Thông báo chỉ là nhắc; danh sách đích cấu hình được; chế độ nghiêm ngặt do người dùng tự bật.
- [VietShield tự nó là mục tiêu tấn công vì đọc mọi file] → Mã Rust an toàn, giới hạn cho file nén, quyền người dùng thường, cập nhật chỉ là dữ liệu có chữ ký.
- [Trình diệt virus khác coi VietShield hoặc dữ liệu của nó là mã độc] → Kho cách ly mã hóa; danh sách mã băm ở dạng nhị phân; luật YARA nén trong gói; tệp chạy được ký mã.
- [Dữ liệu nhận diện mở kém hơn sản phẩm thương mại] → Lớp AMSI dùng nhận diện của trình diệt virus đang cài; nói rõ giới hạn; đo tỉ lệ phát hiện trên bộ mẫu công khai trước bản 1.0 (ngoài CI, trong máy cách ly).
- [Canh clipboard gây lo ngại quyền riêng tư] → Tắt được hoàn toàn; không ghi nội dung clipboard ra đĩa; nhật ký chỉ có loại và số lượng.
- [Bản dựng làm đầy ổ đĩa] → `target/` và `dist/` trên ổ E; `scripts/check-drive.ps1`; tài liệu có lệnh `cargo clean`.

## Migration Plan

Không áp dụng, vì đây là dự án mới. Kế hoạch phát hành:

1. **1.0 (bản đầu, công bố mã nguồn)**: nền tảng dự án, lõi nhận diện và che thông tin, cửa sổ Làm sạch, `vietshield redact`/`restore`, quét theo yêu cầu bằng lớp mã băm. Dữ liệu nhận diện nền chỉ có mẫu thử EICAR.
2. **1.1**: lớp luật YARA, phân tích tĩnh, cách ly, cập nhật dữ liệu có chữ ký.
3. **1.2**: bảo vệ thời gian thực, canh clipboard, làm sạch file.
4. **1.3**: AMSI, cổng API cục bộ, lịch quét, khay hệ thống.
5. **2.0**: mọi ngưỡng trong `specs/performance` qua CI; ký mã; thay đổi `vietshield-integration` trong kho `f-ecosystem` đưa app vào F-Store.

Số 1.0.0 được chọn làm số của bản đầu tiên theo quyết định ngày 2026-12-11 (cùng lúc đổi tên từ F-Shield thành VietShield). Nó không có nghĩa là mọi requirement trong change này đã xong: `tasks.md` ghi task nào đã xác minh, và ứng dụng cùng README phải nói rõ lớp bảo vệ nào chưa có.

## Open Questions

Các câu hỏi này cũng được ghi trong `QUESTIONS.md` ở gốc kho mã.

- Nguồn dữ liệu nhận diện nào được duyệt? Đề xuất: MalwareBazaar của abuse.ch (CC0) cho mã băm; bộ luật YARA chỉ lấy luật có license trong danh sách cho phép. Bộ luật dùng Detection Rule License cần ngoại lệ.
- Kho TUF của dữ liệu nhận diện đặt ở đâu: máy chủ F-Eco hay GitHub Releases? Ai giữ khóa gốc?
- Chứng thư ký mã Authenticode lấy ở đâu? Thiếu nó thì gói không nộp được vào F-Store, và trình diệt virus khác dễ báo nhầm.
- Có cần tiện ích trình duyệt (Chrome, Edge) ở bản 2.0 để nhận đúng trang LLM theo URL không?
- VietShield có cần đăng nhập F-Eco không (ví dụ để đồng bộ từ điển riêng giữa các máy)? Thiết kế hiện tại không xin scope nào.
- Tên "VietShield" (đổi từ "F-Shield" ngày 2026-12-11) chưa được tra cứu nhãn hiệu. Cần tra cứu trước khi phát hành công khai.
- Có đưa mô hình học máy (NER) cho tên người và địa chỉ vào bản sau không, và chấp nhận bộ cài nặng thêm bao nhiêu?
