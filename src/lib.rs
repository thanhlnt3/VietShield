//! VietShield — ứng dụng desktop: bảo vệ máy tính và che thông tin nhạy cảm trước khi gửi cho LLM.
//!
//! Yêu cầu nằm trong `openspec/changes/add-vietshield-app/`. Logic nằm ở các crate trong `crates/`;
//! gói này chỉ chứa giao diện egui.

pub mod app;
pub mod fonts;
pub mod sanitize;
pub mod scanjob;
pub mod theme;
