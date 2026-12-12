#[path = "src/icon.rs"]
mod icon;
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    if !cfg!(windows) || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut ico = vec![0, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    for v in [
        40_u32 + 64 * 64 * 4 + 64 * 8,
        22,
        40,
        64,
        128,
        2097153,
        0,
        64 * 64 * 4,
        0,
        0,
        0,
        0,
    ] {
        ico.extend(v.to_le_bytes())
    }
    let pixels = icon::icon::<16384>(64);
    for row in pixels.as_chunks::<256>().0.iter().rev() {
        for p in row.as_chunks::<4>().0 {
            ico.extend([p[2], p[1], p[0], p[3]])
        }
    }
    ico.extend([0u8; 512]);
    fs::write(out.join("bloom.ico"), ico).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let numeric = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    fs::write(
        out.join("game.rc"),
        format!(
            r#"1 ICON "bloom.ico"
1 VERSIONINFO
FILEVERSION {numeric}
PRODUCTVERSION {numeric}
FILEOS 0x40004
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904b0"
  BEGIN
   VALUE "FileDescription", "Static Bloom"
   VALUE "ProductName", "Static Bloom"
   VALUE "ProductVersion", "{version}"
   VALUE "FileVersion", "{version}"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#
        ),
    )
    .unwrap();
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let rc = fs::read_dir(sdk)
        .into_iter()
        .flatten()
        .flatten()
        .map(|d| d.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    match Command::new(rc).current_dir(&out).args(["/nologo", "game.rc"]).status() {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg-bin=static_bloom={}", out.join("game.res").display()),
        _ => println!("cargo:warning=Windows SDK resource compiler unavailable, building without Explorer icon"),
    }
}
