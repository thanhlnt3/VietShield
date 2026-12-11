# Câu hỏi còn mở

Chỗ nào spec chưa rõ thì ghi ở đây, không tự đoán (xem `AGENTS.md`). Khi có câu trả lời, cập nhật spec hoặc `design.md` rồi xóa câu hỏi.

## Cần người quyết định

1. **Nguồn dữ liệu nhận diện.** Nguồn nào được duyệt? Đề xuất: MalwareBazaar của abuse.ch (CC0) cho mã băm; bộ luật YARA chỉ lấy luật có license trong danh sách cho phép. Bộ luật dùng Detection Rule License cần ngoại lệ trong `third_party/license-exceptions.toml`. Chừng nào chưa có nguồn, dữ liệu nền chỉ có mẫu thử EICAR và lượt quét không phát hiện được mã độc thật.
2. **Kho TUF của dữ liệu nhận diện** đặt ở đâu: máy chủ F-Eco hay GitHub Releases? Ai giữ khóa gốc?
3. **Chứng thư ký mã Authenticode** lấy ở đâu? Thiếu nó thì gói không nộp được vào F-Store, và trình diệt virus khác dễ báo nhầm một tệp chạy chưa ký có chức năng quét.
4. **Tên "VietShield"** (đổi từ "F-Shield" ngày 2026-12-11) chưa được tra cứu nhãn hiệu. Cần tra cứu trước khi phát hành công khai.
5. **Tiện ích trình duyệt** (Chrome, Edge) có cần ở bản 2.0 để nhận đúng trang LLM theo URL không?
6. **Đăng nhập F-Eco.** VietShield có cần đăng nhập không (ví dụ để đồng bộ từ điển riêng giữa các máy)? Thiết kế hiện tại không xin scope nào.
7. **Mô hình học máy (NER)** cho tên người và địa chỉ có đưa vào bản sau không, và chấp nhận bộ cài nặng thêm bao nhiêu?

## Phát sinh khi viết mã bản 1.0

8. **Trường bắt buộc của `f-app.toml`.** Ví dụ trong `docs/integration-guide.md` của F-Eco có `privacy_policy`. Trường này có bắt buộc với app không xin scope nào không? Manifest hiện chưa có vì chưa có địa chỉ trang chính sách. Chưa chạy được `f-dev validate` trên máy này (chưa có `f-dev`).
9. **Độ tin cậy của phát hiện dựa trên ngữ cảnh.** `design.md` (D9) mô tả phát hiện nhờ từ khóa đứng gần (CMND, BHXH, hộ chiếu, CVV, OTP) có độ tin cậy thấp hơn phát hiện có số kiểm tra. Mã hiện trả về mức "cao" cho các loại này khi có từ khóa. Giữ như mã hay hạ xuống "trung bình"? Việc này đổi thứ tự ưu tiên khi hai phát hiện chồng nhau.
10. **Điều khoản dùng file thử EICAR.** Dự án chỉ chứa mã băm SHA-256 của file thử và ghép chuỗi lúc chạy trong test. Cần xác nhận điều khoản của EICAR cho phép việc này trong sản phẩm phân phối.
11. **Tên thiết bị dành riêng của Windows** (`CON`, `NUL`, `COM1`...). Lượt quét nên báo các đường dẫn này là "không quét được" hay bỏ qua im lặng? Spec `malware-scanning` chưa nói.
