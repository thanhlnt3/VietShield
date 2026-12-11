//! Nhận diện thông tin nhạy cảm (specs/sensitive-data-detection, design.md D8).
//!
//! Ba kiểu bộ nhận diện:
//! 1. mẫu kèm bộ kiểm (CCCD, số thẻ, điện thoại, khóa API, khóa riêng PEM, JWT, email);
//! 2. mẫu kèm ngữ cảnh (số tài khoản, CMND, BHXH, hộ chiếu, mã số thuế, CVV, OTP, mật khẩu);
//! 3. từ điển riêng của người dùng.
//!
//! Mọi mẫu chạy bằng crate `regex` (thời gian tuyến tính) trên bản đã bỏ dấu của văn bản,
//! rồi vị trí được đổi về văn bản gốc.

use crate::fold::Folded;
use crate::kind::{Confidence, Kind};
use crate::validate;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// Một đoạn nhạy cảm trong văn bản gốc. `start` và `end` là vị trí byte, luôn trên ranh giới ký tự.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub start: usize,
    pub end: usize,
    pub kind: Kind,
    pub confidence: Confidence,
}

/// Một mục trong từ điển riêng của người dùng.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DictEntry {
    pub text: String,
    pub kind: Kind,
}

/// Bộ nhận diện. `enabled` là các loại đang bật; `dictionary` là từ điển riêng.
#[derive(Debug, Clone)]
pub struct Detector {
    pub enabled: BTreeSet<Kind>,
    pub dictionary: Vec<DictEntry>,
}

impl Default for Detector {
    fn default() -> Self {
        Detector { enabled: Kind::ALL.into_iter().filter(|k| k.default_enabled()).collect(), dictionary: Vec::new() }
    }
}

impl Detector {
    /// Bộ nhận diện chỉ bật các loại đã cho.
    pub fn with_kinds(kinds: impl IntoIterator<Item = Kind>) -> Self {
        Detector { enabled: kinds.into_iter().collect(), dictionary: Vec::new() }
    }

    /// Các phát hiện thuộc loại đang bật, không chồng nhau, xếp theo vị trí.
    pub fn detect(&self, text: &str) -> Vec<Finding> {
        self.run(text, |k| self.enabled.contains(&k))
    }

    /// Mọi phát hiện, kể cả loại đang tắt (để giao diện hiện gợi ý tên người, địa chỉ).
    pub fn detect_all(&self, text: &str) -> Vec<Finding> {
        self.run(text, |_| true)
    }

    fn run(&self, text: &str, wanted: impl Fn(Kind) -> bool) -> Vec<Finding> {
        let folded = Folded::new(text);
        let lower = folded.lower();
        let mut cands = Vec::new();
        let scan = Scan { text: &folded.text, lower: &lower, re: patterns() };
        scan.dictionary(&self.dictionary, &mut cands);
        scan.private_keys(&mut cands);
        scan.api_keys(&mut cands);
        let url_spans = scan.url_passwords(&mut cands);
        scan.password_assignments(&mut cands);
        scan.emails(&url_spans, &mut cands);
        scan.cards(&mut cands);
        scan.phones(&mut cands);
        scan.digit_runs(&mut cands);
        scan.passports(&mut cands);
        scan.names(&mut cands);
        cands.retain(|c| wanted(c.kind));

        let mut out: Vec<Finding> = resolve(cands)
            .into_iter()
            .filter_map(|c| {
                let (start, end) = folded.src_range(c.s, c.e);
                (end > start).then_some(Finding { start, end, kind: c.kind, confidence: c.conf })
            })
            .collect();
        out.sort_by_key(|f| f.start);
        // Hai đoạn khác nhau trong bản bỏ dấu có thể chạm nhau trong bản gốc; giữ đoạn đứng trước.
        let mut end = 0;
        out.retain(|f| {
            let keep = f.start >= end;
            if keep {
                end = f.end;
            }
            keep
        });
        out
    }
}

/// Ứng viên, vị trí tính trong bản đã bỏ dấu. `order` nhỏ hơn thì được ưu tiên khi hòa.
#[derive(Debug, Clone, Copy)]
struct Cand {
    s: usize,
    e: usize,
    kind: Kind,
    conf: Confidence,
    order: u8,
}

