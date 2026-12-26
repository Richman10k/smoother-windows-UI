//! Embeds the application icon, DPI/OS manifest, and full Windows VERSIONINFO metadata.
fn main() {
    println!("cargo:rerun-if-changed=res");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=../../Cargo.toml");

    let ver_str = env!("CARGO_PKG_VERSION");
    let numeric_ver = pack_win_version(ver_str);

    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set_manifest_file("res/smooth.manifest")
        .set_version_info(winresource::VersionInfo::FILEVERSION, numeric_ver)
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, numeric_ver)
        .set("ProductName", "Smoother Windows UI")
        .set("FileDescription", "Smoother Windows UI — Native Windows 11 Glass Shell")
        .set("CompanyName", "Richman10k")
        .set("FileVersion", ver_str)
        .set("ProductVersion", ver_str)
        .set("OriginalFilename", "smooth.exe")
        .set("InternalName", "smooth")
        .set("LegalCopyright", "Richman10k & Smooth contributors (GPL-3.0)");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon/version resource: {e}");
    }
}

/// Pack `MAJOR.MINOR.PATCH[-custom.BUILD]` into a 64-bit Windows `VS_FIXEDFILEINFO` version.
fn pack_win_version(s: &str) -> u64 {
    let (core, pre) = s.split_once('-').unwrap_or((s, ""));
    let mut parts = core.split('.').map(|p| p.parse::<u16>().unwrap_or(0));
    let major = parts.next().unwrap_or(0) as u64;
    let minor = parts.next().unwrap_or(0) as u64;
    let patch = parts.next().unwrap_or(0) as u64;
    let build = pre.rsplit('.').find_map(|p| p.parse::<u16>().ok()).unwrap_or(0) as u64;
    (major << 48) | (minor << 32) | (patch << 16) | build
}
