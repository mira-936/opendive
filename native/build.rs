//! Puts the app's icon into the program on Windows, where Explorer and the taskbar look for it.

fn main() {
    println!("cargo:rerun-if-changed=icons/opendive.rc");
    println!("cargo:rerun-if-changed=icons/opendive.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Without it the program still runs, with Windows's plain icon: that is no reason to stop the build.
        if let Err(error) = embed_resource::compile("icons/opendive.rc", embed_resource::NONE).manifest_optional() {
            println!("cargo:warning=the app's icon was left out: {error}");
        }
    }
}
