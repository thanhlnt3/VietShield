//! Danh sách mã băm SHA-256 của mã độc đã biết (design.md D3, lớp 2).
//!
//! Bản 1.0 giữ danh sách trong bộ nhớ, đã sắp xếp, tra bằng tìm nhị phân. Định dạng file nhị
//! phân ánh xạ bộ nhớ và gói dữ liệu có chữ ký thuộc nhóm task 9.

use crate::verdict::ThreatKind;

/// Một mã băm đã biết, kèm tên nhận diện và loại mối nguy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashEntry {
    pub sha256: [u8; 32],
    pub name: String,
    pub kind: ThreatKind,
}

/// Danh sách mã băm đã sắp xếp.
#[derive(Debug, Clone, Default)]
pub struct HashDb {
    entries: Vec<HashEntry>,
}

/// SHA-256 của file thử chuẩn EICAR. Đây là mã băm, không phải nội dung file.
const EICAR_SHA256: &str = "275a021bbfb6489e54d471899f7db9d1663fc695ec2fe2a2c4538aabf651fd0f";

impl HashDb {
    /// Tạo danh sách từ các mục đã cho. Mục trùng mã băm thì giữ mục đầu.
    pub fn new(mut entries: Vec<HashEntry>) -> Self {
        entries.sort_by(|a, b| a.sha256.cmp(&b.sha256));
        entries.dedup_by(|b, a| a.sha256 == b.sha256);
        HashDb { entries }
    }

    /// Dữ liệu nền đi kèm ứng dụng. Bản 1.0 chỉ có file thử chuẩn EICAR.
    pub fn builtin() -> Self {
        let sha256 = vietshield_core::hex32(EICAR_SHA256).expect("mã băm cố định phải hợp lệ");
        HashDb::new(vec![HashEntry { sha256, name: "EICAR-Test-File".to_string(), kind: ThreatKind::TestFile }])
    }

    /// Đọc danh sách dạng văn bản: mỗi dòng `<sha256 hex> <tên nhận diện> [loại]`.
    /// Dòng trống và dòng bắt đầu bằng `#` được bỏ qua. Trả về danh sách và số dòng hỏng.
    pub fn from_text(text: &str) -> (Self, usize) {
        let mut entries = Vec::new();
        let mut bad = 0;
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let mut parts = line.split_whitespace();
            let parsed = parts.next().and_then(vietshield_core::hex32).zip(parts.next());
            match parsed {
                Some((sha256, name)) => {
                    let kind = parts.next().map_or(ThreatKind::Other, ThreatKind::from_code);
                    entries.push(HashEntry { sha256, name: name.to_string(), kind });
                }
                None => bad += 1,
            }
        }
        (HashDb::new(entries), bad)
    }

    /// Gộp thêm các mục của danh sách khác.
    pub fn merge(self, other: HashDb) -> Self {
        let mut entries = self.entries;
        entries.extend(other.entries);
        HashDb::new(entries)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Tìm một mã băm bằng tìm nhị phân.
    pub fn lookup(&self, sha256: &[u8; 32]) -> Option<&HashEntry> {
        self.entries.binary_search_by(|e| e.sha256.cmp(sha256)).ok().map(|i| &self.entries[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(byte: u8) -> [u8; 32] {
        [byte; 32]
    }

    #[test]
    fn lookup_finds_every_entry() {
        let entries: Vec<HashEntry> =
            (0u8..200).rev().map(|b| HashEntry { sha256: h(b), name: format!("Mau-{b}"), kind: ThreatKind::Other }).collect();
        let db = HashDb::new(entries);
        assert_eq!(db.len(), 200);
        for b in 0u8..200 {
            assert_eq!(db.lookup(&h(b)).unwrap().name, format!("Mau-{b}"));
        }
        assert!(db.lookup(&h(250)).is_none());
    }

    #[test]
    fn duplicates_are_removed() {
        let e = |name: &str| HashEntry { sha256: h(1), name: name.into(), kind: ThreatKind::Other };
        let db = HashDb::new(vec![e("A"), e("B")]);
        assert_eq!(db.len(), 1);
    }

    #[test]
    fn reads_text_lists() {
        let text = format!(
            "# danh sách thử\n\n{} Thu.Trojan trojan\n{}  Thu.KhongLoai\nkhong-phai-ma-bam Ten\n{}\n",
            "ab".repeat(32),
            "CD".repeat(32),
            "ef".repeat(32),
        );
        let (db, bad) = HashDb::from_text(&text);
        assert_eq!((db.len(), bad), (2, 2));
        assert_eq!(db.lookup(&[0xab; 32]).unwrap().kind, ThreatKind::Trojan);
        assert_eq!(db.lookup(&[0xcd; 32]).unwrap().kind, ThreatKind::Other);
    }

    #[test]
    fn builtin_has_eicar_and_merges() {
        let (extra, _) = HashDb::from_text(&format!("{} Thu.Worm worm", "11".repeat(32)));
        let db = HashDb::builtin().merge(extra);
        assert_eq!(db.len(), 2);
        assert!(db.lookup(&vietshield_core::hex32(EICAR_SHA256).unwrap()).unwrap().name.contains("EICAR"));
    }
}
