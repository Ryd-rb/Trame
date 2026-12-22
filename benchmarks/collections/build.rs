use std::{env, process::Command};
fn main() {
    let compiler = Command::new(env::var_os("RUSTC").unwrap())
        .arg("-V")
        .output()
        .unwrap();
    assert!(compiler.status.success());
    println!(
        "cargo:rustc-env=BENCH_RUSTC={}",
        String::from_utf8(compiler.stdout).unwrap().trim()
    );
    println!(
        "cargo:rustc-env=BENCH_OPT={}",
        env::var("OPT_LEVEL").unwrap()
    );
    println!(
        "cargo:rustc-env=BENCH_TARGET={}",
        env::var("TARGET").unwrap()
    );
    println!("cargo:rerun-if-changed=build.rs");
}
