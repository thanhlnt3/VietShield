//! CLI `vietshield` (specs/batch-cli, design.md D12).
//!
//! Mã thoát: `0` không tìm thấy gì; `1` có mối nguy (lệnh `scan`) hoặc có thông tin nhạy cảm
//! (lệnh `redact`); `2` lỗi. Với `--json`, đầu ra chuẩn là JSON Lines, thông điệp cho người đọc
//! đi ra đầu ra lỗi chuẩn.

use clap::{Parser, Subcommand, ValueEnum};
use vietshield_engine::{scan_paths, Engine, ScanControl, ScanEvent};
use vietshield_privacy::{Detector, Kind, Session};
use serde_json::json;
use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "vietshield",
    about = "VietShield: bảo vệ máy tính và che thông tin nhạy cảm trước khi gửi cho LLM",
    disable_version_flag = true
)]
struct Cli {
    /// In phiên bản VietShield
    #[arg(short = 'V', long)]
    version: bool,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Quét file và thư mục để tìm mối nguy
    Scan {
        /// File hoặc thư mục cần quét
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Việc làm với mối nguy tìm thấy
        #[arg(long, value_enum, default_value_t = Action::Report)]
        action: Action,
        /// Ghi kết quả dạng JSON Lines ra đầu ra chuẩn
        #[arg(long)]
        json: bool,
    },
    /// Che thông tin nhạy cảm trong văn bản
    Redact {
        /// File văn bản UTF-8; `-` hoặc bỏ trống để đọc từ đầu vào chuẩn
        input: Option<PathBuf>,
        /// Ghi bản đã che ra file này thay vì đầu ra chuẩn
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Ghi bảng nhãn ra file này để khôi phục sau. File chứa giá trị thật: hãy giữ kín
        #[arg(long)]
        map: Option<PathBuf>,
        /// Chỉ che các loại này, ngăn bởi dấu phẩy (ví dụ: CCCD,THE,MAT_KHAU)
        #[arg(long, value_delimiter = ',')]
        types: Vec<String>,
        /// Ghi danh sách phát hiện dạng JSON Lines ra đầu ra chuẩn (không kèm giá trị gốc)
        #[arg(long)]
        json: bool,
    },
    /// Thay nhãn trong văn bản về giá trị thật bằng bảng nhãn
    Restore {
        /// File văn bản UTF-8; `-` hoặc bỏ trống để đọc từ đầu vào chuẩn
        input: Option<PathBuf>,
        /// Bảng nhãn do `vietshield redact --map` tạo
        #[arg(long)]
        map: PathBuf,
        /// Ghi kết quả ra file này thay vì đầu ra chuẩn
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// In trạng thái của VietShield
    Status {
        /// Ghi dạng JSON ra đầu ra chuẩn
        #[arg(long)]
        json: bool,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Action {
    /// Chỉ báo cáo, không đổi gì trên đĩa
    Report,
    /// Cách ly file độc hại
    Quarantine,
}

/// Lỗi dừng lệnh, in ra đầu ra lỗi chuẩn, mã thoát 2.
struct Failure(String);

type Outcome = Result<ExitCode, Failure>;

const FOUND: u8 = 1;
const ERROR: u8 = 2;

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.version {
        println!("{} {}", vietshield_core::PRODUCT_NAME, vietshield_core::VERSION);
        return ExitCode::SUCCESS;
    }
    let outcome = match cli.command {
        Some(Command::Scan { paths, action, json }) => scan(&paths, action, json),
        Some(Command::Redact { input, output, map, types, json }) => {
            redact(input.as_deref(), output.as_deref(), map.as_deref(), &types, json)
        }
        Some(Command::Restore { input, map, output }) => restore(input.as_deref(), &map, output.as_deref()),
        Some(Command::Status { json }) => status(json),
        None => Err(Failure("thiếu lệnh; chạy `vietshield --help` để xem các lệnh".to_string())),
    };
    match outcome {
        Ok(code) => code,
        Err(Failure(message)) => {
            eprintln!("vietshield: lỗi: {message}");
            ExitCode::from(ERROR)
        }
    }
}

/// Đọc văn bản UTF-8 từ file hoặc từ đầu vào chuẩn (`-` hoặc không có tham số). Bỏ BOM nếu có.
fn read_text(input: Option<&Path>) -> Result<String, Failure> {
    let (bytes, source) = match input.filter(|p| p.as_os_str() != "-") {
        Some(path) => {
            let bytes = std::fs::read(path)
                .map_err(|e| Failure(format!("không đọc được {}: {e}", path.display())))?;
            (bytes, path.display().to_string())
        }
        None => {
            let mut bytes = Vec::new();
            io::stdin()
                .read_to_end(&mut bytes)
                .map_err(|e| Failure(format!("không đọc được đầu vào chuẩn: {e}")))?;
            (bytes, "đầu vào chuẩn".to_string())
        }
    };
    let text = String::from_utf8(bytes).map_err(|_| Failure(format!("{source} không phải văn bản UTF-8")))?;
    Ok(text.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(text))
}

/// Ghi văn bản ra file, hoặc ra đầu ra chuẩn nếu không có file.
fn write_text(output: Option<&Path>, text: &str) -> Result<(), Failure> {
    match output {
        Some(path) => {
            std::fs::write(path, text).map_err(|e| Failure(format!("không ghi được {}: {e}", path.display())))
        }
        None => {
            let mut out = io::stdout().lock();
            out.write_all(text.as_bytes())
                .and_then(|_| out.flush())
                .map_err(|e| Failure(format!("không ghi được đầu ra chuẩn: {e}")))
        }
    }
}

fn redact(input: Option<&Path>, output: Option<&Path>, map: Option<&Path>, types: &[String], json: bool) -> Outcome {
    let detector = if types.is_empty() {
        Detector::default()
    } else {
        let mut kinds = Vec::new();
        for code in types.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
            let kind = Kind::from_code(code).ok_or_else(|| {
                let all: Vec<&str> = Kind::ALL.iter().map(|k| k.code()).collect();
                Failure(format!("không có loại `{code}`; các loại: {}", all.join(", ")))
            })?;
            kinds.push(kind);
        }
        Detector::with_kinds(kinds)
    };

    let text = read_text(input)?;
    let findings = detector.detect(&text);
    let mut session = Session::new();
    let redaction = session.redact(&text, &findings);

    let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
    for item in &redaction.items {
        *by_kind.entry(item.finding.kind.code()).or_default() += 1;
    }

    if json {
        // Không kèm giá trị gốc: chỉ loại, vị trí, độ tin cậy và nhãn.
        let mut out = io::stdout().lock();
        for item in &redaction.items {
            let line = json!({
                "type": "finding",
                "kind": item.finding.kind.code(),
                "start": item.finding.start,
                "end": item.finding.end,
                "confidence": item.finding.confidence,
                "label": item.label,
            });
            writeln!(out, "{line}").map_err(|e| Failure(format!("không ghi được đầu ra chuẩn: {e}")))?;
        }
        let summary = json!({ "type": "summary", "findings": redaction.items.len(), "by_kind": by_kind });
        writeln!(out, "{summary}").map_err(|e| Failure(format!("không ghi được đầu ra chuẩn: {e}")))?;
        if let Some(path) = output {
            write_text(Some(path), &redaction.text)?;
        }
    } else {
        write_text(output, &redaction.text)?;
    }

    if let Some(path) = map {
        std::fs::write(path, session.to_json())
            .map_err(|e| Failure(format!("không ghi được bảng nhãn {}: {e}", path.display())))?;
    }

    if redaction.items.is_empty() {
        eprintln!("vietshield: không tìm thấy thông tin nhạy cảm. Hãy đọc lại trước khi gửi.");
        Ok(ExitCode::SUCCESS)
    } else {
        let parts: Vec<String> = by_kind.iter().map(|(code, n)| format!("{n} {code}")).collect();
        eprintln!(
            "vietshield: đã che {} thông tin ({}). Nhận diện tự động có thể bỏ sót: hãy đọc lại trước khi gửi.",
            redaction.items.len(),
            parts.join(", ")
        );
        Ok(ExitCode::from(FOUND))
    }
}

fn restore(input: Option<&Path>, map: &Path, output: Option<&Path>) -> Outcome {
    let map_json = std::fs::read_to_string(map)
        .map_err(|e| Failure(format!("không đọc được bảng nhãn {}: {e}", map.display())))?;
    let session = Session::from_json(&map_json).map_err(Failure)?;
    let text = read_text(input)?;
    let restored = session.restore(&text);
    write_text(output, &restored.text)?;
    if !restored.unknown.is_empty() {
        eprintln!(
            "vietshield: {} nhãn không khôi phục được: {}",
            restored.unknown.len(),
            restored.unknown.join(", ")
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn scan(paths: &[PathBuf], action: Action, json: bool) -> Outcome {
    if action == Action::Quarantine && !vietshield_quarantine::AVAILABLE {
        return Err(Failure(
            "bản này chưa có kho cách ly (nhóm task 8); dùng `--action report` để chỉ báo cáo".to_string(),
        ));
    }
    if let Some(missing) = paths.iter().find(|p| !p.exists()) {
        return Err(Failure(format!("đường dẫn không tồn tại: {}", missing.display())));
    }

    let engine = Engine::with_builtin_data();
    let control = ScanControl::new();
    let mut out = io::stdout().lock();
    let summary = scan_paths(&engine, paths, &control, |event| {
        // Lỗi ghi đầu ra (ví dụ đường ống đã đóng) không làm dừng lượt quét.
        let _ = match (&event, json) {
            (ScanEvent::Detection(d), true) => writeln!(
                out,
                "{}",
                json!({
                    "type": "detection",
                    "path": d.path.display().to_string(),
                    "level": d.verdict.level,
                    "kind": d.verdict.kind,
                    "name": d.verdict.name,
                    "layer": d.verdict.layer,
                    "sha256": d.verdict.sha256,
                })
            ),
            (ScanEvent::Detection(d), false) => writeln!(
                out,
                "{}: {} — {} ({}, lớp {})",
                d.path.display(),
                d.verdict.level.name_vi(),
                d.verdict.name.as_deref().unwrap_or("?"),
                d.verdict.kind.map_or("khác", |k| k.name_vi()),
                d.verdict.layer.map_or("?", |l| l.name_vi()),
            ),
            (ScanEvent::Unreadable(path, reason), true) => writeln!(
                out,
                "{}",
                json!({ "type": "unreadable", "path": path.display().to_string(), "reason": reason })
            ),
            (ScanEvent::Unreadable(path, reason), false) => {
                writeln!(out, "{}: không quét được: {reason}", path.display())
            }
            (ScanEvent::File(_), _) => Ok(()),
        };
    });

    let line = json!({
        "type": "summary",
        "files": summary.files,
        "bytes": summary.bytes,
        "detections": summary.detections.len(),
        "unreadable": summary.unreadable.len(),
        "elapsed_ms": summary.elapsed.as_millis() as u64,
    });
    if json {
        let _ = writeln!(out, "{line}");
    }
    let message = if summary.detections.is_empty() {
        format!(
            "Không tìm thấy mối nguy. Đã quét {} file trong {:.1} giây.",
            summary.files,
            summary.elapsed.as_secs_f64()
        )
    } else {
        format!(
            "Tìm thấy {} mối nguy trong {} file ({:.1} giây). Chưa đổi gì trên đĩa.",
            summary.detections.len(),
            summary.files,
            summary.elapsed.as_secs_f64()
        )
    };
    if json {
        eprintln!("vietshield: {message}");
    } else {
        let _ = writeln!(out, "{message}");
        if !summary.unreadable.is_empty() {
            let _ = writeln!(out, "{} file không quét được.", summary.unreadable.len());
        }
    }
    Ok(if summary.detections.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(FOUND) })
}

fn status(json: bool) -> Outcome {
    let engine = Engine::with_builtin_data();
    let data_dir = vietshield_core::paths::data_dir();
    let self_test = engine.self_test();
    if json {
        let line = json!({
            "product": vietshield_core::PRODUCT_NAME,
            "version": vietshield_core::VERSION,
            "data_dir": data_dir.display().to_string(),
            "engine_self_test": self_test,
            "hash_count": engine.hash_count(),
            "layers": ["hash"],
            "quarantine_available": vietshield_quarantine::AVAILABLE,
            "realtime_protection": false,
        });
        println!("{line}");
    } else {
        println!("{} {}", vietshield_core::PRODUCT_NAME, vietshield_core::VERSION);
        println!("Thư mục dữ liệu: {}", data_dir.display());
        println!(
            "Bộ máy phát hiện: {} (lớp mã băm, {} mã băm trong dữ liệu nền)",
            if self_test { "hoạt động" } else { "KHÔNG hoạt động" },
            engine.hash_count()
        );
        println!("Cách ly: chưa có trong bản này");
        println!("Bảo vệ thời gian thực: chưa có trong bản này");
        println!("Lá chắn dữ liệu: `vietshield redact`, `vietshield restore`");
    }
    Ok(if self_test { ExitCode::SUCCESS } else { ExitCode::from(ERROR) })
}
