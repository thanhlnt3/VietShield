# Tasks

Quy ước: `- [x]` là task đã xác minh, có dòng "Đã xác minh" nêu căn cứ. Task làm dở vẫn để `- [ ]` và có dòng "Trạng thái". Task không có dòng nào bên dưới là chưa bắt đầu.

## 1. Nền tảng dự án

- [x] 1.1 Tạo Cargo workspace tại `E:\F-Eco\VietShield` gồm `vietshield-app`, `vietshield-core`, `vietshield-privacy`, `vietshield-engine`, `vietshield-quarantine`, `vietshield-cli`; xác minh bằng `cargo build --workspace` chạy được trên Windows x64 và mọi file sinh ra nằm dưới `target/` trên ổ E
  Đã xác minh (2026-12-11, sau khi đổi tên thành VietShield và nâng lên 1.0.0): `cargo build --workspace --locked` và `cargo test --workspace` (128 test) chạy được trên Windows 10 Pro 1909 x64; `scripts/check-drive.ps1` báo kho mã, `target/` và `dist/` đều ở ổ E.
- [x] 1.2 Thêm `scripts/check-drive.ps1`, `scripts/dev-env.ps1`, `scripts/release.ps1` và `.cargo/config.toml` ghi rõ thư mục bản dựng; xác minh bằng các scenario của `build-and-release` ("`CARGO_TARGET_DIR` trỏ về ổ C", "Ổ đĩa sắp đầy", "Phiên bản lệch nhau", "Bản chưa ký")
  Đã xác minh (2026-12-11) bằng cách chạy script: `CARGO_TARGET_DIR=C:\build` thì `check-drive.ps1` và `release.ps1` dừng trước khi dựng (mã thoát 1, không tạo `C:\build`); `-MinFreeGB 1000` thì cảnh báo dung lượng và gợi ý `cargo clean`; sửa tạm `f-app.toml` thành 1.1.0 thì `release.ps1` báo "phiên bản lệch nhau: Cargo.toml ghi 1.0.0, f-app.toml ghi 1.1.0"; `release.ps1 -DryRun` tạo `dist\1.0.0-dev\vietshield-1.0.0-dev-windows-x64-unsigned.zip`; `dev-env.ps1` chỉ đổi biến của phiên hiện tại. Chưa thử: scenario "Kho mã bị sao chép sang ổ C" (chỉ thử chiều ngược lại bằng `VIETSHIELD_BUILD_DRIVE=C`), và dựng thật sau khi nạp `dev-env.ps1` (cần mạng để tải lại gói).
- [ ] 1.3 Thêm `deny.toml` (danh sách license cho phép), `third_party/native.toml` (thư viện native, phông, nguồn dữ liệu nhận diện), `third_party/license-exceptions.toml` và công cụ `tools/vietshield-license-check`; xác minh bằng test thêm crate GPL, crate GPL gián tiếp, crate không rõ license và nguồn dữ liệu không khai license thì kiểm tra thất bại
  Trạng thái (2026-12-09): đã có `deny.toml`, `third_party/native.toml`, `third_party/license-exceptions.toml`. Chưa có `tools/vietshield-license-check` và các test từ chối crate GPL. Máy này chưa cài `cargo-deny` nên `cargo deny check` chưa chạy; đã đối chiếu tay license của 253 crate trong bản dựng với danh sách cho phép, không crate nào nằm ngoài.
- [ ] 1.4 Phông và giao diện đồng bộ F-Launcher: phông hệ thống có kiểm chữ tiếng Việt, Noto Sans dự phòng, bảng màu sáng và tối, màu nhấn `#0f6b5c`, nút chính; xác minh bằng các scenario "Chữ tiếng Việt", "Phông hệ thống hỏng" và so ảnh chụp với F-Launcher
  Trạng thái (2026-12-09): `src/fonts.rs` và `src/theme.rs` đã xong, có test (phông đi kèm đủ chữ tiếng Việt, dữ liệu hỏng bị bỏ qua, luôn có phông dự phòng, độ tương phản chữ từ 4,5:1 ở cả hai giao diện). Đã mở ứng dụng và xem ảnh chụp giao diện sáng và tối: chữ tiếng Việt hiện đúng. Chưa so ảnh chụp cạnh F-Launcher.
