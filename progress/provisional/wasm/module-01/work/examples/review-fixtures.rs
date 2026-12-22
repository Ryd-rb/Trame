use std::fs;
fn main() {
    let c = trame_wasm::lower(include_bytes!(
        "../../../../../../design/examples/split/split.trame"
    ))
    .unwrap();
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    fs::create_dir_all(&out).unwrap();
    let fixture = serde_json::json!({"name":"split","source":String::from_utf8(c.source().into()).unwrap(),"target":String::from_utf8(c.target().into()).unwrap(),"binary":c.binary(),"map":String::from_utf8(c.map().into()).unwrap()});
    fs::write(
        out.join("split.json"),
        serde_json::to_vec_pretty(&fixture).unwrap(),
    )
    .unwrap();
}
