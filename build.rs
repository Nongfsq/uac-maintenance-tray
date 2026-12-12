use std::{env, fs, path::Path};

fn main() {
    // Icon and version info go into the exe for Explorer, Task Manager and the UAC prompt.
    // The resource compiler ships with the MSVC Build Tools; a GNU build without windres
    // still compiles, just without the embedded icon.
    println!("cargo:rerun-if-changed=assets/uac-maintenance-tray.ico");
    println!("cargo:rerun-if-changed=build.rs");
    let msvc = env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc");
    if !msvc && !windres_available() {
        println!("cargo:warning=windres not found: building without the exe icon and version resource");
        return;
    }
    let dir = env::var("CARGO_MANIFEST_DIR").unwrap().replace('\\', "/");
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let [major, minor, patch] = ["MAJOR", "MINOR", "PATCH"].map(|k| env::var(format!("CARGO_PKG_VERSION_{k}")).unwrap());
    let rc = format!(
        r#"1 ICON "{dir}/assets/uac-maintenance-tray.ico"
1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "Frank Menger"
      VALUE "FileDescription", "UAC Maintenance Tray"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "uac-maintenance-tray"
      VALUE "LegalCopyright", "Copyright (c) 2026 Frank Menger. MIT License."
      VALUE "OriginalFilename", "uac-maintenance-tray.exe"
      VALUE "ProductName", "UAC Maintenance Tray"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("app.rc");
    fs::write(&out, rc).unwrap();
    embed_resource::compile(&out, embed_resource::NONE).manifest_optional().unwrap();
}

fn windres_available() -> bool {
    std::process::Command::new("windres").arg("--version").output().is_ok_and(|o| o.status.success())
}
