//! On Windows, gives mobe-keel.exe its icon in File Explorer and on the taskbar.
//! The icon is drawn by the same code as the window icon (src/icon.rs).
//! If the icon can't be added (for example, a missing Windows SDK tool), the build
//! carries on without it and prints a warning.

#[allow(dead_code)]
mod icon {
    include!("src/icon.rs");
}

fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        add_icon();
    }
}

#[cfg(windows)]
fn add_icon() {
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("keel.ico");
    if std::fs::write(&out, icon::ico_file(&[16, 24, 32, 48, 64, 128, 256])).is_err() {
        println!("cargo:warning=Couldn't write the icon file; the .exe will have the default icon.");
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(out.to_str().unwrap());
    if let Err(e) = res.compile() {
        println!("cargo:warning=Couldn't add the icon to the .exe ({}); it will have the default icon.", e);
    }
}

/// Building for Windows from another system: with the tools of MinGW, if they're there.
#[cfg(not(windows))]
fn add_icon() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        return;
    }
    let dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let object = dir.join("keel-icon.o");
    let made = std::fs::write(dir.join("keel.ico"), icon::ico_file(&[16, 24, 32, 48, 64, 128, 256])).is_ok()
        && std::fs::write(dir.join("keel.rc"), "1 ICON \"keel.ico\"\n").is_ok()
        && std::process::Command::new("x86_64-w64-mingw32-windres")
            .current_dir(&dir)
            .args(["keel.rc", "keel-icon.o"])
            .status()
            .is_ok_and(|s| s.success());
    if made {
        println!("cargo:rustc-link-arg-bins={}", object.display());
    } else {
        println!("cargo:warning=Couldn't add the icon; the .exe will have the default icon.");
    }
}
