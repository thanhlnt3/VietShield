//! Cửa sổ chính của VietShield (specs/protection-dashboard): thanh điều hướng bên trái và ba màn
//! hình Tổng quan, Quét, Làm sạch.
//!
//! Bản 1.0 nói thật về giới hạn của mình: màn hình Tổng quan liệt kê rõ lớp bảo vệ nào đã có và
//! lớp nào chưa có, không hiển thị trạng thái "được bảo vệ" khi chưa có bảo vệ thời gian thực.

use crate::fonts;
use crate::sanitize::SanitizeState;
use crate::scanjob::ScanState;
use crate::theme::{self, Palette};
use eframe::egui;
use egui::{Align, Color32, CornerRadius, FontFamily, Layout, Margin, RichText, Stroke};
use vietshield_engine::Engine;
use vietshield_privacy::{Kind, MaskStyle};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Overview,
    Scan,
    Sanitize,
}

impl Screen {
    const ALL: [Screen; 3] = [Screen::Overview, Screen::Scan, Screen::Sanitize];

    /// Tên dùng trên dòng lệnh: `--screen overview|scan|sanitize`.
    pub fn from_arg(name: &str) -> Option<Screen> {
        match name.to_ascii_lowercase().as_str() {
            "overview" | "tong-quan" => Some(Screen::Overview),
            "scan" | "quet" => Some(Screen::Scan),
            "sanitize" | "lam-sach" => Some(Screen::Sanitize),
            _ => None,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Screen::Overview => "Tổng quan",
            Screen::Scan => "Quét",
            Screen::Sanitize => "Làm sạch",
        }
    }
}

/// Cách mở ứng dụng, đọc từ dòng lệnh:
/// `vietshield-app [--screen overview|scan|sanitize] [--theme light|dark] [--sanitize FILE] [ĐƯỜNG_DẪN...]`.
///
/// Đường dẫn được quét ngay khi mở; đây là lối vào cho menu chuột phải "Quét bằng VietShield"
/// (tasks.md nhóm 7). Tham số lạ bị bỏ qua, vì bản phát hành không có console để báo lỗi.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Launch {
    pub screen: Option<Screen>,
    pub dark: bool,
    pub scan_targets: Vec<PathBuf>,
    /// File văn bản mở sẵn trong màn hình Làm sạch (`--sanitize FILE`).
    pub sanitize_file: Option<PathBuf>,
}

impl Launch {
    pub fn from_args<I, S>(args: I) -> Launch
    where
        I: IntoIterator<Item = S>,
        S: Into<std::ffi::OsString>,
    {
        let mut launch = Launch::default();
        let mut args = args.into_iter().map(Into::into);
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--screen") => {
                    let value = args.next();
                    launch.screen = value.as_ref().and_then(|v| v.to_str()).and_then(Screen::from_arg).or(launch.screen);
                }
                Some("--theme") => {
                    let value = args.next();
                    launch.dark = value.as_ref().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case("dark"));
                }
                Some("--sanitize") => launch.sanitize_file = args.next().map(PathBuf::from).or(launch.sanitize_file),
                Some(option) if option.starts_with("--") => {}
                _ => launch.scan_targets.push(PathBuf::from(arg)),
            }
        }
        launch
    }

    /// Màn hình mở đầu: có đường dẫn cần quét thì là màn hình Quét, có file cần che thì là Làm sạch.
    pub fn start_screen(&self) -> Screen {
        if !self.scan_targets.is_empty() {
            Screen::Scan
        } else if self.sanitize_file.is_some() {
            Screen::Sanitize
        } else {
            self.screen.unwrap_or(Screen::Overview)
        }
    }
}

pub struct ShieldApp {
    screen: Screen,
    dark: bool,
    engine: Arc<Engine>,
    engine_ok: bool,
    data_dir: PathBuf,
    sanitize: SanitizeState,
    scan: ScanState,
    /// Thông báo ngắn sau một thao tác (ví dụ "Đã sao chép").
    notice: Option<String>,
    /// Lỗi của thao tác gần nhất trên màn hình Làm sạch.
    error: Option<String>,
}

