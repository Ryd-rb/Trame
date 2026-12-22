use crate::{arguments as arg, database as db, database_test_support::*, scope::*, *};
use rusqlite::Connection;

fn profile() -> arg::Profile {
    arg::Profile {
        default_format: Some(arg::Format::Compact),
        default_input: Some(1024),
        revisions: revisions(),
    }
}
fn argv(args: &[&[u8]]) -> arg::Inputs {
    arg::Inputs {
        argv: args.iter().map(|s| s.to_vec()).collect(),
        ..Default::default()
    }
}

#[test]
fn materializes_complete_ordered_duplicates_and_boundaries() {
    let (_dir, path, p) = fixture(&[0, 1024, 1024, 2048, 65535]);
    let c = db::capture(&path, &p).unwrap();
    assert_eq!(
        c.rows()
            .iter()
            .map(|r| (r.key, r.value))
            .collect::<Vec<_>>(),
        [(0, 0), (1, 1024), (2, 1024), (3, 2048), (4, 65535)]
    );
    assert_eq!(c.check_current(&path, &p), Ok(()));
}

#[test]
fn same_path_change_invalidates_and_consumption_stays_pinned() {
    let (_dir, path, p) = fixture(&[0, 1024, 1024, 2048]);
    let c = db::capture(&path, &p).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute("INSERT INTO inputs VALUES(9,2049)", [])
        .unwrap();
    assert_eq!(c.check_current(&path, &p), Err(Failure::Stale));
    assert_eq!(c.rows().len(), 4);
    assert!(
        db::capture(&path, &p)
            .unwrap()
            .rows()
            .iter()
            .any(|r| r.value == 2049)
    );
}

#[test]
fn replacement_at_same_path_with_changed_values_is_stale() {
    let (_dir, path, p) = fixture(&[1]);
    let c = db::capture(&path, &p).unwrap();
    // Replace database contents, preserving path and row count.
    Connection::open(&path)
        .unwrap()
        .execute("UPDATE inputs SET value=2", [])
        .unwrap();
    assert_eq!(c.check_current(&path, &p), Err(Failure::Stale));
}

#[test]
fn row_order_is_key_order_not_insertion_order() {
    let (_dir, path, p) = fixture(&[]);
    Connection::open(&path)
        .unwrap()
        .execute_batch("INSERT INTO inputs VALUES(30,1024),(10,0),(20,1024)")
        .unwrap();
    let c = db::capture(&path, &p).unwrap();
    assert_eq!(
        c.rows().iter().map(|r| r.key).collect::<Vec<_>>(),
        [10, 20, 30]
    );
}

#[test]
fn empty_and_unverified_captures_preserve_all_obligations() {
    let (_dir, path, mut p) = fixture(&[]);
    assert_eq!(db::capture(&path, &p).unwrap_err(), Failure::Empty);
    p.completeness = db::Completeness::UnverifiedSubset;
    assert_eq!(db::capture(&path, &p).unwrap_err(), Failure::Incomplete);
    let r = report(Err(Failure::Incomplete));
    assert_eq!(r.status, "unresolved");
    assert!(r.original_obligations_retained);
    assert!(!r.publication_authorized);
}

#[test]
fn query_failure_never_issues_negative_proof() {
    let (_dir, path, mut p) = fixture(&[1]);
    p.table = "missing".into();
    assert_eq!(db::capture(&path, &p).unwrap_err(), Failure::Query);
    assert!(report(Err(Failure::Query)).original_obligations_retained);
}

#[test]
fn null_text_real_blob_and_out_of_range_invalidate_whole_capture() {
    for (sql, expected) in [
        ("NULL", Failure::Null),
        ("'1024'", Failure::LossyConversion),
        ("1024.0", Failure::LossyConversion),
        ("X'0004'", Failure::LossyConversion),
        ("-1", Failure::LossyConversion),
        ("65536", Failure::LossyConversion),
    ] {
        let (_dir, path, p) = fixture(&[0]);
        Connection::open(&path)
            .unwrap()
            .execute_batch(&format!("INSERT INTO inputs VALUES(1,{sql})"))
            .unwrap();
        assert_eq!(db::capture(&path, &p).unwrap_err(), expected);
    }
}