- [ ] 1.5 Thư mục dữ liệu (`FECO_APP_DATA_DIR` hoặc mặc định), `settings.json` đọc ghi nguyên tử, xử lý file cài đặt hỏng; xác minh bằng các scenario "Thư mục dữ liệu do launcher cấp", "Chạy ngoài launcher", "File cài đặt hỏng"
  Trạng thái (2026-12-09): `vietshield_core::paths` đã chọn thư mục dữ liệu theo `FECO_APP_DATA_DIR` hoặc mặc định, có test cho "Thư mục dữ liệu do launcher cấp" và "Chạy ngoài launcher". Chưa có `settings.json`; bản 1.0 chưa ghi gì vào thư mục dữ liệu.
- [ ] 1.6 CI GitHub Actions trên `windows-latest`: license, `cargo build --workspace --locked`, `cargo test --workspace`, `openspec validate`; job Linux cho `vietshield-core` và `vietshield-privacy`; xác minh bằng một PR thử làm hỏng test và một PR thử làm hỏng spec
  Trạng thái (2026-12-09): đã viết `.github/workflows/ci.yml`. Chưa chạy lần nào vì kho mã chưa được đẩy lên GitHub; chưa có job Linux.
- [ ] 1.7 Công cụ tạo dữ liệu tham chiếu (`tools/vietshield-testdata`): cây 10.000 file 2 GB không có mã độc, văn bản 100.000 ký tự có 200 thông tin nhạy cảm giả; xác minh hai lần tạo cho cùng mã băm

## 2. Nhận diện thông tin nhạy cảm (`sensitive-data-detection`)

- [x] 2.1 Khung bộ nhận diện: kiểu `Finding` (vị trí, loại, độ tin cậy), chuẩn hóa NFC kèm bảng ánh xạ vị trí, gộp đoạn chồng nhau; xác minh bằng unit test cho scenario "Hai mẫu cùng khớp", "Vị trí với chữ có dấu", "Chữ có dấu dạng tổ hợp"
  Đã xác minh (2026-12-09): test `hai_mau_cung_khop`, `vi_tri_voi_chu_co_dau`, `chu_co_dau_dang_to_hop`, `cac_phat_hien_khong_chong_nhau` trong `vietshield-privacy`, cùng các test của `fold.rs`.
- [x] 2.2 Giấy tờ định danh: CCCD (mã tỉnh, mã thế kỷ), CMND, hộ chiếu, BHXH theo ngữ cảnh, mã số thuế có số kiểm tra; xác minh bằng các scenario của requirement "Giấy tờ định danh Việt Nam"
  Đã xác minh (2026-12-09): test `cccd_hop_le`, `day_12_so_khong_phai_cccd`, `cmnd_can_ngu_canh`, `ma_so_thue`, `bhxh_va_ho_chieu_theo_ngu_canh`. Còn câu hỏi về mức độ tin cậy của phát hiện theo ngữ cảnh (QUESTIONS.md, câu 9).
- [x] 2.3 Tài chính: số thẻ (Luhn, cách nhóm), số tài khoản, CVV, OTP theo ngữ cảnh có dấu và không dấu; xác minh bằng các scenario của "Thông tin tài chính" và "Từ khóa không dấu"
  Đã xác minh (2026-12-09): test `so_the_viet_cach_nhom`, `so_the_dung_sau_mot_so_khac`, `day_16_so_sai_luhn`, `so_tai_khoan_theo_ngu_canh`, `day_so_khong_co_ngu_canh`, `cvv_va_otp`, `tu_khoa_khong_dau`.
- [x] 2.4 Mật khẩu và khóa bí mật: phép gán mật khẩu, khóa API theo tiền tố, JWT, khối PEM, mật khẩu trong URL; xác minh bằng các scenario của "Mật khẩu và khóa bí mật", với dữ liệu thử ghép lúc chạy
  Đã xác minh (2026-12-09): test `gan_mat_khau_tieng_viet`, `mat_khau_co_tu_chen_giua`, `tu_chen_giua_khong_gay_nhan_nham`, `khong_nham_ma_nguon_la_mat_khau`, `khoa_api_theo_tien_to`, `jwt`, `khoa_rieng_pem`, `mat_khau_trong_chuoi_ket_noi`; khóa thử được ghép lúc chạy.
