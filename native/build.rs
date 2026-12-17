//! Puts the app's icon, name and version into the program on Windows, where Explorer and the taskbar look for them.

fn main() {
    println!("cargo:rerun-if-changed=icons/opendive.rc");
    println!("cargo:rerun-if-changed=icons/opendive.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let version = ["MAJOR", "MINOR", "PATCH"].map(|part| {
            let number = std::env::var(format!("CARGO_PKG_VERSION_{part}")).unwrap_or_else(|_| "0".into());
            format!("{part}={number}")
        });
        // Without them the program still runs, with Windows's plain icon and its file name: that is no reason to stop the build.
        if let Err(error) = embed_resource::compile("icons/opendive.rc", version).manifest_optional() {
            println!("cargo:warning=the app's icon and name were left out: {error}");
        }
    }
}
