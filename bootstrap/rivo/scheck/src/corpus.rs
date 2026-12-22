//! Test-only byte assembler. Never compiled into the checker or used to select production code.
use super::*;
use std::fs;
const PROGRESS: [u8; 8] = [72, 255, 79, 16, 72, 255, 71, 32];
fn kind(t: Ty) -> u32 {
    match t {
        Ty::Ptr => 1,
        Ty::Bool => 0,
        Ty::U(n) => n.ilog2() - 1,
        Ty::I(n) => n.ilog2() + 4,
    }
}
#[derive(Default)]
struct Fixture {
    b: Vec<u8>,
    labels: Vec<usize>,
    relocs: Vec<(usize, usize)>,
}
impl Fixture {
    fn d(&mut self, n: usize) {
        self.b.extend((n as u32).to_le_bytes())
    }
    fn transfer(&mut self, op: &[u8], to: usize) {
        self.b.extend(op);
        self.relocs.push((self.b.len(), to));
        self.d(0)
    }
    fn trap(&mut self, id: u32, d: usize) {
        self.b.push(184);
        self.b.extend(id.to_le_bytes());
        self.b.push(186);
        self.d(d);
        self.b.extend([15, 11])
    }
    fn copy(&mut self, a: &[Arg]) {
        for (i, item) in a.iter().enumerate() {
            for j in [0, 8] {
                match item {
                    Arg::Const(x, _) => {
                        self.b.extend([72, 184]);
                        self.b.extend(&x.to_le_bytes()[j..j + 8])
                    }
                    Arg::Slot(s, _) => {
                        self.b.extend([72, 139, 135]);
                        self.d(48 + 16 * s + j)
                    }
                }
                self.b.extend([72, 137, 135]);
                self.d(4096 + 16 * i + j)
            }
        }
    }
    fn edge(&mut self, e: &Edge) {
        self.copy(&e.args);
        self.b.extend(PROGRESS);
        self.trap(128, e.args.len());
        self.transfer(&[233], e.pc)
    }
    fn op(&mut self, n: &Node, name: &str) {
        let codes = "add sub mul addw subw mulw div rem and or xor inv shl lsr eq lt le asr cast bits select off pos load store";
        let k = codes.split_whitespace().position(|s| s == name).unwrap() as u32 + 1;
        let t = kind(n.args[0].ty());
        let out = kind(if k == 25 { n.args[1].ty() } else { n.out[0] });
        let d = 48 + 16 * n.dest;
        if matches!(k,9..=11|15..=17) && matches!(t, 0 | 2..=5) {
            self.b.extend([
                72,
                139,
                135,
                0,
                16,
                0,
                0,
                72,
                match k {
                    9 => 35,
                    10 => 11,
                    11 => 51,
                    _ => 59,
                },
                135,
                16,
                16,
                0,
                0,
            ]);
            if k >= 15 {
                self.b.extend([
                    15,
                    match k {
                        15 => 148,
                        16 => 146,
                        _ => 150,
                    },
                    192,
                    15,
                    182,
                    192,
                ]);
            }
            self.b.extend([72, 137, 135]);
            self.d(d);
        } else {
            self.trap(k + t * 256 + out * 65536, d)
        }
    }
    fn assemble(mut self, p: &Program, manifest: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let end = p.code.len();
        self.b.extend([72, 199, 7, 0, 0, 0, 0]);
        self.transfer(&[232], p.entry);
        self.transfer(&[233], end + 1);
        let mut sites = String::from("[host host entry 0 17]");
        for (i, n) in p.code.iter().enumerate() {
            let at = self.b.len();
            self.labels.push(at);
            self.transfer(&[72, 131, 127, 16, 0, 15, 132], end);
            self.copy(&n.args);
            match &n.op {
                Op::Core(k) => {
                    self.op(n, k);
                    self.b.extend(PROGRESS);
                    self.transfer(&[233], i + 1)
                }
                Op::Go(e) => self.edge(e),
                Op::If(a, b) => {
                    self.b.extend([128, 191, 0, 16, 0, 0, 0, 15, 132]);
                    let loc = self.b.len();
                    self.d(0);
                    self.edge(a);
                    let size = (self.b.len() - loc - 4) as u32;
                    self.b[loc..loc + 4].copy_from_slice(&size.to_le_bytes());
                    self.edge(b);
                }
                Op::Call(to) => {
                    self.b.extend(PROGRESS);
                    self.trap(
                        129 + 256 * n.args.len() as u32 + 65536 * n.out.len() as u32,
                        48 + n.dest * 16,
                    );
                    self.transfer(&[232], *to);
                    self.transfer(&[233], i + 1)
                }
                Op::Ret => {
                    self.b.extend(PROGRESS);
                    self.trap(130, n.args.len());
                    self.b.push(195)
                }
            }
            sites.push_str(&format!(" [{} {at} {}]", n.site.join(" "), self.b.len()));
        }
        let tail = self.b.len();
        self.labels.push(tail);
        self.b.extend([72, 199, 7, 1, 0, 0, 0]);
        self.labels.push(self.b.len());
        for (at, label) in self.relocs {
            let d = self.labels[label] as i32 - at as i32 - 4;
            self.b[at..at + 4].copy_from_slice(&d.to_le_bytes())
        }
        let image = format!(
            "!1 (abi rivo.sys-x64/1 base '0000000000010000' code '{}' entry 0 format rivo.sys-image/1 sites [{sites} [host host fuel {tail} {}]] source '{}')",
            hash(&self.b),
            self.b.len(),
            hash(manifest)
        );
        (self.b, image.into_bytes())
    }
}
fn pack(modules: Map<String, Vec<u8>>, manifest: Vec<u8>, job: &str, result: &str) -> Snapshot {
    let p = source::link(&modules, &manifest).unwrap();
    let (code, image) = Fixture::default().assemble(&p, &manifest);
    Snapshot {
        modules,
        manifest,
        image,
        code,
        job: job.as_bytes().into(),
        result: result.as_bytes().into(),
    }
}
fn vector(name: &str, job: &str, result: &str) -> Snapshot {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("vectors")
        .join(name);
    let mut m = Map::new();
    for file in fs::read_dir(dir).unwrap() {
        let f = file.unwrap();
        m.insert(
            f.file_name().into_string().unwrap(),
            fs::read(f.path()).unwrap(),
        );
    }
    let manifest = m.remove("manifest.trc").unwrap();
    pack(m, manifest, job, result)
}
fn tiny(signature: &str, block: &str, job: &str, result: &str) -> Snapshot {
    let b = format!("!s1 (name T entry f decls [[fn f {signature} c [{block}]]])").into_bytes();
    let m = format!(
        "!1 (format rivo.systems/1 main T modules [[T t.trame '{}']] signatures [[c {signature}]])",
        hash(&b)
    );
    pack(
        Map::from([("t.trame".into(), b)]),
        m.into_bytes(),
        job,
        result,
    )
}
const SCAN: &str =
    "!1 (args [[ptr 0 0] [int '1'] [int '0']] buffers [[1 '41' 1 0]] format rivo.job/1 fuel 7)";
