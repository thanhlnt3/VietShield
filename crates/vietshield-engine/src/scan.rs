//! Điều phối quét theo yêu cầu (specs/malware-scanning, design.md D4).
//!
//! Bản 1.0 quét tuần tự trên luồng gọi. Nhóm luồng, bộ nhớ đệm kết quả và file nén thuộc
//! nhóm task 5 và 7.

use crate::verdict::{Level, Verdict};
use crate::Engine;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::{Duration, Instant};
use walkdir::WalkDir;

/// Một phát hiện trong lượt quét.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub path: PathBuf,
    pub verdict: Verdict,
}

/// Tổng kết một lượt quét.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanSummary {
    /// Số file đã quét xong.
    pub files: u64,
    /// Tổng số byte đã đọc.
    pub bytes: u64,
    pub detections: Vec<Detection>,
    /// File không quét được, kèm lý do. Lượt quét không dừng vì chúng.
    pub unreadable: Vec<(PathBuf, String)>,
    /// Lượt quét bị người dùng hủy giữa chừng. Các kết quả đã có vẫn được giữ.
    pub cancelled: bool,
    pub elapsed: Duration,
}

/// Sự kiện gửi ra trong lúc quét, để giao diện hiện tiến độ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanEvent {
    /// Bắt đầu quét một file.
    File(PathBuf),
    Detection(Detection),
    Unreadable(PathBuf, String),
}

const RUNNING: u8 = 0;
const PAUSED: u8 = 1;

/// Điều khiển một lượt quét từ luồng khác: tạm dừng, tiếp tục, hủy.
#[derive(Debug, Default)]
pub struct ScanControl {
    cancel: AtomicBool,
    state: AtomicU8,
}

impl ScanControl {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    pub fn set_paused(&self, paused: bool) {
        self.state.store(if paused { PAUSED } else { RUNNING }, Ordering::SeqCst);
    }

    pub fn is_paused(&self) -> bool {
        self.state.load(Ordering::SeqCst) == PAUSED
    }

    /// Chờ khi đang tạm dừng. Trả `false` nếu lượt quét đã bị hủy.
    fn checkpoint(&self) -> bool {
        while self.is_paused() && !self.is_cancelled() {
            std::thread::sleep(Duration::from_millis(50));
        }
        !self.is_cancelled()
    }
}

fn io_reason(e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        NotFound => "không còn tồn tại".to_string(),
        PermissionDenied => "không đủ quyền hoặc đang bị khóa".to_string(),
        _ => match e.raw_os_error() {
            // ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION trên Windows.
            Some(32) | Some(33) if cfg!(windows) => "đang bị khóa".to_string(),
            _ => e.to_string(),
        },
    }
}

