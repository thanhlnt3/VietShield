//! Bỏ dấu tiếng Việt kèm bảng ánh xạ vị trí về văn bản gốc (design.md D8).
//!
//! Bộ nhận diện so khớp trên bản đã bỏ dấu, nên từ khóa "mật khẩu", "mat khau" và "mật khẩu"
//! viết ở dạng tổ hợp (NFD) đều khớp như nhau. Kết quả được đổi về vị trí trong văn bản gốc.

use unicode_normalization::char::{decompose_canonical, is_combining_mark};

/// Văn bản đã bỏ dấu. `text` giữ nguyên hoa thường; chữ cái tiếng Việt thành chữ ASCII.
pub struct Folded {
    pub text: String,
    /// `map[i]` là vị trí byte trong văn bản gốc của ký tự sinh ra byte `i` của `text`.
    /// Có thêm một phần tử cuối bằng độ dài văn bản gốc.
    map: Vec<usize>,
}

impl Folded {
    pub fn new(src: &str) -> Self {
        let mut text = String::with_capacity(src.len());
        let mut map = Vec::with_capacity(src.len() + 1);
        let mut buf = [0u8; 4];
        for (offset, c) in src.char_indices() {
            if c.is_ascii() {
                text.push(c);
                map.push(offset);
                continue;
            }
            let mut push = |d: char| {
                let d = match d {
                    'đ' => 'd',
                    'Đ' => 'D',
                    other => other,
                };
                if is_combining_mark(d) {
                    return;
                }
                let n = d.encode_utf8(&mut buf).len();
                text.push(d);
                for _ in 0..n {
                    map.push(offset);
                }
            };
            decompose_canonical(c, &mut push);
        }
        map.push(src.len());
        Folded { text, map }
    }

    /// Bản chữ thường của `text`. Cùng độ dài byte nên dùng chung bảng ánh xạ.
    pub fn lower(&self) -> String {
        self.text.to_ascii_lowercase()
    }

    /// Đổi khoảng `[start, end)` trong `text` về khoảng trong văn bản gốc.
    /// Hai đầu luôn rơi vào ranh giới ký tự của văn bản gốc. Dấu tổ hợp đi sau ký tự cuối
    /// được tính vào khoảng.
    pub fn src_range(&self, start: usize, end: usize) -> (usize, usize) {
        let last = self.map.len() - 1;
        (self.map[start.min(last)], self.map[end.min(last)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_normalization::UnicodeNormalization;

    #[test]
    fn folds_vietnamese() {
        let f = Folded::new("Mật khẩu của Đặng Thị Hằng");
        assert_eq!(f.text, "Mat khau cua Dang Thi Hang");
        assert_eq!(f.lower(), "mat khau cua dang thi hang");
    }

    #[test]
    fn nfc_and_nfd_fold_the_same() {
        let nfc = "số tài khoản";
        let nfd: String = nfc.nfd().collect();
        assert_ne!(nfc, nfd);
        assert_eq!(Folded::new(nfc).text, Folded::new(&nfd).text);
    }

    #[test]
    fn ranges_map_back_to_source() {
        let src = "chị Hằng: 0912345678!";
        let f = Folded::new(src);
        let s = f.text.find("0912345678").unwrap();
        let (a, b) = f.src_range(s, s + 10);
        assert_eq!(&src[a..b], "0912345678");
        let s = f.text.find("Hang").unwrap();
        let (a, b) = f.src_range(s, s + 4);
        assert_eq!(&src[a..b], "Hằng");
    }

    #[test]
    fn combining_marks_stay_inside_the_range() {
        let src: String = "Hằng ơi".nfd().collect();
        let f = Folded::new(&src);
        let (a, b) = f.src_range(0, 4);
        assert_eq!(src[a..b].nfc().collect::<String>(), "Hằng");
        assert!(src.is_char_boundary(a) && src.is_char_boundary(b));
    }

    #[test]
    fn keeps_other_scripts_and_emoji() {
        let src = "日本語 😀 abc";
        let f = Folded::new(src);
        assert_eq!(f.text, src);
        let (a, b) = f.src_range(0, f.text.len());
        assert_eq!((a, b), (0, src.len()));
    }
}
