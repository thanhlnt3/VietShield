//! Trạng thái của màn hình Làm sạch (specs/llm-redaction, specs/llm-guard-channels), tách khỏi
//! egui để kiểm thử được.
//!
//! Có hai phiên: `committed` giữ các nhãn đã rời ứng dụng (đã sao chép), `preview` là bản nháp
//! tính lại mỗi lần văn bản đổi. Nhờ vậy nhãn đã gửi cho LLM không đổi số khi người dùng gõ
//! thêm, còn nhãn chưa gửi thì không để lại rác trong bảng nhãn.

use vietshield_privacy::redact::normalize_value;
use vietshield_privacy::{Confidence, Detector, Kind, MaskStyle, RedactedItem, Session};

/// Một dòng trong danh sách phát hiện: một giá trị nhạy cảm, có thể xuất hiện nhiều lần.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub kind: Kind,
    /// Giá trị như người dùng viết ở lần xuất hiện đầu tiên.
    pub value: String,
    pub label: Option<String>,
    pub confidence: Confidence,
    /// `false` nếu người dùng đã chọn không che giá trị này.
    pub masked: bool,
    pub count: usize,
}

#[derive(Debug, Clone, Default)]
pub struct SanitizeState {
    /// Văn bản gốc người dùng dán vào.
    pub input: String,
    /// Bản đã che, an toàn để sao chép.
    pub output: String,
    pub items: Vec<RedactedItem>,
    pub detector: Detector,
    style: MaskStyle,
    committed: Session,
    preview: Session,
    /// Câu trả lời của LLM, còn chứa nhãn.
    pub reply: String,
    /// Câu trả lời sau khi thay nhãn về giá trị thật.
    pub restored: String,
    /// Nhãn trong câu trả lời mà phiên này không biết.
    pub unknown: Vec<String>,
}