impl ShieldApp {
    pub fn new(cc: &eframe::CreationContext<'_>, launch: Launch) -> Self {
        fonts::install(&cc.egui_ctx);
        theme::apply(&cc.egui_ctx, launch.dark);
        let engine = Engine::with_builtin_data();
        let engine_ok = engine.self_test();
        let mut app = Self {
            screen: launch.start_screen(),
            dark: launch.dark,
            engine: Arc::new(engine),
            engine_ok,
            data_dir: vietshield_core::paths::data_dir(),
            sanitize: SanitizeState::new(),
            scan: ScanState::default(),
            notice: None,
            error: None,
        };
        if engine_ok && !launch.scan_targets.is_empty() {
            app.start_scan(&cc.egui_ctx, launch.scan_targets);
        }
        if let Some(path) = &launch.sanitize_file {
            app.open_text_file(path);
        }
        app
    }

    /// Nạp một file văn bản UTF-8 vào màn hình Làm sạch. File gốc không bị sửa.
    fn open_text_file(&mut self, path: &std::path::Path) {
        match read_text_file(path) {
            Ok(text) => {
                self.sanitize.input = text;
                self.sanitize.refresh();
                self.notice = None;
            }
            Err(reason) => self.error = Some(format!("Không mở được {}: {reason}", path.display())),
        }
    }

    fn start_scan(&mut self, ctx: &egui::Context, targets: Vec<PathBuf>) {
        let ctx = ctx.clone();
        self.scan.start(Arc::clone(&self.engine), targets, move || ctx.request_repaint());
    }
}

impl eframe::App for ShieldApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let p = Palette::of(self.dark);
        self.scan.poll();
        if self.scan.is_running() {
            ui.ctx().request_repaint_after(Duration::from_millis(120));
        }

        egui::Panel::left("nav")
            .exact_size(208.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(p.chrome).inner_margin(Margin::same(12)))
            .show(ui, |ui| self.nav(ui, &p));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.canvas).inner_margin(Margin::same(20)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.screen {
                    Screen::Overview => self.overview(ui, &p),
                    Screen::Scan => self.scan_screen(ui, &p),
                    Screen::Sanitize => self.sanitize_screen(ui, &p),
                });
            });
    }

    fn on_exit(&mut self) {
        self.scan.cancel();
    }
}

/// File văn bản lớn hơn mức này không được nạp vào màn hình Làm sạch; dùng `vietshield redact` cho file lớn.
const MAX_TEXT_FILE_BYTES: u64 = 5 * 1024 * 1024;

fn read_text_file(path: &std::path::Path) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("không phải file".to_string());
    }
    if meta.len() > MAX_TEXT_FILE_BYTES {
        return Err("file lớn hơn 5 MB; hãy dùng lệnh `vietshield redact`".to_string());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| "không phải văn bản UTF-8".to_string())?;
    Ok(text.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(text))
}

fn bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).family(FontFamily::Name(fonts::BOLD.into())).size(size)
}

