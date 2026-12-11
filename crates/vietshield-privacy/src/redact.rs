//! Che bằng nhãn `[LOẠI_N]` và khôi phục (specs/llm-redaction, design.md D9).
//!
//! Một [`Session`] giữ bảng nhãn của một phiên: cùng một giá trị luôn nhận cùng một nhãn,
//! qua nhiều lần che liên tiếp. Bảng nhãn chỉ nằm trong bộ nhớ; chỉ khi người gọi yêu cầu
//! ([`Session::to_json`]) nó mới được đưa ra ngoài.

use crate::detect::Finding;
use crate::fold::Folded;
use crate::kind::Kind;
use crate::validate;
use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

/// Kiểu che cho một loại thông tin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MaskStyle {
    /// Thay bằng nhãn `[LOẠI_N]`. Khôi phục được.
    #[default]
    #[serde(rename = "label")]
    Label,
    /// Giữ vài ký tự đầu và cuối, ví dụ `091*****78`. Không khôi phục được.
    #[serde(rename = "partial")]
    Partial,
    /// Xóa hẳn. Không khôi phục được.
    #[serde(rename = "remove")]
    Remove,
}

/// Một dòng của bảng nhãn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub label: String,
    pub kind: Kind,
    /// Giá trị gốc, theo cách viết gặp đầu tiên.
    pub value: String,
}

/// Một phát hiện đã được xử lý trong lần che.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedactedItem {
    pub finding: Finding,
    /// Nhãn của giá trị. `None` với kiểu che một phần và xóa hẳn.
    pub label: Option<String>,
    /// Chuỗi đã đặt vào văn bản thay cho giá trị gốc.
    pub replacement: String,
    /// Người dùng đã bỏ che giá trị này: văn bản giữ nguyên giá trị gốc.
    pub excluded: bool,
}

/// Kết quả một lần che.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redaction {
    pub text: String,
    pub items: Vec<RedactedItem>,
}

/// Kết quả một lần khôi phục.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restored {
    pub text: String,
    /// Các nhãn có dạng hợp lệ nhưng không có trong bảng nhãn; được giữ nguyên trong `text`.
    pub unknown: Vec<String>,
}

/// Bảng nhãn ở dạng lưu ra file (`vietshield redact --map`).
#[derive(Debug, Serialize, Deserialize)]
struct SessionFile {
    version: u32,
    entries: Vec<Entry>,
    #[serde(default)]
    reserved: Vec<String>,
}

/// Phiên che: bảng nhãn, kiểu che theo loại, và các giá trị người dùng đã bỏ che.
#[derive(Debug, Clone, Default)]
pub struct Session {
    entries: Vec<Entry>,
    index: HashMap<(Kind, String), usize>,
    counters: HashMap<Kind, u32>,
    /// Chuỗi trông như nhãn đã có sẵn trong văn bản gốc. Không bao giờ được cấp cho giá trị thật,
    /// và không bị thay khi khôi phục.
    reserved: BTreeSet<String>,
    /// Kiểu che theo loại. Loại không có ở đây dùng [`MaskStyle::Label`].
    pub styles: HashMap<Kind, MaskStyle>,
    excluded: HashSet<(Kind, String)>,
}

/// Mẫu nhận ra nhãn, kể cả khi LLM đổi nhẹ cách viết: `[ cccd_1 ]`, `[Tai_Khoan_2]`.
fn label_pattern() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\[\s*([a-z]+(?:_[a-z]+)*)\s*_\s*(\d{1,6})\s*\]").expect("mẫu regex cố định phải hợp lệ")
    })
}

/// Dạng chuẩn `[LOẠI_N]` của một lần khớp `label_pattern`, và loại nếu mã loại hợp lệ.
fn canonical(caps: &Captures) -> (String, Option<Kind>) {
    let code = caps[1].to_ascii_uppercase();
    let n: u32 = caps[2].parse().unwrap_or(0);
    (format!("[{code}_{n}]"), Kind::from_code(&code))
}

/// Khóa so sánh của một giá trị: hai cách viết của cùng một giá trị cho cùng một khóa.
pub fn normalize_value(kind: Kind, value: &str) -> String {
    let digits = || value.chars().filter(char::is_ascii_digit).collect::<String>();
    match kind {
        Kind::Cccd | Kind::Cmnd | Kind::Mst | Kind::Bhxh | Kind::The | Kind::TaiKhoan | Kind::Cvv | Kind::Otp => {
            digits()
        }
        Kind::Sdt => {
            let d = digits();
            validate::phone(&d).unwrap_or(d)
        }
        Kind::Email | Kind::HoChieu => value.to_lowercase(),
        Kind::Ten | Kind::DiaChi | Kind::Rieng => {
            Folded::new(value).lower().split_whitespace().collect::<Vec<_>>().join(" ")
        }
        Kind::MatKhau | Kind::KhoaApi | Kind::KhoaRieng => value.to_string(),
    }
}

