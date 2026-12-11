//! Kiểm thử đầu-cuối của `vietshield` theo các scenario trong specs/batch-cli.
//!
//! Dữ liệu thử là địa chỉ email ở tên miền dành riêng cho ví dụ (RFC 2606), không phải bí mật thật.
//! Lệnh `scan` không được thử với file EICAR trên đĩa: trình diệt virus của máy phát triển sẽ xóa
//! file giữa lúc test. Lớp phát hiện được thử trong bộ nhớ ở `vietshield-engine`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const EMAIL: &str = "an@example.com";

fn vietshield() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_vietshield"));
    // Không để biến môi trường của máy làm đổi thư mục dữ liệu trong test.
    command.env_remove("FECO_APP_DATA_DIR");
    command
}

fn run(args: &[&str], stdin: Option<&[u8]>) -> Output {
    let mut child = vietshield()
        .args(args)
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("không chạy được vietshield");
    if let Some(bytes) = stdin {
        child.stdin.take().unwrap().write_all(bytes).unwrap();
    }
    child.wait_with_output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("đầu ra chuẩn phải là UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Thư mục tạm trong `target/` của kho mã (ổ E), tự xóa khi xong.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("thiếu gốc kho mã");
        let dir = root.join("target").join("test-tmp").join(format!("cli-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn arg(path: &Path) -> &str {
    path.to_str().expect("đường dẫn thử phải là UTF-8")
}

#[test]
fn phien_ban_trung_voi_cargo() {
    let output = run(&["--version"], None);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output).trim(), format!("VietShield {}", env!("CARGO_PKG_VERSION")));
}

#[test]
fn thieu_lenh_la_loi() {
    let output = run(&[], None);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn che_tu_dau_vao_chuan() {
    let output = run(&["redact"], Some(format!("Gửi cho {EMAIL} nhé").as_bytes()));
    assert_eq!(output.status.code(), Some(1), "có thông tin nhạy cảm thì mã thoát là 1");
    assert_eq!(stdout(&output), "Gửi cho [EMAIL_1] nhé");
    assert!(!stderr(&output).contains(EMAIL), "thông điệp không được lộ giá trị gốc");
}

#[test]
fn van_ban_sach_thoat_0_va_giu_nguyen() {
    let text = "Hôm nay trời đẹp.\nKhông có gì cần che.\n";
    let output = run(&["redact", "-"], Some(text.as_bytes()));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), text);
}

#[test]
fn che_roi_khoi_phuc_cho_lai_van_ban_goc() {
    let tmp = TempDir::new("round-trip");
    let (source, masked, map, back) = (tmp.path("a.txt"), tmp.path("a.masked.txt"), tmp.path("a.fsmap.json"), tmp.path("a.back.txt"));
    let text = format!("Kính gửi {EMAIL},\r\nxin trả lời về {EMAIL} trước thứ Sáu.\r\n");
    std::fs::write(&source, &text).unwrap();

    let output = run(&["redact", arg(&source), "-o", arg(&masked), "--map", arg(&map)], None);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).is_empty(), "có -o thì không in bản đã che ra đầu ra chuẩn");
    let masked_text = std::fs::read_to_string(&masked).unwrap();
    assert!(!masked_text.contains(EMAIL));
    assert_eq!(masked_text.matches("[EMAIL_1]").count(), 2, "cùng một giá trị thì cùng một nhãn");

    let output = run(&["restore", arg(&masked), "--map", arg(&map), "-o", arg(&back)], None);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(std::fs::read(&back).unwrap(), text.as_bytes(), "khôi phục phải cho lại đúng từng byte");
}

#[test]
fn khong_ghi_bang_nhan_khi_khong_yeu_cau() {
    let tmp = TempDir::new("no-map");
    let (source, masked) = (tmp.path("a.txt"), tmp.path("b.txt"));
    std::fs::write(&source, format!("thư cho {EMAIL}")).unwrap();

    let output = run(&["redact", arg(&source), "-o", arg(&masked)], None);
    assert_eq!(output.status.code(), Some(1));

    // Ngoài file gốc, không file nào trong thư mục chứa giá trị gốc.
    for entry in std::fs::read_dir(&tmp.0).unwrap() {
        let path = entry.unwrap().path();
        if path != source {
            let content = std::fs::read_to_string(&path).unwrap();
            assert!(!content.contains(EMAIL), "{} chứa giá trị gốc", path.display());
        }
    }
    assert_eq!(std::fs::read_dir(&tmp.0).unwrap().count(), 2, "chỉ có file gốc và bản đã che");
}

