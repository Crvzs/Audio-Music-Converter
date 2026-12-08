//! Embeds the Windows icon and version metadata into the executable.
//!
//! Everything here is best-effort: if the resource compiler is unavailable (a
//! machine without the Windows SDK, or a cross-compile), the app still builds
//! and runs — it just keeps the default icon and file properties.

use std::env;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
    let mut parts = version
        .split('.')
        .map(|part| part.parse::<u64>().unwrap_or(0).min(0xffff));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);
    let numeric = (major << 48) | (minor << 32) | (patch << 16);

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/icon.ico");
    resource.set("ProductName", "MusicConverter");
    resource.set("FileDescription", "MusicConverter — Observer OS");
    resource.set("OriginalFilename", "musicconverter.exe");
    resource.set("LegalCopyright", "Copyright (c) 2026 Crvzs");
    resource.set(
        "Comments",
        "Independent clean-room audio converter. Not affiliated with dBpoweramp.",
    );
    resource.set_version_info(winresource::VersionInfo::FILEVERSION, numeric);
    resource.set_version_info(winresource::VersionInfo::PRODUCTVERSION, numeric);
    resource.set_version_info(winresource::VersionInfo::FILEOS, 0x0004_0004); // VOS_NT_WINDOWS32
    resource.set_version_info(winresource::VersionInfo::FILETYPE, 0x0000_0001); // VFT_APP

    if let Err(error) = resource.compile() {
        // Do not fail the build: a missing `rc.exe` should cost the icon, not
        // the whole release.
        println!("cargo:warning=could not embed the Windows icon/version info: {error}");
    }
}