/// Che một phần: giữ 3 ký tự đầu và 2 ký tự cuối. Giá trị ngắn thì che hết.
fn mask_partial(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let n = chars.len();
    if n <= 5 {
        return "*".repeat(n);
    }
    let mut out = String::with_capacity(value.len());
    out.extend(&chars[..3]);
    out.extend(std::iter::repeat_n('*', n - 5));
    out.extend(&chars[n - 2..]);
    out
}

impl Session {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bảng nhãn hiện tại, theo thứ tự cấp nhãn.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Bỏ che (hoặc che lại) một giá trị ở mọi chỗ nó xuất hiện. Nhãn của giá trị vẫn được giữ chỗ,
    /// nên số thứ tự của các nhãn khác không đổi.
    pub fn set_excluded(&mut self, kind: Kind, value: &str, excluded: bool) {
        let key = (kind, normalize_value(kind, value));
        if excluded {
            self.excluded.insert(key);
        } else {
            self.excluded.remove(&key);
        }
    }

    pub fn is_excluded(&self, kind: Kind, value: &str) -> bool {
        self.excluded.contains(&(kind, normalize_value(kind, value)))
    }

    fn style(&self, kind: Kind) -> MaskStyle {
        self.styles.get(&kind).copied().unwrap_or_default()
    }

    fn label_for(&mut self, kind: Kind, value: &str) -> String {
        let key = (kind, normalize_value(kind, value));
        if let Some(&i) = self.index.get(&key) {
            return self.entries[i].label.clone();
        }
        let counter = self.counters.entry(kind).or_insert(0);
        let label = loop {
            *counter += 1;
            let candidate = format!("[{}_{}]", kind.code(), counter);
            if !self.reserved.contains(&candidate) {
                break candidate;
            }
        };
        self.index.insert(key, self.entries.len());
        self.entries.push(Entry { label: label.clone(), kind, value: value.to_string() });
        label
    }

    /// Che `text` theo các phát hiện đã cho (xếp theo vị trí, không chồng nhau, như kết quả của
    /// [`crate::Detector::detect`]). Phần ngoài các phát hiện được giữ nguyên từng ký tự.
    pub fn redact(&mut self, text: &str, findings: &[Finding]) -> Redaction {
        // Chỉ nhận phát hiện hợp lệ: trong văn bản, trên ranh giới ký tự, không chồng đoạn trước.
        let mut valid: Vec<Finding> = Vec::with_capacity(findings.len());
        let mut cursor = 0;
        for f in findings {
            let ok = f.start >= cursor
                && f.end > f.start
                && f.end <= text.len()
                && text.is_char_boundary(f.start)
                && text.is_char_boundary(f.end);
            if ok {
                valid.push(*f);
                cursor = f.end;
            }
        }

        // Chuỗi trông như nhãn có sẵn trong phần không bị che: giữ chỗ để không cấp trùng và
        // không khôi phục nhầm.
        let mut cursor = 0;
        for f in valid.iter().map(|f| (f.start, f.end)).chain([(text.len(), text.len())]) {
            for caps in label_pattern().captures_iter(&text[cursor..f.0]) {
                let (label, kind) = canonical(&caps);
                if kind.is_some() && !self.entries.iter().any(|e| e.label == label) {
                    self.reserved.insert(label);
                }
            }
            cursor = f.1;
        }

        let mut out = String::with_capacity(text.len());
        let mut items = Vec::with_capacity(valid.len());
        let mut cursor = 0;
        for f in valid {
            out.push_str(&text[cursor..f.start]);
            let value = &text[f.start..f.end];
            let excluded = self.is_excluded(f.kind, value);
            let (label, replacement) = match self.style(f.kind) {
                MaskStyle::Label => {
                    let label = self.label_for(f.kind, value);
                    (Some(label.clone()), label)
                }
                MaskStyle::Partial => (None, mask_partial(value)),
                MaskStyle::Remove => (None, String::new()),
            };
            if excluded {
                out.push_str(value);
            } else {
                out.push_str(&replacement);
            }
            items.push(RedactedItem { finding: f, label, replacement, excluded });
            cursor = f.end;
        }
        out.push_str(&text[cursor..]);
        Redaction { text: out, items }
    }

