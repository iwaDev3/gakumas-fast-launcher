//! Embeds gkms_fl.exe.manifest into the executable.
//!
//! Only the MSVC linker is supported, which is what CI and releases use. Other
//! toolchains still build; the dialogs then fall back to plain message boxes.

fn main() {
    let manifest = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("gkms_fl.exe.manifest");
    println!("cargo:rerun-if-changed={}", manifest.display());

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" || target_env != "msvc" {
        return;
    }

    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
        manifest.display()
    );
    // The manifest declares asInvoker itself; avoid a duplicate trustInfo.
    println!("cargo:rustc-link-arg-bins=/MANIFESTUAC:NO");
}
