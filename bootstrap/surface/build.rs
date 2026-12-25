//! Offline development compiler for a Trame surface application.
#![forbid(unsafe_code)]
use std::{
    collections::BTreeMap,
    env, fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};
mod link;
mod replay;
#[rustfmt::skip]
#[path = "../native/lower.rs"]
mod lower;

fn read(root: &Path, file: &str) -> Result<Vec<u8>, String> {
    let path = root.join(format!("{file}.trame"));
    let meta = fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !meta.is_file() || meta.len() > trame_compact::LIMIT as u64 {
        return Err(format!(
            "expected a bounded regular file at {}",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    fs::File::open(&path)
        .and_then(|f| {
            f.take(trame_compact::LIMIT as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|e| e.to_string())?;
    if bytes.len() > trame_compact::LIMIT {
        return Err(format!("{file}: source size"));
    }
    println!("cargo:rerun-if-changed={}", path.display());
    Ok(bytes)
}
fn validated(out: &Path, file: &str, bytes: &[u8]) {
    let binary = out.join(file);
    fs::write(&binary, bytes).expect("write module");
    let result = Command::new("spirv-val")
        .args(["--target-env", "vulkan1.2"])
        .arg(&binary)
        .output()
        .expect("Vulkan SDK spirv-val on PATH");
    assert!(
        result.status.success(),
        "{file}: SPIR-V validator: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read(&binary).expect("reread validated SPIR-V"),
        bytes,
        "unexpected shader binary change"
    );
}
fn device(root: &Path, id: &str) {
    assert!(
        !id.is_empty()
            && id.len() <= 64
            && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'),
        "invalid device root"
    );
    assert!(
        env::var_os("CARGO_FEATURE_REFERENCE").is_none(),
        "run CPU reference verification separately"
    );
    println!("cargo:rustc-cfg=trame_device");
    let app = link::device::link(id, |n| read(root, n))
        .unwrap_or_else(|e| panic!("Trame compute plan: {e}"));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    validated(&out, "program.spv", &app.graphics.bytes());
    trame_gpu::audit::check_module(
        &app.graphics.words,
        &app.graphics.bindings,
        &app.graphics.entries,
    )
    .expect("graphics storage bounds and interfaces");
    trame_gpu::audit::translation(&app.source, &app.graphics.words).expect("graphics translation");
    for (i, (name, module)) in app.modules.iter().enumerate() {
        println!("Validating compute entry {name}");
        validated(&out, &format!("compute-{i}.spv"), &module.bytes());
    }
    fs::write(out.join("plan.rs"), app.plan).unwrap();
}
fn main() {
    println!("cargo:rustc-check-cfg=cfg(trame_device)");
    println!("cargo:rerun-if-env-changed=TRAME_DEVICE");
    println!("cargo:rustc-check-cfg=cfg(trame_feedback)");
    println!("cargo:rerun-if-env-changed=TRAME_FEEDBACK");
    println!("cargo:rustc-check-cfg=cfg(trame_installed_frontend)");
    println!("cargo:rustc-check-cfg=cfg(trame_surface_sample)");
    if env::var_os("TRAME_APP").is_none() {
        println!("cargo:rustc-cfg=trame_surface_sample");
    }
    println!("cargo:rerun-if-env-changed=TRAME_APP");
    println!("cargo:rerun-if-env-changed=TRAME_SOURCE_ID");
    for path in [
        "build.rs",
        "replay.rs",
        "link.rs",
        "link",
        "../native/lower.rs",
        "../native/lower",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let root = env::var_os("TRAME_APP")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("sample"));
    let root = root.canonicalize().expect("Trame application directory");
    assert!(
        !root.to_string_lossy().contains(['\n', '\r']),
        "invalid source path"
    );
    if let Some(id) = env::var_os("TRAME_DEVICE") {
        if env::var_os("TRAME_FEEDBACK").is_some() {
            println!("cargo:rustc-cfg=trame_feedback");
        }
        device(&root, id.to_str().expect("device root name"));
        return;
    }
    let mut files = BTreeMap::new();
    let mut app = link::link(|n| {
        let bytes = read(&root, n)?;
        files.insert(n.to_string(), bytes.clone());
        Ok(bytes)
    })
    .unwrap_or_else(|e| panic!("Trame application: {e}"));
    // A project may supply additional checked workload obligations. Its
    // human-readable instructions are data. Never run commands from them.
    let recipe = root.join("README.trame");
    let project = match fs::symlink_metadata(&recipe) {
        Ok(_) => Some(read(&root, "README").expect("Trame build program")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => panic!("Trame build program: {e}"),
    };
    let runs = link::project::read(project.as_deref(), &files)
        .unwrap_or_else(|e| panic!("Trame build program: {e}"));
    if let Some(bytes) = project {
        files.insert("README".into(), bytes);
    }
    app.plan.push_str(&format!(
        "pub const TRIALS:&[(i32,i32,u32,i64)]=&{runs:?};\n"
    ));
    let (kernel, mut native) =
        trame_kernel::compile(&app.source).unwrap_or_else(|e| panic!("Trame kernel: {e}"));
    if env::var_os("CARGO_FEATURE_REFERENCE").is_some() {
        lower::module(&mut native, "program", &kernel.module, &kernel.contracts);
        replay::shadow(&mut app.plan, &kernel.module);
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if env::var_os("TRAME_APP").is_none() {
        let (_, scalar) = trame_kernel::compile(include_bytes!("../kernel/tests/scalar.trame"))
            .expect("scalar test kernel");
        fs::write(out.join("scalar-test.rs"), scalar).unwrap();
    }
    let claims = trame_finite::verify(kernel.source.as_bytes(), &kernel.contracts, &app.proofs)
        .unwrap_or_else(|e| panic!("Trame predicate check: {e}"));
    let source = trame_finite::source::Source::read(&files)
        .unwrap_or_else(|e| panic!("Trame source reader: {e}"));
    let cpu = source
        .check_expansion(kernel.source.as_bytes())
        .unwrap_or_else(|e| panic!("Trame CPU expansion: {e}"));
    let proofs = source
        .prove(&claims)
        .unwrap_or_else(|e| panic!("Trame source predicate check: {e}"));
    let log = format!(
        "{}Source replay cases={} work units={}\nCPU expansion {cpu:?}\n",
        claims, claims.cases, proofs.steps
    );
    fs::write(out.join("claims.txt"), log).unwrap();
    let mut sites = String::new();
    for (name, mask) in source.sites().iter().zip(&proofs.outcomes) {
        sites.push_str(&format!("{mask} {name}\n"));
    }
    fs::write(out.join("source-sites.txt"), sites).unwrap();
    if env::var_os("CARGO_FEATURE_REFERENCE").is_some() {
        // Embed the bytes we read, with no second filesystem lookup.
        // Only the test target ever includes these private copies.
        let mut table = String::from("[\n");
        for (i, (name, bytes)) in files.iter().enumerate() {
            let file = format!("/unit-{i}.trame");
            fs::write(out.join(&file[1..]), bytes).unwrap();
            table.push_str(&format!("({name:?}.to_owned(),include_bytes!(concat!(env!(\"OUT_DIR\"),{file:?})).to_vec()),\n"));
        }
        table.push(']');
        fs::write(out.join("units.rs"), table).unwrap();
    }
    replay::emit(&mut app.plan, &claims);
    let binary = out.join("program.spv");
    fs::write(&binary, app.gpu.bytes()).unwrap();
    let result = Command::new("spirv-val")
        .args(["--target-env", "vulkan1.2"])
        .arg(&binary)
        .output()
        .expect("Vulkan SDK spirv-val on PATH");
    assert!(
        result.status.success(),
        "SPIR-V validator: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let checked = fs::read(&binary).expect("reread validated SPIR-V");
    assert_eq!(checked, app.gpu.bytes(), "unexpected shader binary change");
    let report =
        trame_gpu::audit::check_module(&app.gpu.words, &app.gpu.bindings, &app.gpu.entries)
            .expect("shader storage bounds and interfaces");
    let shader = files.get(&app.gpu.name).expect("linked graphics source");
    let correspondence =
        trame_gpu::audit::translation(shader, &app.gpu.words).expect("shader translation");
    fs::write(
        out.join("storage.txt"),
        format!("{report:?}\nShader translation {correspondence:?}\n"),
    )
    .unwrap();
    fs::write(out.join("program.ums.trame"), kernel.source).unwrap();
    fs::write(out.join("installed.rs"), native).unwrap();
    fs::write(out.join("plan.rs"), app.plan).unwrap();
}