    /// Thay các nhãn trong `text` về giá trị thật. Nhãn lạ được giữ nguyên và liệt kê trong `unknown`.
    pub fn restore(&self, text: &str) -> Restored {
        let by_label: HashMap<&str, &str> =
            self.entries.iter().map(|e| (e.label.as_str(), e.value.as_str())).collect();
        let mut unknown = Vec::new();
        let restored = label_pattern().replace_all(text, |caps: &Captures| {
            let (label, kind) = canonical(caps);
            if self.reserved.contains(&label) {
                return caps[0].to_string();
            }
            if let Some(value) = by_label.get(label.as_str()) {
                return value.to_string();
            }
            if kind.is_some() && !unknown.contains(&label) {
                unknown.push(label);
            }
            caps[0].to_string()
        });
        Restored { text: restored.into_owned(), unknown }
    }

    /// Bảng nhãn ở dạng JSON, để lưu ra file theo yêu cầu của người dùng. Chứa giá trị thật.
    pub fn to_json(&self) -> String {
        let file = SessionFile {
            version: 1,
            entries: self.entries.clone(),
            reserved: self.reserved.iter().cloned().collect(),
        };
        serde_json::to_string_pretty(&file).expect("bảng nhãn luôn chuyển được sang JSON")
    }

    /// Đọc lại bảng nhãn đã lưu.
    pub fn from_json(json: &str) -> Result<Session, String> {
        let file: SessionFile = serde_json::from_str(json).map_err(|e| format!("bảng nhãn không hợp lệ: {e}"))?;
        if file.version != 1 {
            return Err(format!("bảng nhãn có phiên bản {} chưa hỗ trợ", file.version));
        }
        let mut session = Session { reserved: file.reserved.into_iter().collect(), ..Session::default() };
        for entry in file.entries {
            let caps = label_pattern().captures(&entry.label);
            let number = caps
                .filter(|c| c[0].len() == entry.label.len() && Kind::from_code(&c[1]) == Some(entry.kind))
                .and_then(|c| c[2].parse::<u32>().ok())
                .ok_or_else(|| format!("nhãn không hợp lệ trong bảng nhãn: {}", entry.label))?;
            let counter = session.counters.entry(entry.kind).or_insert(0);
            *counter = (*counter).max(number);
            session.index.insert((entry.kind, normalize_value(entry.kind, &entry.value)), session.entries.len());
            session.entries.push(entry);
        }
        Ok(session)
    }

