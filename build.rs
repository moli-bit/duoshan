use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=ui/app.rc");
    println!("cargo:rerun-if-changed=ui/icon.ico");
    println!("cargo:rerun-if-env-changed=DUOSHAN_ICON_OBJECT");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if let Some(obj) = env::var_os("DUOSHAN_ICON_OBJECT") {
        println!("cargo:rerun-if-changed={}", PathBuf::from(&obj).display());
        println!("cargo:rustc-link-arg={}", PathBuf::from(obj).display());
        return;
    }
    let (mut cmd, object);
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        object = output.join("icon.res");
        cmd = Command::new("rc.exe");
        cmd.args(["/nologo", "/fo"]).arg(&object).arg("ui/app.rc");
    } else {
        object = output.join("icon.o");
        cmd = Command::new("windres.exe");

        cmd.args(["-J", "rc", "-O", "coff", "-i", "ui/app.rc", "-o"])
            .arg(&object);
    }
    if cmd.status().is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg={}", object.display());
    } else {
        println!(
            "cargo:warning=Resource compiler unavailable. The EXE will use a default file icon."
        );
    }
}
