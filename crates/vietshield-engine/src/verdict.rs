//! Kết quả quét của một file (specs/detection-engine, "Kết quả có ba mức và nêu rõ căn cứ").

use serde::{Deserialize, Serialize};

/// Mức kết luận. Thứ tự tăng dần theo mức nguy hiểm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Level {
    #[serde(rename = "clean")]
    Clean,
    #[serde(rename = "suspicious")]
    Suspicious,
    #[serde(rename = "malicious")]
    Malicious,
}

impl Level {
    pub fn name_vi(self) -> &'static str {
        match self {
            Level::Clean => "Sạch",
            Level::Suspicious => "Nghi ngờ",
            Level::Malicious => "Độc hại",
        }
    }
}

/// Loại mối nguy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThreatKind {
    #[serde(rename = "virus")]
    Virus,
    #[serde(rename = "trojan")]
    Trojan,
    #[serde(rename = "ransomware")]
    Ransomware,
    #[serde(rename = "worm")]
    Worm,
    #[serde(rename = "spyware")]
    Spyware,
    #[serde(rename = "adware")]
    Adware,
    #[serde(rename = "pua")]
    Pua,
    /// File thử chuẩn (EICAR): không nguy hiểm, dùng để kiểm tra bộ máy.
    #[serde(rename = "test-file")]
    TestFile,
    #[serde(rename = "other")]
    Other,
}

impl ThreatKind {
    pub fn name_vi(self) -> &'static str {
        match self {
            ThreatKind::Virus => "virus",
            ThreatKind::Trojan => "trojan",
            ThreatKind::Ransomware => "ransomware",
            ThreatKind::Worm => "sâu",
            ThreatKind::Spyware => "phần mềm gián điệp",
            ThreatKind::Adware => "phần mềm quảng cáo",
            ThreatKind::Pua => "phần mềm không mong muốn",
            ThreatKind::TestFile => "file thử",
            ThreatKind::Other => "khác",
        }
    }

    /// Đọc loại mối nguy từ mã trong file dữ liệu. Mã lạ thành [`ThreatKind::Other`].
    pub fn from_code(code: &str) -> ThreatKind {
        match code.trim().to_ascii_lowercase().as_str() {
            "virus" => ThreatKind::Virus,
            "trojan" => ThreatKind::Trojan,
            "ransomware" => ThreatKind::Ransomware,
            "worm" => ThreatKind::Worm,
            "spyware" => ThreatKind::Spyware,
            "adware" => ThreatKind::Adware,
            "pua" => ThreatKind::Pua,
            "test-file" => ThreatKind::TestFile,
            _ => ThreatKind::Other,
        }
    }
}

/// Lớp đã phát hiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer {
    #[serde(rename = "hash")]
    Hash,
    #[serde(rename = "rule")]
    Rule,
    #[serde(rename = "static")]
    Static,
    #[serde(rename = "amsi")]
    Amsi,
}

impl Layer {
    pub fn name_vi(self) -> &'static str {
        match self {
            Layer::Hash => "mã băm",
            Layer::Rule => "luật",
            Layer::Static => "phân tích tĩnh",
            Layer::Amsi => "AMSI",
        }
    }
}

/// Kết quả quét một file. Kết quả khác "Sạch" luôn có loại, tên nhận diện và lớp phát hiện.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    pub level: Level,
    pub kind: Option<ThreatKind>,
    pub name: Option<String>,
    pub layer: Option<Layer>,
    /// SHA-256 của nội dung, dạng hex chữ thường.
    pub sha256: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_are_ordered() {
        assert!(Level::Clean < Level::Suspicious && Level::Suspicious < Level::Malicious);
    }

    #[test]
    fn unknown_threat_code_is_other() {
        assert_eq!(ThreatKind::from_code("Trojan"), ThreatKind::Trojan);
        assert_eq!(ThreatKind::from_code("gi-do"), ThreatKind::Other);
    }
}
