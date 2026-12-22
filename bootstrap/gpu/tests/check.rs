use std::{
    io::Write,
    process::{Command, Stdio},
};
use trame_gpu::compile;

const SOURCE:&str="!g1 (name sample_program bindings [[words a 512] [image b]] entries [[vertex start] [fragment use_word]]
 decls [
  [fn start [index i32 element i32] f4 [
   [let t [float [and index 1]]]
   [ret [f4 t [sub f1 t] f0 f1]]
  ]]
  [fn eval [u f2 i i32] f2 [
   [let v [float [get a i]]]
   [for j 0 3 [[set v [add v [float j]]]]]
   [if [lt v f2] [[set v [mul v f0.5]]] [[set v [sub v f0.1]]]]
   [ret [add [sat u] v]]
  ]]
  [fn use_word [position f2 instance i32] f4 [
   [let p [eval position instance]]
   [if [lt p.x f0] [[ret [f4 f0]]]]
   [let t [sample b p f0]]
   [ret [select [gt p.y f0] t [f4 t.xy f0 f1]]]
  ]]
 ])";

#[test]
fn multi_entry_module_passes_independent_instruction_validation() {
    let module = compile(SOURCE.as_bytes()).unwrap();
    assert!(module.entries[0].reads.is_empty());
    assert_eq!(
        module.entries[1]
            .reads
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["a", "b"]
    );
    let mut child = Command::new("spirv-val")
        .args(["--target-env", "vulkan1.2", "-"])
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Vulkan SDK spirv-val");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&module.bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
#[test]
fn malformed_programs_are_refused_before_code_is_available() {
    for (from, to) in [
        ("!g1 ", "!k1 "),
        ("[image b]", "[image a]"),
        ("a 512", "a 0"),
        ("[fragment use_word]", "[fragment start]"),
        ("[fragment use_word]", "[vertex use_word]"),
        ("[eval position instance]", "[eval position position]"),
        ("eval", "xy"),
        ("eval position instance", "use_word position instance"),
        ("[sample b p f0]", "[sample a p f0]"),
        ("t.xy", "t.zzzzz"),
        ("[float j]", "[float instance]"),
        ("0 3", "0 1000"),
        ("[set v [add v [float j]]]", "[set j 1]"),
        ("[get a i]", "[get a f1]"),
        ("[sat u]", "[unknown u]"),
        ("[sat u]", "[add u 1]"),
        ("[mul v f0.5]", "[mul v fNaN]"),
        ("[f4 f0]", "[f2 f1]"),
        ("[ret [add [sat u] v]]", "[let h v]"),
        ("name sample_program", "name demo extra 1"),
    ] {
        let mutant = SOURCE.replace(from, to);
        assert_ne!(mutant, SOURCE);
        assert!(compile(mutant.as_bytes()).is_err(), "accepted {to}");
    }
}
