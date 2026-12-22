//! Handwritten finite process doubles. Neither a compiler nor x86 validation.
//! Two separately built executables, no linked auditor, oracle or producer.
use std::{env, fs, process};
fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args == ["stage0"] {
        return;
    }
    assert!(env::var_os("RIVO_AUDIT_POLICY").is_none());
    let request = fs::read_to_string("request.trc").unwrap();
    let token = request
        .split_ascii_whitespace()
        .nth(2)
        .unwrap()
        .trim_matches('\'');
    let mode = fs::read_to_string("host/runtime").unwrap();
    let code = fs::read("compiler/code.bin").unwrap();
    let cwd = env::current_dir().unwrap();
    let names: &[&str] = if cfg!(runner) {
        &["compiler", "job.trc", "actual.trc"]
    } else {
        &["frozen", "compiler", "job.trc", "result.trc"]
    };
    assert_eq!(args.len(), names.len() + 1);
    for (arg, name) in args.iter().skip(1).zip(names) {
        assert_eq!(std::path::Path::new(arg), cwd.join(name));
    }
    if cfg!(runner) {
        assert_eq!(args[0], "run");
        assert_eq!(args.len(), 4);
        assert!(!std::path::Path::new("result.trc").exists());
        if mode == "attempt" {
            // Deliberately swallow a denied launch and try to return success.
            let _ = process::Command::new(env::current_exe().unwrap())
                .arg("stage0")
                .status();
        }
        let job = fs::read_to_string(&args[2]).unwrap();
        let input = job
            .split("buffers [")
            .nth(1)
            .unwrap()
            .split("] [")
            .next()
            .unwrap();
        // The toy transducer is deliberately capable of repeating a wrong byte.
        let byte = match code.as_slice() {
            [0x91] | [0x81] => "91",
            _ => "90",
        };
        let actual = format!(
            "!1 (buffers [{input}] [1 '{byte}' 0 1]] format rivo.result/1 returns [] status ok ticks 2 trace [[Toy emit write] [Toy emit done]])"
        );
        fs::write(&args[3], actual).unwrap();
        if mode == "surplus" { fs::write("unexpected", b"retain this").unwrap(); }
        println!("!1 (code run.observed detail '{token}' status ok)");
    } else {
        assert_eq!(args[0], "check");
        assert_eq!(args.len(), 5);
        let src = fs::read_to_string(std::path::Path::new(&args[1]).join("toy.trame")).unwrap();
        let result = fs::read_to_string(&args[4]).unwrap();
        if !src.contains("[store u8] [out [u8 '144']]")
            || !result.contains("[1 '90' 0 1]")
            || !matches!(code.as_slice(), [0x80] | [0x90])
        {
            println!(
                "!1 (code bad.translation detail '{token} Toy/emit/write expected 90' status reject)"
            );
            process::exit(4)
        }
        match mode.as_str() {
            "staleFail" => {
                println!("!1 (code bad.translation detail 'old witness' status reject)");
                process::exit(4)
            }
            "late" if request.contains("generation 2 ") => {
                println!(
                    "!1 (code divergence detail '{token} {} final-witness' status reject)",
                    "x".repeat(20000)
                );
                process::exit(4)
            }
            "stale" => println!("!1 (code translation.checked detail obsolete status ok)"),
            "extra" => println!("!1 () !1 ()"),
            "false" => println!("!1 (code translation.checked detail '{token}' status reject)"),
            "human" => {
                println!("!1 (code ask_human detail '{token} ambiguity' status unresolved)");
                process::exit(5)
            }
            "delay" => std::thread::sleep(std::time::Duration::from_secs(3)),
            _ => println!("!1 (code translation.checked detail '{token}' status ok)"),
        }
    }
}
