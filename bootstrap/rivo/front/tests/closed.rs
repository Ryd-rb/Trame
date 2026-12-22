use rivo_front::{Error, Limits, load};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use trame_bootstrap as base;
use trame_systems_ir_provisional::transport;

struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "rivo-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("in")).unwrap();
        Self(root)
    }
    fn input(&self) -> PathBuf {
        self.0.join("in")
    }
    fn output(&self) -> PathBuf {
        self.0.join("out")
    }
    fn manifest(&self) -> PathBuf {
        self.input().join("manifest.trc")
    }
    fn error(&self) -> Error {
        load(&self.input(), Limits::default())
            .err()
            .expect("expected rejection")
    }
    fn write(&self, modules: &[(&str, &str)], sigs: &str) {
        let mut rows = vec![];
        for (i, (name, raw)) in modules.iter().enumerate() {
            let file = format!("unit{i}.trame");
            fs::write(self.input().join(&file), raw).unwrap();
            rows.push(format!(
                "[{name} {file} '{:x}']",
                Sha256::digest(raw.as_bytes())
            ));
        }
        let main = modules.last().unwrap().0;
        fs::write(
            self.manifest(),
            format!(
                "!1 (format rivo.systems/1 main {main} modules [{}] signatures [{sigs}])\r\n",
                rows.join(" ")
            ),
        )
        .unwrap();
    }
    fn cli(&self, exit: i32, code: &str) {
        let result = std::process::Command::new(env!("CARGO_BIN_EXE_rivo-front"))
            .arg("validate")
            .arg(self.input())
            .arg(self.output())
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(exit), "{result:?}");
        assert!(result.stderr.is_empty());
        let reply = transport::record(&result.stdout).unwrap();
        assert_eq!(reply.as_object().unwrap().len(), 3);
        assert!(reply["detail"].is_string());
        assert_eq!(reply["code"], code);
        assert_eq!(
            reply["status"],
            match exit {
                0 => "ok",
                4 => "reject",
                5 => "unresolved",
                6 => "io",
                _ => panic!(),
            }
        );
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        // Only files in private, test-created directories. Never follow links.
        for path in [self.input(), self.output()] {
            if path
                .symlink_metadata()
                .is_ok_and(|m| m.is_dir() && !m.is_symlink())
            {
                for entry in fs::read_dir(&path).unwrap() {
                    let e = entry.unwrap();
                    assert!(
                        e.file_type().unwrap().is_file() || e.file_type().unwrap().is_symlink()
                    );
                    fs::remove_file(e.path()).unwrap();
                }
                fs::remove_dir(path).unwrap()
            }
        }
        fs::remove_dir(&self.0).unwrap();
    }
}