#[test]
fn khoi_phuc_bao_nhan_khong_biet() {
    let tmp = TempDir::new("unknown-label");
    let map = tmp.path("m.json");
    let output = run(&["redact", "--map", arg(&map)], Some(format!("thư cho {EMAIL}").as_bytes()));
    assert_eq!(output.status.code(), Some(1));

    let output = run(&["restore", "--map", arg(&map)], Some("[EMAIL_1] và [EMAIL_7]".as_bytes()));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), format!("{EMAIL} và [EMAIL_7]"));
    assert!(stderr(&output).contains("[EMAIL_7]"));
}

#[test]
fn json_khong_kem_gia_tri_goc() {
    let output = run(&["redact", "--json"], Some(format!("thư cho {EMAIL}").as_bytes()));
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output);
    assert!(!out.contains(EMAIL), "JSON không được chứa giá trị gốc");
    let lines: Vec<serde_json::Value> = out.lines().map(|l| serde_json::from_str(l).expect("mỗi dòng là một JSON")).collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["type"], "finding");
    assert_eq!(lines[0]["kind"], "EMAIL");
    assert_eq!(lines[0]["label"], "[EMAIL_1]");
    assert_eq!(lines[1]["type"], "summary");
    assert_eq!(lines[1]["findings"], 1);
}

#[test]
fn chi_che_loai_duoc_chon() {
    let input = format!("thư cho {EMAIL}");
    let output = run(&["redact", "--types", "CCCD,THE"], Some(input.as_bytes()));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), input);

    let output = run(&["redact", "--types", "email"], Some(input.as_bytes()));
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn loai_khong_ton_tai_la_loi() {
    let output = run(&["redact", "--types", "KHONG_CO"], Some(b"abc"));
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("KHONG_CO"));
    assert!(stdout(&output).is_empty());
}

#[test]
fn bo_bom_va_tu_choi_van_ban_khong_phai_utf8() {
    let mut with_bom = vec![0xEF, 0xBB, 0xBF];
    with_bom.extend_from_slice("xin chào".as_bytes());
    let output = run(&["redact"], Some(&with_bom));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "xin chào");

    let output = run(&["redact"], Some(&[0xFF, 0xFE, 0x00, 0x41]));
    assert_eq!(output.status.code(), Some(2));
    assert!(stdout(&output).is_empty());
}

#[test]
fn file_khong_ton_tai_la_loi() {
    let tmp = TempDir::new("missing");
    let output = run(&["redact", arg(&tmp.path("khong-co.txt"))], None);
    assert_eq!(output.status.code(), Some(2));
    let output = run(&["scan", arg(&tmp.path("khong-co"))], None);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn quet_thu_muc_sach() {
    let tmp = TempDir::new("scan-clean");
    std::fs::write(tmp.path("ghi chú.txt"), "xin chào").unwrap();
    std::fs::write(tmp.path("b.bin"), [0u8; 4096]).unwrap();

    let output = run(&["scan", arg(&tmp.0)], None);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stdout(&output).contains("Không tìm thấy mối nguy"));

    let output = run(&["scan", arg(&tmp.0), "--json"], None);
    assert_eq!(output.status.code(), Some(0));
    let out = stdout(&output);
    let last: serde_json::Value = serde_json::from_str(out.lines().last().unwrap()).unwrap();
    assert_eq!(last["type"], "summary");
    assert_eq!(last["files"], 2);
    assert_eq!(last["detections"], 0);
}

#[test]
fn cach_ly_chua_co_thi_bao_loi_ro_rang() {
    let tmp = TempDir::new("scan-quarantine");
    std::fs::write(tmp.path("a.txt"), "a").unwrap();
    let output = run(&["scan", arg(&tmp.0), "--action", "quarantine"], None);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("cách ly"));
    assert!(tmp.path("a.txt").exists(), "không được đổi gì trên đĩa");
}

#[test]
fn trang_thai_dang_json() {
    let output = run(&["status", "--json"], None);
    assert_eq!(output.status.code(), Some(0));
    let status: serde_json::Value = serde_json::from_str(stdout(&output).trim()).unwrap();
    assert_eq!(status["product"], "VietShield");
    assert_eq!(status["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(status["engine_self_test"], true);
    assert_eq!(status["realtime_protection"], false);
    assert_eq!(status["quarantine_available"], false);
}