#[test]
fn refuses_views_virtual_tables_generated_columns_and_query_injection() {
    let (_dir, path, mut p) = fixture(&[1]);
    let c = Connection::open(&path).unwrap();
    c.execute_batch("CREATE VIEW v AS SELECT * FROM inputs; CREATE TABLE generated(id INTEGER PRIMARY KEY, value AS (id+1)); CREATE TABLE wr(id INTEGER PRIMARY KEY, value) WITHOUT ROWID; CREATE VIRTUAL TABLE virt USING fts5(value);").unwrap();
    for name in ["v", "generated", "wr", "virt", "inputs; DROP TABLE inputs"] {
        p.table = name.into();
        assert_eq!(db::capture(&path, &p).unwrap_err(), Failure::Unsupported);
    }
}

#[test]
fn primary_key_must_be_single_nonnullable_integer() {
    let (_dir, path, mut p) = fixture(&[1]);
    Connection::open(&path).unwrap().execute_batch("CREATE TABLE bad(id TEXT PRIMARY KEY, value); INSERT INTO bad VALUES('x',1); CREATE TABLE pair(id INTEGER, value, PRIMARY KEY(id,value));").unwrap();
    for name in ["bad", "pair"] {
        p.table = name.into();
        assert_eq!(db::capture(&path, &p).unwrap_err(), Failure::Unsupported);
    }
}

#[test]
fn schema_visibility_and_every_revision_invalidate() {
    let (_dir, path, p) = fixture(&[1]);
    let c = db::capture(&path, &p).unwrap();
    for i in 0..12 {
        let mut next = p.clone();
        match i {
            0 => next.visibility.tenant.push('x'),
            1 => next.visibility.access_policy.push('x'),
            2 => next.visibility.session_context.push('x'),
            3 => next.visibility.schema_revision.push('x'),
            4 => next.visibility.source_identity.push('x'),
            5 => next.revisions.contract.bytes += 1,
            6 => next.revisions.program.bytes += 1,
            7 => next.revisions.model.bytes += 1,
            8 => next.revisions.parser.bytes += 1,
            9 => next.revisions.launcher.bytes += 1,
            10 => next.revisions.policy.bytes += 1,
            _ => next.revisions.lowering.bytes += 1,
        }
        assert_eq!(c.check_current(&path, &next), Err(Failure::Stale));
    }
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE unrelated(a)")
        .unwrap();
    assert_eq!(c.check_current(&path, &p), Err(Failure::Stale));
}

#[test]
fn projection_and_path_are_bound() {
    let (_a, path, p) = fixture(&[1]);
    let (_b, other, _) = fixture(&[1]);
    let c = db::capture(&path, &p).unwrap();
    assert_eq!(c.check_current(&other, &p), Err(Failure::Stale));
    let mut changed = p.clone();
    changed.max_rows += 1;
    assert_eq!(c.check_current(&path, &changed), Err(Failure::Stale));
}

#[test]
fn limits_and_missing_authorization_fail_closed() {
    let (_dir, path, mut p) = fixture(&[1, 2]);
    p.max_rows = 1;
    assert_eq!(db::capture(&path, &p).unwrap_err(), Failure::Limit);
    p.max_rows = 0;
    assert_eq!(db::capture(&path, &p).unwrap_err(), Failure::Limit);
    p.max_rows = 100;
    p.visibility.access_policy.clear();
    assert_eq!(db::capture(&path, &p).unwrap_err(), Failure::Unauthorized);
}

#[test]
fn readonly_capture_preserves_database_and_missing_path_is_not_created() {
    let (dir, path, p) = fixture(&[1]);
    let before = std::fs::read(&path).unwrap();
    db::capture(&path, &p).unwrap();
    assert_eq!(before, std::fs::read(&path).unwrap());
    let missing = dir.path().join("absent.sqlite");
    assert_eq!(db::capture(&missing, &p).unwrap_err(), Failure::Storage);
    assert!(!missing.exists());
}