- [ ] 2.5 Liên hệ và danh tính: điện thoại Việt Nam, email; tên người và địa chỉ theo luật với độ tin cậy thấp; xác minh bằng các scenario của "Thông tin liên hệ và danh tính"
  Trạng thái (2026-12-09): điện thoại, email và tên người đã xong, có test (`dien_thoai_co_dau_ngan`, `email`, `ten_nguoi_la_goi_y`). Chưa có bộ nhận diện địa chỉ nhà: loại `DIA_CHI` tồn tại nhưng chưa có luật nào sinh ra nó.
- [ ] 2.6 Từ điển riêng: khớp không dấu, không phân biệt hoa thường, nguyên từ; lưu mã hóa; xác minh bằng các scenario của "Từ điển riêng của người dùng" và "Từ điển riêng trên đĩa"
  Trạng thái (2026-12-09): phần khớp đã xong, có test (`tu_dien_khop_khong_dau`, `tu_dien_khop_nguyen_tu`). Chưa lưu từ điển ra đĩa, chưa mã hóa, chưa có giao diện nhập từ điển.
- [x] 2.7 Bật, tắt từng loại; mặc định tắt loại độ tin cậy thấp; xác minh bằng scenario "Tắt loại email" và "Tên người là gợi ý"
  Đã xác minh (2026-12-09): test `tat_loai_email`, `ten_nguoi_la_goi_y`; màn hình Làm sạch có ô bật tắt từng loại (test `tat_mot_loai` của `sanitize.rs`).
- [ ] 2.8 Kiểm thử ngẫu nhiên: 10.000 chuỗi Unicode ngẫu nhiên, văn bản 10 triệu ký tự; xác minh không dừng, vị trí hợp lệ, thời gian tuyến tính
  Trạng thái (2026-12-09): test `chuoi_unicode_ngau_nhien` (10.000 chuỗi) và `van_ban_dai` (2 triệu ký tự) qua. Chưa thử 10 triệu ký tự và chưa đo thời gian tuyến tính.

## 3. Che và khôi phục (`llm-redaction`)

- [x] 3.1 Phiên che: nhãn `[LOẠI_N]`, nhất quán theo giá trị đã chuẩn hóa, giữ qua nhiều lượt; xác minh bằng các scenario của "Che bằng nhãn có kiểu và số thứ tự" và "Nhất quán trong một phiên"
  Đã xác minh (2026-12-09): test `che_mot_cau`, `hai_gia_tri_cung_loai`, `gia_tri_lap_lai`, `cung_so_the_khac_cach_viet`, `cung_so_dien_thoai_khac_dau_so_quoc_gia`, `luot_thu_hai_cua_cuoc_tro_chuyen`.
- [x] 3.2 Giữ nguyên phần còn lại của văn bản, xử lý chuỗi giống nhãn có sẵn trong văn bản gốc; xác minh bằng scenario "Khối mã" và "Văn bản gốc đã có chuỗi giống nhãn"
  Đã xác minh (2026-12-09): test `khoi_ma`, `van_ban_goc_da_co_chuoi_giong_nhan`.
- [x] 3.3 Khôi phục: nhãn đúng, nhãn bị đổi cách viết, nhãn lạ; xác minh bằng các scenario của "Khôi phục câu trả lời" và test che rồi khôi phục cho lại văn bản gốc từng byte
  Đã xác minh (2026-12-09): test `khoi_phuc`, `llm_doi_cach_viet_nhan`, `nhan_la`, `che_roi_khoi_phuc_cho_lai_van_ban_goc`, và test đầu-cuối `che_roi_khoi_phuc_cho_lai_van_ban_goc` của `vietshield-cli` (so từng byte, có xuống dòng CRLF).
- [x] 3.4 Kiểu che theo loại: nhãn, che một phần, xóa hẳn; không lưu giá trị gốc với hai kiểu sau; xác minh bằng scenario "Che một phần số điện thoại"
  Đã xác minh (2026-12-09): test `che_mot_phan_so_dien_thoai`, `che_mot_phan_gia_tri_ngan`, `xoa_han`.
- [ ] 3.5 Bỏ che từng phát hiện, che thêm đoạn bôi chọn, áp dụng cho mọi chỗ cùng giá trị; xác minh bằng các scenario của "Xem trước và chỉnh trước khi dùng"
  Trạng thái (2026-12-09): thư viện đã xong, có test (`bo_che_phat_hien_sai`, `che_them_bang_tay`); màn hình Làm sạch có ô "Che" cho từng giá trị, áp dụng cho mọi chỗ cùng giá trị (test `bo_che_mot_gia_tri`). Giao diện chưa có thao tác che thêm đoạn bôi chọn.
