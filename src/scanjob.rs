//! Một lượt quét chạy ở luồng nền (specs/malware-scanning): giao diện không bị đứng, người dùng
//! tạm dừng hoặc hủy được.

use vietshield_engine::{scan_paths, Detection, Engine, ScanControl, ScanEvent, ScanSummary};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};

enum Message {
    Detection(Detection),
    Unreadable(PathBuf, String),
    Done(ScanSummary),
}

#[derive(Default)]
struct Progress {
    files: AtomicU64,
    current: Mutex<Option<PathBuf>>,
}

struct Running {
    control: Arc<ScanControl>,
    progress: Arc<Progress>,
    rx: Receiver<Message>,
}

/// Trạng thái quét mà giao diện hiển thị.
#[derive(Default)]
pub struct ScanState {
    running: Option<Running>,
    /// Các đích của lượt quét gần nhất.
    pub targets: Vec<PathBuf>,
    pub detections: Vec<Detection>,
    pub unreadable: Vec<(PathBuf, String)>,
    /// Tổng kết của lượt quét gần nhất đã xong.
    pub summary: Option<ScanSummary>,
    /// Lượt quét dừng bất thường (luồng nền kết thúc mà không gửi tổng kết).
    pub failed: bool,
}

impl ScanState {
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn is_paused(&self) -> bool {
        self.running.as_ref().is_some_and(|r| r.control.is_paused())
    }

    /// Số file đã quét trong lượt đang chạy.
    pub fn files_done(&self) -> u64 {
        self.running.as_ref().map_or(0, |r| r.progress.files.load(Ordering::Relaxed))
    }

    /// File đang được quét.
    pub fn current(&self) -> Option<PathBuf> {
        let running = self.running.as_ref()?;
        running.progress.current.lock().ok()?.clone()
    }

    /// Bắt đầu quét `targets` ở luồng nền. `wake` được gọi khi có kết quả mới để giao diện vẽ lại.
    pub fn start(&mut self, engine: Arc<Engine>, targets: Vec<PathBuf>, wake: impl Fn() + Send + 'static) {
        if self.is_running() || targets.is_empty() {
            return;
        }
        self.detections.clear();
        self.unreadable.clear();
        self.summary = None;
        self.failed = false;
        self.targets = targets.clone();

        let control = Arc::new(ScanControl::new());
        let progress = Arc::new(Progress::default());
        let (tx, rx) = mpsc::channel();
        let (thread_control, thread_progress) = (Arc::clone(&control), Arc::clone(&progress));

        let spawned = std::thread::Builder::new().name("vietshield-scan".into()).spawn(move || {
            let summary = scan_paths(&engine, &targets, &thread_control, |event| match event {
                ScanEvent::File(path) => {
                    thread_progress.files.fetch_add(1, Ordering::Relaxed);
                    if let Ok(mut current) = thread_progress.current.lock() {
                        *current = Some(path);
                    }
                }
                ScanEvent::Detection(detection) => {
                    let _ = tx.send(Message::Detection(detection));
                    wake();
                }
                ScanEvent::Unreadable(path, reason) => {
                    let _ = tx.send(Message::Unreadable(path, reason));
                }
            });
            let _ = tx.send(Message::Done(summary));
            wake();
        });

        match spawned {
            Ok(_) => self.running = Some(Running { control, progress, rx }),
            Err(_) => self.failed = true,
        }
    }

    pub fn set_paused(&self, paused: bool) {
        if let Some(running) = &self.running {
            running.control.set_paused(paused);
        }
    }

    /// Yêu cầu dừng. Lượt quét kết thúc ở file kế tiếp và vẫn gửi tổng kết.
    pub fn cancel(&self) {
        if let Some(running) = &self.running {
            running.control.set_paused(false);
            running.control.cancel();
        }
    }

    /// Nhận kết quả từ luồng nền. Gọi mỗi khung hình.
    pub fn poll(&mut self) {
        let Some(running) = &self.running else {
            return;
        };
        loop {
            match running.rx.try_recv() {
                Ok(Message::Detection(detection)) => self.detections.push(detection),
                Ok(Message::Unreadable(path, reason)) => self.unreadable.push((path, reason)),
                Ok(Message::Done(summary)) => {
                    self.summary = Some(summary);
                    self.running = None;
                    return;
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.failed = true;
                    self.running = None;
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn wait(state: &mut ScanState) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while state.is_running() {
            assert!(Instant::now() < deadline, "lượt quét không kết thúc");
            state.poll();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Thư mục tạm nằm trong `target/` của kho mã (ổ E), không dùng thư mục tạm của hệ thống.
    fn temp_dir(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn quet_nen_tra_ve_tong_ket() {
        let dir = temp_dir("scanjob-clean");
        std::fs::write(dir.join("a.txt"), b"xin chao").unwrap();
        std::fs::write(dir.join("b.txt"), b"tam biet").unwrap();

        let mut state = ScanState::default();
        state.start(Arc::new(Engine::with_builtin_data()), vec![dir.clone()], || {});
        assert!(state.is_running());
        wait(&mut state);

        let summary = state.summary.clone().expect("thiếu tổng kết");
        assert_eq!(summary.files, 2);
        assert!(state.detections.is_empty());
        assert!(!summary.cancelled && !state.failed);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn huy_khi_dang_tam_dung_van_ket_thuc() {
        let dir = temp_dir("scanjob-cancel");
        for i in 0..50 {
            std::fs::write(dir.join(format!("{i}.txt")), b"noi dung").unwrap();
        }
        let mut state = ScanState::default();
        state.start(Arc::new(Engine::with_builtin_data()), vec![dir.clone()], || {});
        state.set_paused(true);
        state.cancel();
        wait(&mut state);
        assert!(state.summary.is_some() && !state.failed);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn khong_co_dich_thi_khong_chay() {
        let mut state = ScanState::default();
        state.start(Arc::new(Engine::with_builtin_data()), Vec::new(), || {});
        assert!(!state.is_running());
    }
}