/// Quét các file và thư mục đã cho (kể cả thư mục con). Không đi theo liên kết tượng trưng.
/// Lỗi của một file không làm dừng lượt quét.
pub fn scan_paths(
    engine: &Engine,
    paths: &[PathBuf],
    control: &ScanControl,
    mut on_event: impl FnMut(ScanEvent),
) -> ScanSummary {
    let started = Instant::now();
    let mut summary = ScanSummary::default();

    'outer: for root in paths {
        if !root.exists() {
            let reason = "không còn tồn tại".to_string();
            on_event(ScanEvent::Unreadable(root.clone(), reason.clone()));
            summary.unreadable.push((root.clone(), reason));
            continue;
        }
        for entry in WalkDir::new(root).follow_links(false) {
            if !control.checkpoint() {
                summary.cancelled = true;
                break 'outer;
            }
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    let path = e.path().map(Path::to_path_buf).unwrap_or_else(|| root.clone());
                    let reason = e.io_error().map(io_reason).unwrap_or_else(|| e.to_string());
                    on_event(ScanEvent::Unreadable(path.clone(), reason.clone()));
                    summary.unreadable.push((path, reason));
                    continue;
                }
            };
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path().to_path_buf();
            on_event(ScanEvent::File(path.clone()));

            // Cô lập lỗi: một file làm bộ phân tích hỏng thì chỉ file đó bị ghi "không quét được".
            let result = catch_unwind(AssertUnwindSafe(|| engine.scan_file(&path)));
            match result {
                Ok(Ok(verdict)) => {
                    summary.files += 1;
                    summary.bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
                    if verdict.level != Level::Clean {
                        let detection = Detection { path, verdict };
                        on_event(ScanEvent::Detection(detection.clone()));
                        summary.detections.push(detection);
                    }
                }
                Ok(Err(e)) => {
                    let reason = io_reason(&e);
                    on_event(ScanEvent::Unreadable(path.clone(), reason.clone()));
                    summary.unreadable.push((path, reason));
                }
                Err(_) => {
                    let reason = "bộ phân tích gặp lỗi".to_string();
                    on_event(ScanEvent::Unreadable(path.clone(), reason.clone()));
                    summary.unreadable.push((path, reason));
                }
            }
        }
    }
    summary.elapsed = started.elapsed();
    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eicar_test_content;
    use std::fs;

    /// Thư mục tạm cho một test, tự xóa khi xong. Nằm trong thư mục bản dựng của dự án (trên ổ E),
    /// không phải thư mục tạm của hệ thống.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            // Gốc kho mã là hai cấp trên thư mục của crate.
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("thiếu gốc kho mã");
            let base = root.join("target").join("test-tmp");
            let dir = base.join(format!("{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Bộ máy thử với một mã băm của nội dung lành tính tự tạo. Không ghi nội dung EICAR ra đĩa,
    /// vì trình diệt virus trên máy phát triển sẽ xóa file giữa lúc test.
    fn test_engine(marker: &[u8]) -> Engine {
        let sha = Engine::with_builtin_data().scan_bytes(marker).sha256;
        let (db, bad) = crate::HashDb::from_text(&format!("{sha} VietShield.Test.Marker trojan"));
        assert_eq!(bad, 0);
        Engine::new(crate::HashDb::builtin().merge(db))
    }

    const MARKER: &[u8] = b"VIETSHIELD-TEST-MARKER: noi dung lanh tinh dung de kiem thu lop ma bam\n";

    #[test]
    fn quet_thu_muc_ke_ca_thu_muc_con() {
        let tmp = TempDir::new("quet-thu-muc");
        fs::create_dir_all(tmp.0.join("thư mục con").join("cháu")).unwrap();
        fs::write(tmp.0.join("sạch.txt"), "xin chào").unwrap();
        fs::write(tmp.0.join("thư mục con").join("Hợp đồng thuê nhà.pdf.exe"), MARKER).unwrap();
        fs::write(tmp.0.join("thư mục con").join("cháu").join("ảnh.bin"), [0u8; 1000]).unwrap();

        let engine = test_engine(MARKER);
        let mut events = Vec::new();
        let summary = scan_paths(&engine, &[tmp.0.clone()], &ScanControl::new(), |e| events.push(e));

        assert_eq!(summary.files, 3);
        assert!(!summary.cancelled);
        assert!(summary.unreadable.is_empty());
        assert_eq!(summary.detections.len(), 1);
        let d = &summary.detections[0];
        assert!(d.path.ends_with("Hợp đồng thuê nhà.pdf.exe"), "tên file tiếng Việt giữ đúng dấu");
        assert_eq!(d.verdict.level, Level::Malicious);
        assert_eq!(d.verdict.name.as_deref(), Some("VietShield.Test.Marker"));
        assert_eq!(events.iter().filter(|e| matches!(e, ScanEvent::File(_))).count(), 3);
        assert_eq!(events.iter().filter(|e| matches!(e, ScanEvent::Detection(_))).count(), 1);
    }

    #[test]
    fn may_sach() {
        let tmp = TempDir::new("may-sach");
        fs::write(tmp.0.join("a.txt"), "a").unwrap();
        fs::write(tmp.0.join("b.txt"), "b").unwrap();
        let summary = scan_paths(&Engine::with_builtin_data(), &[tmp.0.clone()], &ScanControl::new(), |_| {});
        assert_eq!((summary.files, summary.detections.len()), (2, 0));
        assert_eq!(summary.bytes, 2);
    }

    #[test]
    fn duong_dan_khong_ton_tai_khong_lam_dung_luot_quet() {
        let tmp = TempDir::new("khong-ton-tai");
        fs::write(tmp.0.join("a.txt"), "a").unwrap();
        let missing = tmp.0.join("khong-co");
        let summary =
            scan_paths(&Engine::with_builtin_data(), &[missing.clone(), tmp.0.clone()], &ScanControl::new(), |_| {});
        assert_eq!(summary.files, 1);
        assert_eq!(summary.unreadable.len(), 1);
        assert_eq!(summary.unreadable[0].0, missing);
    }

    #[test]
    fn quet_mot_file_don() {
        let tmp = TempDir::new("mot-file");
        let file = tmp.0.join("một file.bin");
        fs::write(&file, MARKER).unwrap();
        let summary = scan_paths(&test_engine(MARKER), &[file.clone()], &ScanControl::new(), |_| {});
        assert_eq!(summary.files, 1);
        assert_eq!(summary.detections[0].path, file);
    }

    #[test]
    fn huy_giua_chung_giu_ket_qua_da_co() {
        let tmp = TempDir::new("huy");
        for i in 0..20 {
            fs::write(tmp.0.join(format!("{i:02}.bin")), MARKER).unwrap();
        }
        let engine = test_engine(MARKER);
        let control = ScanControl::new();
        let mut seen = 0;
        let summary = scan_paths(&engine, &[tmp.0.clone()], &control, |e| {
            if matches!(e, ScanEvent::Detection(_)) {
                seen += 1;
                if seen == 2 {
                    control.cancel();
                }
            }
        });
        assert!(summary.cancelled);
        assert_eq!(summary.detections.len(), 2, "hai mối nguy đã tìm thấy vẫn nằm trong kết quả");
        assert!(summary.files < 20);
    }

    #[test]
    fn tam_dung_roi_tiep_tuc() {
        let tmp = TempDir::new("tam-dung");
        for i in 0..5 {
            fs::write(tmp.0.join(format!("{i}.txt")), "x").unwrap();
        }
        let engine = Engine::with_builtin_data();
        let control = ScanControl::new();
        control.set_paused(true);
        std::thread::scope(|s| {
            let worker = s.spawn(|| scan_paths(&engine, &[tmp.0.clone()], &control, |_| {}));
            std::thread::sleep(Duration::from_millis(200));
            assert!(!worker.is_finished(), "lượt quét phải đứng yên khi đang tạm dừng");
            control.set_paused(false);
            let summary = worker.join().unwrap();
            assert_eq!(summary.files, 5);
            assert!(!summary.cancelled);
        });
    }

    #[test]
    fn noi_dung_eicar_trong_bo_nho_bi_phat_hien() {
        let v = Engine::with_builtin_data().scan_bytes(&eicar_test_content());
        assert_eq!(v.level, Level::Malicious);
    }
}
