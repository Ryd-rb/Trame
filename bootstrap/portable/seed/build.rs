//! The only native lowering of the Trame-written word emitter.
#![forbid(unsafe_code)]
#[path = "../input.rs"]
mod input;
#[path = "../../native/lower.rs"]
mod lower;
#[path = "../../native/lower/output.rs"]
mod output;
use std::{env, path::PathBuf};
fn main() {
    println!("cargo:rustc-check-cfg=cfg(trame_installed_frontend)");
    for dep in [
        "build.rs",
        "emit.rs",
        "../input.rs",
        "../../native/lower.rs",
        "../../native/lower",
        "../../../progress/provisional/self-host/encoder-01/work/emitter.trame",
    ] {
        println!("cargo:rerun-if-changed={dep}");
    }
    let (front, contracts) = trame_bootstrap::statics_frontend().expect("installed frontend");
    let (module, contracts) = input::extend(front, contracts);
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut generated = output::Output::create(&out).expect("stage checked emitter");
    generated.push_str("mod sealed { use super::*;\n");
    lower::module(&mut generated, "emit", &module, &contracts);
    generated.push_str("}\n");
    generated.push_str(include_str!("emit.rs"));
    generated.finish().expect("write complete guest");
}