fn copy_exact(a: &Path, b: &Path) {
    let names = |dir: &Path| {
        fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(names(a), names(b));
    for n in names(a) {
        assert_eq!(fs::read(a.join(&n)).unwrap(), fs::read(b.join(&n)).unwrap())
    }
}

const HASH: &[u8] = include_bytes!("../../../../stdlib/hash/hash_map.trame");
const FRONT: &[u8] = include_bytes!("../front.trame");
const SIMPLE: &str = "!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret []]]]]])";

#[test]
fn snapshot_retains_exact_validated_bytes_after_input_changes() {
    let c = Case::new();
    c.write(&[("M", SIMPLE)], "[c [] []]");
    let manifest = fs::read(c.manifest()).unwrap();
    let snapshot = rivo_front::snapshot(&c.input(), Limits::default()).unwrap();
    fs::write(c.manifest(), b"changed").unwrap();
    fs::write(c.input().join("unit0.trame"), b"changed").unwrap();
    assert_eq!(snapshot.manifest, manifest);
    assert_eq!(
        snapshot.files,
        [("unit0.trame".into(), SIMPLE.as_bytes().to_vec())]
    );
    assert_eq!(snapshot.linked.module.name, "M");
    assert_eq!(
        snapshot.linked.graph.symbols[0].origin.digest,
        format!("{:x}", Sha256::digest(SIMPLE.as_bytes()))
    );
}
#[test]
fn real_closed_bundles_and_byte_preservation() {
    type Fixture<'a> = (&'a [u8], &'a [(&'a str, &'a [u8])], usize);
    let fixtures: [Fixture; 3] = [
        (
            include_bytes!("../vectors/encoder.trc"),
            &[("scan", base::SCANNER), ("encoder", base::COMPILER)],
            12,
        ),
        (
            include_bytes!("../vectors/front.trc"),
            &[("hash_map", HASH), ("front", FRONT)],
            18,
        ),
        (
            include_bytes!("../vectors/flow.trc"),
            &[
                ("scan", base::SCANNER),
                ("lex", base::LEX),
                ("decode", base::DECODE),
                ("hash_map", HASH),
                ("layout", base::LAYOUT),
                ("keys", base::KEYS),
                ("symbols", base::SYMBOLS),
                ("blocks", base::BLOCKS),
                ("flow", base::FLOW),
            ],
            81,
        ),
    ];
    for (manifest, files, count) in fixtures {
        let c = Case::new();
        fs::write(c.manifest(), manifest).unwrap();
        for (n, raw) in files {
            fs::write(c.input().join(format!("{n}.trame")), raw).unwrap()
        }
        c.cli(0, "front.validated");
        copy_exact(&c.input(), &c.output());
        let l = load(&c.output(), Limits::default()).unwrap();
        assert_eq!(l.contracts.len(), count);
        assert_eq!(l.module.decls.len(), count);
        assert!(l.graph.sites.iter().any(|s| s.target.is_some()));
        assert!(l.graph.sites.iter().all(|s| {
            let f = &l.graph.symbols[s.function];
            let ir = l.module.function(&f.linked).unwrap();
            let b = &ir.blocks[s.block];
            b.steps.get(s.ordinal).map_or(&b.site, |op| &op.site) == &s.name
        }));
        eprintln!(
            "{} functions={count} sites={} ticks={}",
            l.module.name,
            l.graph.sites.len(),
            l.ticks
        );
    }
}

#[test]
fn exact_binding_aliases_and_calls_survive_execution() {
    use trame_systems_ir_provisional::machine::{Data, Effects, Machine};
    let c = Case::new();
    let a = "!s1 (name A entry a decls [[fn a [] [u8] ca [[b [] [[s [[v u8]] [call local] []]] [r ret [v]]]]] [fn local [] [u8] cl [[b [] [] [r ret [[u8 '2']]]]]]])";
    let b = a
        .replace("name A entry a", "name B entry b")
        .replace("fn a ", "fn b ")
        .replace(" ca ", " cb ")
        .replace("'2'", "'3'");
    let main = "!s1 (name M entry rivo_0 decls [[import a procedure ca] [import b procedure cb] [fn rivo_0 [] [u8] cm [[b [] [[one [[a u8]] [call a] []] [two [[b u8]] [call b] []] [sum [[v u8]] [add] [a b]]] [r ret [v]]]]]])";
    c.write(
        &[("A", a), ("B", &b), ("M", main)],
        "[ca [] [u8]] [cb [] [u8]] [cl [] [u8]] [cm [] [u8]]",
    );
    let l = load(&c.input(), Limits::default()).unwrap();
    let names = &l.graph.symbols;
    assert_ne!(names[1].linked, names[3].linked);
    assert_eq!((names[4].definition, names[5].definition), (0, 2));
    let one = l.graph.sites.iter().find(|s| s.name == "one").unwrap();
    assert_eq!(one.target, Some(0));
    assert_eq!(one.outputs, [1]);
    assert!(main[one.byte as usize..].starts_with("[one "));
    let (module, contracts) = rivo_front::link(&c.input()).unwrap();
    let mut vm = Machine::new(
        module,
        &contracts,
        vec![],
        Default::default(),
        Effects {
            reads: vec![],
            writes: vec![],
        },
    )
    .unwrap();
    vm.run_isolated(100).unwrap();
    assert_eq!(vm.result(0).unwrap(), [Data::integer("u8", 5).unwrap()]);
}

#[test]
fn reject_binding_order_cycles_ambiguity_and_missing_contracts() {
    let a = SIMPLE.replace("name M", "name A");
    let b = a.replace("name A", "name B");
    let main = "!s1 (name M entry run decls [[import f procedure c] [fn run [] [] d [[b [] [[s [] [call f] []]] [r ret []]]]]])";
    let sig = "[c [] []] [d [] []]";
    let cycle = a.replace("decls [", "decls [[import run procedure d] ");
    let wrong = a.replace(" c ", " other ");
    let missing = main.replace("call f", "call z");
    let badcall = main.replace("[call f] []", "[call f] [[u8 '1']]");
    let dup = SIMPLE.replace("decls [", "decls [[static f u8 '00'] ");
    for (units, reg, code) in [
        (vec![("M", main)], sig, "import.missing"),
        (
            vec![("A", &a), ("B", &b), ("M", main)],
            sig,
            "import.ambiguous",
        ),
        (vec![("A", &cycle), ("M", main)], sig, "import.order"),
        (
            vec![("A", &wrong), ("M", main)],
            "[c [] []] [d [] []] [other [] []]",
            "import.missing",
        ),
        (vec![("A", &a), ("M", &missing)], sig, "operation.signature"),
        (vec![("A", &a), ("M", &badcall)], sig, "operation.signature"),
        (
            vec![("A", &a), ("M", SIMPLE)],
            "[c [] []]",
            "module.disconnected",
        ),
        (vec![("M", &dup)], "[c [] []]", "flow.invalid"),
        (vec![("M", SIMPLE)], "", "contract.unbound"),
        (vec![("M", SIMPLE)], "[c [u8] []]", "contract.signature"),
        (vec![("M", SIMPLE)], "[c [] []] [c [] []]", "contract.order"),
        (
            vec![("M", SIMPLE)],
            "[c [] []] [d [u11] []]",
            "contract.type",
        ),
        (vec![("M", SIMPLE)], "[d [] []] [c [] []]", "contract.order"),
        (vec![("M", SIMPLE)], sig, "contract.extra"),
        (
            vec![("M", SIMPLE), ("M", SIMPLE)],
            "[c [] []]",
            "module.duplicate",
        ),
    ] {
        let c = Case::new();
        c.write(&units, reg);
        let e = c.error();
        assert_eq!(e.code, code, "{e:?} {units:?}");
        assert!(!c.output().exists());
    }
}

#[test]
fn transaction_transport_and_limits() {
    let c = Case::new();
    c.cli(6, "io.file");
    c.write(&[("M", SIMPLE)], "[c [] []]");
    let sig = fs::read_to_string(c.manifest()).unwrap();
    for (bad, code) in [
        (sig.replace("!1 ", ""), "manifest.transport"),
        (sig.replace("!1 ", "!s1 "), "manifest.transport"),
        (sig.replace("main M", "main M extra 1"), "manifest.shape"),
        (
            sig.replace("main M", "main M 'ma\\u{69}n' M"),
            "manifest.transport",
        ),
        (sig.replace("unit0.trame", "../unit0.trame"), "path.unsafe"),
        (sig.replace("unit0.trame", "NUL.trame"), "path.unsafe"),
        (sig.replace("main M", "main X"), "module.root"),
        (
            sig.replace("rivo.systems/1", "rivo.systems/2"),
            "manifest.shape",
        ),
    ] {
        fs::write(c.manifest(), bad).unwrap();
        assert_eq!(c.error().code, code)
    }
    fs::write(c.manifest(), sig).unwrap();
    fs::write(c.input().join("x.trame"), b"").unwrap();
    assert_eq!(c.error().code, "bundle.extra");
    fs::remove_file(c.input().join("x.trame")).unwrap();
    fs::write(c.input().join("unit0.trame"), format!("{SIMPLE} ")).unwrap();
    c.cli(4, "module.digest");
    assert!(!c.output().exists());
    c.write(&[("M", SIMPLE)], "[c [] []]");
    for limits in [
        Limits {
            words: 0,
            ..Limits::default()
        },
        Limits {
            fuel: 0,
            ..Limits::default()
        },
    ] {
        assert_eq!(
            load(&c.input(), limits).err().unwrap().status,
            rivo_front::Status::Unresolved
        )
    }
    assert!(rivo_front::validate(&c.input(), &c.input().join("new")).is_err());
    c.cli(0, "front.validated");
    c.cli(4, "output.exists");
    copy_exact(&c.input(), &c.output());
    assert_eq!(fs::read_dir(&c.0).unwrap().count(), 2);
}

fn parity(source: &str, expected: std::result::Result<(), (&str, &str)>) {
    use trame_systems_ir_provisional::ir::{Contract, Contracts, Module};
    let c = Case::new();
    c.write(&[("M", source)], "[c [] []]");
    let l = load(&c.input(), Limits::default());
    let contracts = Contracts::from([("c".into(), Contract::default())]);
    let oracle = Module::decode(source.as_bytes()).and_then(|m| m.validate(&contracts));
    match expected {
        Ok(()) => {
            oracle.unwrap();
            l.unwrap();
        }
        Err((code, diagnostic)) => {
            assert_eq!(oracle.unwrap_err().0, diagnostic, "{source}");
            let err = l.err().expect("expected guest veto");
            assert_eq!(err.code, code, "{err:?} {source}");
        }
    }
}

fn program(steps: &str) -> String {
    format!("!s1 (name M entry f decls [[fn f [] [] c [[b [] [{steps}] [r ret []]]]]])")
}

#[test]
fn operations_and_typed_control() {
    for good in [
        "[s [[n u8]] [add] [[u8 '2'] [u8 '4']]]",
        "[s [[n i128]] [asr] [[i128 '-2'] [u8 '2']]]",
        "[s [[n i16]] [bits i16] [[u16 '7']]]",
        "[s [[n bool]] [select] [[bool +] [bool +] [bool -]]]",
        "[s [[n u8]] [cast u8] [[i16 '5']]]",
        "[s [] [call f] []]",
        "[s [[p ptr]] [stack '8'] [[u64 '16']]] [t [[q ptr]] [off] [p [i128 '2']]] [u [[v bool]] [eq] [p q]] [w [[x u64]] [pos] [q]] [y [] [store bool] [p v]] [z [[k bool]] [load bool] [p]]",
        "[s [[v [cell i32]]] [cell i32] [[i32 '0']]] [w [] [write] [v [i32 '2']]] [t [[n i32]] [read] [v]] [u [[old i32] [ok bool]] [cas] [v n n]]",
        "[s [[tx [tx [u8]]] [rx [rx [u8]]]] [channel [u8]] []] [t [] [post] [tx [u8 '1']]] [u [[x u8]] [take] [rx]]",
        "[s [[h [task []]]] [spawn f] []] [j [] [join] [h]]",
    ] {
        parity(&program(good), Ok(()))
    }
    for (bad, diagnostic) in [
        ("[s [] [add] [[u8 '1'] [u8 '2']]]", "step.results:s"),
        (
            "[s [[x u8] [y u8]] [add] [[u8 '1'] [u8 '2']]]",
            "step.results:s",
        ),
        (
            "[s [[x u8]] [add] [[u8 '1'] [i8 '2']]]",
            "opcode.input-types",
        ),
        ("[s [[x u8]] [mul] [[u8 '1']]]", "opcode.input-types"),
        (
            "[s [[x bool]] [lt] [[bool +] [bool -]]]",
            "opcode.input-types",
        ),
        (
            "[s [[x u8]] [asr] [[u8 '1'] [u8 '1']]]",
            "opcode.input-types",
        ),
        (
            "[s [[x u8]] [shl] [[u8 '1'] [u16 '1']]]",
            "opcode.input-types",
        ),
        ("[s [[x u8]] [bits u8] [[u16 '1']]]", "bits.width"),
        (
            "[s [[p ptr]] [stack '8'] [[u64 '8']]] [t [[q ptr]] [off] [p [u64 '1']]]",
            "type.signature",
        ),
        ("[s [[x u8]] [load u8] [[u8 '1']]]", "type.signature"),
        ("[s [[x ptr]] [global nope] []]", "global.undefined"),
        ("[s [] [call f] [[u8 '1']]]", "type.signature"),
        (
            "[s [[p [task []]]] [spawn f] []] [t [[q [task []]]] [select] [[bool +] p p]]",
            "opcode.input-types",
        ),
    ] {
        parity(&program(bad), Err(("operation.signature", diagnostic)))
    }
    for (bad, diag) in [
        ("[s [[x u8]] [inv] [x]]", "local.undefined"),
        ("[s [[x u8]] [inv] [[u8 '256']]]", "integer.range"),
    ] {
        parity(&program(bad), Err(("flow.invalid", diag)))
    }
    parity(
        &program("[s [[x ptr]] [load ptr] [[u8 '1']]]"),
        Err(("decode.invalid", "opcode.scalar")),
    );
    parity(
        &SIMPLE.replace(
            "[r ret []]]",
            "[r ret []]] [dead [] [[s [] [add] []]] [end ret []]]",
        ),
        Err(("operation.signature", "opcode.input-types")),
    );
    let image = SIMPLE.replace(
        "decls [",
        "decls [[static g [record [[a u8] [b u32]]] '0100000002000000'] ",
    );
    parity(&image, Ok(()));
    parity(
        &image.replace("01000000", "01010000"),
        Err(("decode.invalid", "layout.padding")),
    );
}
#[test]
fn linear_alternatives_and_effects() {
    let spawn = "[s [[h [task []]]] [spawn f] []]";
    parity(
        &program(spawn),
        Err(("linear.leak", "linear.untransferred")),
    );
    parity(
        &program(&format!("{spawn} [a [] [join] [h]] [b [] [join] [h]]")),
        Err(("linear.move", "linear.use-after-move")),
    );
    let branches = format!(
        "!s1 (name M entry f decls [[fn f [] [] c [
        [b [] [{spawn}] [t if [bool +] [end [h]] [end [h]]]]
        [end [[z [task []]]] [[x [] [join] [z]]] [r ret []]]
        [other [] [] [k ret []]]
    ]]])"
    );
    parity(&branches, Ok(()));
    parity(
        &branches.replace("[end [h]] [end [h]]", "[end [h]] [other []]"),
        Err(("linear.leak", "linear.untransferred")),
    );
    let copy = branches
        .replace("[end [h]]", "[end [h h]]")
        .replace("[z [task []]]", "[z [task []]] [v [task []]]")
        .replace("[x [] [join] [z]]", "[x [] [join] [z]] [y [] [join] [v]]");
    parity(&copy, Err(("linear.move", "linear.duplicate-move")));
    let c = Case::new();
    c.write(&[("M", &branches)], "[c [] []]");
    let error = load(
        &c.input(),
        Limits {
            effects: 0,
            ..Limits::default()
        },
    )
    .err()
    .unwrap();
    assert_eq!(error.code, "effect.denied");
    assert!(error.detail.contains("M f s byte"));
    let svc = SIMPLE.replace("decls [", "decls [[import pool_a pool c] ");
    c.write(&[("M", &svc)], "[c [] []]");
    assert_eq!(c.error().code, "effect.denied");
}
#[test]
fn physical_aliases_and_links() {
    let c = Case::new();
    c.write(&[("M", SIMPLE)], "[c [] []]");
    let src = c.input().join("unit0.trame");
    let other = c.output();
    fs::create_dir(&other).unwrap();
    let alias = other.join("other.trame");
    if let Err(e) = fs::hard_link(&src, &alias) {
        if matches!(
            e.kind(),
            std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::Unsupported
        ) {
            eprintln!("BLOCKED hard-link creation: {e}");
            fs::create_dir(&alias).unwrap();
            fs::remove_file(&src).unwrap();
            fs::rename(&alias, &src).unwrap();
            assert_eq!(c.error().code, "path.unsafe");
            fs::remove_dir(&src).unwrap();
            return;
        }
        panic!("{e}")
    }
    assert_eq!(c.error().code, "path.unsafe");
    #[cfg(unix)]
    {
        fs::remove_file(&src).unwrap();
        std::os::unix::fs::symlink(&alias, &src).unwrap();
        assert_eq!(c.error().code, "path.unsafe")
    }
}