#[test]
fn explicit_precedence_includes_cli_csv_override() {
    let mut i = argv(&[b"--format=csv", b"--input", b"2049"]);
    i.config = vec![
        (b"format".to_vec(), b"csv".to_vec()),
        (b"input".to_vec(), b"1".to_vec()),
    ];
    i.environment = vec![
        (b"TRAME_FORMAT".to_vec(), b"compact".to_vec()),
        (b"TRAME_INPUT".to_vec(), b"2".to_vec()),
    ];
    let c = arg::capture(&i, &profile()).unwrap();
    match c.route(arg::Format::Compact) {
        arg::Route::GeneralFallback(r) => {
            assert_eq!(r.format(), arg::Format::Csv);
            assert_eq!(r.input(), 2049)
        }
        _ => panic!("CSV override must retain fallback"),
    }
    i.argv.clear();
    let c = arg::capture(&i, &profile()).unwrap();
    match c.route(arg::Format::Compact) {
        arg::Route::Specialized(r) => assert_eq!(r.input(), 2),
        _ => panic!("environment wins config"),
    }
}

#[test]
fn aliases_and_repeated_flags_last_wins_preserve_original_bytes() {
    let i = argv(&[
        b"-f",
        b"csv",
        b"--format=compact",
        b"--input=0",
        b"-k",
        b"65535",
    ]);
    let c = arg::capture(&i, &profile()).unwrap();
    assert_eq!(c.original().argv, i.argv);
    match c.normalized() {
        arg::Invocation::Run(r) => {
            assert_eq!(r.format(), arg::Format::Compact);
            assert_eq!(r.input(), 65535)
        }
        _ => panic!(),
    }
}

#[test]
fn optional_defaults_allow_missing_values_only_when_supplied() {
    let mut p = profile();
    p.default_format = None;
    p.default_input = None;
    assert_eq!(
        arg::capture(&arg::Inputs::default(), &p).unwrap_err(),
        Failure::MissingArgument
    );
    let c = arg::capture(&argv(&[b"--format=compact", b"--input=0"]), &p).unwrap();
    assert!(matches!(c.normalized(), arg::Invocation::Run(_)));
    assert!(matches!(
        arg::capture(&argv(&[b"--help"]), &p).unwrap().normalized(),
        arg::Invocation::Help
    ));
}

#[test]
fn parsing_failures_are_distinct_from_normal_invocations() {
    for value in [
        b"".as_slice(),
        b"01",
        b"65536",
        b"-1",
        b"1.0",
        b" 1",
        b"1 ",
        b"1e2",
        b"\xff",
    ] {
        assert_eq!(
            arg::capture(&argv(&[b"--input", value]), &profile()).unwrap_err(),
            Failure::Argument
        );
    }
    for args in [
        vec![b"--unknown".as_slice()],
        vec![b"1".as_slice()],
        vec![b"--format=xml".as_slice()],
    ] {
        assert_eq!(
            arg::capture(&argv(&args), &profile()).unwrap_err(),
            Failure::Argument
        );
    }
    assert_eq!(
        arg::capture(&argv(&[b"--input"]), &profile()).unwrap_err(),
        Failure::MissingArgument
    );
}

#[test]
fn help_short_circuit_is_an_explicit_pinned_parser_rule() {
    let c = arg::capture(&argv(&[b"-h", b"--unknown"]), &profile()).unwrap();
    assert!(matches!(c.route(arg::Format::Compact), arg::Route::Help));
    assert_eq!(
        arg::capture(&argv(&[b"--unknown", b"-h"]), &profile()).unwrap_err(),
        Failure::Argument
    );
}

#[test]
fn malformed_overridden_configuration_is_still_an_error() {
    let mut i = argv(&[b"--format=compact"]);
    i.config = vec![(b"format".to_vec(), b"xml".to_vec())];
    assert_eq!(arg::capture(&i, &profile()).unwrap_err(), Failure::Argument);
    i.config.clear();
    i.environment = vec![(b"OTHER".to_vec(), b"x".to_vec())];
    assert_eq!(arg::capture(&i, &profile()).unwrap_err(), Failure::Argument);
}

#[test]
fn argument_identity_changes_even_if_effective_values_do_not() {
    let p = profile();
    let i = arg::Inputs::default();
    let c = arg::capture(&i, &p).unwrap();
    assert_eq!(c.check_current(&i, &p), Ok(()));
    assert_eq!(
        c.check_current(&argv(&[b"--format=compact"]), &p),
        Err(Failure::Stale)
    );
    let mut next = p.clone();
    next.revisions.launcher.bytes += 1;
    assert_eq!(c.check_current(&i, &next), Err(Failure::Stale));
    next = p;
    next.revisions.parser.bytes += 1;
    assert_eq!(c.check_current(&i, &next), Err(Failure::InvalidBinding));
}