const ANSWER: &str = "!1 (buffers [[1 '41' 1 0]] format rivo.result/1 returns [[int '65']] status ok ticks 7 trace [[Scan byte_at bound] [Scan byte_at readable] [Scan byte_at widen] [Scan byte_at locate] [Scan byte_at fetch] [Scan byte_at extend] [Scan byte_at found]])";
fn mutate(s: &mut Snapshot, at: usize) {
    let before = hash(&s.code);
    s.code[at] ^= 1;
    s.image = String::from_utf8(s.image.clone())
        .unwrap()
        .replace(&before, &hash(&s.code))
        .into_bytes();
}
#[test]
fn scanner_both_arms_and_fault() {
    assert_eq!(
        verify(&vector("scan", SCAN, ANSWER)).unwrap().steps.len(),
        7
    );
    let eof = "!1 (buffers [[1 '41' 1 0]] format rivo.result/1 returns [[int '256']] status ok ticks 3 trace [[Scan byte_at bound] [Scan byte_at readable] [Scan byte_at end]])";
    verify(&vector("scan", &SCAN.replace("'1'", "'0'"), eof)).unwrap();
    for (job, status) in [
        (SCAN.replace("41' 1", "41' 0"), "grant"),
        (SCAN.replace("ptr 0 0", "ptr 0 1"), "bounds"),
        (SCAN.replace("fuel 7", "fuel 4"), "fuel"),
    ] {
        let result = format!(
            "!1 (buffers [[1 '41' {} 0]] format rivo.result/1 returns [] status {status} ticks 4 trace [[Scan byte_at bound] [Scan byte_at readable] [Scan byte_at widen] [Scan byte_at locate]])",
            u8::from(status != "grant")
        );
        let run = verify(&vector("scan", &job, &result)).unwrap();
        assert_eq!(run.fault_pc, Some(4));
    }
}
#[test]
fn changes_with_fresh_digests() {
    let mut s = vector("scan", SCAN, ANSWER);
    // Every single-byte one-bit perturbation on the complete smaller Echo object, including never-taken fuel.
    let mut echo = vector(
        "echo",
        "!1 (args [[int '7']] buffers [] format rivo.job/1 fuel 1)",
        "!1 (buffers [] format rivo.result/1 returns [[int '7']] status ok ticks 1 trace [[Echo run done]])",
    );
    verify(&echo).unwrap();
    for i in 0..echo.code.len() {
        for bit in 0..8 {
            let mut code = echo.code.clone();
            code[i] ^= 1 << bit;
            let image = String::from_utf8(echo.image.clone())
                .unwrap()
                .replace(&hash(&echo.code), &hash(&code));
            let p = source::link(&echo.modules, &echo.manifest).unwrap();
            assert!(
                machine::decode(image.as_bytes(), &code, &p, &echo.manifest).is_err(),
                "accepted {i}:{bit}"
            );
        }
    }
    echo.modules.get_mut("echo.trame").unwrap().push(b' ');
    assert_eq!(verify(&echo).unwrap_err().code, "module-digest");
    for (pattern, offset) in [
        (&[0x0f, 0x92, 0xc0][..], 1),
        (&[0x48, 0x8b, 0x87][..], 3),
        (&[0x0f, 0x0b][..], 0),
        (&[0x48, 0xff, 0x47, 32][..], 3),
        (&[128, 191, 0, 16, 0, 0, 0, 15, 132][..], 9),
    ] {
        let i = s
            .code
            .windows(pattern.len())
            .position(|v| v == pattern)
            .unwrap()
            + offset;
        mutate(&mut s, i);
        assert!(verify(&s).is_err());
        mutate(&mut s, i);
    }
    s.image = String::from_utf8(s.image)
        .unwrap()
        .replace("byte_at end", "byte_at alien")
        .into_bytes();
    assert_eq!(verify(&s).unwrap_err().code, "site");
    for change in [
        ANSWER.replace("ticks 7", "ticks 6"),
        ANSWER.replace(" bound", " bogus"),
        ANSWER.replace("'41'", "'40'"),
        ANSWER.replace("'65'", "'64'"),
    ] {
        assert!(verify(&vector("scan", SCAN, &change)).is_err())
    }
}