impl SanitizeState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Tính lại bản đã che. Gọi sau mỗi thay đổi của văn bản gốc hoặc của thiết lập.
    pub fn refresh(&mut self) {
        let findings = self.detector.detect(&self.input);
        let mut preview = self.committed.clone();
        let redaction = preview.redact(&self.input, &findings);
        self.output = redaction.text;
        self.items = redaction.items;
        self.preview = preview;
    }

    /// Ghi nhận rằng bản đã che vừa rời ứng dụng: từ đây các nhãn của nó được giữ nguyên.
    pub fn commit(&mut self) {
        self.committed = self.preview.clone();
    }

    pub fn style(&self) -> MaskStyle {
        self.style
    }

    /// Đổi kiểu che cho mọi loại.
    pub fn set_style(&mut self, style: MaskStyle) {
        self.style = style;
        for kind in Kind::ALL {
            self.committed.styles.insert(kind, style);
        }
        self.refresh();
    }

    /// Bật hoặc tắt việc che một giá trị cụ thể (người dùng xác nhận đó không phải bí mật).
    pub fn set_masked(&mut self, kind: Kind, value: &str, masked: bool) {
        self.committed.set_excluded(kind, value, !masked);
        self.refresh();
    }

    /// Bật hoặc tắt một loại thông tin.
    pub fn set_kind_enabled(&mut self, kind: Kind, enabled: bool) {
        if enabled {
            self.detector.enabled.insert(kind);
        } else {
            self.detector.enabled.remove(&kind);
        }
        self.refresh();
    }

    /// Danh sách phát hiện, gộp các lần xuất hiện của cùng một giá trị.
    pub fn rows(&self) -> Vec<Row> {
        let mut rows: Vec<(String, Row)> = Vec::new();
        for item in &self.items {
            let Some(value) = self.input.get(item.finding.start..item.finding.end) else {
                continue;
            };
            let key = normalize_value(item.finding.kind, value);
            match rows.iter_mut().find(|(k, r)| r.kind == item.finding.kind && *k == key) {
                Some((_, row)) => {
                    row.count += 1;
                    row.confidence = row.confidence.max(item.finding.confidence);
                }
                None => rows.push((
                    key,
                    Row {
                        kind: item.finding.kind,
                        value: value.to_string(),
                        label: item.label.clone(),
                        confidence: item.finding.confidence,
                        masked: !item.excluded,
                        count: 1,
                    },
                )),
            }
        }
        rows.into_iter().map(|(_, row)| row).collect()
    }

    /// Số thông tin đang được che trong bản xem trước.
    pub fn masked_count(&self) -> usize {
        self.items.iter().filter(|i| !i.excluded).count()
    }

    /// Số nhãn phiên này đang giữ (kể cả bản nháp).
    pub fn label_count(&self) -> usize {
        self.preview.entries().len()
    }

    /// Thay nhãn trong câu trả lời của LLM về giá trị thật.
    pub fn restore_reply(&mut self) {
        let restored = self.preview.restore(&self.reply);
        self.restored = restored.text;
        self.unknown = restored.unknown;
    }

    /// Xóa phiên: văn bản, bảng nhãn và kết quả. Thiết lập loại và kiểu che được giữ lại.
    pub fn clear(&mut self) {
        self.input.clear();
        self.output.clear();
        self.items.clear();
        self.reply.clear();
        self.restored.clear();
        self.unknown.clear();
        self.committed.clear();
        self.preview.clear();
        let style = self.style;
        for kind in Kind::ALL {
            self.committed.styles.insert(kind, style);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Địa chỉ dùng tên miền dành riêng cho ví dụ (RFC 2606), không phải dữ liệu thật.
    const A: &str = "an@example.com";
    const B: &str = "binh@example.org";

    #[test]
    fn nhan_da_sao_chep_giu_nguyen_so() {
        let mut s = SanitizeState::new();
        s.input = format!("Gửi {A} nhé");
        s.refresh();
        assert_eq!(s.output, "Gửi [EMAIL_1] nhé");
        s.commit();

        // Thêm một địa chỉ khác đứng TRƯỚC: địa chỉ cũ vẫn là EMAIL_1.
        s.input = format!("Hỏi {B} rồi gửi {A} nhé");
        s.refresh();
        assert_eq!(s.output, "Hỏi [EMAIL_2] rồi gửi [EMAIL_1] nhé");
    }

    #[test]
    fn ban_nhap_khong_de_lai_nhan_thua() {
        let mut s = SanitizeState::new();
        s.input = format!("Gửi {A}");
        s.refresh();
        s.input = format!("Gửi {B}");
        s.refresh();
        assert_eq!(s.output, "Gửi [EMAIL_1]");
        assert_eq!(s.label_count(), 1);
    }

    #[test]
    fn khoi_phuc_cau_tra_loi() {
        let mut s = SanitizeState::new();
        s.input = format!("Gửi {A}");
        s.refresh();
        s.commit();
        s.reply = "Đã soạn thư cho [EMAIL_1] và [EMAIL_9].".to_string();
        s.restore_reply();
        assert_eq!(s.restored, format!("Đã soạn thư cho {A} và [EMAIL_9]."));
        assert_eq!(s.unknown, vec!["[EMAIL_9]".to_string()]);
    }

    #[test]
    fn bo_che_mot_gia_tri() {
        let mut s = SanitizeState::new();
        s.input = format!("{A} và {B}, nhắc lại {A}");
        s.refresh();
        let rows = s.rows();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].count, 2);
        assert!(rows.iter().all(|r| r.masked));

        s.set_masked(Kind::Email, A, false);
        assert!(s.output.starts_with(A));
        assert!(!s.output.contains(B));
        assert_eq!(s.masked_count(), 1);
        assert!(!s.rows()[0].masked);

        s.set_masked(Kind::Email, A, true);
        assert!(!s.output.contains(A));
    }

    #[test]
    fn tat_mot_loai() {
        let mut s = SanitizeState::new();
        s.input = format!("Gửi {A}");
        s.set_kind_enabled(Kind::Email, false);
        assert_eq!(s.output, s.input);
        s.set_kind_enabled(Kind::Email, true);
        assert_eq!(s.output, "Gửi [EMAIL_1]");
    }

    #[test]
    fn doi_kieu_che() {
        let mut s = SanitizeState::new();
        s.input = format!("Gửi {A}");
        s.set_style(MaskStyle::Remove);
        assert!(!s.output.contains(A));
        assert!(!s.output.contains("[EMAIL_1]"));
        s.set_style(MaskStyle::Label);
        assert_eq!(s.output, "Gửi [EMAIL_1]");
    }

    #[test]
    fn xoa_phien_xoa_bang_nhan() {
        let mut s = SanitizeState::new();
        s.input = format!("Gửi {A}");
        s.refresh();
        s.commit();
        s.clear();
        assert!(s.input.is_empty() && s.output.is_empty());
        assert_eq!(s.label_count(), 0);
        s.reply = "[EMAIL_1]".to_string();
        s.restore_reply();
        assert_eq!(s.restored, "[EMAIL_1]");
    }
}