fn scope() -> Scope {
    Scope {
        format: "um.scope/1".into(),
        run: "synthetic-run".into(),
        contract: artifact(),
        program: artifact(),
        model: artifact(),
        mode: Mode::Observe,
        entry: "main".into(),
        bindings: vec![Binding {
            parameter: "k".into(),
            source: Source::Argv {
                parser: arg::parser_artifact(),
                capture: artifact(),
                normalization: artifact(),
            },
        }],
        composition: artifact(),
        disclosure_policy: artifact(),
        enforcement: None,
    }
}

#[test]
fn scope_modes_require_enforcement_but_never_authorize_release() {
    let mut s = scope();
    s.validate().unwrap();
    s.enforcement = Some(artifact());
    assert_eq!(s.validate(), Err(Failure::InvalidScope));
    for mode in [Mode::Batch, Mode::Guarded] {
        s.mode = mode;
        s.validate().unwrap();
        s.enforcement = None;
        assert_eq!(s.validate(), Err(Failure::InvalidScope));
        s.enforcement = Some(artifact());
    }
    assert!(!report(Ok(())).publication_authorized);
}

#[test]
fn scope_roundtrip_closed_fields_duplicates_and_revisions() {
    let s = scope();
    let bytes = trame_wire::compact::to_vec(&s).unwrap();
    Scope::parse(&bytes)
        .unwrap()
        .check_base(&revisions())
        .unwrap();
    let mut value = trame_wire::compact::to_value(&s).unwrap();
    value["unknown"] = trame_wire::compact::Value::Bool(true);
    assert!(Scope::parse(&trame_wire::compact::to_vec(&value).unwrap()).is_err());
    let mut next = revisions();
    next.contract.bytes += 1;
    assert_eq!(s.check_base(&next), Err(Failure::Stale));
    let text = String::from_utf8(bytes).unwrap();
    let duplicate = text.replacen("(", "(format um.scope/1 ", 1);
    assert!(Scope::parse(duplicate.as_bytes()).is_err());
    let mut s = s;
    s.bindings.push(s.bindings[0].clone());
    assert_eq!(s.validate(), Err(Failure::InvalidScope));
}

#[test]
fn invalid_artifacts_and_unbound_scope_are_rejected() {
    for digest in ["A".repeat(64), "1".repeat(63), "g".repeat(64)] {
        let mut a = artifact();
        a.sha256 = digest;
        assert_eq!(a.validate(), Err(Failure::InvalidBinding));
    }
    let mut s = scope();
    s.run = "../escape".into();
    assert_eq!(s.validate(), Err(Failure::InvalidScope));
    s = scope();
    s.format = "um.request/1".into();
    assert_eq!(s.validate(), Err(Failure::InvalidScope));
}

#[test]
fn scope_requires_explicit_null_and_nested_sources_are_closed() {
    let mut value = trame_wire::compact::to_value(scope()).unwrap();
    value.as_object_mut().unwrap().remove("enforcement");
    assert!(Scope::parse(&trame_wire::compact::to_vec(&value).unwrap()).is_err());
    value = trame_wire::compact::to_value(scope()).unwrap();
    value["bindings"][0]["source"]["extra"] = trame_wire::compact::Value::Bool(true);
    assert!(Scope::parse(&trame_wire::compact::to_vec(&value).unwrap()).is_err());
    value = trame_wire::compact::to_value(scope()).unwrap();
    let text = trame_wire::compact::to_string(&value).unwrap().replacen(
        "type argv",
        "type argv type argv",
        1,
    );
    assert!(Scope::parse(text.as_bytes()).is_err());
}

#[test]
fn private_snapshot_record_retains_schema_query_types_and_actual_rows() {
    let (_dir, path, p) = fixture(&[0, 1024, 1024, 2048]);
    let capture = db::capture(&path, &p).unwrap();
    let r = capture.private_record();
    assert_eq!(
        r.query,
        "SELECT \"id\",\"value\" FROM main.\"inputs\" ORDER BY \"id\" ASC"
    );
    assert!(r.parameters.is_empty());
    assert!(r.schema.iter().any(|e| e.1 == "inputs"));
    assert!(!r.sqlite_source_id.is_empty());
    assert_eq!(
        r.conversion,
        "INTEGER->u16-exact/nonnullable/key-ascending-binary"
    );
    assert!(std::ptr::eq(r.rows, capture.rows()));
    assert_eq!(format!("{r:?}"), "PrivateRecord(<private>)");
}

