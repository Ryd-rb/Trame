use spirv::Op;
use std::{
    fs,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
use trame_gpu::compute::*;
fn layout() -> Layout {
    Layout {
        storage: vec![
            Storage {
                name: "source".into(),
                words: 64,
                writable: false,
            },
            Storage {
                name: "dest".into(),
                words: 256,
                writable: true,
            },
        ],
        launches: vec![Launch {
            name: "work".into(),
            max: [4, 1, 1],
        }],
        passes: 1,
    }
}
fn entry() -> Entry {
    Entry {
        name: "stage".into(),
        local: [8, 8, 1],
        shared_words: 64,
        iterations: 64,
        reads: vec!["source".into()],
        writes: vec!["dest".into()],
        single: false,
    }
}
fn build(program: &str, entry: &Entry) -> Result<Module, String> {
    let mut p = Program::default();
    let src = format!("!c2 (name compute const () decls :\n{program}\n)");
    p.import("compute", src.as_bytes())?;
    p.compile(&layout(), entry)
}
fn compile(code: &str, e: &Entry) -> Result<Module, String> {
    build(&format!("  fn stage v ::\n    {code}\n    ret"), e)
}
fn validate(m: &Module) {
    static INDEX: AtomicUsize = AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!(
        "trame-compute-{}-{}.spv",
        std::process::id(),
        INDEX.fetch_add(1, Ordering::Relaxed)
    ));
    fs::File::create_new(&path).unwrap();
    fs::write(&path, m.bytes()).unwrap();
    let out = Command::new("spirv-val")
        .args(["--target-env", "vulkan1.2"])
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}: {}",
        path.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    fs::remove_file(path).unwrap()
}
fn mutate(m: &Module, op: Op, operand: usize, x: u32) -> Vec<u32> {
    let mut w = m.words.clone();
    let mut i = 5;
    while i < w.len() {
        if w[i] & 65535 == op as u32 {
            w[i + 1 + operand] = x;
            return w;
        }
        i += (w[i] >> 16) as usize;
    }
    panic!("missing {op:?}")
}
#[test]
fn shared_memory_storage_and_atomic_transactions() {
    let e = entry();
    let m = compile(
        "let i ++ local 0 << local 1 3; put shared i source.i; barrier
    let x get shared xor i 1; put dest i x; barrier
    atomMin dest 65 i; atomMax dest 66 i; atomOr dest 67 x
    atomAnd dest 68 i; atomAdd dest 69 popcount x; atomXor dest 70 firstbit x",
        &e,
    )
    .unwrap();
    validate(&m);
    assert!(!m.int64);
    assert!(audit::check(&mutate(&m, Op::ExecutionMode, 2, 7), &layout(), &e).is_err());
    let mut bad = e.clone();
    bad.shared_words = 63;
    assert!(audit::check(&m.words, &layout(), &bad).is_err());
    let mut bad = layout();
    bad.storage[0].words += 1;
    assert!(audit::check(&m.words, &bad, &e).is_err());
    assert!(audit::check(&mutate(&m, Op::ULessThan, 3, 2), &layout(), &e).is_err());
    assert!(audit::check(&mutate(&m, Op::ControlBarrier, 2, 0), &layout(), &e).is_err());
}
#[test]
fn signed_loops_calls_and_private_dispatch() {
    let e = Entry {
        single: true,
        local: [1; 3],
        shared_words: 0,
        ..entry()
    };
    let m = build(
        "  fn visit i a:r n ::
    let v 0
    for i 0 n ::
      if eq i 16 ::
        return v
      set v add v a.i
    while gt v 10 ::
      set v sub v 2
    return */ v n 5
  fn stage v ::
    let x visit source 8
    put dest 0 select lt x 0 neg x rem x 5
    launch work x 1 1; ret",
        &e,
    )
    .unwrap();
    validate(&m);
    assert!(m.int64);
    assert!(m.producers.contains("work"));
    let other = Layout {
        launches: vec![Launch {
            name: "work".into(),
            max: [2, 1, 1],
        }],
        ..layout()
    };
    assert!(audit::check(&m.words, &other, &e).is_err());
    validate(
        &Program::default()
            .draws(
                &layout(),
                &[Draw {
                    slot: 1,
                    index: 7,
                    vertices: 6,
                    limit: 64,
                    pass: 0,
                }],
            )
            .unwrap(),
    );
}
#[test]
fn reject_ambiguous_permissions_and_divergent_collectives() {
    for src in [
        "put source 0 1",
        "atomAdd source 2 1",
        "launch work 1 1 1",
        "let x gid 3",
        "let x << 1 32",
        "put missing 0 0",
        "let x f2",
        "if eq local 0 0 ::\n      barrier",
        "if eq local 0 1 ::\n      ret\n    barrier",
        "for i 0 8 ::\n      barrier",
        "for i 0 8 ::\n      set i 0",
        "let n shared.0; set n +",
    ] {
        assert!(compile(src, &entry()).is_err(), "accepted {src}")
    }
    assert!(
        build(
            "  fn f v ::\n    barrier; ret\n  fn stage v ::\n    f; ret",
            &entry()
        )
        .is_err()
    );
    assert!(
        build(
            "  fn f v x:m y:r ::\n    put x 0 y.0; ret\n  fn stage v ::\n    f dest dest; ret",
            &entry()
        )
        .is_err()
    );
    assert!(
        build(
            "  fn f v a:r ::\n    put dest 0 a.0; ret\n  fn stage v ::\n    f dest; ret",
            &entry()
        )
        .is_err()
    );
    let serial = Entry {
        single: true,
        local: [1; 3],
        ..entry()
    };
    for src in [
        "if eq gid 0 0 ::\n      launch work 1 1 1",
        "launch work 1 1 1; launch work 1 1 1",
        "if eq gid 0 1 ::\n      ret\n    launch work 1 1 1",
    ] {
        assert!(compile(src, &serial).is_err(), "accepted {src}")
    }
    for bad in [
        Entry {
            local: [0, 1, 1],
            ..entry()
        },
        Entry {
            reads: vec!["dest".into()],
            ..entry()
        },
        Entry {
            shared_words: 16385,
            ..entry()
        },
        Entry {
            iterations: 0,
            ..entry()
        },
        Entry {
            single: true,
            ..entry()
        },
        Entry {
            writes: vec!["source".into()],
            ..entry()
        },
    ] {
        assert!(compile("let n 1", &bad).is_err())
    }
    assert!(
        compile(
            "let i shared.0",
            &Entry {
                shared_words: 0,
                ..entry()
            }
        )
        .is_err()
    );
}

