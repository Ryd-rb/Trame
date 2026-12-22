//! Same actual encoder through the typed interpreter, installed bootstrap
//! and new byte interpreter. No checker internals and no native mapping.
#![forbid(unsafe_code)]
use rivo_sys::{Effect, Fault, Image, Run, compile};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
use trame_bootstrap::{Bootstrap, COMPILER, IMAGE_CAPACITY, SCANNER};
use trame_native_bootstrap::{Machine, Observed, Region, encoder};
use trame_systems_ir_provisional::machine::{Data, Effect as Typed};
use trame_wire::compact::{self, Value, value};

const MANIFEST: &[u8] = include_bytes!("../../front/vectors/encoder.trc");
const SPLIT: &[u8] = include_bytes!("../../../../examples/split.trame");
fn digest(x: &[u8]) -> String {
    format!("{:x}", Sha256::digest(x))
}
fn hex(x: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for b in x {
        write!(&mut s, "{b:02x}").unwrap()
    }
    s
}
fn bits(data: &[u8]) -> u128 {
    let mut b = [0; 16];
    b[..data.len()].copy_from_slice(data);
    u128::from_le_bytes(b)
}
fn input(source: &[u8], cap: usize, fuel: u64) -> Vec<u8> {
    let n = source.len();
    compact::to_vec(&value!({"args":[["ptr",0,0],["int",n.to_string()],["ptr",1,0],["int",cap.to_string()]],
        "buffers":[[n,hex(source),n,0],[cap,"a5".repeat(cap),cap,cap]],"format":"rivo.job/1","fuel":fuel})).unwrap()
}

struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "rivo-source-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let s = root.join("S");
        fs::create_dir(&s).unwrap();
        for (name, data) in [
            ("manifest.trc", MANIFEST),
            ("scan.trame", SCANNER),
            ("encoder.trame", COMPILER),
        ] {
            fs::write(s.join(name), data).unwrap();
        }
        Self(root)
    }
    fn source(&self) -> PathBuf {
        self.0.join("S")
    }
    fn cli(&self, args: &[&str], code: i32) -> Value {
        let r = Command::new(env!("CARGO_BIN_EXE_rivo-sys"))
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(code), "{r:?}");
        assert!(r.stderr.is_empty());
        let reply = compact::parse(&r.stdout).unwrap();
        assert_eq!(
            reply["status"],
            match code {
                0 => "ok",
                4 => "reject",
                5 => "unresolved",
                6 => "io",
                _ => unreachable!(),
            }
        );
        reply
    }
    fn finish(self) {
        for file in ["manifest.trc", "scan.trame", "encoder.trame"] {
            fs::remove_file(self.source().join(file)).unwrap()
        }
        fs::remove_dir(self.source()).unwrap();
        fs::remove_dir(self.0).unwrap();
    }
}