#[test]
fn currentness_check_does_not_authorize_later_database_reread() {
    let (_dir, path, p) = fixture(&[1]);
    let c = db::capture(&path, &p).unwrap();
    c.check_current(&path, &p).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute("UPDATE inputs SET value=2049", [])
        .unwrap();
    assert_eq!(c.rows()[0].value, 1);
    assert_eq!(c.check_current(&path, &p), Err(Failure::Stale));
}

#[test]
fn changing_caller_inputs_cannot_change_existing_route_or_consumed_argument() {
    let mut i = argv(&[b"--format=compact", b"--input=0"]);
    let p = profile();
    let c = arg::capture(&i, &p).unwrap();
    i.argv = vec![b"--format=csv".to_vec(), b"--input=2049".to_vec()];
    match c.route(arg::Format::Compact) {
        arg::Route::Specialized(r) => assert_eq!(r.input(), 0),
        _ => panic!(),
    }
    assert_eq!(c.check_current(&i, &p), Err(Failure::Stale));
    let fresh = arg::capture(&i, &p).unwrap();
    match fresh.route(arg::Format::Compact) {
        arg::Route::GeneralFallback(r) => assert_eq!(r.input(), 2049),
        _ => panic!(),
    }
}

#[test]
fn private_debug_and_public_diagnostics_do_not_expose_values_paths_or_hashes() {
    let (_dir, path, p) = fixture(&[43123]);
    let c = db::capture(&path, &p).unwrap();
    assert_eq!(format!("{c:?}"), "Capture(<private>)");
    assert_eq!(format!("{p:?}"), "Projection(<private>)");
    let a = arg::capture(&argv(&[b"--input=43123"]), &profile()).unwrap();
    for debug in [
        format!("{a:?}"),
        format!("{:?}", a.original()),
        format!("{:?}", a.normalized()),
        format!("{:?}", a.profile()),
    ] {
        assert!(!debug.contains("43123"));
        assert!(!debug.contains(&artifact().sha256));
    }
    assert_eq!(
        format!("{:?}", report(Err(Failure::Query))),
        "PublicReport { status: \"unresolved\", reason: Some(Query), original_obligations_retained: true, publication_authorized: false }"
    );
}

#[test]
fn exact_scope_bytes_are_retained_without_canonicalizing_identity() {
    let canonical = trame_wire::compact::to_vec(&scope()).unwrap();
    let alternate = String::from_utf8(canonical.clone()).unwrap().replacen(
        "format um.scope/1",
        "'format' 'um.scope/1'",
        1,
    ) + "\r\n";
    let a = Scope::parse(&canonical).unwrap();
    let b = Scope::parse(alternate.as_bytes()).unwrap();
    assert_eq!(b.raw_bytes(), alternate.as_bytes());
    assert_eq!(a.scope().run, b.scope().run);
    assert_ne!(a.artifact("scope").unwrap(), b.artifact("scope").unwrap());
    assert_eq!(
        b.artifact("scope").unwrap(),
        Artifact::from_bytes("scope", alternate.as_bytes()).unwrap()
    );
}

#[test]
fn compact_scope_rejects_non_maps_at_every_record_position() {
    use trame_wire::compact::{self, Value};
    let original = compact::to_value(scope()).unwrap();
    let tuple = Value::Array(vec!["fixture".into(), 0u64.into(), "0".repeat(64).into()]);
    for key in [
        "contract",
        "program",
        "model",
        "composition",
        "disclosurePolicy",
        "enforcement",
    ] {
        let mut v = original.clone();
        v[key] = tuple.clone();
        assert!(Scope::parse(&compact::to_vec(&v).unwrap()).is_err());
    }
    let mut v = original.clone();
    v["bindings"][0] = Value::Array(vec!["k".into(), v["bindings"][0]["source"].clone()]);
    assert!(Scope::parse(&compact::to_vec(&v).unwrap()).is_err());
    for key in ["parser", "capture", "normalization"] {
        let mut v = original.clone();
        v["bindings"][0]["source"][key] = tuple.clone();
        assert!(Scope::parse(&compact::to_vec(&v).unwrap()).is_err());
    }
    let tuple_root = Value::Array(original.as_object().unwrap().values().cloned().collect());
    assert!(Scope::parse(&compact::to_vec(&tuple_root).unwrap()).is_err());
}

