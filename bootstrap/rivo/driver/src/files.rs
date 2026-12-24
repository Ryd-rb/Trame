//! Single-writer, local-development file transactions. A failed stage is
//! retained. Only an exact, known successful replay is retired here.
use super::{Result, absolute, digest, encoded, pending, reject};
use rivo_front::output;
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use trame_wire::compact::{Value, value};

pub fn write(path: &Path, data: &[u8]) -> Result<()> {
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    f.write_all(data)?;
    f.sync_all()?;
    Ok(())
}
pub fn put(path: &Path, v: Value) -> Result<()> {
    write(path, &encoded(v)?)
}

fn valid(name: &str) -> bool {
    name.len() <= 128
        && !matches!(name, "" | "." | "..")
        && !name.ends_with('.')
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'-'))
}
pub fn names(dir: &Path) -> Result<Vec<String>> {
    output::directory(dir)?;
    let mut names = vec![];
    for e in fs::read_dir(dir)? {
        let name = e?
            .file_name()
            .into_string()
            .map_err(|_| reject("driver.name", "non UTF-8 entry"))?;
        if !valid(&name) {
            return Err(reject("driver.name", "invalid directory entry"));
        }
        if names.len() >= 1024 {
            return Err(pending("driver.files", "entry limit"));
        }
        names.push(name);
    }
    names.sort();
    Ok(names)
}
pub fn exact(dir: &Path, entries: &[&str]) -> Result<()> {
    let mut e = entries.to_vec();
    e.sort();
    if names(dir)? != e {
        return Err(reject("driver.files", "missing or unrecognized file"));
    }
    Ok(())
}
pub type Tree = BTreeMap<String, Option<String>>;
pub fn tree(dir: &Path) -> Result<Tree> {
    fn walk(
        base: &Path,
        prefix: &str,
        level: usize,
        out: &mut Tree,
        total: &mut usize,
    ) -> Result<()> {
        if level > 5 {
            return Err(pending("driver.depth", "tree depth limit"));
        }
        for name in names(base)? {
            if out.len() >= 1024 {
                return Err(pending("driver.entries", "tree entry limit"));
            }
            let path = base.join(&name);
            let key = format!("{prefix}{name}");
            let entry = path.symlink_metadata()?;
            if entry.is_dir() {
                output::directory(&path)?;
                out.insert(key.clone(), None);
                walk(&path, &format!("{key}/"), level + 1, out, total)?;
            } else {
                let b = output::read(&path)?;
                *total += b.len();
                if *total > 64 << 20 {
                    return Err(pending("driver.tree", "tree exceeds 64 MiB"));
                }
                out.insert(key, Some(digest(&b)));
            }
        }
        Ok(())
    }
    let mut map = Tree::new();
    walk(dir, "", 0, &mut map, &mut 0)?;
    Ok(map)
}
pub fn unchanged(dir: &Path, expected: &Tree) -> Result<()> {
    if *expected != tree(dir)? {
        return Err(reject("driver.changed", "file set or contents changed"));
    }
    Ok(())
}
pub fn assets(tree: &Tree) -> Value {
    Value::Array(
        tree.iter()
            .map(|(name, hash)| value!([name, hash]))
            .collect(),
    )
}
pub struct Stage {
    root: PathBuf,
    destination: Option<PathBuf>,
}
impl Stage {
    pub fn new(out: &Path, inputs: &[&Path]) -> Result<Self> {
        let target = absolute(out)?;
        let parent = output::destination(&target, inputs)?;
        let root = Self::create(parent, &target)?;
        Ok(Self {
            root,
            destination: Some(target),
        })
    }
    pub fn replay(input: &Path) -> Result<Self> {
        output::directory(input)?;
        let subject = absolute(input)?;
        let parent = subject
            .parent()
            .ok_or_else(|| reject("driver.parent", "no peer directory"))?;
        let root = Self::create(parent, &subject)?;
        Ok(Self {
            root,
            destination: None,
        })
    }
    fn create(parent: &Path, guard: &Path) -> Result<PathBuf> {
        output::directory(parent)?;
        // A previous process can have the same PID. Its failed output
        // belongs to that attempt. Never open it or clear it for reuse.
        for slot in 0..64 {
            let name = format!(".rivo-stage-{}-{slot}", std::process::id());
            let p = parent.join(&name);
            if p == guard
                || (cfg!(windows)
                    && guard
                        .file_name()
                        .is_some_and(|s| s.eq_ignore_ascii_case(std::ffi::OsStr::new(&name))))
            {
                return Err(reject("driver.path", "reserved stage"));
            }
            match fs::create_dir(&p) {
                Ok(()) => return Ok(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        Err(pending("driver.stage", "no fresh stage slot"))
    }
    pub fn dir(&self) -> &Path {
        &self.root
    }
    pub fn commit(self, expected: &Tree) -> Result<()> {
        unchanged(&self.root, expected)?;
        if let Some(out) = self.destination {
            output::publish(&self.root, &out)?;
        } else {
            // Replay cleanup is authorized only after all fresh output
            // has matched the expected product and all names are checked.
            for (name, hash) in expected.iter().rev() {
                let p = self.root.join(name);
                if hash.is_some() {
                    fs::remove_file(p)?
                } else {
                    fs::remove_dir(p)?
                }
            }
            fs::remove_dir(self.root)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retained_stages_survive_pid_reuse() {
        let pid = std::process::id();
        let base = std::env::temp_dir().join(format!("rivo-peer-test-{pid}"));
        fs::create_dir(&base).unwrap();
        let path = |slot| base.join(format!(".rivo-stage-{pid}-{slot}"));
        assert!(Stage::new(&path(0), &[]).is_err());
        #[cfg(windows)]
        assert!(Stage::new(&base.join(format!(".RIVO-STAGE-{pid}-0")), &[]).is_err());
        fs::create_dir(path(0)).unwrap();
        let evidence = path(0).join("failure");
        write(&evidence, b"preserve").unwrap();
        let out = base.join("output");
        let s = Stage::new(&out, &[]).unwrap();
        assert_eq!(s.dir(), path(1));
        s.commit(&Tree::new()).unwrap();
        let s = Stage::replay(&out).unwrap();
        assert_eq!(s.dir(), path(1));
        s.commit(&Tree::new()).unwrap();
        for slot in 1..64 {
            fs::create_dir(path(slot)).unwrap();
        }
        assert!(Stage::replay(&out).is_err());
        assert_eq!(output::read(&evidence).unwrap(), b"preserve");
        fs::remove_file(evidence).unwrap();
        for slot in 0..64 {
            fs::remove_dir(path(slot)).unwrap();
        }
        fs::remove_dir(out).unwrap();
        fs::remove_dir(base).unwrap();
    }
    #[test]
    fn caller_and_failed_stages_survive_collisions_and_unknown_writes() {
        let t = std::env::temp_dir().join(format!("rivo-stage-test-{}", std::process::id()));
        fs::create_dir(&t).unwrap();
        let out = t.join("output");
        let s = Stage::new(&out, &[]).unwrap();
        let p = s.dir().to_owned();
        write(&p.join("receipt"), b"before").unwrap();
        let expected = tree(&p).unwrap();
        write(&p.join("unknown"), b"preserve").unwrap();
        assert!(s.commit(&expected).is_err());
        assert_eq!(output::read(&p.join("unknown")).unwrap(), b"preserve");
        assert!(!out.exists());
        fs::remove_file(p.join("unknown")).unwrap();
        fs::remove_file(p.join("receipt")).unwrap();
        fs::remove_dir(p).unwrap();
        let s = Stage::new(&out, &[]).unwrap();
        let p = s.dir().to_owned();
        write(&out, b"race").unwrap();
        assert!(s.commit(&Tree::new()).is_err());
        assert_eq!(output::read(&out).unwrap(), b"race");
        fs::remove_file(out).unwrap();
        fs::remove_dir(p).unwrap();
        fs::remove_dir(t).unwrap();
    }
}
