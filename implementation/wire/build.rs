//! Generate a validator adapter for each top-level definition in the frozen schema.
fn main() {
    let path = "um1.schema.trc";
    println!("cargo:rerun-if-changed={path}");
    let bytes = std::fs::read(path).expect("frozen wire schema");
    let schema: trame_compact::Value = trame_compact::from_slice(&bytes).expect("compact schema");
    let mut generated = String::new();
    for entry in schema["oneOf"].as_array().expect("record union") {
        let name = entry["$ref"].as_str().unwrap().rsplit('/').next().unwrap();
        generated.push_str(&format!(
            "pub(crate) fn validate_{}(v: &trame_compact::Value) -> Result<(), Diagnostic> {{ crate::schema::validate(\"{}\", v) }}\n",
            name.to_lowercase(), name
        ));
    }
    std::fs::write(
        std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("adapters.rs"),
        generated,
    )
    .unwrap();
}