#[test]
fn encoder_real_dependency_and_word() {
    let input = b"!u1\nret 0 0 0\n";
    let hex = input.iter().fold(String::new(), |mut s, v| {
        use std::fmt::Write;
        write!(s, "{v:02x}").unwrap();
        s
    });
    let job = format!(
        "!1 (args [[ptr 0 0] [int '{}'] [ptr 1 0] [int '12']] buffers [[{} '{hex}' {} 0] [12 '' 12 12]] format rivo.job/1 fuel 10000)",
        input.len(),
        input.len(),
        input.len()
    );
    let mut s = vector("encoder", &job, "");
    let p = source::link(&s.modules, &s.manifest).unwrap();
    let j = input::job(&s.job, &p).unwrap();
    let a = model::run(&p, &j).unwrap();
    assert_eq!(a.status, "ok");
    assert_eq!(a.returns, [0, 12]);
    assert_eq!(a.buffers[1].bytes.as_slice(), b"UM16\x01\0\x01\0\x12\0\0\0");
    let trace = a
        .steps
        .iter()
        .map(|step| format!("[{}]", p.code[step.pc].site.join(" ")))
        .collect::<Vec<_>>()
        .join(" ");
    s.result=format!("!1 (buffers [[{} '{hex}' {} 0] [12 '554d31360100010012000000' 12 12]] format rivo.result/1 returns [[int '0'] [int '12']] status ok ticks {} trace [{trace}])",input.len(),input.len(),a.steps.len()).into_bytes();
    let r = verify(&s).unwrap();
    assert_eq!(
        r.steps
            .iter()
            .filter(|x| x.memory.as_ref().is_some_and(|e| e.write))
            .count(),
        2
    );
    let manifest = String::from_utf8(s.manifest.clone()).unwrap();
    let missing = manifest.replace("byte_at_contract", "alien");
    assert!(source::link(&s.modules, missing.as_bytes()).is_err());
    let mut wrong = s.modules.clone();
    wrong.remove("scan.trame");
    assert!(source::link(&wrong, &s.manifest).is_err());
    s.manifest.push(b' ');
    assert_eq!(verify(&s).unwrap_err().code, "digest");
}
#[test]
fn store_identity_and_sparse() {
    let j = "!1 (args [[ptr 0 0] [ptr 1 0]] buffers [[1 '00' 1 1] [1 '00' 1 1]] format rivo.job/1 fuel 3)";
    let block = "[b [[x ptr] [y ptr]] [[write [] [store u8] [y [u8 '9']]] [same [[b bool]] [eq] [x y]]] [done ret [b]]]";
    let ans = "!1 (buffers [[1 '00' 1 1] [1 '09' 1 1]] format rivo.result/1 returns [[bool -]] status ok ticks 3 trace [[T f write] [T f same] [T f done]])";
    let build = |job: &str, result: &str| tiny("[ptr ptr] [bool]", block, job, result);
    let s = build(j, ans);
    assert_eq!(verify(&s).unwrap().steps[0].memory.as_ref().unwrap().ptr, 1);
    let mut alias = build(&j.replace("ptr 1", "ptr 0"), ans);
    assert!(verify(&alias).is_err());
    alias.result = ans
        .replace("[1 '00' 1 1] [1 '09'", "[1 '09' 1 1] [1 '00'")
        .replace("bool -", "bool +")
        .into_bytes();
    verify(&alias).unwrap();
    let changed = ans.replace("'09'", "'00'");
    assert_eq!(verify(&build(j, &changed)).unwrap_err().code, "effects");
    let sparse = j
        .replace("ptr 1 0", "ptr 1 1")
        .replace("[1 '00' 1 1]", "[2 '' 2 2]");
    assert_eq!(verify(&build(&sparse, ans)).unwrap_err().code, "sparse");
    // Rebind both halves of a pointer to another slot with the same initial byte.
    let mut wrong = build(j, ans);
    let before = hash(&wrong.code);
    wrong.code[31] = 48;
    wrong.code[45] = 56;
    wrong.image = String::from_utf8(wrong.image.clone())
        .unwrap()
        .replace(&before, &hash(&wrong.code))
        .into_bytes();
    assert!(verify(&wrong).is_err());
}
#[test]
fn rollback_and_prefix() {
    let block = "[b [[x ptr]] [[store [] [store u8] [x [u8 '9']]] [load [[v u8]] [load u8] [x]]] [end ret [v]]]";
    let j = "!1 (args [[ptr 0 0]] buffers [[1 '00' 0 1]] format rivo.job/1 fuel 5)";
    let ans = "!1 (buffers [[1 '00' 0 1]] format rivo.result/1 returns [] status grant ticks 1 trace [[T f store]])";
    let s = tiny("[ptr] [u8]", block, j, ans);
    let r = verify(&s).unwrap();
    assert_eq!(r.buffers[0].bytes, [9]);
    assert_eq!(r.fault_pc, Some(1));
    let committed = tiny("[ptr] [u8]", block, j, &ans.replace("'00'", "'09'"));
    assert_eq!(verify(&committed).unwrap_err().code, "effects");
}
#[test]
fn faults_and_bounds() {
    for (op, ty, x, y, fault) in [
        ("div", "i8", "-128", "-1", "overflow"),
        ("rem", "i8", "-128", "-1", "overflow"),
        (
            "add",
            "u128",
            "340282366920938463463374607431768211455",
            "1",
            "overflow",
        ),
        ("shl", "u8", "1", "8", "shift"),
        ("div", "u64", "1", "0", "division-by-zero"),
    ] {
        let block =
            format!("[b [] [[step [[z {ty}]] [{op}] [[{ty} '{x}'] [{ty} '{y}']]]] [done ret [z]]]");
        let answer = format!(
            "!1 (buffers [] format rivo.result/1 returns [] status {fault} ticks 0 trace [])"
        );
        verify(&tiny(
            &format!("[] [{ty}]"),
            &block,
            "!1 (args [] buffers [] format rivo.job/1 fuel 2)",
            &answer,
        ))
        .unwrap();
    }
}
#[test]
fn bounded_all_echo_inputs() {
    let s = vector("echo", "", "");
    let p = source::link(&s.modules, &s.manifest).unwrap();
    let image = machine::decode(&s.image, &s.code, &p, &s.manifest).unwrap();
    for x in 0..=255 {
        for fuel in 0..=1 {
            let j = Job {
                args: vec![x],
                buffers: vec![],
                fuel,
            };
            let a = model::run(&p, &j).unwrap();
            let b = machine::execute(&image, &j).unwrap();
            assert_eq!(a, b);
            assert_eq!(a.steps.len() as u64, fuel);
            if fuel == 1 {
                assert_eq!(a.returns, [x])
            } else {
                assert_eq!(a.status, "fuel")
            }
        }
    }
}
#[test]
fn reject_transport_and_malformed_dead_arms() {
    for text in [
        "!1 (a 1 '\\u{61}' 2)",
        "!1 [1[]]",
        "!1 18446744073709551616",
        "!1 0 1",
        "!1 '\\u{d800}'",
        "!s1 ()",
        "{}",
    ] {
        assert!(compact::parse(text.as_bytes()).is_err());
    }
    let s = vector("scan", SCAN, ANSWER);
    for (old, new) in [
        ("[eof []]", "[eof [s]]"),
        ("[u16 '256']", "[u16 '65536']"),
        ("end ret", "found ret"),
        ("[load u8]", "[unknown]"),
    ] {
        let mut m = s.modules.clone();
        let b = m.get_mut("scan.trame").unwrap();
        let before = hash(b);
        *b = String::from_utf8(b.clone())
            .unwrap()
            .replace(old, new)
            .into_bytes();
        assert_ne!(hash(b), before);
        let manifest = String::from_utf8(s.manifest.clone())
            .unwrap()
            .replace(&before, &hash(b));
        assert!(source::link(&m, manifest.as_bytes()).is_err())
    }
}