#[test]
fn compact_scope_refuses_missing_fields_and_database_source_extensions() {
    use trame_wire::compact;
    let original = compact::to_value(scope()).unwrap();
    for key in original.as_object().unwrap().keys() {
        let mut v = original.clone();
        v.as_object_mut().unwrap().remove(key);
        assert!(
            Scope::parse(&compact::to_vec(&v).unwrap()).is_err(),
            "{key}"
        );
    }
    let mut s = scope();
    s.bindings[0].source = Source::Database {
        projection: artifact(),
        schema: artifact(),
        snapshot: artifact(),
        visibility: artifact(),
        conversions: artifact(),
    };
    let bytes = compact::to_vec(&s).unwrap();
    Scope::parse(&bytes).unwrap();
    let original = compact::to_value(&s).unwrap();
    for key in [
        "projection",
        "schema",
        "snapshot",
        "visibility",
        "conversions",
        "type",
    ] {
        let mut v = original.clone();
        v["bindings"][0]["source"]
            .as_object_mut()
            .unwrap()
            .remove(key);
        assert!(Scope::parse(&compact::to_vec(&v).unwrap()).is_err());
    }
    let mut v = original;
    v["bindings"][0]["source"]["extra"] = 1u64.into();
    assert!(Scope::parse(&compact::to_vec(&v).unwrap()).is_err());
}

#[test]
fn compact_scope_enforces_transport_without_legacy_or_source_fallback() {
    let bytes = trame_wire::compact::to_vec(&scope()).unwrap();
    let text = String::from_utf8(bytes.clone()).unwrap();
    for bad in [
        text.replacen("!1 ", "!2 ", 1),
        text.replacen("!1 ", "!s1 ", 1),
        text.replacen("!1 ", "!w1 ", 1),
        format!("\u{feff}{text}"),
        format!("{text} ()"),
        text.replacen(
            "format um.scope/1",
            "format um.scope/1 'fo\\u{72}mat' um.scope/1",
            1,
        ),
        text.replacen("bytes 1", "bytes 18446744073709551616", 1),
        "{\"format\":\"um.scope/1\"}".to_string(),
    ] {
        assert!(Scope::parse(bad.as_bytes()).is_err(), "{bad}");
    }
    let mut invalid_utf8 = bytes;
    invalid_utf8.push(255);
    assert!(Scope::parse(&invalid_utf8).is_err());
}

#[test]
fn compact_scope_size_depth_and_field_limits_are_enforced() {
    use trame_wire::compact;
    let mut bytes = compact::to_vec(&scope()).unwrap();
    bytes.resize(compact::LIMIT, b' ');
    assert!(Scope::parse(&bytes).is_ok());
    bytes.push(b' ');
    assert!(matches!(Scope::parse(&bytes), Err(Failure::Limit)));
    let deep = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
    assert!(matches!(Scope::parse(deep.as_bytes()), Err(Failure::Limit)));
    let mut s = scope();
    s.run = "a".repeat(96);
    s.entry = "界".repeat(64);
    s.bindings[0].parameter = "界".repeat(64);
    Scope::parse(&compact::to_vec(&s).unwrap()).unwrap();
    s.entry.push('x');
    assert!(s.validate().is_err());
    s = scope();
    s.run = "a".repeat(97);
    assert!(s.validate().is_err());
    s = scope();
    s.bindings[0].parameter = "a".repeat(65);
    assert!(s.validate().is_err());
    s = scope();
    s.bindings = (0..512)
        .map(|i| Binding {
            parameter: format!("p{i}"),
            source: s.bindings[0].source.clone(),
        })
        .collect();
    Scope::parse(&compact::to_vec(&s).unwrap()).unwrap();
    s.bindings.push(Binding {
        parameter: "last".into(),
        source: s.bindings[0].source.clone(),
    });
    assert!(Scope::parse(&compact::to_vec(&s).unwrap()).is_err());
    let mut a = artifact();
    a.bytes = i32::MAX as u32;
    a.validate().unwrap();
    a.bytes += 1;
    assert!(a.validate().is_err());
}

