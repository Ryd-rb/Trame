use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};
use trame_process::Installed;
use trame_wire::Artifact;
pub fn installed(
    name: &str,
    component: &str,
    port: &str,
    exe: &OnceLock<(PathBuf, String)>,
) -> Installed {
    let (path, pin) = exe.get_or_init(|| {
        let here = std::env::current_exe().unwrap();
        let target = here
            .ancestors()
            .nth(3)
            .unwrap()
            .join(format!("{name}-target"));
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join(component)
            .join("Cargo.toml");
        assert!(
            std::process::Command::new(env!("CARGO"))
                .args([
                    "build",
                    "--offline",
                    "--locked",
                    "--quiet",
                    "--manifest-path"
                ])
                .arg(manifest)
                .arg("--target-dir")
                .arg(&target)
                .status()
                .unwrap()
                .success()
        );
        let path = target
            .join("debug")
            .join(format!("trame-{name}{}", std::env::consts::EXE_SUFFIX));
        let pin = Artifact::from_bytes(port, &std::fs::read(&path).unwrap()).unwrap();
        (path, pin.sha256)
    });
    Installed::open(path, pin).unwrap()
}
pub fn inventory() -> Installed {
    static EXE: OnceLock<(PathBuf, String)> = OnceLock::new();
    installed("inventory", "inventory", "checker", &EXE)
}
