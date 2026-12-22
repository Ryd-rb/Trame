use std::{collections::BTreeMap, path::Path};
use trame_refinement::{Closure, Result};
fn regular(path: &Path) -> Result<Vec<u8>> {
    let m = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    let mut link = m.file_type().is_symlink();
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        link |= m.file_attributes() & 0x400 != 0;
    }
    if !m.is_file() || link {
        return Err("bounded regular non-link input required".into());
    }
    use std::io::Read;
    const MAX: u64 = 4 * 1024 * 1024;
    if m.len() > MAX {
        return Err("unresolved: file size limit".into());
    }
    let mut raw = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX + 1).read_to_end(&mut raw))
        .map_err(|e| e.to_string())?;
    if raw.len() as u64 > MAX {
        return Err("unresolved: file size limit".into());
    }
    Ok(raw)
}
fn load(dir: &Path) -> Result<Closure> {
    let m = std::fs::symlink_metadata(dir).map_err(|e| e.to_string())?;
    let mut link = m.file_type().is_symlink();
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        link |= m.file_attributes() & 0x400 != 0;
    }
    if !m.is_dir() || link {
        return Err("regular non-link directory required".into());
    }
    let mut c = BTreeMap::new();
    let mut total = 0usize;
    for e in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let e = e.map_err(|e| e.to_string())?;
        let n = e.file_name().to_str().ok_or("non UTF-8 name")?.to_owned();
        if !trame_refinement::id(&n) {
            return Err("invalid closure name".into());
        }
        let bytes = regular(&e.path())?;
        total += bytes.len();
        if total > 64 * 1024 * 1024 || c.len() >= 256 {
            return Err("unresolved: closure resource limit".into());
        }
        c.insert(n, bytes);
    }
    Ok(c)
}
fn run() -> Result<trame_checker_data::Value> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let checked = match args.as_slice() {
        [mode, dir] if mode == "--bundle" => {
            trame_refinement::selection::check_bundle(&load(Path::new(dir))?)?
        }
        [mode, request, dir] if mode == "--request" => {
            trame_refinement::check_request(&regular(Path::new(request))?, &load(Path::new(dir))?)?
        }
        _ => return Err("usage: trame-refinement --bundle DIR | --request REQUEST DIR".into()),
    };
    Ok(
        trame_checker_data::value!({"format":"trame.refinement-check/1","status":"checked","inputs":checked.report.inputs,"image_sha256":checked.report.image_sha256,"request":checked.request_binding(),"stages":checked.stages,"bindings":checked.bindings(),"source_outcomes":checked.report.source_witnesses.len(),"target_outcomes":checked.report.symbolic_witnesses.len(),"binary_outcomes":checked.report.binary_witnesses.len(),"limitations":["development result; independently approved model and authenticated provenance required","no eligibility, admission, live-trial or physical measurement authority"]}),
    )
}
fn main() {
    match run() {
        Ok(v) => println!("{}", trame_checker_data::to_string(&v).unwrap()),
        Err(e) => {
            eprintln!(
                "{}",
                trame_checker_data::to_string(&trame_checker_data::value!({"format":"trame.refinement-check/1","status":if e.starts_with("unresolved:"){"unresolved"}else{"reject"},"diagnostics":[e]})).unwrap()
            );
            std::process::exit(4);
        }
    }
}