#[test]
fn arithmetic_and_bit_patterns() {
    let job = "!1 (args [] buffers [] format rivo.job/1 fuel 2)";
    for (op, t, x, u, y, answer) in [
        ("add", "i8", "-4", "i8", "1", "-3"),
        ("mul", "i16", "-2", "i16", "-3", "6"),
        ("sub", "i32", "0", "i32", "1", "-1"),
        ("addw", "u8", "255", "u8", "1", "0"),
        ("subw", "i8", "-128", "i8", "1", "127"),
        ("mulw", "u16", "65535", "u16", "3", "65533"),
        ("div", "i64", "-7", "i64", "3", "-2"),
        ("rem", "i128", "-7", "i128", "3", "-1"),
        ("lsr", "i8", "-1", "u8", "1", "127"),
        ("asr", "i16", "-3", "u8", "1", "-2"),
        (
            "shl",
            "u128",
            "1",
            "u8",
            "127",
            "170141183460469231731687303715884105728",
        ),
        ("xor", "u64", "255", "u64", "15", "240"),
        ("and", "u16", "13", "u16", "6", "4"),
        ("or", "u8", "160", "u8", "15", "175"),
    ] {
        let b = format!("[s [] [[op [[r {t}]] [{op}] [[{t} '{x}'] [{u} '{y}']]]] [end ret [r]]]");
        let ans = format!(
            "!1 (buffers [] format rivo.result/1 returns [[int '{answer}']] status ok ticks 2 trace [[T f op] [T f end]])"
        );
        verify(&tiny(&format!("[] [{t}]"), &b, job, &ans)).unwrap();
    }
    let b = "[s [] [[a [[v i64]] [cast i64] [[i8 '-1']]] [b [[w u64]] [bits u64] [v]] [c [[z u64]] [select] [[bool +] w [u64 '0']]]] [d ret [z]]]";
    let ans = "!1 (buffers [] format rivo.result/1 returns [[int '18446744073709551615']] status ok ticks 4 trace [[T f a] [T f b] [T f c] [T f d]])";
    verify(&tiny("[] [u64]", b, &job.replace("fuel 2", "fuel 4"), ans)).unwrap();
}

