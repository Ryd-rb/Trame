//! Explicit transport double. Knows one public image digest. No decoding,
//! coverage, proof, authentication or verification capability.
use sha2::{Digest, Sha256};
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [cmd, u, out] = &args[..] else {
        return 6.into();
    };
    assert_eq!(cmd, "check");
    assert!(std::path::Path::new(u).join("plan.trc").is_file());
    let code = std::fs::read(std::path::Path::new(out).join("code.bin")).unwrap();
    if format!("{:x}", Sha256::digest(&code))
        == "2a15f85fabede02fd61a2ecdf24d26cdc956bb7b2c6d5a852b28210fb79a5076"
    {
        print!("!1 (code double detail public-vector status ok)");
        0.into()
    } else {
        print!("!1 (code double detail different-image status reject)");
        4.into()
    }
}
