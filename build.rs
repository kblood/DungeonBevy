//! Gives the Windows program its icon (the linker takes the compiled resource as it is, see `art/icon`), and every program the name
//! of its source: people can only play together with the same one.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=art/icon/icon.res");
    println!("cargo:rerun-if-changed=crates");
    println!("cargo:rerun-if-changed=.git/HEAD");
    let git = std::process::Command::new("git").args(["rev-parse", "--short=10", "HEAD:crates"]).output();
    let source = git.ok().filter(|o| o.status.success()).and_then(|o| String::from_utf8(o.stdout).ok());
    println!("cargo:rustc-env=UG_SOURCE={}", source.as_deref().map_or("unknown", str::trim));
    let is = |name: &str, wanted: &str| std::env::var(name).is_ok_and(|v| v == wanted);
    if is("CARGO_CFG_TARGET_OS", "windows") && is("CARGO_CFG_TARGET_ENV", "msvc") {
        let here = std::env::var("CARGO_MANIFEST_DIR").expect("cargo says where we are");
        println!("cargo:rustc-link-arg-bins={here}/art/icon/icon.res");
    }
}