- [ ] 3.6 Lưu phiên mã hóa (XChaCha20-Poly1305, khóa bảo vệ bằng DPAPI), hạn 24 giờ, xóa mọi phiên; ghi đè bộ nhớ khi đóng phiên; xác minh bằng các scenario của "Bảng nhãn chỉ nằm trên máy và có hạn" và "Tài khoản khác trên cùng máy"
  Trạng thái (2026-12-09): chưa làm. Bảng nhãn chỉ nằm trong bộ nhớ của phiên; `vietshield redact --map` ghi bảng nhãn dạng JSON KHÔNG mã hóa.

## 4. Cửa sổ Làm sạch và CLI che (`llm-guard-channels`, `batch-cli`)

- [ ] 4.1 Màn hình Làm sạch: ô văn bản gốc, xem trước có tô sáng nhãn, danh sách phát hiện, sao chép, ô khôi phục, nút Xóa, dòng nhắc đọc lại; xác minh bằng test UI cho các scenario của "Cửa sổ Làm sạch" và "Nói rõ giới hạn"
  Trạng thái (2026-12-09): màn hình đã có ô văn bản gốc, bản đã che, danh sách phát hiện, sao chép, mở file văn bản, ô khôi phục, Xóa phiên, kiểu che, dòng nhắc đọc lại. Logic có test trong `src/sanitize.rs` (7 test); đã mở ứng dụng với file mẫu và xem ảnh chụp. Chưa tô sáng nhãn trong bản xem trước; chưa có test UI tự động; chưa bấm thử "Sao chép" và ô khôi phục trên ứng dụng thật.
- [x] 4.2 `vietshield redact` và `vietshield restore`: file hoặc đầu vào chuẩn, `-o`, `--map`, `--types`, `--json`, mã thoát; xác minh bằng các scenario của "Lệnh che và khôi phục", "Đầu ra cho máy đọc", "Mã thoát ổn định"
  Đã xác minh (2026-12-09): 15 test đầu-cuối trong `crates/vietshield-cli/tests/cli.rs` cho "Che qua đường ống", "Che rồi khôi phục", "Không ghi bảng nhãn khi không yêu cầu", "Giới hạn loại", "JSON của lệnh che", "File không tồn tại", "Xem phiên bản". Phần của lệnh `scan` nằm ở task 5.7.

## 5. Bộ máy phát hiện và quét theo yêu cầu (`detection-engine`, `malware-scanning`)

- [ ] 5.1 Kiểu kết quả (mức, loại mối nguy, tên nhận diện, lớp), giao diện lớp phát hiện, chuỗi lớp dừng khi "Độc hại"; xác minh bằng unit test cho "Kết quả có ba mức và nêu rõ căn cứ"
  Trạng thái (2026-12-09): đã có kiểu `Verdict` (ba mức, loại mối nguy, tên, lớp, SHA-256), có test. Chưa có giao diện chung cho các lớp phát hiện và chuỗi lớp: bộ máy mới gọi thẳng lớp mã băm.
- [x] 5.2 Lớp mã băm: SHA-256 theo luồng, danh sách nhị phân đã sắp xếp, tìm nhị phân; nhận diện EICAR; xác minh bằng scenario "Khớp mã băm", "File 4 GB", "Tự kiểm tra", với nội dung EICAR ghép lúc chạy
  Đã xác minh (2026-12-09): test `khop_ma_bam`, `doc_theo_luong_cho_cung_ket_qua`, `noi_dung_eicar_trong_bo_nho_bi_phat_hien`, tự kiểm tra `self_test` (lệnh `vietshield status`). Luồng lớn được thử với 256 MB sinh lúc đọc (`luong_lon_khong_nap_ca_vao_bo_nho`), chưa thử file 4 GB trên đĩa.
- [ ] 5.3 Điều phối quét: duyệt thư mục, nhóm luồng, tiến độ, tạm dừng, hủy, file không đọc được; xác minh bằng các scenario của "Tiến độ, tạm dừng và hủy" và "File không đọc được không làm dừng lượt quét"
  Trạng thái (2026-12-09): duyệt thư mục, tiến độ, tạm dừng, hủy, file không đọc được đã xong, có test (`quet_thu_muc_ke_ca_thu_muc_con`, `tam_dung_roi_tiep_tuc`, `huy_giua_chung_giu_ket_qua_da_co`, `duong_dan_khong_ton_tai_khong_lam_dung_luot_quet`, và 3 test của `src/scanjob.rs`). Lượt quét chạy một luồng, chưa có nhóm luồng.