#[test]
fn multibyte_grants_alignment_and_initialization() {
    let b = "[s [[p ptr]] [[write [] [store u16] [p [u16 '4660']]] [read [[r u16]] [load u16] [p]]] [end ret [r]]]";
    let j = "!1 (args [[ptr 0 0]] buffers [[4 '' 2 2]] format rivo.job/1 fuel 3)";
    let ans = "!1 (buffers [[4 '3412' 2 2]] format rivo.result/1 returns [[int '4660']] status ok ticks 3 trace [[T f write] [T f read] [T f end]])";
    let r = verify(&tiny("[ptr] [u16]", b, j, ans)).unwrap();
    assert_eq!(r.steps[0].memory.as_ref().unwrap().bytes, [52, 18]);
    for (offset, grant, status) in [(1, 4, "alignment"), (0, 1, "grant"), (4, 4, "bounds")] {
        let job = j
            .replace("ptr 0 0", &format!("ptr 0 {offset}"))
            .replace("2 2]", &format!("2 {grant}]"));
        let ans = format!(
            "!1 (buffers [[4 '' 2 {grant}]] format rivo.result/1 returns [] status {status} ticks 0 trace [])"
        );
        verify(&tiny("[ptr] [u16]", b, &job, &ans)).unwrap();
    }
    let b = "[s [[p ptr]] [[read [[r u16]] [load u16] [p]]] [end ret [r]]]";
    let ans = "!1 (buffers [[4 '' 2 2]] format rivo.result/1 returns [] status uninitialized ticks 0 trace [])";
    verify(&tiny("[ptr] [u16]", b, j, ans)).unwrap();
}

