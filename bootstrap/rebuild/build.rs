#![forbid(unsafe_code)]
include!("make.rs");
mod corpus;
fn main() {
    make(Some((
        previous::LINKED_SOURCE,
        previous::GENERATED_RUST,
        previous::LINK_TICKS,
    )));
    let observations = corpus::observe(previous::encode);
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("first.trc"), corpus::tape(&observations))
        .expect("retain first generation observations");
}
