//! Render a saved compact timing record. Always report every row and keep the raw samples.
#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};
use trame_wire::compact::{Value, from_slice};

fn number(v: &Value) -> u64 {
    v.as_u64().unwrap()
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn quartiles(data: &[f64]) -> [f64; 3] {
    assert!(data.len() >= 4 && data.len().is_multiple_of(4));
    let mut list = data.to_vec();
    list.sort_by(f64::total_cmp);
    [1, 2, 3].map(|i| {
        let k = list.len() * i / 4;
        (list[k - 1] + list[k]) / 2.0
    })
}
fn timing(data: &[f64]) -> String {
    let [a, b, c] = quartiles(data);
    format!("{b:.2} ({a:.2}–{c:.2})")
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (path, scans) = match args.as_slice() {
        [path] => (path, false),
        [flag, path] if flag == "--scans" => (path, true),
        _ => panic!("expected [--scans] FILE.trc"),
    };
    let bytes = std::fs::read(path).unwrap();
    let data: Value = from_slice(&bytes).unwrap();
    assert_eq!(text(&data["format"]), "trame.collection-timing/1");
    assert_eq!(text(&data["order"]), "alternate-starting-trame");
    let cols = data["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(text)
        .collect::<Vec<_>>();
    assert_eq!(cols, ["trameNs", "rustNs"]);
    let pairs = number(&data["pairs"]);
    let mut groups = BTreeMap::new();
    let mut sizes = BTreeSet::new();
    let mut ahead = 0;
    let mut total = 0;
    let mut names = BTreeSet::new();
    for row in data["rows"].as_array().unwrap() {
        let id = text(&row["structure"]);
        let rust = text(&row["rust"]);
        let n = number(&row["size"]);
        let ops = number(&row["operations"]) as f64;
        let ticks = number(&row["trameTicks"]) as f64;
        assert!(ops > 0.0 && ticks > 0.0);
        let samples = row["nanoseconds"].as_array().unwrap();
        assert_eq!(samples.len() as u64, pairs);
        let (mut a, mut b, mut ratios) = (vec![], vec![], vec![]);
        for pair in samples {
            let ab = pair.as_array().unwrap();
            assert_eq!(ab.len(), 2);
            let x = number(&ab[0]) as f64;
            let y = number(&ab[1]) as f64;
            assert!(x > 0.0 && y > 0.0);
            a.push(x / ops);
            b.push(y / ops);
            ratios.push(x / y);
        }
        let ratio = quartiles(&ratios)[1];
        total += 1;
        if ratio < 1.0 {
            ahead += 1
        }
        names.insert(id);
        assert!(sizes.insert((id, rust, n)));
        groups.entry((id, rust)).or_insert_with(Vec::new).push((
            n,
            timing(&a),
            timing(&b),
            ratio,
            ticks / ops,
            text(&row["workload"]),
        ));
    }
    println!("# Paired collection measurements\n");
    println!(
        "Trame had the lower median paired time in {ahead} of {total} comparisons across {} named structures and interfaces. Each row uses {pairs} alternating pairs. Timings are median nanoseconds per operation, with the middle 50% in parentheses. A ratio above 1 means Trame took longer. Ratios are computed within pairs before taking the median.\n",
        names.len()
    );
    if scans {
        assert_eq!(names, BTreeSet::from(["vector", "weighted_csr"]));
        assert_eq!(groups.len(), 8);
        assert_eq!(total, 32);
        assert_eq!(pairs, 20);
        println!(
            "Each operation is one first-match search or minimum-frontier selection over resident inputs. Construction is excluded. Both sides consume the complete returned tuple.\n"
        );
    } else {
        println!(
            "Graph operations include validation and a complete traversal for CSR, a complete shortest-path or topological run for weighted CSR and construction, closure and edge count for dense graphs. Sparse-table builds include one complete construction and consuming the table. Other rows average the operations in the indicated workload. See the [method](../../README.md) and [raw samples](samples.trc).\n"
        );
    }
    println!(
        "| Trame | Rust equivalent | Size | Trame ns | Rust ns | Trame / Rust | Ticks per op |"
    );
    println!("|---|---|---:|---:|---:|---:|---:|");
    let mut tasks = BTreeSet::new();
    for ((id, rust), mut rows) in groups {
        rows.sort_by_key(|r| r.0);
        if scans {
            assert!(rows.iter().map(|r| r.0).eq([32, 512, 4096, 32768]));
            assert!(rows.iter().all(|r| r.5 == rows[0].5));
        } else {
            assert_eq!(rows.len(), 2);
        }
        for (n, a, b, ratio, ticks, task) in rows {
            println!(
                "| \x60{id}\x60 | \x60{rust}\x60 | {n} | {a} | {b} | {ratio:.2}× | {ticks:.1} |"
            );
            tasks.insert((id, task));
        }
    }
    println!("\n## Workloads\n");
    for (id, task) in tasks {
        println!("- \x60{id}\x60 uses {task}.")
    }
    println!(
        "\nThe executable SHA-256 is \x60{}\x60. Built with \x60{}\x60 for \x60{}\x60.",
        text(&data["executableSha256"]),
        text(&data["rustc"]),
        text(&data["target"])
    );
}
