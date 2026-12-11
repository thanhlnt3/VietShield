//! Phông chữ giao diện.
//!
//! Giống F-Launcher: ưu tiên phông hệ thống (Segoe UI, rồi Arial, Tahoma) đọc lúc chạy, sau khi
//! kiểm tra phông có đủ chữ tiếng Việt. Noto Sans (OFL-1.1) đi kèm dự án là phông dự phòng và
//! luôn đứng sau trong danh sách, nên ký tự thiếu ở phông hệ thống vẫn hiển thị được.
//!
//! Phông mặc định của egui (Ubuntu-Light, Ubuntu Font Licence) không nằm trong danh sách giấy
//! phép được phép (specs/dependency-licensing), nên tính năng `default_fonts` bị tắt.

use egui::{FontData, FontDefinitions, FontFamily};
use std::path::PathBuf;
use std::sync::Arc;

static NOTO_REGULAR: &[u8] = include_bytes!("../assets/fonts/NotoSans-Regular.ttf");
static NOTO_BOLD: &[u8] = include_bytes!("../assets/fonts/NotoSans-Bold.ttf");

/// Tên họ phông đậm, dùng với `FontFamily::Name`.
pub const BOLD: &str = "bold";

/// Mọi chữ cái có dấu của tiếng Việt (chữ thường và chữ hoa) cùng chữ đ.
const VIETNAMESE: &str = "àáảãạăằắẳẵặâầấẩẫậèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵđ\
ÀÁẢÃẠĂẰẮẲẴẶÂẦẤẨẪẬÈÉẺẼẸÊỀẾỂỄỆÌÍỈĨỊÒÓỎÕỌÔỒỐỔỖỘƠỜỚỞỠỢÙÚỦŨỤƯỪỨỬỮỰỲÝỶỸỴĐ";

/// Cặp (thường, đậm) của các phông hệ thống, theo thứ tự ưu tiên.
const SYSTEM_FACES: [(&str, &str); 3] =
    [("segoeui.ttf", "seguisb.ttf"), ("arial.ttf", "arialbd.ttf"), ("tahoma.ttf", "tahomabd.ttf")];

/// Phông đơn cách của hệ thống cho mã băm và đường dẫn.
const SYSTEM_MONO: [&str; 2] = ["consola.ttf", "cour.ttf"];

/// Không đọc file phông lớn hơn mức này.
const MAX_FACE_BYTES: u64 = 40 * 1024 * 1024;

fn system_font_dir() -> Option<PathBuf> {
    let windir = std::env::var_os("WINDIR").or_else(|| std::env::var_os("SystemRoot"))?;
    Some(PathBuf::from(windir).join("Fonts"))
}

fn read_face(name: &str) -> Option<Vec<u8>> {
    let path = system_font_dir()?.join(name);
    let meta = std::fs::metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FACE_BYTES {
        return None;
    }
    std::fs::read(path).ok()
}

/// Ký hiệu giao diện mà phông hệ thống phải có, cùng danh sách với F-Launcher.
const SYMBOLS: &str = "→←↑↓";

fn covers(bytes: &[u8], required: &[&str]) -> bool {
    use skrifa::MetadataProvider;
    let Ok(font) = skrifa::FontRef::from_index(bytes, 0) else {
        return false;
    };
    let charmap = font.charmap();
    required.iter().flat_map(|s| s.chars()).all(|c| charmap.map(c).is_some())
}

/// `true` nếu phông đọc được và có đủ chữ tiếng Việt.
pub fn covers_vietnamese(bytes: &[u8]) -> bool {
    covers(bytes, &[VIETNAMESE])
}

/// Phông hệ thống chỉ được nhận khi cả nét thường và nét đậm đủ chữ tiếng Việt và ký hiệu.
fn system_pair() -> Option<(Vec<u8>, Vec<u8>)> {
    SYSTEM_FACES.iter().find_map(|(regular, bold)| {
        let regular = read_face(regular).filter(|b| covers(b, &[VIETNAMESE, SYMBOLS]))?;
        let bold = read_face(bold).filter(|b| covers(b, &[VIETNAMESE, SYMBOLS]))?;
        Some((regular, bold))
    })
}

pub fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("noto".into(), Arc::new(FontData::from_static(NOTO_REGULAR)));
    fonts.font_data.insert("noto-bold".into(), Arc::new(FontData::from_static(NOTO_BOLD)));

    let mut regular: Vec<String> = Vec::new();
    let mut bold: Vec<String> = Vec::new();
    if let Some((system_regular, system_bold)) = system_pair() {
        fonts.font_data.insert("system".into(), Arc::new(FontData::from_owned(system_regular)));
        fonts.font_data.insert("system-bold".into(), Arc::new(FontData::from_owned(system_bold)));
        regular.push("system".into());
        bold.push("system-bold".into());
    }
    regular.push("noto".into());
    bold.push("noto-bold".into());

    let mut mono: Vec<String> = Vec::new();
    if let Some(bytes) = SYSTEM_MONO.iter().find_map(|name| read_face(name)) {
        if skrifa::FontRef::from_index(&bytes, 0).is_ok() {
            fonts.font_data.insert("system-mono".into(), Arc::new(FontData::from_owned(bytes)));
            mono.push("system-mono".into());
        }
    }
    mono.extend(regular.iter().cloned());

    fonts.families.insert(FontFamily::Proportional, regular);
    fonts.families.insert(FontFamily::Monospace, mono);
    fonts.families.insert(FontFamily::Name(BOLD.into()), bold);
    fonts
}

pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(definitions());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phong_di_kem_du_chu_tieng_viet() {
        assert!(covers_vietnamese(NOTO_REGULAR));
        assert!(covers_vietnamese(NOTO_BOLD));
    }

    #[test]
    fn du_lieu_hong_khong_duoc_coi_la_phong() {
        assert!(!covers_vietnamese(b"khong phai phong chu"));
        assert!(!covers_vietnamese(&[]));
    }

    #[test]
    fn luon_co_phong_du_phong_di_kem() {
        let fonts = definitions();
        for family in [FontFamily::Proportional, FontFamily::Monospace, FontFamily::Name(BOLD.into())] {
            let names = fonts.families.get(&family).expect("thiếu họ phông");
            assert!(names.iter().any(|n| n.starts_with("noto")), "{family:?} thiếu phông dự phòng");
            assert!(names.iter().all(|n| fonts.font_data.contains_key(n)));
        }
    }
}
