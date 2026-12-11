//! Bộ máy phát hiện của VietShield (specs/detection-engine, design.md D3–D4).
//!
//! Bản 1.0 có lớp mã băm và điều phối quét theo yêu cầu. Bộ máy không bao giờ chạy hay nạp
//! file đang quét: nó chỉ đọc byte.

pub mod hashdb;
pub mod scan;
pub mod verdict;

pub use hashdb::{HashDb, HashEntry};
pub use scan::{scan_paths, Detection, ScanControl, ScanEvent, ScanSummary};
pub use verdict::{Layer, Level, ThreatKind, Verdict};

use sha2::{Digest, Sha256};
use std::io::{self, Read};
use std::path::Path;

/// Bộ máy phát hiện: chuỗi lớp từ rẻ đến đắt. Lớp nào kết luận "Độc hại" thì dừng.
pub struct Engine {
    hashes: HashDb,
}

impl Engine {
    /// Bộ máy với danh sách mã băm đã cho.
    pub fn new(hashes: HashDb) -> Self {
        Engine { hashes }
    }

    /// Bộ máy với dữ liệu nền đi kèm ứng dụng.
    pub fn with_builtin_data() -> Self {
        Engine::new(HashDb::builtin())
    }

    /// Số mã băm trong dữ liệu nhận diện đang dùng.
    pub fn hash_count(&self) -> usize {
        self.hashes.len()
    }

    /// Quét một luồng dữ liệu. Đọc theo từng khối, không nạp cả nội dung vào bộ nhớ.
    pub fn scan_reader(&self, mut reader: impl Read) -> io::Result<Verdict> {
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            };
            hasher.update(&buf[..n]);
        }
        let digest: [u8; 32] = hasher.finalize().into();
        Ok(self.verdict_for_hash(digest))
    }

    /// Quét một khối byte trong bộ nhớ.
    pub fn scan_bytes(&self, bytes: &[u8]) -> Verdict {
        let digest: [u8; 32] = Sha256::digest(bytes).into();
        self.verdict_for_hash(digest)
    }

    /// Quét một file trên đĩa.
    pub fn scan_file(&self, path: &Path) -> io::Result<Verdict> {
        self.scan_reader(std::fs::File::open(path)?)
    }

    fn verdict_for_hash(&self, digest: [u8; 32]) -> Verdict {
        let sha256 = vietshield_core::to_hex(&digest);
        match self.hashes.lookup(&digest) {
            Some(entry) => Verdict {
                level: Level::Malicious,
                kind: Some(entry.kind),
                name: Some(entry.name.clone()),
                layer: Some(Layer::Hash),
                sha256,
            },
            None => Verdict { level: Level::Clean, kind: None, name: None, layer: None, sha256 },
        }
    }

    /// Tự kiểm tra: tạo nội dung file thử chuẩn EICAR trong bộ nhớ rồi quét
    /// (specs/detection-engine, "Nhận diện file thử chuẩn EICAR").
    pub fn self_test(&self) -> bool {
        let v = self.scan_bytes(&eicar_test_content());
        v.level == Level::Malicious && v.name.as_deref().is_some_and(|n| n.contains("EICAR"))
    }
}

/// Nội dung file thử chuẩn EICAR (68 byte). Được ghép từ nhiều mảnh lúc chạy, để chuỗi này không
/// nằm liền mạch trong kho mã (specs/dependency-licensing, "Kho mã không chứa mã độc thật").
pub fn eicar_test_content() -> Vec<u8> {
    let parts: [&[u8]; 5] = [b"X5O!P%@AP[4\\PZX54(P^)", b"7CC)7}$EIC", b"AR-STANDARD-ANTI", b"VIRUS-TEST-FI", b"LE!$H+H*"];
    parts.concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eicar_content_is_the_standard_68_bytes() {
        assert_eq!(eicar_test_content().len(), 68);
    }

    #[test]
    fn khop_ma_bam() {
        // Scenario "Khớp mã băm" và "Tự kiểm tra".
        let engine = Engine::with_builtin_data();
        let v = engine.scan_bytes(&eicar_test_content());
        assert_eq!(v.level, Level::Malicious);
        assert_eq!(v.layer, Some(Layer::Hash));
        assert_eq!(v.kind, Some(ThreatKind::TestFile));
        assert!(v.name.as_deref().unwrap().contains("EICAR"));
        assert_eq!(v.sha256, "275a021bbfb6489e54d471899f7db9d1663fc695ec2fe2a2c4538aabf651fd0f");
        assert!(engine.self_test());
    }

    #[test]
    fn file_sach() {
        let engine = Engine::with_builtin_data();
        let v = engine.scan_bytes(b"xin chao VietShield");
        assert_eq!(v.level, Level::Clean);
        assert!(v.kind.is_none() && v.name.is_none() && v.layer.is_none());
        assert_eq!(v.sha256.len(), 64);
    }

    #[test]
    fn doc_theo_luong_cho_cung_ket_qua() {
        /// Trả dữ liệu từng 7 byte một, để kiểm tra việc đọc theo khối.
        struct Drip<'a>(&'a [u8]);
        impl Read for Drip<'_> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                let n = self.0.len().min(7).min(buf.len());
                buf[..n].copy_from_slice(&self.0[..n]);
                self.0 = &self.0[n..];
                Ok(n)
            }
        }
        let engine = Engine::with_builtin_data();
        let content = eicar_test_content();
        assert_eq!(engine.scan_reader(Drip(&content)).unwrap(), engine.scan_bytes(&content));
    }

    #[test]
    fn luong_lon_khong_nap_ca_vao_bo_nho() {
        // 256 MB số 0, sinh ra khi đọc: bộ máy chỉ giữ một khối 64 KB.
        let engine = Engine::with_builtin_data();
        let v = engine.scan_reader(io::repeat(0).take(256 * 1024 * 1024)).unwrap();
        assert_eq!(v.level, Level::Clean);
    }
}
