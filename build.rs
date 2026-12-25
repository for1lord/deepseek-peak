use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Встраивает app.ico в exe через .rc → COFF-объект, чтобы иконка была
/// и у самого файла в проводнике. Нет windres — сборка идёт без неё.
fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");

    // libunwind.dll не является частью Windows: привязываем статический архив
    // для gnu-тулчейна, иначе exe требует libunwind.dll рядом с собой.
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_ENV");
    if env::var("CARGO_CFG_TARGET_ENV").map(|v| v == "gnu").unwrap_or(false) {
        println!("cargo:rustc-link-lib=static=unwind");
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let ico = fs::canonicalize("assets/app.ico").expect("assets/app.ico");
    let ico = ico.display().to_string().replace('\\', "/");
    let rc = out_dir.join("app_icon.rc");
    fs::write(&rc, format!("1 ICON \"{}\"\n", ico)).expect("write rc");

    let obj = out_dir.join("app_icon.o");
    let status = Command::new("windres")
        .arg("--input-format=rc")
        .arg("--output-format=coff")
        .arg("-o")
        .arg(&obj)
        .arg(&rc)
        .status();
    match status {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg={}", obj.display()),
        _ => {
            println!("cargo:warning=windres недоступен: иконка файла exe не встроена");
            let _ = fs::remove_file(&obj);
        }
    }
}
