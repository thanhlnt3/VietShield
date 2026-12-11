//! Thư mục dữ liệu của VietShield (design.md D11, specs/feco-integration).
//!
//! - Khi F-Launcher mở app: thư mục trong biến `FECO_APP_DATA_DIR`.
//! - Chạy ngoài launcher trên Windows: `%LOCALAPPDATA%\F-Eco\VietShield`.
//! - Nền tảng khác: `$XDG_DATA_HOME/f-eco/vietshield` hoặc `~/.local/share/f-eco/vietshield`.

use std::ffi::OsString;
use std::path::PathBuf;

/// Các biến môi trường quyết định thư mục dữ liệu; tách riêng để test không phải sửa môi trường thật.
#[derive(Debug, Default, Clone)]
pub struct DataDirEnv {
    pub feco_app_data_dir: Option<OsString>,
    pub local_app_data: Option<OsString>,
    pub xdg_data_home: Option<OsString>,
    pub home: Option<OsString>,
}

impl DataDirEnv {
    pub fn from_process() -> Self {
        Self {
            feco_app_data_dir: std::env::var_os("FECO_APP_DATA_DIR"),
            local_app_data: std::env::var_os("LOCALAPPDATA"),
            xdg_data_home: std::env::var_os("XDG_DATA_HOME"),
            home: std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")),
        }
    }
}

fn non_empty(v: &Option<OsString>) -> Option<PathBuf> {
    v.as_ref().filter(|s| !s.is_empty()).map(PathBuf::from)
}

/// Tính thư mục dữ liệu từ các biến môi trường đã cho. Không tạo thư mục.
pub fn resolve_data_dir(env: &DataDirEnv) -> PathBuf {
    if let Some(p) = non_empty(&env.feco_app_data_dir) {
        return p;
    }
    if cfg!(windows) {
        if let Some(p) = non_empty(&env.local_app_data) {
            return p.join("F-Eco").join("VietShield");
        }
    }
    if let Some(p) = non_empty(&env.xdg_data_home) {
        return p.join("f-eco").join("vietshield");
    }
    if let Some(p) = non_empty(&env.home) {
        return p.join(".local").join("share").join("f-eco").join("vietshield");
    }
    PathBuf::from(".vietshield")
}

/// Thư mục dữ liệu của tiến trình hiện tại.
pub fn data_dir() -> PathBuf {
    resolve_data_dir(&DataDirEnv::from_process())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_dir_wins() {
        // Scenario "Thư mục dữ liệu do launcher cấp".
        let env = DataDirEnv {
            feco_app_data_dir: Some("X:/feco/apps/vietshield".into()),
            local_app_data: Some("C:/Users/a/AppData/Local".into()),
            ..Default::default()
        };
        assert_eq!(resolve_data_dir(&env), PathBuf::from("X:/feco/apps/vietshield"));
    }

    #[test]
    fn empty_launcher_dir_is_ignored() {
        let env = DataDirEnv {
            feco_app_data_dir: Some("".into()),
            xdg_data_home: Some("/data".into()),
            local_app_data: Some("C:/L".into()),
            ..Default::default()
        };
        let dir = resolve_data_dir(&env);
        assert_ne!(dir, PathBuf::from(""));
        assert!(dir.ends_with("VietShield") || dir.ends_with("vietshield"));
    }

    #[test]
    fn default_dir_outside_launcher() {
        // Scenario "Chạy ngoài launcher".
        let env = DataDirEnv {
            local_app_data: Some("C:/Users/a/AppData/Local".into()),
            home: Some("/home/a".into()),
            ..Default::default()
        };
        let dir = resolve_data_dir(&env);
        if cfg!(windows) {
            assert_eq!(dir, PathBuf::from("C:/Users/a/AppData/Local").join("F-Eco").join("VietShield"));
        } else {
            assert_eq!(dir, PathBuf::from("/home/a/.local/share/f-eco/vietshield"));
        }
    }

    #[test]
    fn falls_back_without_any_variable() {
        assert_eq!(resolve_data_dir(&DataDirEnv::default()), PathBuf::from(".vietshield"));
    }
}