fn card<R>(ui: &mut egui::Ui, p: &Palette, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn primary_button(ui: &mut egui::Ui, p: &Palette, text: &str, enabled: bool) -> egui::Response {
    let fill = if enabled { p.accent } else { p.pressed };
    let ink = if enabled { p.on_accent } else { p.muted };
    ui.add_enabled(enabled, egui::Button::new(RichText::new(text).color(ink)).fill(fill))
}

/// Một dòng trạng thái: chấm màu, tên, mô tả.
fn status_row(ui: &mut egui::Ui, p: &Palette, color: Color32, state: &str, name: &str, detail: &str) {
    ui.scope(|ui| {
        // Dòng tiêu đề chỉ cao bằng chữ và nằm sát dòng mô tả của nó.
        ui.spacing_mut().interact_size.y = 0.0;
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.horizontal_wrapped(|ui| {
            ui.label(bold(state, 13.0).color(color));
            ui.label(bold(name, 14.5).color(p.text));
        });
        ui.label(RichText::new(detail).color(p.muted));
    });
}

fn path_label(ui: &mut egui::Ui, p: &Palette, path: &std::path::Path) {
    ui.add(egui::Label::new(RichText::new(path.display().to_string()).monospace().color(p.text_dim)).truncate());
}

impl ShieldApp {
    fn nav(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.add_space(6.0);
        ui.label(bold(vietshield_core::PRODUCT_NAME, 20.0).color(p.accent_ink));
        ui.label(RichText::new(format!("Phiên bản {}", vietshield_core::VERSION)).small().color(p.muted));
        ui.add_space(12.0);

        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
            for screen in Screen::ALL {
                let selected = self.screen == screen;
                let button = egui::Button::new(screen.title())
                    .selected(selected)
                    .fill(if selected { p.selection } else { p.chrome })
                    .stroke(Stroke::NONE)
                    .min_size(egui::vec2(0.0, 36.0));
                if ui.add(button).clicked() {
                    self.screen = screen;
                    self.notice = None;
                }
            }
        });

        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            let label = if self.dark { "Giao diện sáng" } else { "Giao diện tối" };
            if ui.button(label).clicked() {
                self.dark = !self.dark;
                theme::apply(ui.ctx(), self.dark);
            }
        });
    }

    fn overview(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.label(bold("Tổng quan", 22.0).color(p.text));
        ui.label(
            RichText::new("VietShield bổ sung cho phần mềm diệt virus của máy, không thay thế nó. Hãy giữ Microsoft Defender bật.")
                .color(p.muted),
        );
        ui.add_space(4.0);

        card(ui, p, |ui| {
            ui.label(bold("Đang hoạt động", 16.0).color(p.text));
            ui.add_space(2.0);
            status_row(
                ui,
                p,
                p.success,
                "SẴN SÀNG",
                "Lá chắn dữ liệu",
                "Nhận diện và che mật khẩu, số thẻ, tài khoản ngân hàng, căn cước công dân, khóa API... trước khi gửi cho LLM; \
                 khôi phục giá trị thật trong câu trả lời. Mọi việc diễn ra trên máy này.",
            );
            if ui.button("Mở Làm sạch").clicked() {
                self.screen = Screen::Sanitize;
            }
            ui.separator();
            let (color, state) = if self.engine_ok { (p.success, "SẴN SÀNG") } else { (p.danger, "LỖI") };
            status_row(
                ui,
                p,
                color,
                state,
                "Quét theo yêu cầu",
                &format!(
                    "Lớp mã băm SHA-256, {} mã băm trong dữ liệu nền. Dữ liệu nền của bản này chỉ có mẫu thử EICAR, \
                     nên lượt quét chưa phát hiện được mã độc thật.",
                    self.engine.hash_count()
                ),
            );
            if !self.engine_ok {
                ui.label(RichText::new("Bộ máy phát hiện không qua được bài tự kiểm tra. Hãy cài lại VietShield.").color(p.danger));
            }
            if ui.button("Mở Quét").clicked() {
                self.screen = Screen::Scan;
            }
        });

        card(ui, p, |ui| {
            ui.label(bold("Chưa có trong bản này", 16.0).color(p.text));
            ui.add_space(2.0);
            for (name, detail) in [
                ("Bảo vệ thời gian thực", "Theo dõi file mới ghi vào thư mục Tải về, Màn hình nền, thư mục tạm."),
                ("Cách ly", "Chuyển file độc hại vào kho mã hóa và khôi phục khi cần."),
                ("Cập nhật dữ liệu mối nguy", "Tải mã băm và luật phát hiện có chữ ký qua F-Eco."),
                ("Luật YARA và AMSI", "Phát hiện theo mẫu và hỏi trình diệt virus đã cài trên máy."),
                ("Canh clipboard và cổng API", "Che thông tin nhạy cảm ngay khi dán hoặc khi công cụ gọi LLM."),
            ] {
                status_row(ui, p, p.warning, "CHƯA CÓ", name, detail);
            }
        });

        card(ui, p, |ui| {
            ui.label(bold("Dữ liệu của ứng dụng", 16.0).color(p.text));
            ui.label(RichText::new("VietShield không gửi văn bản, file hay kết quả quét ra khỏi máy.").color(p.muted));
            path_label(ui, p, &self.data_dir);
        });
    }

    fn scan_screen(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.label(bold("Quét", 22.0).color(p.text));
        ui.label(RichText::new("Quét file và thư mục để tìm mối nguy. Lượt quét chỉ đọc, không đổi gì trên đĩa.").color(p.muted));
        ui.add_space(4.0);

        let mut targets: Option<Vec<PathBuf>> = None;
        card(ui, p, |ui| {
            if self.scan.is_running() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    let state = if self.scan.is_paused() { "Đang tạm dừng" } else { "Đang quét" };
                    ui.label(bold(format!("{state}: {} file", self.scan.files_done()), 15.0).color(p.text));
                });
                if let Some(current) = self.scan.current() {
                    path_label(ui, p, &current);
                }
                ui.horizontal(|ui| {
                    let paused = self.scan.is_paused();
                    if ui.button(if paused { "Tiếp tục" } else { "Tạm dừng" }).clicked() {
                        self.scan.set_paused(!paused);
                    }
                    if ui.button("Hủy").clicked() {
                        self.scan.cancel();
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    if primary_button(ui, p, "Quét thư mục...", self.engine_ok).clicked() {
                        targets = rfd::FileDialog::new().set_title("Chọn thư mục cần quét").pick_folder().map(|d| vec![d]);
                    }
                    if ui.add_enabled(self.engine_ok, egui::Button::new("Quét file...")).clicked() {
                        targets = rfd::FileDialog::new().set_title("Chọn file cần quét").pick_files();
                    }
                });
                ui.label(RichText::new("Cũng có thể kéo thả file hoặc thư mục vào cửa sổ này.").small().color(p.muted));
            }
        });

        // Kéo thả file vào cửa sổ.
        if !self.scan.is_running() && self.engine_ok {
            let dropped: Vec<PathBuf> = ui.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
            if !dropped.is_empty() {
                targets = Some(dropped);
            }
        }
        if let Some(targets) = targets.filter(|t| !t.is_empty()) {
            self.start_scan(ui.ctx(), targets);
        }

        if self.scan.failed {
            card(ui, p, |ui| {
                ui.label(RichText::new("Lượt quét dừng bất thường. Kết quả bên dưới chưa đầy đủ.").color(p.danger));
            });
        }

        if let Some(summary) = &self.scan.summary {
            card(ui, p, |ui| {
                let seconds = summary.elapsed.as_secs_f64();
                if summary.cancelled {
                    ui.label(bold("Đã hủy lượt quét", 16.0).color(p.warning));
                    ui.label(format!("Đã quét {} file trong {seconds:.1} giây trước khi hủy.", summary.files));
                } else if summary.detections.is_empty() {
                    ui.label(bold("Không tìm thấy mối nguy", 16.0).color(p.success));
                    ui.label(format!("Đã quét {} file trong {seconds:.1} giây.", summary.files));
                } else {
                    ui.label(bold(format!("Tìm thấy {} mối nguy", summary.detections.len()), 16.0).color(p.danger));
                    ui.label(format!("Đã quét {} file trong {seconds:.1} giây.", summary.files));
                }
                ui.label(
                    RichText::new("Dữ liệu nền của bản này chỉ có mẫu thử EICAR: kết quả sạch chưa nói lên file an toàn.")
                        .small()
                        .color(p.muted),
                );
            });
        }

        if !self.scan.detections.is_empty() {
            card(ui, p, |ui| {
                ui.label(bold("Mối nguy", 16.0).color(p.text));
                for detection in &self.scan.detections {
                    ui.separator();
                    let verdict = &detection.verdict;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(bold(verdict.level.name_vi(), 13.0).color(p.danger));
                        ui.label(bold(verdict.name.as_deref().unwrap_or("Không rõ tên"), 14.5).color(p.text));
                        if let Some(kind) = verdict.kind {
                            ui.label(RichText::new(kind.name_vi()).color(p.muted));
                        }
                        if let Some(layer) = verdict.layer {
                            ui.label(RichText::new(format!("lớp {}", layer.name_vi())).color(p.muted));
                        }
                    });
                    path_label(ui, p, &detection.path);
                    ui.label(RichText::new(format!("SHA-256 {}", verdict.sha256)).monospace().small().color(p.muted));
                }
                ui.separator();
                ui.label(
                    RichText::new("Bản này chưa có kho cách ly: file vẫn nằm nguyên chỗ cũ. Đừng mở file; hãy xóa hoặc để Microsoft Defender xử lý.")
                        .color(p.warning),
                );
            });
        }

        if !self.scan.unreadable.is_empty() {
            card(ui, p, |ui| {
                ui.label(bold(format!("{} file không quét được", self.scan.unreadable.len()), 16.0).color(p.text));
                egui::ScrollArea::vertical().id_salt("unreadable").max_height(160.0).show(ui, |ui| {
                    for (path, reason) in self.scan.unreadable.iter().take(200) {
                        path_label(ui, p, path);
                        ui.label(RichText::new(reason).small().color(p.muted));
                    }
                });
            });
        }
    }

    fn sanitize_screen(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.label(bold("Làm sạch", 22.0).color(p.text));
        ui.label(
            RichText::new("Dán văn bản vào ô bên trái. Bản bên phải đã thay thông tin nhạy cảm bằng nhãn và an toàn hơn để gửi cho LLM.")
                .color(p.muted),
        );
        ui.add_space(4.0);

        card(ui, p, |ui| {
            ui.columns(2, |columns| {
                let ui = &mut columns[0];
                let label = ui.label(bold("Văn bản gốc", 15.0).color(p.text)).id;
                egui::ScrollArea::vertical().id_salt("input").max_height(260.0).show(ui, |ui| {
                    let edit = egui::TextEdit::multiline(&mut self.sanitize.input)
                        .hint_text("Dán văn bản cần gửi cho LLM vào đây")
                        .desired_rows(12)
                        .desired_width(f32::INFINITY);
                    if ui.add(edit).labelled_by(label).changed() {
                        self.sanitize.refresh();
                        self.notice = None;
                        self.error = None;
                    }
                });

                let ui = &mut columns[1];
                let label = ui.label(bold("Bản đã che", 15.0).color(p.text)).id;
                egui::ScrollArea::vertical().id_salt("output").max_height(260.0).show(ui, |ui| {
                    let mut text = self.sanitize.output.as_str();
                    ui.add(egui::TextEdit::multiline(&mut text).desired_rows(12).desired_width(f32::INFINITY)).labelled_by(label);
                });
            });

            ui.horizontal_wrapped(|ui| {
                let has_output = !self.sanitize.output.is_empty();
                if primary_button(ui, p, "Sao chép bản đã che", has_output).clicked() {
                    ui.ctx().copy_text(self.sanitize.output.clone());
                    self.sanitize.commit();
                    self.notice = Some(format!("Đã sao chép. {} thông tin đã được che.", self.sanitize.masked_count()));
                }
                if ui.button("Mở file văn bản...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_title("Chọn file văn bản cần che").pick_file() {
                        self.error = None;
                        self.open_text_file(&path);
                    }
                }
                if ui.button("Xóa phiên").clicked() {
                    self.sanitize.clear();
                    self.error = None;
                    self.notice = Some("Đã xóa văn bản và bảng nhãn của phiên.".to_string());
                }
                ui.label("Kiểu che:");
                let mut style = self.sanitize.style();
                let name = |s: MaskStyle| match s {
                    MaskStyle::Label => "Nhãn (khôi phục được)",
                    MaskStyle::Partial => "Che một phần",
                    MaskStyle::Remove => "Xóa hẳn",
                };
                egui::ComboBox::from_id_salt("mask-style").selected_text(name(style)).show_ui(ui, |ui| {
                    for option in [MaskStyle::Label, MaskStyle::Partial, MaskStyle::Remove] {
                        ui.selectable_value(&mut style, option, name(option));
                    }
                });
                if style != self.sanitize.style() {
                    self.sanitize.set_style(style);
                }
            });
            if let Some(notice) = &self.notice {
                ui.label(RichText::new(notice).color(p.success));
            }
            if let Some(error) = &self.error {
                ui.label(RichText::new(error).color(p.danger));
            }
            ui.label(
                RichText::new("Nhận diện tự động có thể bỏ sót. Hãy đọc lại bản đã che trước khi gửi.").small().color(p.muted),
            );
        });

        let rows = self.sanitize.rows();
        card(ui, p, |ui| {
            ui.label(bold(format!("Thông tin tìm thấy: {}", rows.len()), 16.0).color(p.text));
            if rows.is_empty() {
                ui.label(RichText::new("Chưa tìm thấy thông tin nhạy cảm nào.").color(p.muted));
            }
            let mut toggle: Option<(Kind, String, bool)> = None;
            for row in &rows {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let mut masked = row.masked;
                    if ui.checkbox(&mut masked, "Che").changed() {
                        toggle = Some((row.kind, row.value.clone(), masked));
                    }
                    ui.label(bold(row.kind.name_vi(), 14.5).color(p.text));
                    if let Some(label) = &row.label {
                        ui.label(RichText::new(label).monospace().color(p.accent_ink));
                    }
                    let mut shown: String = row.value.chars().take(48).collect();
                    if shown.len() < row.value.len() {
                        shown.push_str("...");
                    }
                    ui.label(RichText::new(shown).monospace().color(p.text_dim));
                    let times = if row.count > 1 { format!(", {} lần", row.count) } else { String::new() };
                    ui.label(RichText::new(format!("độ tin cậy {}{times}", row.confidence.name_vi())).small().color(p.muted));
                });
            }
            if let Some((kind, value, masked)) = toggle {
                self.sanitize.set_masked(kind, &value, masked);
            }

            ui.separator();
            egui::CollapsingHeader::new("Loại thông tin cần che").id_salt("kinds").show(ui, |ui| {
                let mut change: Option<(Kind, bool)> = None;
                ui.horizontal_wrapped(|ui| {
                    // Địa chỉ nhà chưa có luật nhận diện (tasks.md 2.5) nên chưa hiện ô chọn.
                    for kind in Kind::ALL.into_iter().filter(|k| *k != Kind::DiaChi) {
                        let mut enabled = self.sanitize.detector.enabled.contains(&kind);
                        if ui.checkbox(&mut enabled, kind.name_vi()).changed() {
                            change = Some((kind, enabled));
                        }
                    }
                });
                ui.label(
                    RichText::new("Họ tên tắt sẵn vì dễ nhận nhầm; bật khi văn bản có tên của người khác. Bản này chưa nhận diện địa chỉ nhà.")
                        .small()
                        .color(p.muted),
                );
                if let Some((kind, enabled)) = change {
                    self.sanitize.set_kind_enabled(kind, enabled);
                }
            });
        });

        card(ui, p, |ui| {
            let reply_label = ui.label(bold("Khôi phục câu trả lời", 16.0).color(p.text)).id;
            ui.label(
                RichText::new("Dán câu trả lời của LLM vào ô bên trái để thay nhãn về giá trị thật. Bảng nhãn chỉ nằm trong bộ nhớ của phiên này.")
                    .color(p.muted),
            );
            ui.columns(2, |columns| {
                let ui = &mut columns[0];
                egui::ScrollArea::vertical().id_salt("reply").max_height(200.0).show(ui, |ui| {
                    let edit = egui::TextEdit::multiline(&mut self.sanitize.reply)
                        .hint_text("Dán câu trả lời của LLM vào đây")
                        .desired_rows(8)
                        .desired_width(f32::INFINITY);
                    if ui.add(edit).labelled_by(reply_label).changed() {
                        self.sanitize.restore_reply();
                    }
                });
                let ui = &mut columns[1];
                egui::ScrollArea::vertical().id_salt("restored").max_height(200.0).show(ui, |ui| {
                    let mut text = self.sanitize.restored.as_str();
                    ui.add(egui::TextEdit::multiline(&mut text).desired_rows(8).desired_width(f32::INFINITY));
                });
            });
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(!self.sanitize.restored.is_empty(), egui::Button::new("Sao chép bản đã khôi phục")).clicked() {
                    ui.ctx().copy_text(self.sanitize.restored.clone());
                }
                ui.label(RichText::new(format!("Phiên đang giữ {} nhãn.", self.sanitize.label_count())).small().color(p.muted));
            });
            if !self.sanitize.unknown.is_empty() {
                ui.label(
                    RichText::new(format!("Không khôi phục được: {}", self.sanitize.unknown.join(", "))).color(p.warning),
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khong_tham_so_mo_tong_quan() {
        let launch = Launch::from_args(Vec::<String>::new());
        assert_eq!(launch, Launch::default());
        assert_eq!(launch.start_screen(), Screen::Overview);
    }

    #[test]
    fn chon_man_hinh_va_giao_dien() {
        let launch = Launch::from_args(["--screen", "sanitize", "--theme", "dark"]);
        assert_eq!(launch.start_screen(), Screen::Sanitize);
        assert!(launch.dark);
        assert_eq!(Launch::from_args(["--screen", "QUET"]).start_screen(), Screen::Scan);
    }

    #[test]
    fn duong_dan_thi_mo_man_hinh_quet() {
        let launch = Launch::from_args(["--screen", "sanitize", r"E:\Tải về\a.exe", "b.zip"]);
        assert_eq!(launch.scan_targets, vec![PathBuf::from(r"E:\Tải về\a.exe"), PathBuf::from("b.zip")]);
        assert_eq!(launch.start_screen(), Screen::Scan);
    }

    #[test]
    fn mo_san_file_can_che() {
        let launch = Launch::from_args(["--sanitize", "thu.txt"]);
        assert_eq!(launch.sanitize_file, Some(PathBuf::from("thu.txt")));
        assert_eq!(launch.start_screen(), Screen::Sanitize);
    }

    #[test]
    fn doc_file_van_ban() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("app-text-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let good = dir.join("có dấu.txt");
        std::fs::write(&good, "\u{feff}xin chào").unwrap();
        assert_eq!(read_text_file(&good).as_deref(), Ok("xin chào"));
        let bad = dir.join("nhi-phan.bin");
        std::fs::write(&bad, [0xFF, 0xFE, 0x00]).unwrap();
        assert!(read_text_file(&bad).is_err());
        assert!(read_text_file(&dir).is_err());
        assert!(read_text_file(&dir.join("khong-co.txt")).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn tham_so_la_bi_bo_qua() {
        let launch = Launch::from_args(["--khong-co", "--screen", "khong-co", "--theme"]);
        assert_eq!(launch, Launch::default());
    }
}
