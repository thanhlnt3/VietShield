//! Các loại thông tin nhạy cảm và độ tin cậy của một phát hiện.

use serde::{Deserialize, Serialize};

/// Loại thông tin nhạy cảm. Mã của mỗi loại (`code`) là phần chữ trong nhãn `[LOẠI_N]`,
/// chỉ gồm chữ ASCII in hoa và gạch dưới (specs/llm-redaction).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    #[serde(rename = "CCCD")]
    Cccd,
    #[serde(rename = "CMND")]
    Cmnd,
    #[serde(rename = "HO_CHIEU")]
    HoChieu,
    #[serde(rename = "MST")]
    Mst,
    #[serde(rename = "BHXH")]
    Bhxh,
    #[serde(rename = "THE")]
    The,
    #[serde(rename = "TAI_KHOAN")]
    TaiKhoan,
    #[serde(rename = "CVV")]
    Cvv,
    #[serde(rename = "OTP")]
    Otp,
    #[serde(rename = "MAT_KHAU")]
    MatKhau,
    #[serde(rename = "KHOA_API")]
    KhoaApi,
    #[serde(rename = "KHOA_RIENG")]
    KhoaRieng,
    #[serde(rename = "SDT")]
    Sdt,
    #[serde(rename = "EMAIL")]
    Email,
    #[serde(rename = "TEN")]
    Ten,
    #[serde(rename = "DIA_CHI")]
    DiaChi,
    #[serde(rename = "RIENG")]
    Rieng,
}

impl Kind {
    pub const ALL: [Kind; 17] = [
        Kind::Cccd,
        Kind::Cmnd,
        Kind::HoChieu,
        Kind::Mst,
        Kind::Bhxh,
        Kind::The,
        Kind::TaiKhoan,
        Kind::Cvv,
        Kind::Otp,
        Kind::MatKhau,
        Kind::KhoaApi,
        Kind::KhoaRieng,
        Kind::Sdt,
        Kind::Email,
        Kind::Ten,
        Kind::DiaChi,
        Kind::Rieng,
    ];

    /// Mã dùng trong nhãn, ví dụ `CCCD` trong `[CCCD_1]`.
    pub fn code(self) -> &'static str {
        match self {
            Kind::Cccd => "CCCD",
            Kind::Cmnd => "CMND",
            Kind::HoChieu => "HO_CHIEU",
            Kind::Mst => "MST",
            Kind::Bhxh => "BHXH",
            Kind::The => "THE",
            Kind::TaiKhoan => "TAI_KHOAN",
            Kind::Cvv => "CVV",
            Kind::Otp => "OTP",
            Kind::MatKhau => "MAT_KHAU",
            Kind::KhoaApi => "KHOA_API",
            Kind::KhoaRieng => "KHOA_RIENG",
            Kind::Sdt => "SDT",
            Kind::Email => "EMAIL",
            Kind::Ten => "TEN",
            Kind::DiaChi => "DIA_CHI",
            Kind::Rieng => "RIENG",
        }
    }

    /// Tìm loại theo mã, không phân biệt hoa thường.
    pub fn from_code(code: &str) -> Option<Kind> {
        let code = code.trim();
        Kind::ALL.into_iter().find(|k| k.code().eq_ignore_ascii_case(code))
    }

    /// Tên tiếng Việt hiện trên giao diện.
    pub fn name_vi(self) -> &'static str {
        match self {
            Kind::Cccd => "Căn cước công dân",
            Kind::Cmnd => "Chứng minh nhân dân",
            Kind::HoChieu => "Hộ chiếu",
            Kind::Mst => "Mã số thuế",
            Kind::Bhxh => "Số bảo hiểm xã hội",
            Kind::The => "Số thẻ ngân hàng",
            Kind::TaiKhoan => "Số tài khoản ngân hàng",
            Kind::Cvv => "Mã CVV",
            Kind::Otp => "Mã OTP",
            Kind::MatKhau => "Mật khẩu",
            Kind::KhoaApi => "Khóa API",
            Kind::KhoaRieng => "Khóa riêng",
            Kind::Sdt => "Số điện thoại",
            Kind::Email => "Email",
            Kind::Ten => "Tên người",
            Kind::DiaChi => "Địa chỉ",
            Kind::Rieng => "Từ điển riêng",
        }
    }

    /// Tên tiếng Anh hiện trên giao diện.
    pub fn name_en(self) -> &'static str {
        match self {
            Kind::Cccd => "Citizen ID",
            Kind::Cmnd => "Old national ID",
            Kind::HoChieu => "Passport",
            Kind::Mst => "Tax code",
            Kind::Bhxh => "Social insurance number",
            Kind::The => "Bank card number",
            Kind::TaiKhoan => "Bank account number",
            Kind::Cvv => "CVV code",
            Kind::Otp => "OTP code",
            Kind::MatKhau => "Password",
            Kind::KhoaApi => "API key",
            Kind::KhoaRieng => "Private key",
            Kind::Sdt => "Phone number",
            Kind::Email => "Email",
            Kind::Ten => "Person name",
            Kind::DiaChi => "Address",
            Kind::Rieng => "Custom dictionary",
        }
    }

    /// Loại chỉ có độ tin cậy thấp (tên người, địa chỉ) mặc định tắt
    /// (specs/sensitive-data-detection, "Bật, tắt từng loại").
    pub fn default_enabled(self) -> bool {
        !matches!(self, Kind::Ten | Kind::DiaChi)
    }
}

/// Độ tin cậy của một phát hiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Confidence {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

impl Confidence {
    pub fn name_vi(self) -> &'static str {
        match self {
            Confidence::Low => "thấp",
            Confidence::Medium => "trung bình",
            Confidence::High => "cao",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_ascii_upper_and_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for k in Kind::ALL {
            let code = k.code();
            assert!(code.chars().all(|c| c.is_ascii_uppercase() || c == '_'), "{code}");
            assert!(seen.insert(code), "mã trùng: {code}");
            assert_eq!(Kind::from_code(&code.to_lowercase()), Some(k));
        }
        assert_eq!(Kind::from_code("KHONG_CO"), None);
    }

    #[test]
    fn serde_uses_codes() {
        assert_eq!(serde_json::to_string(&Kind::TaiKhoan).unwrap(), "\"TAI_KHOAN\"");
        assert_eq!(serde_json::from_str::<Kind>("\"CCCD\"").unwrap(), Kind::Cccd);
    }

    #[test]
    fn low_confidence_kinds_are_off_by_default() {
        assert!(!Kind::Ten.default_enabled());
        assert!(!Kind::DiaChi.default_enabled());
        assert!(Kind::Cccd.default_enabled());
    }
}
