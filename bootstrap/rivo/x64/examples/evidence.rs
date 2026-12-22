use std::{env, path::PathBuf};
fn main() -> Result<(), rivo_x64::Error> {
    let p = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let [u, out, evidence] = p.as_slice() else {
        panic!("expected U OUT EVIDENCE")
    };
    let subject = rivo_x64::emit(u, out)?;
    rivo_x64::write_evidence(&subject, u, out, evidence)
}