#[path = "adapters/sys.rs"]
mod sys;

#[test]
fn transitive_effects_across_a_recursive_component() {
    let source="!s1 (name M entry f decls [
      [fn f [] [] c [[b [] [[go_g [] [call g] []]] [r ret []]]]]
      [fn g [] [] c [[b [] [[go_f [] [call f] []] [new [[p ptr]] [stack '8'] [[u64 '1']]] [touch [] [store u8] [p [u8 '2']]]] [r ret []]]]]
    ])";
    let c = Case::new();
    c.write(&[("M", source)], "[c [] []]");
    let l = load(&c.input(), Limits::default()).unwrap();
    assert_eq!(
        l.graph
            .symbols
            .iter()
            .map(|s| s.effects)
            .collect::<Vec<_>>(),
        [10, 10]
    );
    let e = load(
        &c.input(),
        Limits {
            effects: 8,
            ..Default::default()
        },
    )
    .err()
    .unwrap();
    assert_eq!(e.code, "effect.denied");
    assert!(e.detail.starts_with("M g touch "));
    assert_eq!(
        l.graph
            .sites
            .iter()
            .find(|s| s.name == "touch")
            .unwrap()
            .effect,
        2
    );
}
#[test]
fn precise_exhaustion_and_no_partial_publication() {
    let c = Case::new();
    let deep = format!("!1 (x {}{})", "[".repeat(128), "]".repeat(128));
    fs::write(c.manifest(), deep).unwrap();
    c.cli(5, "manifest.limit");
    assert!(!c.output().exists());
    c.write(&[("M", SIMPLE)], "[c [] []]");
    let l = load(&c.input(), Limits::default()).unwrap();
    assert_eq!(
        load(
            &c.input(),
            Limits {
                fuel: l.ticks,
                ..Default::default()
            }
        )
        .unwrap()
        .ticks,
        l.ticks
    );
    let e = load(
        &c.input(),
        Limits {
            fuel: l.ticks - 1,
            ..Default::default()
        },
    )
    .err()
    .unwrap();
    assert_eq!(e.status, rivo_front::Status::Unresolved);
    assert!(!c.output().exists());
}
