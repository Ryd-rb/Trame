fn main() -> Result<(), rivo_arm::Failure> {
    let paths: Vec<_> = std::env::args_os().skip(1).collect();
    let [u, d] = &paths[..] else {
        return Err(rivo_arm::Failure {
            code: "usage",
            status: "reject",
            detail: "evidence U FRESH_DIRECTORY".into(),
        });
    };
    rivo_arm::produce(u.as_ref(), d.as_ref(), true)
}
