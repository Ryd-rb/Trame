//! Shared local file adapter for the development producers. The caller
//! must control the parent and keep inputs immutable during a transaction.
//! No path or environment value is a service grant.
use crate::{Result, bundle, reject};
use std::fs;
use std::path::{Path, PathBuf};

fn bad() -> crate::Error {
    reject("path.unsafe", "expected an ordinary local path")
}
pub fn directory(path: &Path) -> Result<PathBuf> {
    bundle::check_dir(path)
}
fn parent(p: &Path) -> Result<&Path> {
    bundle::check_component(p.file_name().ok_or_else(bad)?)?;
    Ok(p.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new(".")))
}
pub fn read(path: &Path) -> Result<Vec<u8>> {
    directory(parent(path)?)?;
    bundle::bytes(path)
}
/// Check a fresh leaf and keep all output outside the named input trees.
/// Return the original spelling so the same path rules apply at commit.
pub fn destination<'a>(out: &'a Path, inputs: &[&Path]) -> Result<&'a Path> {
    let p = parent(out)?;
    let canonical = directory(p)?;
    for input in inputs {
        let d = directory(input)?;
        for ancestor in canonical.ancestors() {
            if ancestor == d
                || cfg!(windows)
                    && ancestor
                        .as_os_str()
                        .to_string_lossy()
                        .eq_ignore_ascii_case(&d.as_os_str().to_string_lossy())
            {
                return Err(reject(
                    "output.input",
                    "output would modify an input directory",
                ));
            }
        }
    }
    match fs::symlink_metadata(out) {
        Ok(_) => Err(reject("output.exists", "new destination required")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(p),
        Err(e) => Err(e.into()),
    }
}
/// Finish a caller-owned regular file or a fully verified directory.
/// Only a sibling, same-filesystem, no-replace rename is allowed. The
/// caller checks all nested contents and holds exclusive staging access.
pub fn publish(staged: &Path, out: &Path) -> Result<()> {
    let p = destination(out, &[])?;
    if directory(parent(staged)?)? != directory(p)? {
        return Err(bad());
    }
    let meta = fs::symlink_metadata(staged)?;
    if meta.is_dir() {
        directory(staged)?;
    } else if meta.is_file() {
        read(staged)?;
    } else {
        return Err(bad());
    }
    bundle::commit(staged, out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_paths_and_collision_do_not_touch_inputs() {
        let root = std::env::temp_dir().join(format!("rivo-front-output-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let original = root.join("a");
        let target = root.join("b");
        let late = root.join("c");
        fs::write(&original, b"old").unwrap();
        assert!(destination(&target, &[&root]).is_err());
        assert!(read(&root.join("../a")).is_err());
        assert!(destination(&root.join("AUX.trc"), &[]).is_err());
        assert!(destination(&root.join("a:file"), &[]).is_err());
        fs::hard_link(&original, &late).unwrap();
        assert!(read(&late).is_err());
        assert!(publish(&late, &target).is_err());
        fs::remove_file(&late).unwrap();
        publish(&original, &target).unwrap();
        fs::write(&late, b"new").unwrap();
        assert!(publish(&late, &target).is_err());
        assert_eq!(read(&target).unwrap(), b"old");
        assert_eq!(read(&late).unwrap(), b"new");
        fs::remove_file(late).unwrap();
        fs::remove_file(target).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
