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

#[test]
fn link_and_check_the_last_cpu_import_and_refuse_overflow() {
    for count in [64, 65] {
        let mut files = files();
        let mut imports = format!("kernels :{count} clock");
        for i in 1..count {
            let code = format!(
                "!k2 (name unit{i} entry read{i} const () decls :\n  fn read{i} i x ::\n    return add x {i}\n)"
            );
            imports.push_str(&format!(" unit{i}"));
            files.insert(format!("unit{i}"), code.into_bytes());
        }
        let main = String::from_utf8(files["main"].clone()).unwrap();
        files.insert(
            "main".into(),
            main.replace("kernels :1 clock", &imports).into_bytes(),
        );
        let linked = link::link(|name| Ok(files[name].clone()));
        let checked = trame_finite::source::Source::read(&files);
        if count == 64 {
            let (expanded, _) = trame_kernel::compile(&linked.unwrap().source).unwrap();
            assert_eq!(expanded.module.entry, "read63");
            checked
                .unwrap()
                .check_expansion(expanded.source.as_bytes())
                .unwrap();
        } else {
            assert_eq!(linked.err().unwrap(), "duplicate or excess import");
            assert_eq!(checked.err().unwrap(), "duplicate or excess kernel");
        }
    }
}

#[test]
fn draw_budget_counts_passes_even_when_they_share_both_stages() {
    let overlay = "  draw triangle face display 3 1 blend always\n";
    for count in [16, 17, 32, 33] {
        let mut files = files();
        let main = String::from_utf8(files["main"].clone()).unwrap();
        let end = format!("{}  present", overlay.repeat(count - 1));
        files.insert("main".into(), main.replace("  present", &end).into_bytes());
        let linked = link::link(|name| Ok(files[name].clone()));
        let checked = trame_finite::source::Source::read(&files);
        if count <= 32 {
            let app = linked.unwrap();
            assert_eq!(app.gpu.entries.len(), 2);
            assert_eq!(app.plan.matches("Pass{vs:").count(), count);
            checked.unwrap();
        } else {
            assert_eq!(linked.err().unwrap(), "at most 32 draw passes per frame");
            assert_eq!(checked.err().unwrap(), "too many draw commands");
        }
    }
}

#[test]
fn last_display_overlay_still_requires_a_valid_blend_and_instance_range() {
    let overlay = "  draw triangle face display 3 1 blend always\n";
    for (last, valid) in [
        (":3 time 3 8 blend always", true),
        (":3 time 4 8 blend always", false),
        ("1 opaque always", false),
        ("1 blend :2 time 0", false),
    ] {
        let mut files = files();
        let main = String::from_utf8(files["main"].clone()).unwrap();
        let end = format!(
            "{}  draw triangle face display 3 {last}\n  present",
            overlay.repeat(30)
        );
        files.insert("main".into(), main.replace("  present", &end).into_bytes());
        assert_eq!(
            link::link(|n| Ok(files[n].clone())).is_ok(),
            valid,
            "{last}"
        );
    }
}

#[test]
fn larger_notes_keep_the_limits_on_other_guide_sections() {
    let files = files();
    for (field, limit) in [("notes", 128), ("play", 64)] {
        for count in [limit, limit + 1] {
            let mut project = String::new();
            for line in include_str!("../sample/README.trame").lines() {
                if line.starts_with(field) {
                    project.push_str(&format!("{field} :{count}{}", " 'text'".repeat(count)));
                } else {
                    project.push_str(line);
                }
                project.push('\n');
            }
            assert_eq!(
                link::project::read(Some(project.as_bytes()), &files).is_ok(),
                count <= limit
            );
        }
    }
}
