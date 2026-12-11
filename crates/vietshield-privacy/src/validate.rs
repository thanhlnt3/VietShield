//! Các bộ kiểm loại bỏ kết quả sai của mẫu số (design.md D8).

/// Mã tỉnh, thành phố ở 3 số đầu của số căn cước công dân.
const PROVINCE_CODES: [u16; 63] = [
    1, 2, 4, 6, 8, 10, 11, 12, 14, 15, 17, 19, 20, 22, 24, 25, 26, 27, 30, 31, 33, 34, 35, 36, 37, 38, 40, 42, 44,
    45, 46, 48, 49, 51, 52, 54, 56, 58, 60, 62, 64, 66, 67, 68, 70, 72, 74, 75, 77, 79, 80, 82, 83, 84, 86, 87, 89,
    91, 92, 93, 94, 95, 96,
];

fn digits(s: &str) -> Option<Vec<u8>> {
    s.bytes().map(|b| b.is_ascii_digit().then(|| b - b'0')).collect()
}

/// Số căn cước công dân 12 số: 3 số mã tỉnh, 1 số thế kỷ và giới tính, 2 số năm sinh, 6 số ngẫu nhiên.
pub fn cccd(s: &str) -> bool {
    let Some(d) = digits(s) else { return false };
    if d.len() != 12 {
        return false;
    }
    let province = d[0] as u16 * 100 + d[1] as u16 * 10 + d[2] as u16;
    if PROVINCE_CODES.binary_search(&province).is_err() {
        return false;
    }
    // 0, 1: sinh thế kỷ 20 (nam, nữ); 2, 3: sinh thế kỷ 21 (nam, nữ).
    match d[3] {
        0 | 1 => true,
        // Người sinh thế kỷ 21: năm sinh chưa thể vượt quá những năm 2040.
        2 | 3 => d[4] * 10 + d[5] <= 49,
        _ => false,
    }
}

/// Thuật toán Luhn cho số thẻ.
pub fn luhn(d: &[u8]) -> bool {
    if d.len() < 2 {
        return false;
    }
    let mut sum = 0u32;
    for (i, &x) in d.iter().rev().enumerate() {
        let mut v = x as u32;
        if i % 2 == 1 {
            v *= 2;
            if v > 9 {
                v -= 9;
            }
        }
        sum += v;
    }
    sum % 10 == 0
}

/// Đầu số của các tổ chức thẻ phổ biến (Visa, Mastercard, American Express, JCB, Discover,
/// UnionPay, NAPAS). Giảm báo nhầm với mã đơn hàng tình cờ đúng Luhn.
fn known_card_prefix(d: &[u8]) -> bool {
    let p2 = d[0] as u32 * 10 + d[1] as u32;
    let p4 = p2 * 100 + d[2] as u32 * 10 + d[3] as u32;
    d[0] == 4
        || (51..=55).contains(&p2)
        || (2221..=2720).contains(&p4)
        || p2 == 34
        || p2 == 37
        || p2 == 35
        || p4 == 6011
        || p2 == 65
        || p2 == 62
        || p4 == 9704
}

/// Số thẻ ngân hàng: 13–19 số, đúng Luhn, đầu số quen thuộc, không phải toàn một chữ số.
pub fn card(d: &[u8]) -> bool {
    (13..=19).contains(&d.len()) && known_card_prefix(d) && luhn(d) && d.iter().any(|&x| x != d[0])
}

/// Mã số thuế 10 số: số thứ 10 là số kiểm tra của 9 số đầu.
pub fn mst(s: &str) -> bool {
    let Some(d) = digits(s) else { return false };
    if d.len() != 10 {
        return false;
    }
    const WEIGHTS: [u32; 9] = [31, 29, 23, 19, 17, 13, 7, 5, 3];
    let sum: u32 = d.iter().zip(WEIGHTS).map(|(&x, w)| x as u32 * w).sum();
    let check = 10 - (sum % 11) as i32;
    check == d[9] as i32
}

/// Số di động Việt Nam ở dạng chỉ có chữ số (có thể bắt đầu bằng `84` hoặc `0`).
/// Trả về dạng chuẩn bắt đầu bằng `0`.
pub fn phone(digits_only: &str) -> Option<String> {
    let national = if let Some(rest) = digits_only.strip_prefix("84") {
        rest
    } else {
        digits_only.strip_prefix('0')?
    };
    if national.len() != 9 || !national.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    matches!(national.as_bytes()[0], b'3' | b'5' | b'7' | b'8' | b'9').then(|| format!("0{national}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Vec<u8> {
        digits(s).unwrap()
    }

    #[test]
    fn cccd_structure() {
        assert!(cccd("001090012345")); // Hà Nội, nam sinh 1990
        assert!(cccd("079301000001")); // TP Hồ Chí Minh, nữ sinh 2001
        assert!(!cccd("999912345678")); // 999 không phải mã tỉnh
        assert!(!cccd("003090012345")); // 003 không có trong danh mục
        assert!(!cccd("001590012345")); // mã thế kỷ 5 chưa dùng
        assert!(!cccd("00109001234")); // 11 số
        assert!(!cccd("00109001234a"));
    }

    #[test]
    fn province_list_is_sorted() {
        assert!(PROVINCE_CODES.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn luhn_and_card() {
        assert!(card(&d("4111111111111111")));
        assert!(card(&d("5500005555555559")));
        assert!(card(&d("340000000000009")));
        assert!(!card(&d("1234567812345678"))); // sai Luhn
        assert!(!card(&d("4111111111111112")));
        assert!(!card(&d("411111111111"))); // 12 số
        assert!(!card(&d("0000000000000000")));
    }

    #[test]
    fn mst_check_digit() {
        assert!(mst("0123456787"));
        assert!(!mst("0123456789"));
        assert!(!mst("012345678"));
    }

    #[test]
    fn phone_numbers() {
        assert_eq!(phone("0912345678").as_deref(), Some("0912345678"));
        assert_eq!(phone("84912345678").as_deref(), Some("0912345678"));
        assert_eq!(phone("0123456789"), None); // đầu số 1 không phải di động
        assert_eq!(phone("091234567"), None);
    }
}