#[test]
fn historical_format_is_only_a_refusal_control_in_all_layers() {
    for i in [
        argv(&[b"--format=json"]),
        arg::Inputs {
            config: vec![(b"format".to_vec(), b"json".to_vec())],
            ..Default::default()
        },
        arg::Inputs {
            environment: vec![(b"TRAME_FORMAT".to_vec(), b"json".to_vec())],
            ..Default::default()
        },
    ] {
        assert_eq!(arg::capture(&i, &profile()).unwrap_err(), Failure::Argument);
    }
    let c = arg::capture(&arg::Inputs::default(), &profile()).unwrap();
    assert!(matches!(
        c.route(arg::Format::Compact),
        arg::Route::Specialized(_)
    ));
    let bytes = c.private_bytes();
    assert!(bytes.starts_with(b"!1 "));
    let v = trame_wire::compact::parse(bytes).unwrap();
    assert_eq!(v["profile"]["default_format"].as_str(), Some("compact"));
}

#[test]
fn private_compact_snapshot_preserves_signed_sqlite_keys_and_exact_identity() {
    use sha2::{Digest, Sha256};
    let (_dir, path, p) = fixture(&[]);
    Connection::open(&path).unwrap().execute_batch("INSERT INTO inputs VALUES(-9223372036854775808,0),(-1,1),(0,2),(9223372036854775807,65535)").unwrap();
    let c = db::capture(&path, &p).unwrap();
    assert_eq!(
        c.rows().iter().map(|r| r.key).collect::<Vec<_>>(),
        [i64::MIN, -1, 0, i64::MAX]
    );
    let r = c.private_record();
    assert_eq!(
        r.snapshot_identity.as_slice(),
        Sha256::digest(r.compact_bytes).as_slice()
    );
    let v = trame_wire::compact::parse(r.compact_bytes).unwrap();
    assert_eq!(v["format"].as_str(), Some("trame.sqlite-capture/1"));
    assert_eq!(v["rows"][0]["key"]["magnitude"].as_u64(), Some(1u64 << 63));
    assert_eq!(
        v["rows"][0]["key"]["negative"],
        trame_wire::compact::Value::Bool(true)
    );
    assert_eq!(
        v["rows"][2]["key"]["negative"],
        trame_wire::compact::Value::Bool(false)
    );
    c.check_current(&path, &p).unwrap();
}

#[test]
fn argument_item_and_byte_limits_refuse_before_parsing() {
    let mut i = argv(&[b"--help"]);
    i.argv.resize(4096, vec![]);
    arg::capture(&i, &profile()).unwrap();
    i.argv.push(vec![]);
    assert_eq!(arg::capture(&i, &profile()).unwrap_err(), Failure::Limit);
    i = argv(&[b"--help"]);
    i.argv.push(vec![b'x'; 1_048_577]);
    assert_eq!(arg::capture(&i, &profile()).unwrap_err(), Failure::Limit);
}

#[test]
fn scope_mode_must_be_a_string_and_artifact_numbers_are_exact() {
    use trame_wire::compact::{self, Value};
    let mut v = compact::to_value(scope()).unwrap();
    v["mode"] = Value::Object(compact::Map::from([("observe".into(), Value::Null)]));
    assert!(Scope::parse(&compact::to_vec(&v).unwrap()).is_err());
    for number in [
        Value::from("1"),
        Value::Bool(true),
        Value::from(2_147_483_648u64),
        Value::from(u64::MAX),
    ] {
        let mut v = compact::to_value(scope()).unwrap();
        v["contract"]["bytes"] = number;
        assert!(Scope::parse(&compact::to_vec(&v).unwrap()).is_err());
    }
}

#[test]
fn oversized_schema_is_unresolved_without_a_partial_capture() {
    let (_dir, path, p) = fixture(&[1]);
    let ddl = format!("CREATE TABLE oversized(a /*{}*/)", "x".repeat(1_048_576));
    Connection::open(&path)
        .unwrap()
        .execute_batch(&ddl)
        .unwrap();
    assert_eq!(db::capture(&path, &p).unwrap_err(), Failure::Limit);
    assert!(report(Err(Failure::Limit)).original_obligations_retained);
}
