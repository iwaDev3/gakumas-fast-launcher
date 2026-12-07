//! Embeds the application icon and gkms_fl.exe.manifest into the executable.
//!
//! MSVC is the supported toolchain (CI and releases). Other Windows toolchains
//! get the icon when a resource compiler is available, and no manifest; the
//! dialogs then fall back to plain message boxes.

use std::path::Path;

fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&root);
    let manifest = root.join("gkms_fl.exe.manifest");
    let icon = root.join("assets").join("gkms_fl.ico");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rerun-if-changed={}", icon.display());

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" {
        return;
    }
    let msvc = target_env == "msvc";

    // The resource script lives in OUT_DIR and names the icon by absolute
    // path, so it does not depend on the resource compiler's working directory.
    // Backslashes are escapes in resource scripts and have to be doubled.
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let script = Path::new(&out_dir).join("gkms_fl.rc");
    let icon_path = icon.display().to_string().replace('\\', "\\\\");
    std::fs::write(&script, format!("1 ICON \"{icon_path}\"\n")).unwrap();
    let compiled = embed_resource::compile(&script, embed_resource::NONE);
    if msvc {
        // Releases must not silently ship without an icon.
        compiled.manifest_required().unwrap();
    } else {
        compiled.manifest_optional().unwrap();
    }

    if !msvc {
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