- [ ] 5.4 Quét nhanh, quét toàn bộ, quét tùy chọn (hộp thoại, kéo thả); màn hình kết quả; xác minh bằng các scenario của "Quét nhanh" và "Quét toàn bộ và quét tùy chọn"
  Trạng thái (2026-12-09): quét tùy chọn (hộp thoại chọn thư mục, chọn file, tham số dòng lệnh) và màn hình kết quả đã có; đã mở ứng dụng quét thử thư mục `openspec` (23 file). Kéo thả đã viết mã nhưng chưa thử. Chưa có quét nhanh và quét toàn bộ.
- [ ] 5.5 Bộ nhớ đệm kết quả (`redb`), hết hiệu lực khi dữ liệu nhận diện đổi; xác minh bằng các scenario của "Không quét lại file không đổi"
- [ ] 5.6 Cô lập lỗi khi phân tích file; xác minh bằng bộ 10.000 file đảo bit ngẫu nhiên và scenario "File PE hỏng cấu trúc"
  Trạng thái (2026-12-09): mỗi file được quét trong `catch_unwind`. Chưa có bộ 10.000 file đảo bit; lớp mã băm không phân tích cấu trúc file nên chưa có gì để hỏng.
- [ ] 5.7 `vietshield scan` (đường dẫn, `--quick`, `--action`, `--json`, mã thoát); xác minh bằng các scenario của "Lệnh quét"
  Trạng thái (2026-12-09): `vietshield scan <đường dẫn> [--json] [--action report]` đã chạy, có test đầu-cuối (`quet_thu_muc_sach`, `cach_ly_chua_co_thi_bao_loi_ro_rang`, `file_khong_ton_tai_la_loi`). Chưa có `--quick`; `--action quarantine` trả lỗi vì chưa có kho cách ly; mã thoát 1 khi có mối nguy chưa được thử đầu-cuối (không ghi file EICAR ra đĩa trên máy phát triển).

## 6. Luật YARA và phân tích tĩnh (`detection-engine`)

- [ ] 6.1 Tích hợp `yara-x`: nạp mã nguồn luật, biên dịch trên máy, đọc mức và loại từ siêu dữ liệu, bỏ qua luật hỏng; xác minh bằng scenario "Khớp luật" và "Luật hỏng"
- [ ] 6.2 Phân tích tĩnh: đuôi kép, entropy section PE, script mã hóa hoặc tải rồi chạy, macro Office tự chạy, LNK; chỉ kết luận "Nghi ngờ"; xác minh bằng các scenario của "Lớp phân tích tĩnh chỉ kết luận Nghi ngờ" trên file lành tính tự tạo
- [ ] 6.3 Hỏi người dùng với kết quả "Nghi ngờ" (cách ly, bỏ qua, loại trừ); xác minh bằng scenario "Không tự cách ly file nghi ngờ"

## 7. File nén, lịch quét, menu chuột phải (`malware-scanning`)

- [ ] 7.1 Quét trong ZIP, 7z, TAR, GZIP; lồng 3 lớp; giới hạn chống bom nén; RAR và file có mật khẩu; xác minh bằng các scenario của "Quét bên trong file nén"
- [ ] 7.2 Lịch quét theo ngày, tuần; chạy bù khi lỡ; hoãn khi dùng pin; xác minh bằng các scenario của "Quét theo lịch" với đồng hồ giả
- [ ] 7.3 Menu chuột phải "Quét bằng VietShield", chỉ đăng ký khi người dùng bật; xác minh bằng scenario "Menu chuột phải" và "Chưa đồng ý menu chuột phải"
  Trạng thái (2026-12-09): `vietshield-app <đường dẫn...>` đã mở thẳng màn hình Quét và quét các đường dẫn đó (test `duong_dan_thi_mo_man_hinh_quet`). Chưa đăng ký menu chuột phải.

## 8. Cách ly (`quarantine`)

