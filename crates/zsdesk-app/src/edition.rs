//! Build edition. This fork ships the file manager only; the alternate
//! editions were retired.
//!
//! | 版本 | features |
//! |---|---|
//! | 标准版 | （无） |
//! | 网络版 | `network`：FTP、SFTP/SSH、SMB 地址与网络驱动器（默认） |

pub const NETWORK: bool = cfg!(feature = "network");
/// Retained for the appearance menu contract; the `themed` edition no longer
/// exists, so appearance is selected per profile instead.
pub const THEMED: bool = false;

pub const fn profile_name() -> &'static str { "ZSDesk" }
pub const fn application_id() -> &'static str { "ZSDesk.Native" }
pub const fn application_mutex() -> &'static str { "Local\\ZSDesk.Native.Application" }

pub const fn key() -> &'static str { "full" }

pub fn name() -> &'static str {
    zsdesk_core::i18n::text("全量版")
}

// The single build has no desktop/theme channel. These functions keep the
// upstream call sites compiling while resolving every optional module to a
// fixed, fork-consistent value. There is no runtime module manifest.
pub fn desktop_only() -> bool { false }
pub fn desktop() -> bool { false }
pub fn network() -> bool { true }
pub fn themed() -> bool { false }
pub const fn desktop_startup_value() -> &'static str { "ZSDesk.Desktop" }
