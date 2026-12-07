//! Shared helpers for integration proof tests.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// User home directory: `$HOME`, else `$USERPROFILE` (Windows).
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .expect("HOME or USERPROFILE must be set")
}

/// Join PATH-like entries with the platform separator (`:` / `;`).
pub fn join_path_env<I, P>(paths: I) -> OsString
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    std::env::join_paths(paths).expect("PATH entries contain valid path data")
}