/// Bỏ đoạn chồng nhau: giữ độ tin cậy cao hơn; bằng nhau thì giữ đoạn dài hơn; vẫn bằng thì
/// theo thứ tự ưu tiên của bộ nhận diện.
fn resolve(mut cands: Vec<Cand>) -> Vec<Cand> {
    cands.sort_by(|a, b| {
        b.conf.cmp(&a.conf).then((b.e - b.s).cmp(&(a.e - a.s))).then(a.order.cmp(&b.order)).then(a.s.cmp(&b.s))
    });
    let mut accepted: BTreeMap<usize, Cand> = BTreeMap::new();
    for c in cands {
        if c.e <= c.s {
            continue;
        }
        // Các đoạn đã nhận không chồng nhau, nên chỉ cần xem đoạn bắt đầu gần nhất trước `c.e`.
        let overlaps = accepted.range(..c.e).next_back().is_some_and(|(_, a)| a.e > c.s);
        if !overlaps {
            accepted.insert(c.s, c);
        }
    }
    accepted.into_values().collect()
}

struct Patterns {
    private_key: Regex,
    jwt: Regex,
    api_key: Regex,
    secret_assign: Regex,
    url_password: Regex,
    password_assign: Regex,
    email: Regex,
    digit_cluster: Regex,
    phone: Regex,
    digit_run: Regex,
    passport: Regex,
    name: Regex,
    kw_cccd: Regex,
    kw_cmnd: Regex,
    kw_passport: Regex,
    kw_bhxh: Regex,
    kw_mst: Regex,
    kw_account_strong: Regex,
    kw_account_weak: Regex,
    kw_bank: Regex,
    kw_cvv: Regex,
    kw_otp: Regex,
}

fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| {
        let re = |s: &str| Regex::new(s).expect("mẫu regex cố định phải hợp lệ");
        Patterns {
            private_key: re(r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----"),
            jwt: re(r"\beyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}"),
            // Khóa API theo tiền tố của các nhà cung cấp phổ biến.
            api_key: re(concat!(
                r"\b(?:sk-(?:ant-|proj-|live-|test-)?[A-Za-z0-9_-]{20,}",
                r"|AKIA[0-9A-Z]{16}",
                r"|gh[pousr]_[A-Za-z0-9]{30,}",
                r"|github_pat_[A-Za-z0-9_]{30,}",
                r"|xox[baprs]-[A-Za-z0-9-]{10,}",
                r"|AIza[0-9A-Za-z_-]{35}",
                r"|glpat-[A-Za-z0-9_-]{20,}",
                r"|hf_[A-Za-z0-9]{30,})",
            )),
            secret_assign: re(concat!(
                r"(?i)\b(?:api[_-]?key|secret(?:[_-]?key)?|access[_-]?token|auth[_-]?token|client[_-]?secret|token)\b",
                r#"["']?[ \t]*[:=][ \t]*["'`]?([A-Za-z0-9_\-./+=]{12,})"#,
            )),
            url_password: re(r"\b[A-Za-z][A-Za-z0-9+.-]{1,15}://[^\s:/@]+:([^\s@/]+)@"),
            // Nhóm 1: từ khóa. Nhóm 2: tối đa bốn từ chen giữa ("mật khẩu wifi nhà mình là ...").
            // Nhóm 3: dấu gán. Nhóm 4: giá trị.
            password_assign: re(concat!(
                r"(?i)\b(password|passwd|pwd|passphrase|mat ?khau|pass|mk)\b",
                r"((?:[ \t]+[A-Za-z0-9_.-]{1,20}){0,4}?)",
                r#"["']?[ \t]*([:=]|la\b|is\b)[ \t]*["'`]?([^\s"'`,;]{3,})"#,
            )),
            email: re(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+"),
            digit_cluster: re(r"\d(?:[ -]?\d)*"),
            phone: re(r"(?:\+84|84|0)(?:[ .-]?\d){9}"),
            digit_run: re(r"\d+"),
            passport: re(r"\b[A-Z]\d{7,8}\b"),
            name: re(concat!(
                r"\b(?:Nguyen|Tran|Le|Pham|Hoang|Huynh|Phan|Vu|Vo|Dang|Bui|Do|Ho|Ngo|Duong|Ly|Dinh|Truong|Lam|Mai",
                r"|Trinh|Doan|Ha|Ta|Cao|Luong|Luu)(?: [A-Z][a-z]+){1,3}\b",
            )),
            kw_cccd: re(r"\b(?:cccd|can cuoc(?: cong dan)?|so dinh danh)\b"),
            kw_cmnd: re(r"\b(?:cmnd|cmtnd|cmt|chung minh(?: nhan dan| thu)?)\b"),
            kw_passport: re(r"\b(?:ho chieu|passport)\b"),
            kw_bhxh: re(r"\b(?:bhxh|bao hiem xa hoi|so bao hiem)\b"),
            kw_mst: re(r"\b(?:mst|ma so thue|tax code|tax id)\b"),
            kw_account_strong: re(r"\b(?:stk|so tai khoan|so tk|account number|account no|acc no)\b"),
            kw_account_weak: re(r"\b(?:tai khoan|tk|account|chuyen khoan(?: vao| den| toi)?)\b"),
            kw_bank: re(concat!(
                r"\b(?:ngan hang|vietcombank|vcb|techcombank|tcb|bidv|agribank|vietinbank|mbbank|mb bank|acb",
                r"|tpbank|vpbank|sacombank|hdbank|vib|shb|ocb|msb|eximbank|seabank)\b",
            )),
            kw_cvv: re(r"\b(?:cvv2?|cvc2?|ma bao mat(?: the)?)\b"),
            kw_otp: re(r"\b(?:otp|ma xac thuc|ma xac nhan|ma xac minh)\b"),
        }
    })
}

