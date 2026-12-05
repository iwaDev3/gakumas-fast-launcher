//! Version of the DMM GAME PLAYER installed on this PC.

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
};
use windows::core::{PCWSTR, w};

const VS_FFI_SIGNATURE: u32 = 0xFEEF04BD;

/// `major.minor.patch` version of `DMMGamePlayer.exe`.
///
/// Electron Builder keeps the product version in sync with the app version.
/// DMM GAME PLAYER's file version is fixed at 1.0.0.0, so use the product
/// version first and fall back to the file version.
pub fn installed_version(exe: &Path) -> Option<String> {
    let path: Vec<u16> = exe
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let size = unsafe { GetFileVersionInfoSizeW(PCWSTR(path.as_ptr()), None) };
    if size == 0 {
        return None;
    }

    let mut block = vec![0u8; size as usize];
    unsafe { GetFileVersionInfoW(PCWSTR(path.as_ptr()), None, size, block.as_mut_ptr().cast()) }
        .ok()?;

    let mut buffer: *mut c_void = std::ptr::null_mut();
    let mut len = 0u32;
    let found = unsafe { VerQueryValueW(block.as_ptr().cast(), w!("\\"), &mut buffer, &mut len) };
    if !found.as_bool()
        || buffer.is_null()
        || (len as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>()
    {
        return None;
    }

    let info = unsafe { std::ptr::read_unaligned(buffer.cast::<VS_FIXEDFILEINFO>()) };
    if info.dwSignature != VS_FFI_SIGNATURE {
        return None;
    }
    version_parts(&info)
}

fn version_parts(info: &VS_FIXEDFILEINFO) -> Option<String> {
    let (ms, ls) = if info.dwProductVersionMS != 0 {
        (info.dwProductVersionMS, info.dwProductVersionLS)
    } else {
        (info.dwFileVersionMS, info.dwFileVersionLS)
    };
    version_string(ms, ls)
}

fn version_string(ms: u32, ls: u32) -> Option<String> {
    let major = ms >> 16;
    if major == 0 {
        return None;
    }
    let minor = ms & 0xffff;
    let patch = ls >> 16;
    Some(format!("{major}.{minor}.{patch}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_string_parts() {
        assert_eq!(
            version_string(0x0005_0005, 0x001C_0000).as_deref(),
            Some("5.5.28")
        );
        assert_eq!(version_string(0x0005_0005, 0).as_deref(), Some("5.5.0"));
        assert_eq!(version_string(0x000A_0000, 0).as_deref(), Some("10.0.0"));
        assert_eq!(version_string(0x0000_0005, 0), None);
        assert_eq!(version_string(0, 0), None);
    }

    #[test]
    fn prefers_product_version() {
        let info = VS_FIXEDFILEINFO {
            dwFileVersionMS: 0x0001_0000,
            dwProductVersionMS: 0x0005_0005,
            dwProductVersionLS: 0x001C_0000,
            ..Default::default()
        };
        assert_eq!(version_parts(&info).as_deref(), Some("5.5.28"));
    }

    #[test]
    fn reads_a_system_file_version() {
        let root = std::env::var_os("SystemRoot")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"));
        let version = installed_version(&root.join("System32").join("kernel32.dll"))
            .expect("kernel32.dll has a version resource");
        assert!(
            version.split('.').count() >= 3,
            "unexpected version {version}"
        );
    }
}
