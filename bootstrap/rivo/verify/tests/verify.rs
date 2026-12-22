use rivo_verify::*;
use serde::Deserialize;
use trame_checker_data as wire;
const SPLIT: &[u8] = include_bytes!("../../../../examples/split.trame");
const VECTORS: &[u8] = include_bytes!(
    "../../../../progress/provisional/isa-models/rvmodel-02/work/tests/lowering.trc"
);
#[derive(Deserialize)]
struct Public {
    regions: Vec<Region>,
    mutants: Vec<Mutation>,
}
#[derive(Deserialize)]
struct Region {
    id: String,
    image: String,
    profile: String,
    pins: Vec<(usize, String)>,
    paths: [Vec<usize>; 2],
}
#[derive(Deserialize)]
struct Mutation {
    id: String,
    region: String,
    patch: Option<(usize, String)>,
    ticks: Option<[u8; 2]>,
}
fn public() -> Public {
    wire::from_slice(VECTORS).unwrap()
}
fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}
fn unit(source: &[u8], post: &[u8], profile: &str, pins: &[(usize, String)]) -> Closure {
    let pins = wire::to_string(pins).unwrap();
    let plan = format!(
        "!1 (base '0000000000010000' format rivo.m2/1 pins {} profile {profile})",
        &pins[3..]
    );
    Closure::from([
        ("source.trame".into(), source.to_vec()),
        ("source.um16".into(), image(source).unwrap()),
        ("post.trame".into(), post.to_vec()),
        ("plan.trc".into(), plan.into_bytes()),
    ])
}
fn sealed(u: &Closure, profile: &str, hex: &str, rows: &str) -> Closure {
    let code = bytes(hex);
    let target = format!("!1 (format rivo.target/1 profile {profile} rows [{rows}])");
    let map = format!(
        "!1 (base '0000000000010000' format rivo.map/1 plan '{}' post '{}' profile {profile} source '{}' spans [[64 0 {}]] um16 '{}')",
        hash(&u["plan.trc"]),
        hash(&u["post.trame"]),
        hash(&u["source.trame"]),
        code.len(),
        hash(&u["source.um16"])
    );
    Closure::from([
        ("code.bin".into(), code),
        ("target.trc".into(), target.into_bytes()),
        ("map.trc".into(), map.into_bytes()),
    ])
}
fn witness(r: &Region, hex: &str, pinned: bool) -> (Closure, Closure) {
    let u = unit(SPLIT, SPLIT, &r.profile, if pinned { &r.pins } else { &[] });
    let names = match r.id.as_str() {
        "rv-split" => "addi slli bltu sub addi addi jal addi addi addi",
        "rv-mask" => "addi slli sltu addi and sub and addi",
        "arm-split" => "movz subs b.cond sub orr movz b movz movz movz",
        "x86-split" => "cmp ja mov sub mov mov jmp mov mov mov",
        _ => panic!(),
    };
    let mut pc = 0;
    let rows = names
        .split(' ')
        .enumerate()
        .map(|(i, name)| {
            let len = if r.id == "x86-split" {
                [6, 2, 5, 2, 2, 5, 2, 5, 5, 5][i]
            } else {
                4
            };
            let row = format!("[{pc} {name} '{}']", &hex[pc * 2..(pc + len) * 2]);
            pc += len;
            row
        })
        .collect::<Vec<_>>()
        .join(" ");
    let out = sealed(&u, &r.profile, hex, &rows);
    (u, out)
}
fn custom(src: &[u8], post: &[u8], p: &str, hex: &str) -> Result<Report> {
    let u = unit(src, post, p, &[]);
    let rows = disassemble(Profile::parse(p)?, &bytes(hex))?
        .iter()
        .map(|x| {
            format!(
                "[{} {} '{}']",
                x.pc,
                x.mnemonic,
                &hex[x.pc * 2..(x.pc + x.size) * 2]
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    check_bytes(&u, &sealed(&u, p, hex, &rows))
}

#[test]
fn public_regions_and_all_mutants() {
    let data = public();
    assert_eq!((data.regions.len(), data.mutants.len()), (4, 12));
    for r in &data.regions {
        let (u, out) = witness(r, &r.image, true);
        let report = check_bytes(&u, &out).unwrap();
        assert_eq!(report.cuts.len(), 2);
        for (i, c) in report.cuts.iter().enumerate() {
            assert_eq!(c.binary.iter().map(|x| x.0).collect::<Vec<_>>(), r.paths[i]);
            assert_eq!((c.lo, c.hi, c.ticks), [(0, 2048, 6), (2049, 65535, 5)][i]);
        }
        assert_eq!(report.stages.len(), 7);
        for s in &report.stages[..5] {
            assert_eq!(s.inputs, 65536);
            assert_eq!(s.inventory.len(), s.witnesses.len())
        }
        for k in 0..=65535usize {
            let x = k as u64;
            assert_eq!(
                report.results[k],
                if x <= 2048 {
                    [0, x, 2048 - x]
                } else {
                    [1, 0, 0]
                }
            );
        }
        if r.profile == "rv64i/1" {
            rv_crosscheck(&report, &u, &out)
        }
        for m in data.mutants.iter().filter(|m| m.region == r.id) {
            let mut h = r.image.clone();
            let mut claims = Claims {
                cuts: report.cuts.clone(),
                results: vec![],
            };
            if let Some((at, change)) = &m.patch {
                h.replace_range(at * 2..(at * 2 + change.len()).min(h.len()), change)
            }
            if let Some(t) = m.ticks {
                for (row, n) in claims.cuts.iter_mut().zip(t) {
                    row.ticks = n
                }
            }
            let (a, b) = witness(r, &h, true);
            let issue = check_evidence(&a, &b, Some(&claims)).unwrap_err();
            println!("{} {} {}", m.id, issue.code, issue.detail);
            let (code, detail) = match m.id.as_str() {
                "rv-clobber" => ("clobber", "pc 0"),
                "rv-order" => ("result", "input 1 "),
                "rv-jump" => ("path", "input 0 "),
                "rv-no-multiply" | "x86-trailing" => ("encoding", "pc "),
                "x86-bad-edge" => ("destination", "pc 6"),
                "arm-bad-bound" => ("result", "input 0 "),
                "arm-pin" => ("pin", "pc 8"),
                "arm-unknown" => ("undefined", "pc 4"),
                "x86-unknown" => ("undefined", "pc 0"),
                "source-ticks" => ("ticks", "input 2049 "),
                "x86-equal-move" => {
                    let (a, b) = witness(r, &h, false);
                    check_evidence(&a, &b, Some(&claims)).unwrap();
                    ("pin", "pc 15")
                }
                _ => panic!("unrecognized public mutation"),
            };
            assert_eq!(issue.code, code, "{}", m.id);
            assert!(issue.detail.contains(detail));
        }
    }
}

fn rv_crosscheck(r: &Report, u: &Closure, out: &Closure) {
    use trame_isa_models as rv;
    let path = |p: &Path, scale| {
        p.iter()
            .map(|&(pc, e)| rv::NativeStep {
                offset: pc * scale,
                edge: match e {
                    Edge::Next => rv::Edge::Next,
                    Edge::End => rv::Edge::End,
                    Edge::Jump => rv::Edge::Jump,
                    Edge::Taken => rv::Edge::Taken,
                    Edge::Fallthrough => rv::Edge::Fallthrough,
                },
            })
            .collect()
    };
    let image = out["code.bin"].clone();
    let subject = rv::Subject {
        source: u["source.um16"].clone(),
        symbolic: rv::rv::decode(&image).unwrap(),
        max_ticks: 64,
        package: rv::Package {
            profile: "rv64i/1".into(),
            model: rv::MODEL.into(),
            asset: "code".into(),
            asset_count: 1,
            base: 0x10000,
            alignment: 4,
            entry: 0,
            end: image.len(),
            loaded: image.clone(),
            image,
            clobbers: r
                .clobbers
                .iter()
                .copied()
                .filter(|&x| Profile::Rv.scratch(x))
                .collect(),
            pins: vec![],
        },
        rows: r
            .cuts
            .iter()
            .map(|c| rv::Row {
                lo: c.lo,
                hi: c.hi,
                source: c.source.clone(),
                symbolic: path(&c.target, 4),
                binary: path(&c.binary, 1),
                outputs: [10, 11, 12],
            })
            .collect(),
    };
    let other = rv::check(&subject).unwrap();
    assert_eq!(other.inputs, 65536);
    assert_eq!(other.image_sha256, r.image);
    other.revalidate(&subject).unwrap()
}

mod adversarial;
mod chapter;
mod process;