    /// Xóa bảng nhãn. Sau lệnh này không khôi phục được nữa.
    pub fn clear(&mut self) {
        *self = Session { styles: std::mem::take(&mut self.styles), ..Session::default() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::Detector;
    use crate::kind::Confidence;

    fn redact(session: &mut Session, text: &str) -> String {
        let findings = Detector::default().detect(text);
        session.redact(text, &findings).text
    }

    // --- Che bằng nhãn có kiểu và số thứ tự ---

    #[test]
    fn che_mot_cau() {
        let mut s = Session::new();
        assert_eq!(redact(&mut s, "CCCD 001090012345, thẻ 4111 1111 1111 1111"), "CCCD [CCCD_1], thẻ [THE_1]");
    }

    #[test]
    fn hai_gia_tri_cung_loai() {
        let mut s = Session::new();
        assert_eq!(redact(&mut s, "0912345678 và 0987654321"), "[SDT_1] và [SDT_2]");
    }

    // --- Nhất quán trong một phiên ---

    #[test]
    fn gia_tri_lap_lai() {
        let mut s = Session::new();
        let out = redact(&mut s, "STK 0123456789 … chuyển lại vào tài khoản 0123456789");
        assert_eq!(out, "STK [TAI_KHOAN_1] … chuyển lại vào tài khoản [TAI_KHOAN_1]");
    }

    #[test]
    fn cung_so_the_khac_cach_viet() {
        let mut s = Session::new();
        let out = redact(&mut s, "4111 1111 1111 1111 hay 4111-1111-1111-1111");
        assert_eq!(out, "[THE_1] hay [THE_1]");
        assert_eq!(s.entries().len(), 1);
        // Khôi phục dùng cách viết gặp đầu tiên cho mọi chỗ mang nhãn đó.
        assert_eq!(s.restore(&out).text, "4111 1111 1111 1111 hay 4111 1111 1111 1111");
    }

    #[test]
    fn cung_so_dien_thoai_khac_dau_so_quoc_gia() {
        let mut s = Session::new();
        assert_eq!(redact(&mut s, "0912 345 678 = +84912345678"), "[SDT_1] = [SDT_1]");
    }

    #[test]
    fn luot_thu_hai_cua_cuoc_tro_chuyen() {
        let mut s = Session::new();
        assert_eq!(redact(&mut s, "gọi 0912345678"), "gọi [SDT_1]");
        assert_eq!(redact(&mut s, "0912345678 hoặc 0987654321"), "[SDT_1] hoặc [SDT_2]");
    }

    // --- Giữ nguyên phần còn lại của văn bản ---

    #[test]
    fn khoi_ma() {
        let mut s = Session::new();
        let src = "db:\n    host: kho.noi-bo\n    password: Hoa@Sen2026\n    port: 5432\n";
        let out = redact(&mut s, src);
        assert_eq!(out, "db:\n    host: kho.noi-bo\n    password: [MAT_KHAU_1]\n    port: 5432\n");
    }

    #[test]
    fn van_ban_goc_da_co_chuoi_giong_nhan() {
        let mut s = Session::new();
        let src = "Ghi chú [CCCD_1] là ví dụ; số thật: 001090012345";
        let out = redact(&mut s, src);
        assert_eq!(out, "Ghi chú [CCCD_1] là ví dụ; số thật: [CCCD_2]");
        assert_eq!(s.restore(&out).text, src);
        assert!(s.restore(&out).unknown.is_empty());
    }

    // --- Khôi phục câu trả lời ---

    #[test]
    fn khoi_phuc() {
        let mut s = Session::new();
        redact(&mut s, "CCCD 001090012345");
        let r = s.restore("Số [CCCD_1] thuộc Hà Nội");
        assert_eq!(r.text, "Số 001090012345 thuộc Hà Nội");
        assert!(r.unknown.is_empty());
    }

    #[test]
    fn llm_doi_cach_viet_nhan() {
        let mut s = Session::new();
        redact(&mut s, "CCCD 001090012345, STK 0123456789");
        assert_eq!(s.restore("[ cccd_1 ] / [Tai_Khoan_1] / [CCCD_01]").text, "001090012345 / 0123456789 / 001090012345");
    }

    #[test]
    fn nhan_la() {
        let mut s = Session::new();
        redact(&mut s, "CCCD 001090012345");
        let r = s.restore("[CCCD_1] và [CCCD_7], xem [1] và [ghi_chu_2]");
        assert_eq!(r.text, "001090012345 và [CCCD_7], xem [1] và [ghi_chu_2]");
        assert_eq!(r.unknown, ["[CCCD_7]"]);
    }

    #[test]
    fn che_roi_khoi_phuc_cho_lai_van_ban_goc() {
        let src = concat!(
            "Kính gửi chị Hằng,\n\n",
            "  • CCCD: 001090012345\n",
            "  • ĐT: 0912.345.678\r\n",
            "  • STK 0123456789 (Vietcombank)\n",
            "\tmật khẩu: Hoa@Sen2026\n",
            "```yaml\nurl: postgres://admin:S3cret!@db.noi-bo:5432/kho\n```\n",
            "Liên hệ hang@vidu.example 😀",
        );
        let mut s = Session::new();
        let out = redact(&mut s, src);
        for secret in ["001090012345", "0912.345.678", "0123456789", "Hoa@Sen2026", "S3cret!", "hang@vidu.example"] {
            assert!(!out.contains(secret), "còn sót {secret} trong:\n{out}");
        }
        assert_eq!(s.restore(&out).text, src);
    }

    // --- Kiểu che theo từng loại ---

    #[test]
    fn che_mot_phan_so_dien_thoai() {
        let mut s = Session::new();
        s.styles.insert(Kind::Sdt, MaskStyle::Partial);
        assert_eq!(redact(&mut s, "gọi 0912345678"), "gọi 091*****78");
        assert!(s.entries().is_empty(), "không lưu giá trị gốc với kiểu che một phần");
        assert!(!s.to_json().contains("0912345678"));
    }

    #[test]
    fn xoa_han() {
        let mut s = Session::new();
        s.styles.insert(Kind::MatKhau, MaskStyle::Remove);
        assert_eq!(redact(&mut s, "mật khẩu: Hoa@Sen2026."), "mật khẩu: ");
        assert!(s.entries().is_empty());
    }

    #[test]
    fn che_mot_phan_gia_tri_ngan() {
        assert_eq!(mask_partial("123"), "***");
        assert_eq!(mask_partial("Hằng12345"), "Hằn****45");
    }

    // --- Xem trước và chỉnh trước khi dùng ---

    #[test]
    fn bo_che_phat_hien_sai() {
        let text = "STK 0123456789, ĐT 0912345678, STK 0123456789, CCCD 001090012345";
        let findings = Detector::default().detect(text);
        let mut s = Session::new();
        assert_eq!(s.redact(text, &findings).text, "STK [TAI_KHOAN_1], ĐT [SDT_1], STK [TAI_KHOAN_1], CCCD [CCCD_1]");
        s.set_excluded(Kind::TaiKhoan, "0123456789", true);
        let r = s.redact(text, &findings);
        assert_eq!(r.text, "STK 0123456789, ĐT [SDT_1], STK 0123456789, CCCD [CCCD_1]");
        assert!(r.items[0].excluded && r.items[2].excluded && !r.items[1].excluded);
        s.set_excluded(Kind::TaiKhoan, "0123456789", false);
        assert_eq!(s.redact(text, &findings).text, "STK [TAI_KHOAN_1], ĐT [SDT_1], STK [TAI_KHOAN_1], CCCD [CCCD_1]");
    }

    #[test]
    fn che_them_bang_tay() {
        let mut d = Detector::default();
        d.dictionary.push(crate::DictEntry { text: "Dự án Sao Mai".into(), kind: Kind::Rieng });
        let text = "Dự án Sao Mai trễ hạn. Họp về dự án sao mai lúc 9h.";
        let mut s = Session::new();
        let out = s.redact(text, &d.detect(text)).text;
        assert_eq!(out, "[RIENG_1] trễ hạn. Họp về [RIENG_1] lúc 9h.");
    }

    // --- Bảng nhãn ---

    #[test]
    fn luu_va_doc_lai_bang_nhan() {
        let mut s = Session::new();
        let out = redact(&mut s, "Ghi chú [SDT_1]; CCCD 001090012345, gọi 0912345678");
        let loaded = Session::from_json(&s.to_json()).unwrap();
        assert_eq!(loaded.restore(&out).text, "Ghi chú [SDT_1]; CCCD 001090012345, gọi 0912345678");
        // Phiên đọc lại cấp nhãn tiếp theo, không trùng nhãn cũ.
        let mut loaded = loaded;
        assert_eq!(redact(&mut loaded, "0987654321 và 0912345678"), "[SDT_3] và [SDT_2]");
    }

    #[test]
    fn bang_nhan_hong() {
        assert!(Session::from_json("không phải json").is_err());
        assert!(Session::from_json(r#"{"version":2,"entries":[]}"#).is_err());
        let bad = r#"{"version":1,"entries":[{"label":"[SDT_x]","kind":"SDT","value":"1"}]}"#;
        assert!(Session::from_json(bad).is_err());
        let mismatch = r#"{"version":1,"entries":[{"label":"[CCCD_1]","kind":"SDT","value":"1"}]}"#;
        assert!(Session::from_json(mismatch).is_err());
    }

    #[test]
    fn xoa_phien() {
        let mut s = Session::new();
        s.styles.insert(Kind::Email, MaskStyle::Partial);
        redact(&mut s, "CCCD 001090012345");
        s.clear();
        assert!(s.is_empty());
        assert_eq!(s.restore("[CCCD_1]").text, "[CCCD_1]");
        assert_eq!(s.styles.get(&Kind::Email), Some(&MaskStyle::Partial));
    }

    #[test]
    fn phat_hien_khong_hop_le_bi_bo_qua() {
        let text = "ằ 0912345678";
        let bad = [
            Finding { start: 1, end: 3, kind: Kind::Rieng, confidence: Confidence::High }, // giữa ký tự
            Finding { start: 3, end: 999, kind: Kind::Rieng, confidence: Confidence::High }, // ngoài văn bản
            Finding { start: 4, end: 14, kind: Kind::Sdt, confidence: Confidence::High },
            Finding { start: 6, end: 9, kind: Kind::Rieng, confidence: Confidence::High }, // chồng đoạn trước
        ];
        let mut s = Session::new();
        assert_eq!(s.redact(text, &bad).text, "ằ [SDT_1]");
    }
}
