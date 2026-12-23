//! Application-level type and render-graph checks, independent of desktop.
#[path = "../link.rs"]
mod link;
const APP: &str = include_str!("fixtures/main.txt");
const CPU: &str = include_str!("fixtures/clock.txt");
const GPU: &str = include_str!("fixtures/dial.txt");

fn link(app: &str, cpu: &str, gpu: &str) -> Result<link::Application, String> {
    link::link(|n| {
        let source = match n {
            "main" => app,
            "clock" => cpu,
            "dial" => gpu,
            _ => panic!("invalid source request {n}"),
        };
        Ok(trame_source::migrate(source.as_bytes())?.into_bytes())
    })
}

#[test]
fn project_program_binds_sources_and_bounded_workloads() {
    let files = std::collections::BTreeMap::from([
        (
            "main".into(),
            trame_source::migrate(APP.as_bytes()).unwrap().into_bytes(),
        ),
        (
            "clock".into(),
            trame_source::migrate(CPU.as_bytes()).unwrap().into_bytes(),
        ),
        (
            "dial".into(),
            trame_source::migrate(GPU.as_bytes()).unwrap().into_bytes(),
        ),
    ]);
    let recipe = include_str!("fixtures/project.txt");
    let read = |s: &str| {
        trame_source::migrate(s.as_bytes())
            .and_then(|s| link::project::read(Some(s.as_bytes()), &files))
    };
    assert!(link::project::read(None, &files).unwrap().is_empty());
    assert_eq!(
        read(recipe).unwrap(),
        [(810, 0, 241, 15794176), (-1, 1, 4, 262144)]
    );
    for (from, to) in [
        ("!b1 ", "!a1 "),
        ("name demo", "name other"),
        ("entry main", "entry clock"),
        ("windows-x64-vulkan13", "linux"),
        ("main clock dial", "main dial"),
        ("main clock dial", "main clock clock"),
        ("sources", "inputs"),
        ("[neg 1]", "[neg 0]"),
        ("[neg 1]", "[neg 2147483649]"),
        ("810 0", "2147483648 0"),
        ("810 0", "810 2147483648"),
        ("241 15794176", "0 0"),
        ("241 15794176", "4097 0"),
        ("241 15794176", "1 2147483648"),
        ("241 15794176", "241"),
        ("810 0 241 15794176", "[neg 1] 1 4 0"),
        ("[[neg 1] 1 4 262144]", "[1 1 4096 1] [1 2 4096 1]"),
        ("verify ", "execute + verify "),
        ("requires [", "requires ['' "),
    ] {
        let changed = recipe.replace(from, to);
        assert_ne!(changed, recipe);
        assert!(read(&changed).is_err(), "accepted {to}");
    }
}
#[test]
fn links_independent_program_and_validates_cpu() {
    let app = link(APP, CPU, GPU).unwrap();
    assert_eq!(app.gpu.entries.len(), 2);
    assert!(!app.plan.is_empty());
    assert!(app.proofs.is_array());
    let (expanded, _) = trame_kernel::compile(&app.source).unwrap();
    assert_eq!(expanded.module.entry, "tick");
}
#[test]
fn one_array_can_use_the_budget_remaining_after_device_loans() {
    let sized = |n: usize| {
        let row = format!("words time {n}");
        link(
            &APP.replace("words time 4", &row),
            CPU,
            &GPU.replace("words time 4", &row),
        )
    };
    assert!(sized(16_777_217).is_ok());
    assert!(sized(33_554_432 - 6160).is_ok());
    assert!(matches!(sized(33_554_433 - 6160), Err(e) if e.contains("memory limit")));
}

#[test]
fn rejects_bad_loans_headers_calls_and_device_order() {
    for (from, to) in [
        ("!a1 ", "!k1 "),
        ("kernels [clock]", "kernels [clock clock]"),
        ("[clock]", "['../clock']"),
        ("graphics dial", "graphics 'dial.rs'"),
        ("[words time 4]", "[words time 3]"),
        ("[words time 4]", "[words time 0]"),
        ("[words time 4]", "[words time 4] [words time 4]"),
        ("[call init time]", "[call init input]"),
        ("[call tick input time]", "[call tick time time]"),
        ("[call verify]", "[call tick input time]"),
        ("[call verify]", "[call init time]"),
        ("[poll input]", "[poll time]"),
        ("[present]", "[poll input]"),
        ("[quit [time 3]]", "[quit [time 4]]"),
        ("draw triangle face", "draw face triangle"),
        ("opaque always", "blend always"),
        ("opaque always", "opaque [time 0]"),
        ("3 1 opaque", "4 1 opaque"),
        ("3 1 opaque", "3 [time 0 2] opaque"),
        ("[present]", "[call init time] [present]"),
        ("name demo", "name demo injected +"),
        ("time 4]", "time 4] [words input 4]"),
    ] {
        let mutant = APP.replace(from, to);
        assert_ne!(mutant, APP);
        assert!(link(&mutant, CPU, GPU).is_err(), "accepted {to}");
    }
}
#[test]
fn cannot_read_incomplete_or_attached_target_through_helper() {
    let gpu=GPU.replace("bindings [[words time 4]]","bindings [[words time 4] [image a]]")
        .replace("entries [[vertex triangle]","entries [[fragment pre] [vertex triangle]")
        .replace("decls [","decls [[fn pre [p f2 i i32] f4 [[ret [f4 f1]]]] [fn read [] f4 [[ret [sample a [f2 f.2] f0]]]]")
        .replace("[ret [f4 [add color [mul glow [f3 f1 f.86 f.63]]] f1]]","[ret [read]]");
    let app = APP.replace("images []", "images [[texture a 32 32 4]]");
    assert!(link(&app, CPU, &gpu).is_err());
    let app = app.replace(
        "[draw triangle face",
        "[draw triangle pre a 3 1 opaque [time 0]] [draw triangle face",
    );
    link(&app, CPU, &gpu).unwrap();
    assert!(link(&app.replace("triangle pre", "triangle face"), CPU, &gpu).is_err());
    assert!(link(&app.replace("32 32 4", "32 32 7"), CPU, &gpu).is_err());
}
#[test]
fn changed_imports_and_duplicate_signatures_fail() {
    for changed in [
        CPU.replace("name clock", "name other"),
        CPU.replace("entry tick", "entry other"),
        CPU.replace("fn init", "fn tick"),
    ] {
        assert!(link(APP, &changed, GPU).is_err());
    }
    assert!(link(APP, CPU, &GPU.replace("name dial", "name other")).is_err());
}
