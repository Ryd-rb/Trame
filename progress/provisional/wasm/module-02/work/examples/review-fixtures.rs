use std::fs;
#[path = "../tests/support/mod.rs"]
mod support;
fn main() {
    let (c, reg, request) = support::private_fixture();
    request.bind(&c, &reg).unwrap();
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    for a in &reg {
        let name = &a.reference().name;
        let ext = if name == "binary" {
            "wasm"
        } else if ["source", "preopt", "postopt"].contains(&name.as_str()) {
            "trame"
        } else {
            "trc"
        };
        fs::write(out.join(format!("{name}.{ext}")), a.bytes()).unwrap();
    }
    fs::write(
        out.join("request.trc"),
        trame_wire::compact::to_vec(&request).unwrap(),
    )
    .unwrap();
    let fixture = trame_wire::compact::value!({"name":"split","source":String::from_utf8(c.source().into()).unwrap(),"target":String::from_utf8(c.target().into()).unwrap(),"binary":c.binary(),"map":String::from_utf8(c.map().into()).unwrap()});
    fs::write(
        out.join("split.trc"),
        trame_wire::compact::to_vec(&fixture).unwrap(),
    )
    .unwrap();
}