#[test]
fn manually_mapped_load_and_unknown_service() {
    // One external byte read and one return. Independent of Fixture, including the displacements.
    let src=b"!s1 (name T entry f decls [[fn f [ptr] [u8] c [[s [[p ptr]] [[load [[v u8]] [load u8] [p]]] [end ret [v]]]]]])";
    let manifest = format!(
        "!1 (format rivo.systems/1 main T modules [[T t.trame '{}']] signatures [[c [ptr] [u8]]])",
        hash(src)
    )
    .into_bytes();
    let code = vec![
        72, 199, 7, 0, 0, 0, 0, 232, 5, 0, 0, 0, 233, 131, 0, 0, 0, 72, 131, 127, 16, 0, 15, 132,
        113, 0, 0, 0, 72, 139, 135, 48, 0, 0, 0, 72, 137, 135, 0, 16, 0, 0, 72, 139, 135, 56, 0, 0,
        0, 72, 137, 135, 8, 16, 0, 0, 184, 24, 1, 2, 0, 186, 64, 0, 0, 0, 15, 11, 72, 255, 79, 16,
        72, 255, 71, 32, 233, 0, 0, 0, 0, 72, 131, 127, 16, 0, 15, 132, 49, 0, 0, 0, 72, 139, 135,
        64, 0, 0, 0, 72, 137, 135, 0, 16, 0, 0, 72, 139, 135, 72, 0, 0, 0, 72, 137, 135, 8, 16, 0,
        0, 72, 255, 79, 16, 72, 255, 71, 32, 184, 130, 0, 0, 0, 186, 1, 0, 0, 0, 15, 11, 195, 72,
        199, 7, 1, 0, 0, 0,
    ];
    let image=format!("!1 (abi rivo.sys-x64/1 base '0000000000010000' code '{}' entry 0 format rivo.sys-image/1 sites [[host host entry 0 17] [T f load 17 81] [T f end 81 141] [host host fuel 141 148]] source '{}')",hash(&code),hash(&manifest)).into_bytes();
    let mut s=Snapshot{modules:Map::from([("t.trame".into(),src.to_vec())]),manifest,code,image,
       job:b"!1 (args [[ptr 0 0]] buffers [[1 'a5' 1 0]] format rivo.job/1 fuel 2)".to_vec(),
       result:b"!1 (buffers [[1 'a5' 1 0]] format rivo.result/1 returns [[int '165']] status ok ticks 2 trace [[T f load] [T f end]])".to_vec()};
    verify(&s).unwrap();
    let before = hash(&s.code);
    s.code[57] = 127;
    s.image = String::from_utf8(s.image)
        .unwrap()
        .replace(&before, &hash(&s.code))
        .into_bytes();
    assert_eq!(verify(&s).unwrap_err().code, "service");
}