- [ ] 8.1 Kho cách ly mã hóa theo luồng, siêu dữ liệu, thao tác nguyên tử; xác minh bằng các scenario của "Cách ly vô hiệu hóa file" và "Cách ly là nguyên tử" (dừng tiến trình giữa chừng)
- [ ] 8.2 Khôi phục (trùng tên, thư mục gốc mất, thêm loại trừ), xóa vĩnh viễn, tự xóa theo hạn; xác minh bằng các scenario của "Khôi phục" và "Xóa vĩnh viễn và tự xóa theo hạn"
- [ ] 8.3 Danh sách loại trừ theo đường dẫn và SHA-256, áp dụng trước mọi lớp; xác minh bằng các scenario của "Danh sách loại trừ" và "Loại trừ được tôn trọng ở mọi lớp"
- [ ] 8.4 Xử lý file không cách ly được (bị khóa, chỉ đọc); xác minh bằng các scenario của "File không cách ly được"
- [ ] 8.5 Màn hình Cách ly và `vietshield quarantine list|restore|delete`; xác minh bằng scenario "Cách ly bằng CLI, khôi phục bằng ứng dụng" và "Xóa trong script"

## 9. Cập nhật dữ liệu nhận diện (`threat-updates`)

- [ ] 9.1 Định dạng gói dữ liệu, công cụ dựng gói từ các nguồn đã khai trong `third_party/native.toml`, dữ liệu nền đi kèm bản cài; xác minh bằng scenario "Máy chưa từng có mạng"
- [ ] 9.2 Kho TUF đọc bằng `tough`: kiểm chữ ký, hết hạn, chống quay lui; áp dụng nguyên tử; xác minh bằng các scenario của "Dữ liệu cập nhật phải có chữ ký hợp lệ" và "Cập nhật là nguyên tử" với kho TUF thử
- [ ] 9.3 Cập nhật theo chu kỳ, "Cập nhật ngay", nhập `.fsdata`, hiện phiên bản và tuổi dữ liệu; xác minh bằng các scenario còn lại của `threat-updates`
- [ ] 9.4 Từ chối thành phần thực thi trong gói; yêu cầu cập nhật không kèm thông tin máy; xác minh bằng scenario "Gói có tệp chạy" và "Kiểm tra lưu lượng cập nhật"

## 10. Bảo vệ thời gian thực (`realtime-protection`)

- [ ] 10.1 Canh thư mục bằng `notify`, chờ file ngừng ghi, hàng đợi ưu tiên thấp; xác minh bằng các scenario của "Canh thư mục rủi ro" và "Chạy nền nhẹ"
- [ ] 10.2 Ổ rời (`WM_DEVICECHANGE`), cảnh báo `autorun.inf`; xác minh bằng các scenario của "Ổ đĩa rời" với ổ ảo
- [ ] 10.3 Theo dõi mục khởi động cùng máy (khóa `Run`, thư mục Startup, Scheduled Tasks); xác minh bằng các scenario của "Mục khởi động cùng máy"
- [ ] 10.4 Bật, tắt, tạm dừng có thời hạn; đoạn giải thích giới hạn; trạng thái Microsoft Defender; xác minh bằng các scenario của "Bật, tắt và tạm dừng có thời hạn" và "Nói rõ giới hạn"

## 11. Kênh clipboard và file (`llm-guard-channels`)

- [ ] 11.1 Phím tắt toàn cục che clipboard, thông báo số lượng theo loại; xác minh bằng các scenario của "Phím tắt che clipboard"
- [ ] 11.2 Canh clipboard, nhận ra đích LLM theo tiến trình và tiêu đề cửa sổ, thông báo "Che rồi dán"; xác minh bằng các scenario của "Canh clipboard khi chuyển sang ứng dụng LLM" với cửa sổ thử
- [ ] 11.3 Chế độ nghiêm ngặt: tự thay và trả lại clipboard; xác minh bằng các scenario của "Chế độ nghiêm ngặt"
- [ ] 11.4 Danh sách đích LLM: mặc định từ dữ liệu, thêm, bớt, tắt; xác minh bằng các scenario của "Danh sách đích LLM"
- [ ] 11.5 Làm sạch file văn bản thuần và `.docx`, hậu tố `.da-che`, từ chối loại không hỗ trợ; xác minh bằng các scenario của "Làm sạch file" và mở file `.docx` kết quả bằng trình soạn thảo
  Trạng thái (2026-12-09): chưa làm. Hiện có thể mở file văn bản trong màn hình Làm sạch, hoặc dùng `vietshield redact a.txt -o a.da-che.txt`.