fn compare(im: &Image, model: &Bootstrap, src: &[u8], cap: usize) -> Run {
    let reference = model.execute(src, cap, 250_000).unwrap();
    let mut bytes = vec![0xa5; cap];
    let mut marks = vec![false; cap];
    let mut regions = [
        Region::input(src, 1).unwrap(),
        Region::uninitialized(&mut bytes, &mut marks, 8)
            .unwrap()
            .restrict(8..cap, 0..cap)
            .unwrap(),
    ];
    let mut native = Machine::<true>::new(&mut regions, 65_536).unwrap();
    let (a, b) = (native.base(0).unwrap(), native.base(1).unwrap());
    let (status, pos) =
        encoder::v_compile(&mut native, a, src.len() as u64, b, cap as u64).unwrap();
    let run = im.run(&input(src, cap, 65_536)).unwrap();
    assert_eq!(run.fault, None);
    let response = compact::parse(&run.result).unwrap();
    assert_eq!(response["status"], "ok");
    let values = value!([["int", status.to_string()], ["int", pos.to_string()]]);
    assert_eq!(response["returns"], values);
    assert_eq!(
        reference.result(0).unwrap(),
        [
            Data::integer("u8", status).unwrap(),
            Data::integer("u64", pos).unwrap()
        ]
    );
    let memory = reference.allocation(2).unwrap().bytes();
    assert_eq!(native.bytes(1).unwrap(), memory);
    assert_eq!(
        response["buffers"],
        value!([
            [src.len(), hex(src), src.len(), 0],
            [cap, hex(memory), cap, cap]
        ])
    );
    assert_eq!(response["ticks"].as_u64(), Some(reference.tick()));
    assert_eq!(native.ticks(), reference.tick());
    assert_eq!(run.events.len(), native.trace().len());
    assert_eq!(reference.trace().len(), native.trace().len());
    for (tick, ((a, b), c)) in run
        .events
        .iter()
        .zip(reference.trace())
        .zip(native.trace())
        .enumerate()
    {
        let labels = &im.sites()[a.site].name;
        assert_eq!((&labels[1], &labels[2]), (&b.function, &b.site));
        assert_eq!(
            (labels[1].as_str(), labels[2].as_str()),
            (c.function, c.site)
        );
        assert_eq!(response["trace"][tick], value!(labels));
        let obs = match (&a.effect, &b.effect) {
            (Effect::Branch(x), Typed::Branch(y)) if x == y => Observed::Branch(*x),
            (
                Effect::Load {
                    allocation,
                    offset,
                    bytes,
                },
                Typed::Load(p, x),
            )
            | (
                Effect::Store {
                    allocation,
                    offset,
                    bytes,
                },
                Typed::Store(p, x),
            ) => {
                assert_eq!(
                    (*allocation as u64 + 1, *offset, bytes),
                    (p.allocation, p.offset, x)
                );
                if matches!(b.effect, Typed::Load(..)) {
                    Observed::Load(*allocation, *offset, bytes.len(), bits(bytes))
                } else {
                    Observed::Store(*allocation, *offset, bytes.len(), bits(bytes))
                }
            }
            (Effect::Value(_) | Effect::Jump, Typed::None)
            | (Effect::Return, Typed::Return(_) | Typed::Exit(_)) => Observed::Step,
            (Effect::Call(id), Typed::Call(f)) if im.sites()[*id].name[1] == *f => Observed::Step,
            pair => panic!("tick {tick}: {pair:?}"),
        };
        assert_eq!(c.observed, obs, "tick {tick}");
    }
    run
}

#[test]
fn actual_encoder_all_three_executors() {
    let c = Case::new();
    let compiled = compile(&c.source()).unwrap();
    let im = compiled.image();
    assert_eq!(im.bytes().len(), 29_517);
    assert_eq!(
        digest(im.bytes()),
        "139a534c28ff15e355c40fd5c9725b4326c3498e3385ef797bb68b7e572d6cb3"
    );
    let model = Bootstrap::installed().unwrap();
    for src in [
        SPLIT,
        b"!u1\nret 0 0 0\n",
        b"!u1\nret 0 0 0\nunknown 4",
        b"!u1\r\nconst 0 65535\r\nret 0 1 2\r\n",
        b"!u1\njmp 42",
        b"!u1\nshr 0 1 16",
        b"!u1\nconst 1 65536",
        b"bad",
    ] {
        for cap in [IMAGE_CAPACITY, 11] {
            let run = compare(im, &model, src, cap);
            if src == SPLIT && cap == IMAGE_CAPACITY {
                assert_eq!(run.events.len(), 3463);
                let out = compact::parse(&run.result).unwrap();
                assert_eq!(out["returns"], value!([["int", "0"], ["int", "40"]]));
                let sealed = out["buffers"][1][1].as_str().unwrap();
                assert_eq!(
                    &sealed[..80],
                    "554d3136010008000101000805020001100206000403010002040000120604030105010012050606"
                );
                for fuel in [0, 1, 16, 128, 2048, 3461, 3462, 3463] {
                    let r = im.run(&input(src, cap, fuel)).unwrap();
                    assert_eq!(r.events.len(), fuel as usize);
                    assert!(
                        r.events
                            .iter()
                            .zip(&run.events)
                            .all(|(a, b)| a.site == b.site && a.effect == b.effect)
                    );
                    if fuel < 3463 {
                        assert_eq!(r.fault, Some((run.events[fuel as usize].site, Fault::Fuel)));
                        assert_eq!(
                            compact::parse(&r.result).unwrap()["buffers"][1][1],
                            "a5".repeat(cap)
                        );
                    } else {
                        assert_eq!(r.result, run.result)
                    }
                }
            }
        }
    }
    c.finish()
}

