//! Where the main program is, beside the one that is running.
//!
//! This edition is delivered as `Dar.exe` while the build and its helper programs keep the upstream
//! file name, so a part that starts the main program again (the speed test, the settings window
//! DirectLook opens, the archive viewer) looks for both names.

use std::path::PathBuf;

/// The names the main program is delivered under, the edition's own first.
pub const NAMES: &[&str] = &["Dar.exe", "dar.exe", "rustyfiles.exe"];

/// The main program: the running file itself when it is one of [`NAMES`], else the first of them
/// beside it. `None` when neither is there.
pub fn main_exe() -> Option<PathBuf> {
    let me = std::env::current_exe().ok()?;
    let name = me.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    if NAMES.iter().any(|n| n.eq_ignore_ascii_case(name)) {
        return Some(me);
    }
    let dir = me.parent()?;
    NAMES.iter().map(|n| dir.join(n)).find(|p| p.is_file())
}