/// Tên riêng bắt đầu bằng một họ phổ biến nhưng là địa danh, không phải tên người.
const PLACE_NAMES: [&str; 12] = [
    "Ha Noi", "Ho Chi Minh", "Ha Tinh", "Ha Nam", "Ha Giang", "Ha Long", "Ha Tay", "Cao Bang", "Lam Dong",
    "Ha Dong", "Ho Tay", "Do Son",
];

/// Giá trị đi sau phép gán mà không phải mật khẩu thật: tham chiếu biến, lời gọi hàm, giá trị rỗng.
fn looks_like_code(value: &str) -> bool {
    let first = value.chars().next().unwrap_or(' ');
    matches!(first, '$' | '{' | '<' | '%' | '[' | '*')
        || value.contains('(')
        || ["null", "none", "nil", "true", "false", "undefined", "string", "str"]
            .iter()
            .any(|w| value.eq_ignore_ascii_case(w))
}

const CONTEXT_WINDOW: usize = 48;

struct Scan<'a> {
    /// Bản đã bỏ dấu, giữ hoa thường.
    text: &'a str,
    /// Bản đã bỏ dấu, chữ thường. Cùng độ dài với `text`.
    lower: &'a str,
    re: &'static Patterns,
}

impl Scan<'_> {
    fn prev_char(&self, i: usize) -> Option<char> {
        self.text[..i].chars().next_back()
    }

    fn next_char(&self, i: usize) -> Option<char> {
        self.text[i..].chars().next()
    }

    /// Đoạn `[s, e)` không dính liền với chữ, số hay gạch dưới ở hai bên.
    fn word_bounded(&self, s: usize, e: usize) -> bool {
        let inner = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        !inner(self.prev_char(s)) && !inner(self.next_char(e))
    }

    /// Có từ khóa `kw` đứng trước vị trí `s`, cách không quá `max_gap` byte, và ở giữa không có chữ số nào.
    fn context_before(&self, s: usize, kw: &Regex, max_gap: usize) -> bool {
        let mut from = s.saturating_sub(CONTEXT_WINDOW);
        while !self.lower.is_char_boundary(from) {
            from -= 1;
        }
        let window = &self.lower[from..s];
        kw.find_iter(window).last().is_some_and(|m| {
            let gap = &window[m.end()..];
            gap.len() <= max_gap && !gap.bytes().any(|b| b.is_ascii_digit())
        })
    }

    /// Có từ khóa `kw` đứng sau vị trí `e`, cách không quá `max_gap` byte, và ở giữa không có chữ số nào.
    fn context_after(&self, e: usize, kw: &Regex, max_gap: usize) -> bool {
        let mut to = (e + CONTEXT_WINDOW).min(self.lower.len());
        while !self.lower.is_char_boundary(to) {
            to += 1;
        }
        let window = &self.lower[e..to];
        kw.find(window).is_some_and(|m| {
            let gap = &window[..m.start()];
            gap.len() <= max_gap && !gap.bytes().any(|b| b.is_ascii_digit())
        })
    }

    fn dictionary(&self, dict: &[DictEntry], out: &mut Vec<Cand>) {
        for entry in dict {
            let needle = Folded::new(entry.text.trim()).lower();
            if needle.is_empty() {
                continue;
            }
            let mut from = 0;
            while let Some(pos) = self.lower[from..].find(&needle) {
                let s = from + pos;
                let e = s + needle.len();
                if self.word_bounded(s, e) {
                    out.push(Cand { s, e, kind: entry.kind, conf: Confidence::High, order: 0 });
                }
                // Tiến một ký tự để không bỏ sót lần khớp chồng lên lần trước.
                from = s + self.lower[s..].chars().next().map_or(1, char::len_utf8);
            }
        }
    }

    fn private_keys(&self, out: &mut Vec<Cand>) {
        for m in self.re.private_key.find_iter(self.text) {
            out.push(Cand { s: m.start(), e: m.end(), kind: Kind::KhoaRieng, conf: Confidence::High, order: 1 });
        }
    }

    fn api_keys(&self, out: &mut Vec<Cand>) {
        for m in self.re.jwt.find_iter(self.text).chain(self.re.api_key.find_iter(self.text)) {
            out.push(Cand { s: m.start(), e: m.end(), kind: Kind::KhoaApi, conf: Confidence::High, order: 2 });
        }
        for caps in self.re.secret_assign.captures_iter(self.text) {
            let v = caps.get(1).expect("nhóm 1 luôn có");
            if !looks_like_code(v.as_str()) {
                out.push(Cand { s: v.start(), e: v.end(), kind: Kind::KhoaApi, conf: Confidence::Medium, order: 3 });
            }
        }
    }

    /// Mật khẩu trong `scheme://user:mật-khẩu@host`. Trả về các khoảng `scheme://…@` để bộ nhận
    /// diện email không coi `mật-khẩu@host` là email.
    fn url_passwords(&self, out: &mut Vec<Cand>) -> Vec<(usize, usize)> {
        let mut spans = Vec::new();
        for caps in self.re.url_password.captures_iter(self.text) {
            let whole = caps.get(0).expect("nhóm 0 luôn có");
            let pw = caps.get(1).expect("nhóm 1 luôn có");
            spans.push((whole.start(), whole.end()));
            out.push(Cand { s: pw.start(), e: pw.end(), kind: Kind::MatKhau, conf: Confidence::High, order: 4 });
        }
        spans
    }

    fn password_assignments(&self, out: &mut Vec<Cand>) {
        for caps in self.re.password_assign.captures_iter(self.text) {
            let keyword = caps.get(1).expect("nhóm 1 luôn có").as_str();
            let qualified = !caps.get(2).expect("nhóm 2 luôn có").as_str().is_empty();
            let sep = caps.get(3).expect("nhóm 3 luôn có").as_str();
            let v = caps.get(4).expect("nhóm 4 luôn có");
            let value = v.as_str();
            if looks_like_code(value) {
                continue;
            }
            let conf = if qualified {
                // "Mật khẩu wifi: Hoa@Sen2024": nhận. Có từ chen giữa thì bằng chứng yếu hơn, nên
                // từ khóa phải rõ nghĩa ("pass rate: 123456" không tính) và giá trị phải trông
                // giống mật khẩu ("password is required: yes", "mật khẩu wifi là gì?" không tính).
                let strong = value.chars().count() >= 6
                    && value.chars().any(|c| c.is_ascii_digit() || "@#$%^&*!".contains(c));
                if keyword.eq_ignore_ascii_case("pass") || !strong {
                    continue;
                }
                Confidence::Medium
            } else if sep == ":" || sep == "=" {
                Confidence::High
            } else if value.trim_end_matches(['.', ':', '!', '?', ')']).chars().any(|c| !c.is_alphabetic()) {
                // "mật khẩu là Hoa@Sen2026": nhận. "password is required" và "password is
                // required: yes" (dấu câu cuối từ không tính): bỏ qua.
                Confidence::Medium
            } else {
                continue;
            };
            out.push(Cand { s: v.start(), e: v.end(), kind: Kind::MatKhau, conf, order: 5 });
        }
    }

    fn emails(&self, url_spans: &[(usize, usize)], out: &mut Vec<Cand>) {
        for m in self.re.email.find_iter(self.text) {
            if url_spans.iter().any(|&(s, e)| m.start() >= s && m.start() < e) {
                continue;
            }
            out.push(Cand { s: m.start(), e: m.end(), kind: Kind::Email, conf: Confidence::High, order: 6 });
        }
    }

    /// Số thẻ: trong mỗi cụm chữ số (có thể ngăn bởi dấu cách hoặc gạch), tìm dãy nhóm liền nhau
    /// có 13–19 số, đúng Luhn và đúng đầu số.
    fn cards(&self, out: &mut Vec<Cand>) {
        for cluster in self.re.digit_cluster.find_iter(self.text) {
            if cluster.len() < 13 || !self.word_bounded(cluster.start(), cluster.end()) {
                continue;
            }
            // Các nhóm chữ số liền nhau trong cụm.
            let groups: Vec<(usize, usize)> =
                self.re.digit_run.find_iter(cluster.as_str()).map(|m| (m.start(), m.end())).collect();
            let mut i = 0;
            while i < groups.len() {
                let mut best = None;
                let mut digits: Vec<u8> = Vec::with_capacity(19);
                for (j, &(gs, ge)) in groups.iter().enumerate().skip(i) {
                    digits.extend(cluster.as_str().as_bytes()[gs..ge].iter().map(|b| b - b'0'));
                    if digits.len() > 19 {
                        break;
                    }
                    if validate::card(&digits) {
                        best = Some(j);
                    }
                }
                match best {
                    Some(j) => {
                        let s = cluster.start() + groups[i].0;
                        let e = cluster.start() + groups[j].1;
                        out.push(Cand { s, e, kind: Kind::The, conf: Confidence::High, order: 10 });
                        i = j + 1;
                    }
                    None => i += 1,
                }
            }
        }
    }

    fn phones(&self, out: &mut Vec<Cand>) {
        let mut at = 0;
        while let Some(m) = self.re.phone.find_at(self.text, at) {
            let digits: String = m.as_str().chars().filter(char::is_ascii_digit).collect();
            let bounded = self.word_bounded(m.start(), m.end()) && self.prev_char(m.start()) != Some('+');
            if bounded && validate::phone(&digits).is_some() {
                out.push(Cand { s: m.start(), e: m.end(), kind: Kind::Sdt, conf: Confidence::High, order: 11 });
                at = m.end();
            } else {
                // Thử lại từ ký tự kế, phòng khi số điện thoại bắt đầu ở giữa lần khớp hỏng.
                at = m.start() + 1;
            }
            if at >= self.text.len() {
                break;
            }
        }
    }

    /// Các dãy chữ số liền nhau: CCCD theo cấu trúc; các loại còn lại theo ngữ cảnh.
    fn digit_runs(&self, out: &mut Vec<Cand>) {
        let re = self.re;
        for m in re.digit_run.find_iter(self.text) {
            let (s, e, len) = (m.start(), m.end(), m.len());
            if !(3..=19).contains(&len) || !self.word_bounded(s, e) {
                continue;
            }
            let run = m.as_str();
            let mut push = |kind, conf, order, end| out.push(Cand { s, e: end, kind, conf, order });

            if (6..=19).contains(&len) {
                if self.context_before(s, &re.kw_account_strong, 25) {
                    push(Kind::TaiKhoan, Confidence::High, 20, e);
                } else if self.context_before(s, &re.kw_account_weak, 25)
                    || self.context_before(s, &re.kw_bank, 25)
                    || self.context_after(e, &re.kw_bank, 12)
                {
                    push(Kind::TaiKhoan, Confidence::Medium, 20, e);
                }
            }
            if len == 12 {
                if validate::cccd(run) {
                    push(Kind::Cccd, Confidence::High, 30, e);
                } else if self.context_before(s, &re.kw_cccd, 25) {
                    push(Kind::Cccd, Confidence::Medium, 30, e);
                }
            }
            if len == 9 && (self.context_before(s, &re.kw_cmnd, 25) || self.context_before(s, &re.kw_cccd, 25)) {
                push(Kind::Cmnd, Confidence::High, 31, e);
            }
            if len == 10 {
                if validate::mst(run) && self.context_before(s, &re.kw_mst, 25) {
                    // Dạng 10-3 của đơn vị phụ thuộc: tính cả phần "-ddd".
                    let tail = &self.text[e..];
                    let b = tail.as_bytes();
                    let has_suffix = b.len() >= 4
                        && b[0] == b'-'
                        && b[1..4].iter().all(u8::is_ascii_digit)
                        && !b.get(4).is_some_and(u8::is_ascii_alphanumeric);
                    push(Kind::Mst, Confidence::High, 32, if has_suffix { e + 4 } else { e });
                }
                if self.context_before(s, &re.kw_bhxh, 25) {
                    push(Kind::Bhxh, Confidence::High, 33, e);
                }
            }
            if (3..=4).contains(&len) && self.context_before(s, &re.kw_cvv, 12) {
                push(Kind::Cvv, Confidence::High, 34, e);
            }
            if (4..=8).contains(&len) && self.context_before(s, &re.kw_otp, 20) {
                push(Kind::Otp, Confidence::High, 35, e);
            }
        }
    }

    fn passports(&self, out: &mut Vec<Cand>) {
        for m in self.re.passport.find_iter(self.text) {
            if self.context_before(m.start(), &self.re.kw_passport, 25) {
                out.push(Cand { s: m.start(), e: m.end(), kind: Kind::HoChieu, conf: Confidence::High, order: 36 });
            }
        }
    }

    /// Tên người theo luật: một họ phổ biến rồi 1–3 từ viết hoa. Độ tin cậy thấp, mặc định tắt.
    fn names(&self, out: &mut Vec<Cand>) {
        for m in self.re.name.find_iter(self.text) {
            if PLACE_NAMES.iter().any(|p| m.as_str().starts_with(p)) {
                continue;
            }
            out.push(Cand { s: m.start(), e: m.end(), kind: Kind::Ten, conf: Confidence::Low, order: 50 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_normalization::UnicodeNormalization;

    /// Các phát hiện ở dạng (loại, đoạn văn bản gốc).
    fn found(text: &str) -> Vec<(Kind, String)> {
        found_with(&Detector::default(), text)
    }

    fn found_with(d: &Detector, text: &str) -> Vec<(Kind, String)> {
        d.detect(text).into_iter().map(|f| (f.kind, text[f.start..f.end].to_string())).collect()
    }

    fn one(kind: Kind, value: &str) -> Vec<(Kind, String)> {
        vec![(kind, value.to_string())]
    }

    // --- Giấy tờ định danh Việt Nam ---

    #[test]
    fn cccd_hop_le() {
        let text = "Số CCCD của tôi là 001090012345";
        let f = Detector::default().detect(text);
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].kind, f[0].confidence), (Kind::Cccd, Confidence::High));
        assert_eq!(&text[f[0].start..f[0].end], "001090012345");
    }

    #[test]
    fn day_12_so_khong_phai_cccd() {
        assert!(found("Mã đơn hàng 999912345678").is_empty());
    }

    #[test]
    fn cmnd_can_ngu_canh() {
        assert_eq!(found("CMND: 012345678"), one(Kind::Cmnd, "012345678"));
        assert!(found("tổng cộng 123456789 đồng").is_empty());
    }

    #[test]
    fn ma_so_thue() {
        assert_eq!(found("MST 0123456787"), one(Kind::Mst, "0123456787"));
        assert_eq!(found("Mã số thuế: 0123456787-001"), one(Kind::Mst, "0123456787-001"));
        assert!(found("MST 0123456789").is_empty(), "sai số kiểm tra");
    }

    #[test]
    fn bhxh_va_ho_chieu_theo_ngu_canh() {
        assert_eq!(found("Số BHXH 7912345678"), one(Kind::Bhxh, "7912345678"));
        assert_eq!(found("hộ chiếu số B1234567"), one(Kind::HoChieu, "B1234567"));
        assert!(found("mã kho B1234567").is_empty());
    }

    // --- Thông tin tài chính ---

    #[test]
    fn so_the_viet_cach_nhom() {
        assert_eq!(found("thẻ 4111 1111 1111 1111 hết hạn 12/28"), one(Kind::The, "4111 1111 1111 1111"));
        assert_eq!(found("the 4111-1111-1111-1111."), one(Kind::The, "4111-1111-1111-1111"));
        assert_eq!(found("4111111111111111"), one(Kind::The, "4111111111111111"));
    }

    #[test]
    fn so_the_dung_sau_mot_so_khac() {
        let got = found("gọi 0912 345 678 4111 1111 1111 1111 nhé");
        assert_eq!(
            got,
            vec![(Kind::Sdt, "0912 345 678".to_string()), (Kind::The, "4111 1111 1111 1111".to_string())]
        );
    }

    #[test]
    fn day_16_so_sai_luhn() {
        assert!(found("mã vận đơn 1234567812345678").is_empty());
    }

    #[test]
    fn so_tai_khoan_theo_ngu_canh() {
        let text = "Chuyển khoản vào STK 0123456789 Vietcombank, chủ TK Nguyen Van A";
        assert_eq!(found(text), one(Kind::TaiKhoan, "0123456789"));
        assert_eq!(found("0123456789 BIDV"), one(Kind::TaiKhoan, "0123456789"));
    }

    #[test]
    fn day_so_khong_co_ngu_canh() {
        assert!(found("Kho còn 0123456789 sản phẩm").is_empty());
    }

    #[test]
    fn cvv_va_otp() {
        assert_eq!(found("CVV 123"), one(Kind::Cvv, "123"));
        assert_eq!(found("Mã OTP của bạn là 482913"), one(Kind::Otp, "482913"));
        assert!(found("phòng 123, tầng 4829").is_empty());
    }

    // --- Mật khẩu và khóa bí mật ---

    #[test]
    fn gan_mat_khau_tieng_viet() {
        assert_eq!(found("mật khẩu: Hoa@Sen2026"), one(Kind::MatKhau, "Hoa@Sen2026"));
        assert_eq!(found("Mat khau la Hoa@Sen2026 nhe"), one(Kind::MatKhau, "Hoa@Sen2026"));
        assert_eq!(found("password = \"Hoa@Sen2026\""), one(Kind::MatKhau, "Hoa@Sen2026"));
        assert_eq!(found("{\"password\": \"abc12345\"}"), one(Kind::MatKhau, "abc12345"));
    }

    #[test]
    fn mat_khau_co_tu_chen_giua() {
        assert_eq!(found("Mật khẩu wifi: Hoa@Sen2024"), one(Kind::MatKhau, "Hoa@Sen2024"));
        assert_eq!(found("mật khẩu đăng nhập của tôi là Hoa@Sen2026"), one(Kind::MatKhau, "Hoa@Sen2026"));
        assert_eq!(found("mk zalo: abc12345"), one(Kind::MatKhau, "abc12345"));
        assert_eq!(found("Password for the admin account = Xk9#mQ2p"), one(Kind::MatKhau, "Xk9#mQ2p"));
    }

    #[test]
    fn tu_chen_giua_khong_gay_nhan_nham() {
        assert!(found("password is required: yes").is_empty());
        assert!(found("pass rate: 123456").is_empty());
        assert!(found("Mật khẩu wifi là gì?").is_empty());
        assert!(found("mật khẩu phải có ít nhất 8 ký tự").is_empty());
        assert!(found("mật khẩu mới là bắt buộc").is_empty());
        // Từ khóa và giá trị phải cùng một dòng.
        assert!(found("Đổi mật khẩu\nMã đơn: AB123456").is_empty());
    }

    #[test]
    fn khong_nham_ma_nguon_la_mat_khau() {
        assert!(found("password is required").is_empty());
        assert!(found("password = input(\"Nhập: \")").is_empty());
        assert!(found("password: ${DB_PASSWORD}").is_empty());
        assert!(found("password = None").is_empty());
    }

    #[test]
    fn khoa_api_theo_tien_to() {
        // Khóa giả, ghép lúc chạy để công cụ quét bí mật không báo nhầm trên kho mã.
        let key = format!("sk-{}", "a1B2c3D4e5".repeat(4));
        let text = format!("dùng khóa {key} để gọi API");
        assert_eq!(found(&text), one(Kind::KhoaApi, &key));

        let aws = format!("AKIA{}", "ABCDEFGH12345678");
        assert_eq!(found(&format!("aws_access_key_id={aws}")), one(Kind::KhoaApi, &aws));

        let gh = format!("ghp_{}", "x9".repeat(18));
        assert_eq!(found(&format!("token: {gh}")), one(Kind::KhoaApi, &gh));
    }

    #[test]
    fn jwt() {
        let jwt = format!("eyJ{}.eyJ{}.{}", "hbGciOiJIUzI1NiJ9", "zdWIiOiIxMjM0NTYifQ", "c2lnbmF0dXJlX2dpYQ");
        assert_eq!(found(&format!("Authorization: Bearer {jwt}")), one(Kind::KhoaApi, &jwt));
    }

    #[test]
    fn khoa_rieng_pem() {
        let begin = format!("-----BEGIN {}-----", "PRIVATE KEY");
        let end = format!("-----END {}-----", "PRIVATE KEY");
        let block = format!("{begin}\nMIIBVQIBADANBgkqhkiG9w0BAQEFAASC\nAT8wggE7AgEAAkEA\n{end}");
        let text = format!("khóa đây:\n{block}\nhết.");
        assert_eq!(found(&text), one(Kind::KhoaRieng, &block));
    }

    #[test]
    fn mat_khau_trong_chuoi_ket_noi() {
        let text = "postgres://admin:S3cret!@db.noi-bo:5432/kho";
        assert_eq!(found(text), one(Kind::MatKhau, "S3cret!"));
        // Phần `mật-khẩu@host` không bị coi là email.
        assert_eq!(found("https://lan:matkhau99@kho.example.com/x"), one(Kind::MatKhau, "matkhau99"));
    }

    // --- Thông tin liên hệ và danh tính ---

    #[test]
    fn dien_thoai_co_dau_ngan() {
        let got = found("gọi 0912 345 678 hoặc +84 912 345 678");
        assert_eq!(got, vec![(Kind::Sdt, "0912 345 678".into()), (Kind::Sdt, "+84 912 345 678".into())]);
        assert_eq!(found("ĐT: 0912.345.678"), one(Kind::Sdt, "0912.345.678"));
        assert!(found("mã 10912345678").is_empty());
    }

    #[test]
    fn email() {
        assert_eq!(found("gửi về lan.nguyen@congty.example."), one(Kind::Email, "lan.nguyen@congty.example"));
    }

    #[test]
    fn ten_nguoi_la_goi_y() {
        let text = "ông Nguyễn Văn An ký hợp đồng tại Hà Nội";
        let d = Detector::default();
        assert!(d.detect(text).is_empty(), "loại Tên người mặc định tắt");
        let all = d.detect_all(text);
        assert_eq!(all.len(), 1);
        assert_eq!((all[0].kind, all[0].confidence), (Kind::Ten, Confidence::Low));
        assert_eq!(&text[all[0].start..all[0].end], "Nguyễn Văn An");
    }

    // --- Từ điển riêng ---

    #[test]
    fn tu_dien_khop_khong_dau() {
        let mut d = Detector::default();
        d.dictionary.push(DictEntry { text: "Trần Thị Bích".into(), kind: Kind::Ten });
        d.enabled.insert(Kind::Ten);
        let text = "tran thi bich đã duyệt";
        let f = d.detect(text);
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].kind, f[0].confidence), (Kind::Ten, Confidence::High));
        assert_eq!(&text[f[0].start..f[0].end], "tran thi bich");
    }

    #[test]
    fn tu_dien_khop_nguyen_tu() {
        let mut d = Detector::default();
        d.dictionary.push(DictEntry { text: "An".into(), kind: Kind::Rieng });
        let text = "Bạn An sẽ tới, còn Anh ấy thì không";
        assert_eq!(found_with(&d, text), one(Kind::Rieng, "An"));
    }

    // --- Cách trình bày khác nhau ---

    #[test]
    fn tu_khoa_khong_dau() {
        assert_eq!(found("so tai khoan 0123456789 ngan hang BIDV"), one(Kind::TaiKhoan, "0123456789"));
    }

    #[test]
    fn chu_co_dau_dang_to_hop() {
        let text: String = "mật khẩu: abc12345".nfd().collect();
        assert_eq!(found(&text), one(Kind::MatKhau, "abc12345"));
    }

    // --- Vị trí, loại, độ tin cậy ---

    #[test]
    fn hai_mau_cung_khop() {
        let f = Detector::default().detect("STK 001090012345");
        assert_eq!(f.len(), 1, "một dãy số chỉ có một phát hiện");
        assert_eq!(f[0].kind, Kind::TaiKhoan);
    }

    #[test]
    fn vi_tri_voi_chu_co_dau() {
        let text = "Số điện thoại của chị Hằng là 0912345678";
        let f = Detector::default().detect(text);
        assert_eq!(f.len(), 1);
        assert_eq!(&text[f[0].start..f[0].end], "0912345678");
    }

    #[test]
    fn cac_phat_hien_khong_chong_nhau() {
        let text = "STK 0123456789 VCB, CCCD 001090012345, thẻ 4111 1111 1111 1111, mk: a1b2c3, a@b.vn, 0987654321";
        let f = Detector::default().detect(text);
        assert_eq!(f.len(), 6, "{f:?}");
        assert!(f.windows(2).all(|w| w[0].end <= w[1].start));
        let kinds: Vec<Kind> = f.iter().map(|x| x.kind).collect();
        assert_eq!(kinds, [Kind::TaiKhoan, Kind::Cccd, Kind::The, Kind::MatKhau, Kind::Email, Kind::Sdt]);
    }

    // --- Bật, tắt từng loại ---

    #[test]
    fn tat_loai_email() {
        let mut d = Detector::default();
        d.enabled.remove(&Kind::Email);
        assert_eq!(found_with(&d, "a@b.vn và CCCD 001090012345"), one(Kind::Cccd, "001090012345"));
    }

    // --- Văn bản dài và ký tự lạ ---

    /// Bộ sinh số giả ngẫu nhiên nhỏ, xác định, để test không cần thêm thư viện.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    #[test]
    fn chuoi_unicode_ngau_nhien() {
        const POOL: &[&str] = &[
            "0", "1", "4", "9", " ", "-", ".", "@", ":", "=", "/", "+84", "sk-", "mật khẩu", "STK", "ạ", "ẵ", "đ",
            "\u{0301}", "\u{0323}", "😀", "日", "\n", "\t", "[", "]", "_", "a", "Z", "cccd", "://", "\u{200b}", "\0",
        ];
        let mut rng = Rng(0x9E3779B97F4A7C15);
        let d = Detector::default();
        for _ in 0..10_000 {
            let n = (rng.next() % 40) as usize;
            let text: String = (0..n).map(|_| POOL[(rng.next() % POOL.len() as u64) as usize]).collect();
            let all = d.detect_all(&text);
            let mut end = 0;
            for f in &all {
                assert!(f.start >= end && f.end > f.start && f.end <= text.len(), "{text:?} {f:?}");
                assert!(text.is_char_boundary(f.start) && text.is_char_boundary(f.end), "{text:?} {f:?}");
                end = f.end;
            }
        }
    }

    #[test]
    fn van_ban_dai() {
        let line = "Khách Hằng, CCCD 001090012345, ĐT 0912345678, STK 0123456789 VCB, email hang@vidu.example\n";
        let text = line.repeat(20_000); // khoảng 2 triệu ký tự
        let started = std::time::Instant::now();
        let f = Detector::default().detect(&text);
        assert_eq!(f.len(), 20_000 * 4);
        assert!(started.elapsed().as_secs() < 30, "quá chậm: {:?}", started.elapsed());
    }
}