#[test]
fn cli_checks_freshness_pins_and_every_member() {
    let c = Case::new();
    let code = c.0.join("T/code.bin");
    let manifest = c.0.join("T/manifest.trc");
    fs::write(c.0.join("job"), input(SPLIT, 264, 65536)).unwrap();
    let ok = c.cli(&["compile", "S", "T"], 0);
    assert_eq!(ok["detail"], digest(&fs::read(&manifest).unwrap()));
    let compiled = compile(&c.source()).unwrap();
    c.cli(&["map", "S", "T", "layout"], 0);
    let map = fs::read(c.0.join("layout")).unwrap();
    assert_eq!(map, compiled.image().layout().unwrap());
    let index = compact::parse(&map).unwrap();
    let pcs = index["instructions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_u64().unwrap() as usize)
        .collect::<Vec<_>>();
    assert_eq!(&pcs[..3], &[0, 7, 12]);
    assert_eq!(pcs.last(), Some(&compiled.image().bytes().len()));
    assert!(pcs.windows(2).all(|p| p[0] < p[1]));
    assert_eq!(index["entries"].as_array().unwrap().len(), 12);
    assert_eq!(
        index["transitions"].as_array().unwrap().len(),
        compiled.image().sites().len()
    );
    for site in compiled.image().sites() {
        assert!(pcs.binary_search(&site.start).is_ok())
    }
    fs::remove_file(c.0.join("layout")).unwrap();
    let frame = compiled.frame();
    let mut pos = 0;
    for raw in [MANIFEST, SCANNER, COMPILER] {
        assert_eq!(&frame[pos..pos + 8], &(raw.len() as u64).to_le_bytes());
        pos += 8;
        assert_eq!(&frame[pos..pos + raw.len()], raw);
        pos += raw.len();
    }
    assert_eq!(pos, frame.len());
    c.cli(&["compile", "S", "T"], 4);
    c.cli(&["compile", "S", "S/child"], 4);
    c.cli(&["run", "S", "T", "job", "result"], 0);
    let result = fs::read(c.0.join("result")).unwrap();
    assert_eq!(
        result,
        compiled
            .image()
            .run(&input(SPLIT, 264, 65536))
            .unwrap()
            .result
    );
    c.cli(&["run", "S", "T", "job", "result"], 4);
    assert_eq!(fs::read(c.0.join("result")).unwrap(), result);
    let args = ["run", "S", "T", "job", "retry"];
    for target in [&code, &manifest, &c.source().join("scan.trame")] {
        let old = fs::read(target).unwrap();
        let mut bad = old.clone();
        *bad.last_mut().unwrap() ^= 1;
        fs::write(target, bad).unwrap();
        c.cli(&args, 4);
        fs::write(target, old).unwrap();
    }
    let unknown = c.0.join("T/extra");
    fs::write(&unknown, b"keep").unwrap();
    c.cli(&args, 4);
    assert_eq!(fs::read(&unknown).unwrap(), b"keep");
    fs::remove_file(&unknown).unwrap();
    c.cli(&["run", "S", "T", "absent", "retry"], 6);
    fs::write(c.0.join("job"), input(SPLIT, 264, 65537)).unwrap();
    c.cli(&args, 5);
    assert!(!c.0.join("retry").exists());
    for name in ["job", "result", "T/code.bin", "T/manifest.trc"] {
        fs::remove_file(c.0.join(name)).unwrap()
    }
    fs::remove_dir(c.0.join("T")).unwrap();
    c.finish();
}

#[test]
fn scanner_reads_and_end_of_input_through_real_source_bytes() {
    let c = Case::new();
    let mut signatures = Vec::new();
    let scan = compact::parse(SCANNER).unwrap();
    for row in scan["decls"].as_array().unwrap() {
        signatures.push(value!([row[4], row[2], row[3]]));
    }
    signatures.sort_by(|x, y| x[0].as_str().cmp(&y[0].as_str()));
    let manifest = value!({"format":"rivo.systems/1","main":"Scan","modules":[["Scan","scan.trame",digest(SCANNER)]],"signatures":signatures});
    fs::remove_file(c.source().join("encoder.trame")).unwrap();
    fs::write(
        c.source().join("manifest.trc"),
        compact::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    let compiled = compile(&c.source()).unwrap();
    let input = |i: u64, grant: u64, fuel: u64| {
        compact::to_vec(&value!({"args":[["ptr",0,0],["int","1"],["int",i.to_string()]],"buffers":[[1,"41",grant,0]],"format":"rivo.job/1","fuel":fuel})).unwrap()
    };
    let im = compiled.image();
    let trace = im.run(&input(0, 1, 7)).unwrap();
    assert_eq!(trace.result,b"!1 (buffers [[1 '41' 1 0]] format rivo.result/1 returns [[int '65']] status ok ticks 7 trace [[Scan byte_at bound] [Scan byte_at readable] [Scan byte_at widen] [Scan byte_at locate] [Scan byte_at fetch] [Scan byte_at extend] [Scan byte_at found]])");
    for i in [0, 1, 2, u64::MAX] {
        for grant in 0..=1 {
            for fuel in 0..=8 {
                let target = im.run(&input(i, grant, fuel)).unwrap();
                let mut regions = [Region::input(b"A", 1)
                    .unwrap()
                    .restrict(0..grant as usize, 0..0)
                    .unwrap()];
                let mut machine = Machine::<true>::new(&mut regions, fuel).unwrap();
                let p = machine.base(0).unwrap();
                let actual = encoder::v_byte_at(&mut machine, p, 1, i);
                let result = compact::parse(&target.result).unwrap();
                assert_eq!(result["ticks"].as_u64(), Some(machine.ticks()));
                for (e, s) in target.events.iter().zip(machine.trace()) {
                    assert_eq!(im.sites()[e.site].name[2], s.site)
                }
                match actual {
                    Ok((word,)) => {
                        assert_eq!(result["returns"], value!([["int", word.to_string()]]))
                    }
                    Err(reason) => {
                        let (pc, fault) = target.fault.unwrap();
                        if i == 0 && grant == 0 && fuel > 4 {
                            assert_eq!(fault, Fault::Grant);
                            assert_eq!(reason, trame_native_bootstrap::Fault::Access);
                            assert_eq!(im.sites()[pc].name[2], machine.failed_site().unwrap().site)
                        } else {
                            assert_eq!(fault, Fault::Fuel);
                            assert_eq!(reason, trame_native_bootstrap::Fault::Limit);
                            assert!(machine.failed_site().is_none())
                        }
                    }
                }
            }
        }
    }
    fs::remove_file(c.source().join("scan.trame")).unwrap();
    fs::remove_file(c.source().join("manifest.trc")).unwrap();
    fs::remove_dir(c.source()).unwrap();
    fs::remove_dir(c.0).unwrap();
}

#[test]
fn own_emitted_fragments_rebuild_the_next_actual_emitter() {
    use rivo_sys::Frozen;
    // Freeze first. Later stages have no permission to reopen this source.
    let c = Case::new();
    let encoder = Frozen::read(&c.source()).unwrap();
    let seed = encoder.compile(None).unwrap();
    let bytes = include_bytes!("../emit.trame");
    let manifest = value!({"format":"rivo.systems/1","main":"SysEmitter",
        "modules":[["SysEmitter","emit.trame",digest(bytes)]],
        "signatures":[["sys_fragment_contract",["u64","u64","u64"],["u64","u128","u64","u64","u64"]]]});
    let src = c.0.join("emitter");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("emit.trame"), bytes).unwrap();
    fs::write(
        src.join("manifest.trc"),
        compact::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    let closure = Frozen::read(&src).unwrap();
    fs::remove_file(src.join("emit.trame")).unwrap();
    fs::remove_file(src.join("manifest.trc")).unwrap();
    fs::remove_dir(&src).unwrap();
    assert_eq!(closure.compile(Some(&seed)).err().unwrap().code, "sys.seed");

    let mut previous = closure.compile(None).unwrap();
    let binary = previous.image().bytes().to_vec();
    let mapping = previous.image().manifest().unwrap();
    let source_frame = previous.frame();
    println!(
        "self-emitted fragments {} {} {} {}",
        binary.len(),
        digest(&binary),
        digest(&mapping),
        digest(&source_frame)
    );
    for _ in 1..=2 {
        let next = closure.compile(Some(&previous)).unwrap();
        assert_eq!(next.image().bytes(), binary);
        assert_eq!(next.image().manifest().unwrap(), mapping);
        assert_eq!(next.frame(), source_frame);
        let rebuilt = encoder.compile(Some(&next)).unwrap();
        assert_eq!(rebuilt.image().bytes(), seed.image().bytes());
        assert_eq!(
            rebuilt.image().manifest().unwrap(),
            seed.image().manifest().unwrap()
        );
        compare(
            rebuilt.image(),
            &Bootstrap::installed().unwrap(),
            SPLIT,
            IMAGE_CAPACITY,
        );
        previous = next;
    }
    c.finish()
}
