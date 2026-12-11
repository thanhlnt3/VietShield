//! Lõi dùng chung của VietShield, không phụ thuộc giao diện và không phụ thuộc Windows
//! (specs/platform-support, "Lõi không phụ thuộc nền tảng").

pub mod paths;

/// Tên sản phẩm hiện trên giao diện, tiêu đề cửa sổ và `--version`.
pub const PRODUCT_NAME: &str = "VietShield";
/// Mã app trong F-Eco; trùng `id` trong `f-app.toml`.
pub const APP_ID: &str = "vietshield";
/// Phiên bản SemVer; phải trùng `version` trong `f-app.toml` (specs/build-and-release).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Chuỗi hex chữ thường của một dãy byte.
pub fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

/// Đọc 64 ký tự hex thành 32 byte. Trả `None` nếu sai độ dài hoặc có ký tự không phải hex.
pub fn hex32(s: &str) -> Option<[u8; 32]> {
    let s = s.trim();
    if s.len() != 64 || !s.is_ascii() {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, chunk) in s.as_bytes().chunks(2).enumerate() {
        let hi = (chunk[0] as char).to_digit(16)?;
        let lo = (chunk[1] as char).to_digit(16)?;
        out[i] = (hi * 16 + lo) as u8;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let bytes: Vec<u8> = (0u8..32).collect();
        let hex = to_hex(&bytes);
        assert_eq!(hex.len(), 64);
        assert_eq!(hex32(&hex).unwrap().to_vec(), bytes);
        assert_eq!(hex32(&hex.to_uppercase()).unwrap().to_vec(), bytes);
    }

    #[test]
    fn hex32_rejects_bad_input() {
        assert!(hex32("abc").is_none());
        assert!(hex32(&"g".repeat(64)).is_none());
        assert!(hex32(&"é".repeat(32)).is_none());
    }

    #[test]
    fn version_is_semver() {
        let parts: Vec<&str> = VERSION.split('.').collect();
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(|p| p.parse::<u32>().is_ok()));
    }
}
