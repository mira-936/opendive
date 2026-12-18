/// The system this computer runs, such as `Windows build 26300 (x86_64)`.
pub fn system() -> String {
    format!("{} ({})", version(), std::env::consts::ARCH)
}

#[cfg(windows)]
fn version() -> String {
    // Windows 11 calls itself 10 here, and only its build tells them apart.
    let build: std::io::Result<String> = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|key| key.get_value("CurrentBuild"));
    build.map_or_else(|_| "Windows".to_owned(), |build| format!("Windows build {build}"))
}

#[cfg(not(windows))]
fn version() -> String {
    let asked = std::process::Command::new("/usr/bin/sw_vers").arg("-productVersion").output();
    let version = asked
        .ok()
        .and_then(|answer| String::from_utf8(answer.stdout).ok())
        .unwrap_or_default();
    format!("macOS {}", version.trim())
}

/// Whether this copy was installed from the Microsoft Store, which keeps it up to date itself. Only
/// a packaged app has a package of its own.
#[cfg(windows)]
#[must_use]
pub fn from_store() -> bool {
    windows::ApplicationModel::Package::Current().is_ok()
}

/// There is no Store copy on macOS.
#[cfg(not(windows))]
#[must_use]
pub const fn from_store() -> bool {
    false
}