## 12. AMSI và cổng API cục bộ (`detection-engine`, `llm-guard-channels`)

- [ ] 12.1 Lớp AMSI qua `AmsiScanBuffer`, bỏ qua khi không có nhà cung cấp; xác minh bằng các scenario của "Phối hợp với trình diệt virus của hệ điều hành"
- [ ] 12.2 Cổng API cục bộ trên loopback: dạng OpenAI và Anthropic, che yêu cầu, chuyển tiếp qua `rustls`, khôi phục phản hồi; xác minh bằng scenario "Yêu cầu qua cổng" và "Kết nối từ máy khác" với máy chủ giả
- [ ] 12.3 Khôi phục phản hồi truyền theo luồng khi nhãn bị chia mảnh; xác minh bằng scenario "Nhãn bị chia khi truyền theo luồng" và test chia mảnh ở mọi vị trí
- [ ] 12.4 Không lưu header xác thực, chỉ chuyển tiếp tới máy chủ đã cấu hình, không cài chứng thư gốc; xác minh bằng các scenario của "Cổng API không giữ khóa của người dùng" và "Không chặn bắt kết nối mã hóa"

## 13. Tổng quan, lịch sử, thông báo, cài đặt (`protection-dashboard`)

- [ ] 13.1 Màn hình tổng quan ba trạng thái kèm lý do và nút xử lý; hai khu vực chức năng; xác minh bằng các scenario của "Màn hình tổng quan" và "Hai khu vực chức năng rõ ràng"
  Trạng thái (2026-12-09): màn hình Tổng quan liệt kê lớp đang hoạt động và lớp chưa có, kèm nút mở Quét và Làm sạch. Chưa có ba trạng thái tổng hợp, vì bản 1.0 chưa có bảo vệ thời gian thực để báo.
- [ ] 13.2 Lịch sử sự kiện: ghi, lọc, xuất; xác minh bằng các scenario của "Lịch sử sự kiện"
- [ ] 13.3 Thông báo hệ điều hành, bật tắt từng loại; xác minh bằng các scenario của "Thông báo"
- [ ] 13.4 Chạy nền, biểu tượng khay, một bản cho mỗi người dùng, khởi động cùng Windows khi đồng ý; xác minh bằng các scenario của "Chạy nền và biểu tượng khay" và "Mở lần thứ hai"
- [ ] 13.5 Màn hình Cài đặt đủ các mục, hiệu lực ngay, đưa về mặc định; xác minh bằng các scenario của "Cài đặt"
- [ ] 13.6 Dùng bằng bàn phím, tên cho trình đọc màn hình, trạng thái không chỉ bằng màu; xác minh bằng các scenario của "Giao diện dùng được bằng bàn phím và trình đọc màn hình"
  Trạng thái (2026-12-09): các nút và ô nhập đã lộ ra cho UI Automation (đã liệt kê bằng công cụ UIA), ô nhập có tên theo nhãn. Chưa thử đi hết ứng dụng chỉ bằng bàn phím và chưa thử trình đọc màn hình.
- [ ] 13.7 Giao diện tiếng Việt và tiếng Anh, đổi không cần cài lại; xác minh bằng scenario "Đổi ngôn ngữ"

## 14. Quyền riêng tư của chính VietShield (`data-privacy`)

- [ ] 14.1 Test quét thư mục dữ liệu tìm giá trị nhạy cảm đã biết trước sau khi che, quét, dùng cổng API; xác minh bằng các scenario của "Nhật ký và lịch sử không chứa giá trị nhạy cảm"
- [ ] 14.2 Test không có kết nối mạng khi quét, che, cách ly; khi tắt cập nhật và cổng API; xác minh bằng các scenario của "Xử lý trên máy" và "Mạng chỉ dùng cho hai việc đã nêu"
- [ ] 14.3 Xin nâng quyền có giải thích, chỉ khi cần; xác minh bằng các scenario của "Quyền tối thiểu"
- [ ] 14.4 "Xóa mọi dữ liệu của VietShield" và trang "Dữ liệu VietShield lưu"; xác minh bằng các scenario của "Người dùng xóa được mọi dữ liệu"

## 15. Nền tảng và hiệu năng (`platform-support`, `performance`)

