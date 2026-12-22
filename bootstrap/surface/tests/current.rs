#[path = "../link.rs"]
mod link;
use std::collections::BTreeMap;

fn files() -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([
        (
            "main".into(),
            include_bytes!("../sample/main.trame").to_vec(),
        ),
        (
            "clock".into(),
            include_bytes!("../sample/clock.trame").to_vec(),
        ),
        (
            "dial".into(),
            include_bytes!("../sample/dial.trame").to_vec(),
        ),
    ])
}

#[test]
fn current_app_and_build_program_pass_the_real_link_and_source_readers() {
    let files = files();
    let app = link::link(|name| Ok(files[name].clone())).unwrap();
    assert_eq!(app.gpu.entries.len(), 2);
    assert!(!app.plan.is_empty());
    assert!(app.proofs.is_array());
    trame_kernel::compile(&app.source).unwrap();
    trame_finite::source::Source::read(&files).unwrap();
    link::project::read(Some(include_bytes!("../sample/README.trame")), &files).unwrap();
}

#[test]
fn every_public_project_reader_refuses_legacy_authored_source() {
    let good = files();
    for (name, old) in [
        ("main", include_bytes!("fixtures/main.txt").as_slice()),
        ("clock", include_bytes!("fixtures/clock.txt").as_slice()),
        ("dial", include_bytes!("fixtures/dial.txt").as_slice()),
    ] {
        let mut bad = good.clone();
        bad.insert(name.into(), old.to_vec());
        let error = link::link(|name| Ok(bad[name].clone())).err().unwrap();
        assert!(error.contains("revision 2"), "{error}");
        if name != "dial" {
            assert!(trame_finite::source::Source::read(&bad).is_err());
        }
    }
    assert!(link::project::read(Some(include_bytes!("fixtures/project.txt")), &good).is_err());
}

#[test]
fn imported_widths_are_checked_against_real_linked_definitions_even_when_unused() {
    for (width, arguments, valid) in [(2, "x 1", false), (3, "x 1 1", true)] {
        let mut files = files();
        let main = String::from_utf8(files["main"].clone()).unwrap();
        let changed = main.replace("kernels :1 clock", "kernels :2 clock probe");
        assert_ne!(main, changed);
        files.insert("main".into(), changed.into_bytes());
        files.insert("probe".into(), format!(
            "!k2 uses scale:{width}\n(name probe entry unused const () decls :\n  fn unused i x ::\n    return scale {arguments}\n)"
        ).into_bytes());
        let app = link::link(|name| Ok(files[name].clone())).unwrap();
        let result = trame_kernel::compile(&app.source);
        assert_eq!(result.is_ok(), valid);
        if let Ok((expanded, _)) = result {
            trame_finite::source::Source::read(&files)
                .unwrap()
                .check_expansion(expanded.source.as_bytes())
                .unwrap();
        }
    }
}
