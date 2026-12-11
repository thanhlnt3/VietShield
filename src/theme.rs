//! Bảng màu và kiểu dáng theo F-Launcher (specs/feco-integration): nền sáng, thẻ trắng viền mảnh,
//! màu nhấn xanh ngọc `#0f6b5c`, có giao diện tối.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals};

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Bảng màu của một giao diện (sáng hoặc tối).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Nền cửa sổ.
    pub canvas: Color32,
    /// Nền thanh điều hướng.
    pub chrome: Color32,
    /// Nền thẻ và ô nhập.
    pub card: Color32,
    /// Viền thẻ.
    pub border: Color32,
    /// Nền nút và nền khi rê chuột.
    pub raised: Color32,
    /// Nền nút khi bấm.
    pub pressed: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub muted: Color32,
    /// Viền ô nhập.
    pub field_border: Color32,
    pub separator: Color32,
    /// Nền nút chính.
    pub accent: Color32,
    pub accent_hover: Color32,
    /// Màu nhấn dùng cho chữ và biểu tượng trên nền thường.
    pub accent_ink: Color32,
    /// Chữ trên nền màu nhấn.
    pub on_accent: Color32,
    /// Nền mục đang chọn và vùng chữ bôi đen.
    pub selection: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub success: Color32,
}

impl Palette {
    pub const LIGHT: Palette = Palette {
        canvas: rgb(0xf6f8fc),
        chrome: rgb(0xffffff),
        card: rgb(0xffffff),
        border: rgb(0xe0e6ef),
        raised: rgb(0xeef2f8),
        pressed: rgb(0xe2e8f1),
        text: rgb(0x182234),
        text_dim: rgb(0x3b475a),
        muted: rgb(0x5b677a),
        field_border: rgb(0x7d899c),
        separator: rgb(0xe6ebf2),
        accent: rgb(0x0f6b5c),
        accent_hover: rgb(0x14957f),
        accent_ink: rgb(0x0f6b5c),
        on_accent: rgb(0xffffff),
        selection: rgb(0xd3ebe6),
        danger: rgb(0xb22a2a),
        warning: rgb(0x874e00),
        success: rgb(0x127536),
    };

    pub const DARK: Palette = Palette {
        canvas: rgb(0x0d1422),
        chrome: rgb(0x111a2b),
        card: rgb(0x172236),
        border: rgb(0x2c3b50),
        raised: rgb(0x1e2b42),
        pressed: rgb(0x27364f),
        text: rgb(0xebf1f9),
        text_dim: rgb(0xc8d2e1),
        muted: rgb(0xa6b3c6),
        field_border: rgb(0x61708a),
        separator: rgb(0x22304a),
        accent: rgb(0x0f6b5c),
        accent_hover: rgb(0x14957f),
        accent_ink: rgb(0x5fd3bd),
        on_accent: rgb(0xffffff),
        selection: rgb(0x1c4a44),
        danger: rgb(0xff8b85),
        warning: rgb(0xf0b860),
        success: rgb(0x5bbf8f),
    };

    pub fn of(dark: bool) -> Palette {
        if dark {
            Palette::DARK
        } else {
            Palette::LIGHT
        }
    }
}

/// Kiểu hiển thị của egui cho một bảng màu.
fn visuals(dark: bool) -> Visuals {
    let p = Palette::of(dark);
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };

    v.panel_fill = p.canvas;
    v.window_fill = p.card;
    v.extreme_bg_color = p.card;
    v.faint_bg_color = p.raised;
    v.code_bg_color = p.raised;
    v.hyperlink_color = p.accent_ink;
    v.warn_fg_color = p.warning;
    v.error_fg_color = p.danger;
    v.selection.bg_fill = p.selection;
    v.selection.stroke = Stroke::new(1.0, p.accent_ink);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);

    let radius = CornerRadius::same(6);
    let w = &mut v.widgets;

    w.noninteractive.bg_fill = p.canvas;
    w.noninteractive.weak_bg_fill = p.canvas;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.separator);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = radius;

    w.inactive.bg_fill = p.raised;
    w.inactive.weak_bg_fill = p.raised;
    w.inactive.bg_stroke = Stroke::new(1.0, p.field_border);
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = radius;

    w.hovered.bg_fill = p.pressed;
    w.hovered.weak_bg_fill = p.pressed;
    w.hovered.bg_stroke = Stroke::new(1.0, p.accent_hover);
    w.hovered.fg_stroke = Stroke::new(1.5, p.text);
    w.hovered.corner_radius = radius;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.pressed;
    w.active.weak_bg_fill = p.pressed;
    w.active.bg_stroke = Stroke::new(1.0, p.accent_ink);
    w.active.fg_stroke = Stroke::new(1.5, p.text);
    w.active.corner_radius = radius;
    w.active.expansion = 0.0;

    w.open.bg_fill = p.raised;
    w.open.weak_bg_fill = p.raised;
    w.open.bg_stroke = Stroke::new(1.0, p.field_border);
    w.open.fg_stroke = Stroke::new(1.0, p.text);
    w.open.corner_radius = radius;

    v
}

/// Áp bảng màu, bo góc, khoảng cách và cỡ chữ cho toàn ứng dụng, rồi chọn giao diện sáng hoặc tối.
///
/// egui giữ một bộ kiểu riêng cho mỗi giao diện và mặc định đi theo hệ điều hành, nên phải đặt cả
/// hai bộ và chọn giao diện một cách tường minh; nếu không, kiểu có thể rơi vào bộ không được dùng.
pub fn apply(ctx: &egui::Context, dark: bool) {
    ctx.set_visuals_of(egui::Theme::Light, visuals(false));
    ctx.set_visuals_of(egui::Theme::Dark, visuals(true));
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        style.text_styles.insert(TextStyle::Heading, FontId::new(22.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Body, FontId::new(14.5, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Button, FontId::new(14.5, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Small, FontId::new(12.5, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Monospace, FontId::new(13.5, FontFamily::Monospace));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Độ sáng tương đối theo WCAG 2.x.
    fn luminance(c: Color32) -> f64 {
        let channel = |v: u8| {
            let s = f64::from(v) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn mau_nhan_dung_mau_f_launcher() {
        assert_eq!(Palette::LIGHT.accent, Color32::from_rgb(0x0f, 0x6b, 0x5c));
        assert_eq!(Palette::DARK.accent, Color32::from_rgb(0x0f, 0x6b, 0x5c));
    }

    #[test]
    fn chu_du_tuong_phan_tren_moi_nen() {
        for p in [Palette::LIGHT, Palette::DARK] {
            for bg in [p.canvas, p.chrome, p.card, p.raised] {
                for fg in [p.text, p.text_dim, p.muted, p.accent_ink, p.danger, p.warning, p.success] {
                    assert!(contrast(fg, bg) >= 4.5, "{fg:?} trên {bg:?}: {:.2}", contrast(fg, bg));
                }
            }
            assert!(contrast(p.on_accent, p.accent) >= 4.5);
            assert!(contrast(p.accent_ink, p.selection) >= 4.5);
        }
    }
}
