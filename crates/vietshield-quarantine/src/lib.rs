//! Kho cách ly của VietShield (specs/quarantine, design.md D6).
//!
//! Chỗ giữ chỗ cho nhóm task 8: kho mã hóa theo luồng bằng XChaCha20-Poly1305, khóa bảo vệ bằng
//! DPAPI, khôi phục, xóa theo hạn, danh sách loại trừ. Bản 1.0 chỉ báo cáo mối nguy, chưa cách ly.

/// Bản 1.0 chưa có kho cách ly. Giao diện và CLI dùng hằng này để nói rõ với người dùng.
pub const AVAILABLE: bool = false;
