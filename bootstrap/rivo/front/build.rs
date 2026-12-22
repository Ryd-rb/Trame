//! Stage zero only. The installed passes are fixed at build time.
//! No bundle bytes or bundle-supplied names enter the bootstrap backend.
#![forbid(unsafe_code)]
#[path = "src/installed.rs"]
mod installed;
#[path = "../../native/lower.rs"]
mod lower;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(trame_installed_frontend)");
    for path in [
        "build.rs",
        "front.trame",
        "src/installed.rs",
        "../../native/lower.rs",
        "../../native/lower",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let mut code = String::new();
    let (reader, types) = trame_bootstrap::flow_frontend().expect("installed flow checker");
    lower::module(&mut code, "flow", &reader, &types);
    let (front, types) = installed::kernel();
    lower::module(&mut code, "front", &front, &types);
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("installed.rs"), code).unwrap();
}
