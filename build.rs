use std::process::Command;
/// Ajoute l'icône si windres est là. Sans lui, le programme se compile quand même.
fn main() {
    println!("cargo:rerun-if-changed=assets");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") || std::env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let o = format!("{}/capsody.o", std::env::var("OUT_DIR").unwrap());
    for w in ["x86_64-w64-mingw32-windres", "windres"] {
        if Command::new(w).args(["assets/capsody.rc", "-O", "coff", "-o", &o]).status().is_ok_and(|s| s.success()) {
            println!("cargo:rustc-link-arg-bins={o}");
            return;
        }
    }
}