#[test]
fn helpers_are_lexically_scoped() {
    // A caller may use the same local spelling as its callee. The callee
    // sees only the argument, never the entry's binding with that name.
    let m = build(
        "  fn copy v source:m dest:r ::\n    put source 0 dest.0; ret\n  fn stage v ::\n    copy dest source; ret",
        &entry()
    ).unwrap();
    validate(&m);
    assert!(compile("let source 42", &entry()).is_err());
    assert!(
        build(
            "  fn bad v source:r ::\n    put source 0 1; ret\n  fn stage v ::\n    bad dest; ret",
            &entry()
        )
        .is_err()
    );
}

#[test]
fn command_shape_does_not_invalidate_unrelated_pipelines_or_authorize_padding() {
    let mut p = Program::default();
    p.import(
        "compute",
        b"!c2 (name compute const () decls :
  fn stage v ::
    let i gid 0; put dest i add source.i 1; ret
)",
    )
    .unwrap();
    let mut spec = layout();
    let e = entry();
    let original = p.compile(&spec, &e).unwrap();
    spec.launches.push(Launch {
        name: "extra".into(),
        max: [32, 1, 1],
    });
    spec.passes = 2;
    let extended = p.compile(&spec, &e).unwrap();
    assert_eq!(original.words, extended.words);
    audit::check(&original.words, &spec, &e).unwrap();
    let draws = p
        .draws(
            &spec,
            &[Draw {
                slot: 1,
                index: 0,
                vertices: 3,
                limit: 32,
                pass: 1,
            }],
        )
        .unwrap();
    let draw_entry = Entry {
        name: "TrameDraw".into(),
        local: [1; 3],
        shared_words: 0,
        iterations: 1,
        reads: vec!["dest".into()],
        writes: vec![],
        single: true,
    };
    audit::check(&draws.words, &spec, &draw_entry).unwrap();
    spec.passes = 1;
    assert!(audit::check(&draws.words, &spec, &draw_entry).is_err());
}

#[test]
fn workgroup_phases_reserve_fuel_and_require_uniform_control() {
    let e = entry();
    let m = compile(
        "let i ++ local 0 << local 1 3
    if eq i 0 ::
      put shared 63 1
    syncFor round 63 63 ::
      if eq i 0 ::
        put shared 63 select eq round 2 0 1
      barrier
      put dest i round
    syncFor round 1 0 ::
      barrier
    barrier",
        &e,
    )
    .unwrap();
    validate(&m);
    for code in [
        "syncFor step 0 1 ::\n      barrier",
        "syncFor step 65 1 ::\n      barrier",
        "syncFor step 32 1 ::\n      barrier\n    syncFor step 33 0 ::\n      barrier",
        "syncFor step 2 64 ::\n      barrier",
        "syncFor step 2 local 0 ::\n      barrier",
        "syncFor step local 0 0 ::\n      barrier",
        "if eq local 0 0 ::\n      syncFor step 1 0 ::\n        barrier",
        "if eq local 0 0 ::\n      ret\n    syncFor step 1 0 ::\n      barrier",
        "syncFor step 1 0 ::\n      if eq local 0 0 ::\n        ret",
        "syncFor step 1 0 ::\n      if eq local 0 0 ::\n        barrier",
        "syncFor step 1 0 ::\n      for j 0 2 ::\n        barrier",
        "syncFor step 1 0 ::\n      syncFor more 1 0 ::\n        barrier",
        "syncFor step 1 0 ::\n      set step 0",
        "syncFor step 1 0 ::\n      launch work 1 1 1",
    ] {
        assert!(compile(code, &e).is_err(), "unexpectedly accepted {code}");
    }
    assert!(build(
        "  fn f v ::\n    syncFor j 1 0 ::\n      barrier\n    ret\n  fn stage v ::\n    f; ret",&e
    ).is_err());
}