- [ ] 15.1 Chạy trên Windows 10 bản 1909 và Windows 11; DPI cao; đường dẫn tiếng Việt và dài hơn 260 ký tự; xác minh bằng các scenario của `platform-support` trên hai máy thật hoặc máy ảo
  Trạng thái (2026-12-09): ứng dụng dựng và mở được trên Windows 10 Pro 1909 (build 18363), tỉ lệ hiển thị 100%. Chưa thử Windows 11, DPI cao và đường dẫn dài hơn 260 ký tự.
- [ ] 15.2 Chạy song song với Microsoft Defender: file bị Defender xử lý trước, cài đặt Defender không đổi; xác minh bằng các scenario của "Chạy song song với trình diệt virus khác"
- [ ] 15.3 Bộ đo hiệu năng trong CI: tốc độ quét, quét lại, bộ nhớ, tốc độ che, độ trễ cổng API, khởi động; xác minh mọi ngưỡng trong `performance` đạt trên máy tham chiếu
- [ ] 15.4 Đo tải khi chạy nền 10 phút (CPU dưới 1%, bộ nhớ dưới 150 MB); xác minh bằng scenario "Nghỉ"

## 16. Đóng gói, phát hành và tích hợp F-Eco (`build-and-release`, `feco-integration`, `dependency-licensing`)

- [ ] 16.1 Manifest `f-app.toml`; xác minh bằng `f-dev validate --manifest f-app.toml` và scenario "Phiên bản khớp nhau"
  Trạng thái (2026-12-09): đã viết `f-app.toml`; `release.ps1` kiểm phiên bản trùng với `Cargo.toml` và `vietshield --version`. Chưa chạy `f-dev validate` (máy này chưa có `f-dev`); chưa rõ `privacy_policy` có bắt buộc không (QUESTIONS.md, câu 8).
- [ ] 16.2 `scripts/release.ps1` tạo `dist/<phiên bản>/` đủ bố cục, `SHA256SUMS.txt`, `THIRD_PARTY_NOTICES` (`cargo-about`), SBOM (`cargo-cyclonedx`); xác minh bằng các scenario của "Bố cục một bản phát hành" và "Danh sách khớp bản phát hành"
  Trạng thái (2026-12-11): `release.ps1 -DryRun` tạo `dist\1.0.0-dev\` gồm `windows-x64\` (hai tệp chạy, `licenses\`, `f-app.toml`), file nén 7,5 MB, `SHA256SUMS.txt` (đã đối chiếu mã băm file nén), `THIRD_PARTY_NOTICES`, `sbom.cdx.json` (253 thành phần). Khác với task: danh sách và SBOM lập từ `cargo tree`, chưa dùng `cargo-about` và `cargo-cyclonedx`, nên chưa kèm nguyên văn license của từng crate; chưa có thư mục dữ liệu nhận diện nền vì dữ liệu được biên dịch vào tệp chạy; chưa thử trên máy sạch.
- [ ] 16.3 Ký Authenticode trong quy trình phát hành, bản chưa ký có hậu tố `-unsigned`; xác minh bằng các scenario của "Ký mã trước khi nộp vào F-Store"
  Trạng thái (2026-12-09): bản chưa ký mang hậu tố `-unsigned` (đã thấy khi dựng thử). Nhánh ký bằng `Set-AuthenticodeSignature` đã viết nhưng chưa chạy lần nào vì chưa có chứng thư (QUESTIONS.md, câu 3).
- [ ] 16.4 Lệnh dọn dẹp trước khi gỡ; cập nhật giữ dữ liệu; xác minh bằng các scenario của "Cập nhật và gỡ không làm mất bảo vệ hay để lại rác"
- [ ] 16.5 Mục "Giới thiệu → Giấy phép bên thứ ba" và `vietshield --licenses`; xác minh bằng các scenario của "Ghi công và thông báo license"
- [ ] 16.6 Rà soát trước phát hành: trình diệt virus quét kho mã không phát hiện gì, dữ liệu thử là giả, không có bí mật; xác minh bằng các scenario của "Kho mã không chứa mã độc thật" và "Không có bí mật trong kho mã"
- [ ] 16.7 Thay đổi `vietshield-integration` trong kho `f-ecosystem`: quét bằng `feco-codescan`, `integrations/vietshield/` (README, NOTICE, SCAN, `build.sh` dựng ra ổ E), `scripts/dev-apps.sh vietshield`; xác minh bằng các scenario "Quét trước tích hợp", "Gói đủ giấy phép", "Cài và mở"
