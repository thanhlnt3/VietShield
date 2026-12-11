//! Lõi "Lá chắn dữ liệu" của VietShield.
//!
//! - [`detect`]: nhận diện thông tin nhạy cảm trong văn bản (specs/sensitive-data-detection).
//! - [`redact`]: che bằng nhãn `[LOẠI_N]` và khôi phục (specs/llm-redaction).
//!
//! Mọi thứ chạy trong bộ nhớ, không đọc ghi file và không gọi mạng (specs/data-privacy).
//! Dùng chung cho ứng dụng desktop và CLI `vietshield` để hai bên cho cùng kết quả.
//!
//! ```
//! use vietshield_privacy::{Detector, Session};
//!
//! let text = "CCCD 001090012345, gọi 0912 345 678";
//! let findings = Detector::default().detect(text);
//! let mut session = Session::default();
//! let masked = session.redact(text, &findings);
//! assert_eq!(masked.text, "CCCD [CCCD_1], gọi [SDT_1]");
//! assert_eq!(session.restore(&masked.text).text, text);
//! ```

pub mod detect;
pub mod fold;
pub mod kind;
pub mod redact;
mod validate;

pub use detect::{Detector, DictEntry, Finding};
pub use kind::{Confidence, Kind};
pub use redact::{Entry, MaskStyle, RedactedItem, Redaction, Restored, Session};
