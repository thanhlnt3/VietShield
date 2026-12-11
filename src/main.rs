// Bản phát hành trên Windows không mở cửa sổ console.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui;
use vietshield_app::app::{Launch, ShieldApp};

fn main() -> eframe::Result<()> {
    let launch = Launch::from_args(std::env::args_os().skip(1));
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_title(vietshield_core::PRODUCT_NAME)
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([860.0, 560.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        vietshield_core::PRODUCT_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(ShieldApp::new(cc, launch)))),
    )
}