#[test]
fn module_closure_and_exact_wrapper_reservations() {
    let a = b"!s1 (name A entry f decls [[fn f [] [] a [[start [] [] [end ret []]]]]])".to_vec();
    let t = b"!s1 (name T entry g decls [[fn g [] [] b [[start [] [] [end ret []]]]]])".to_vec();
    let mut modules = Map::from([("a.trame".into(), a.clone()), ("t.trame".into(), t.clone())]);
    let manifest = |t: &[u8]| {
        format!("!1 (format rivo.systems/1 main T modules [[A a.trame '{}'] [T t.trame '{}']] signatures [[a [] []] [b [] []]])", hash(&a), hash(t)).into_bytes()
    };
    assert_eq!(
        source::link(&modules, &manifest(&t)).unwrap_err().code,
        "module-surplus"
    );
    let t = b"!s1 (name T entry g decls [[import f procedure a] [fn g [] [] b [[start [] [[call [] [call f] []]] [end ret []]]]]])".to_vec();
    modules.insert("t.trame".into(), t.clone());
    source::link(&modules, &manifest(&t)).unwrap();
    for site in ["entry", "fuel"] {
        let m = format!(
            "!s1 (name host entry host decls [[fn host [] [] c [[start [] [] [{site} ret []]]]]])"
        )
        .into_bytes();
        let manifest = format!("!1 (format rivo.systems/1 main host modules [[host host.trame '{}']] signatures [[c [] []]])",hash(&m)).into_bytes();
        let e = source::link(&Map::from([("host.trame".into(), m)]), &manifest).unwrap_err();
        assert_eq!((e.status, e.code), ("unresolved", "wrapper-site"));
    }
    let m = b"!s1 (name host entry ordinary decls [[fn ordinary [] [] c [[start [] [] [entry ret []]]]]])".to_vec();
    let manifest = format!("!1 (format rivo.systems/1 main host modules [[host host.trame '{}']] signatures [[c [] []]])",hash(&m)).into_bytes();
    source::link(&Map::from([("host.trame".into(), m)]), &manifest).unwrap();
}
