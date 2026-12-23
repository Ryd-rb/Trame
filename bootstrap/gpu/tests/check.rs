use std::{
    io::Write,
    process::{Command, Stdio},
};
// Keep the historical mutation corpus; only migrated revision 2 reaches the compiler.
fn compile(bytes: &[u8]) -> Result<trame_gpu::Module, String> {
    trame_gpu::compile(trame_source::migrate(bytes)?.as_bytes())
}
fn translation(bytes: &[u8], words: &[u32]) -> Result<trame_gpu::audit::Correspondence, String> {
    trame_gpu::audit::translation(trame_source::migrate(bytes)?.as_bytes(), words)
}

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
    validate(&module.bytes());
}

#[test]
fn word_extent_is_bounded_in_source_and_in_binary_layout() {
    use trame_gpu::{Resource, audit::check_module};

    let program = |n: u32| SOURCE.replace("words a 512", &format!("words a {n}"));
    for n in [16_777_217, 33_554_432] {
        let source = program(n);
        let module = compile(source.as_bytes()).unwrap();
        assert_eq!(module.bindings[0].resource, Resource::Words(n));
        check_module(&module.words, &module.bindings, &module.entries).unwrap();
        translation(source.as_bytes(), &module.words).unwrap();
    }
    assert!(compile(program(33_554_433).as_bytes()).is_err());

    // Forge matching resource metadata and array length. The independent
    // layout audit must reject the oversized array even when the two agree.
    let mut m = compile(program(33_554_432).as_bytes()).unwrap();
    m.bindings[0].resource = Resource::Words(33_554_433);
    let mut i = 5;
    let mut changed = false;
    while i < m.words.len() {
        if m.words[i] & 0xffff == spirv::Op::Constant as u32 && m.words[i + 3] == 33_554_432 {
            m.words[i + 3] = 33_554_433;
            changed = true;
        }
        i += (m.words[i] >> 16) as usize;
    }
    assert!(changed);
    let error = check_module(&m.words, &m.bindings, &m.entries).unwrap_err();
    assert!(error.contains("word block extent"), "{error}");
}

#[test]
fn valid_but_different_operations_do_not_establish_translation() {
    use spirv::Op;
    use trame_gpu::audit::check_module;
    let m = compile(SOURCE.as_bytes()).unwrap();
    let inventory = translation(SOURCE.as_bytes(), &m.words).unwrap();
    assert_eq!(
        (
            inventory.entries,
            inventory.functions,
            inventory.decisions,
            inventory.merges
        ),
        (2, 3, 2, 1)
    );
    let mut at = 5;
    let mut offsets = Vec::new();
    while at < m.words.len() {
        offsets.push((Op::from_u32(m.words[at] & 65535).unwrap(), at));
        at += (m.words[at] >> 16) as usize;
    }
    let first = |op| offsets.iter().find(|(code, _)| *code == op).unwrap().1;
    let reject = |words: Vec<u32>| {
        assert_ne!(words, m.words);
        let bytes = words
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>();
        validate(&bytes);
        check_module(&words, &m.bindings, &m.entries).unwrap();
        assert!(translation(SOURCE.as_bytes(), &words).is_err());
    };
    let mut add = m.words.clone();
    let sub = first(Op::FSub);
    add[sub] = (add[sub] & 0xffff0000) | Op::FAdd as u32;
    reject(add);
    let mut swapped = m.words.clone();
    swapped.swap(sub + 3, sub + 4);
    reject(swapped);
    let mut branch = m.words.clone();
    let site = first(Op::BranchConditional);
    branch.swap(site + 2, site + 3);
    reject(branch);
    let mut varying = m.words.clone();
    let store = first(Op::Store);
    let index = offsets
        .iter()
        .filter(|(op, p)| *op == Op::Load && *p < store)
        .nth_back(1)
        .unwrap()
        .1;
    varying[store + 2] = m.words[index + 2];
    reject(varying);
    let mut component = m.words.clone();
    let vector = first(Op::VectorShuffle);
    component.swap(vector + 5, vector + 6);
    reject(component);
    let mut constant = m.words.clone();
    let half = offsets
        .iter()
        .find(|(op, i)| *op == Op::Constant && m.words[*i + 3] == 0.5f32.to_bits())
        .unwrap()
        .1;
    constant[half + 3] = 0.625f32.to_bits();
    reject(constant);
    let mut call = m.words.clone();
    let vertex_call = offsets
        .iter()
        .find(|(op, i)| *op == Op::FunctionCall && *i > store)
        .unwrap()
        .1;
    call.swap(vertex_call + 4, vertex_call + 5);
    reject(call);
}

#[test]
fn phi_edges_and_same_set_descriptor_substitution_are_checked() {
    use spirv::Op;
    use trame_gpu::audit::check_module;
    let code=SOURCE.replace("[image b]", "[image b] [image c]")
      .replace("[let p [eval position instance]]","[let earlier [f2 f1]] [let q position] [if [ne instance 0] [[set q earlier]] [[set q position]]] [let p [eval q instance]]")
      .replace("[let t [sample b p f0]]","[let t [add [sample b p f0] [sample c position f1]]]");
    let m = compile(code.as_bytes()).unwrap();
    validate(&m.bytes());
    let with_change = |old: &str, new: &str| {
        let other = code.replace(old, new);
        assert_ne!(other, code);
        let compiled = compile(other.as_bytes()).unwrap();
        validate(&compiled.bytes());
        check_module(&compiled.words, &m.bindings, &m.entries).unwrap();
        assert!(translation(code.as_bytes(), &compiled.words).is_err());
        assert!(translation(other.as_bytes(), &m.words).is_err());
    };
    with_change(
        "[sample b p f0] [sample c position f1]",
        "[sample c p f0] [sample b position f1]",
    );
    with_change("[get a i]", "[get a 0]");
    with_change("[sample b p f0]", "[sample b p f1]");
    with_change("[eval q instance]", "[eval position instance]");
    with_change("[for j 0 3", "[for j 0 4");
    with_change("[gt p.y f0]", "[gt p.x f0]");
    with_change("[set q position]", "[set q [f2 f0]]");
    let mut at = 5;
    let mut items = Vec::new();
    while at < m.words.len() {
        if m.words[at] as u16 == Op::Phi as u16 {
            items.push(at)
        }
        at += (m.words[at] >> 16) as usize;
    }
    let join = *items.last().unwrap();
    let mut swapped = m.words.clone();
    // Both definitions dominate this branch, so the reversed incoming
    // values still form valid SSA and preserve storage safety.
    swapped.swap(join + 3, join + 5);
    validate(
        &swapped
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    check_module(&swapped, &m.bindings, &m.entries).unwrap();
    assert!(translation(code.as_bytes(), &swapped).is_err());
}

#[test]
fn incomplete_translation_cannot_pass() {
    let m = compile(SOURCE.as_bytes()).unwrap();
    for n in 0..m.words.len() {
        assert!(
            translation(SOURCE.as_bytes(), &m.words[..n]).is_err(),
            "accepted {n} words"
        );
    }
    assert!(
        translation(
            SOURCE.replace("[fragment use_word]", "").as_bytes(),
            &m.words
        )
        .is_err()
    );
}

#[test]
fn export_capacity_is_checked_independently_for_source_and_stage_inventory() {
    fn program(count: usize) -> String {
        use std::fmt::Write;
        let mut source = String::from("!g2 (\nname checks\nbindings ::\n  words data 8\ndecls :\n");
        let mut entries = String::from("entries ::\n");
        for i in 0..count {
            let (stage, parameter) = if i % 2 == 0 {
                ("vertex", "index")
            } else {
                ("fragment", "p:f2")
            };
            writeln!(
                source,
                "  fn pass{i} f4 {parameter} instance ::\n    return v4 float get data instance zero zero one"
            )
            .unwrap();
            writeln!(entries, "  {stage} 'pass{i}'").unwrap();
        }
        format!("{source}{entries})\n")
    }

    let input = program(32);
    let module = trame_gpu::compile(input.as_bytes()).unwrap();
    validate(&module.bytes());
    let last = &module.entries[31];
    assert_eq!(last.name, "pass31");
    assert_eq!(last.kind, trame_gpu::Stage::Fragment);
    assert!(last.reads.contains("data"));
    let checked = trame_gpu::audit::translation(input.as_bytes(), &module.words).unwrap();
    assert_eq!(checked.entries, 32);

    let too_many = program(33);
    assert!(trame_gpu::compile(too_many.as_bytes()).is_err());
    let error = trame_gpu::audit::translation(too_many.as_bytes(), &module.words).unwrap_err();
    assert!(error.contains("graphics inventory bound"));
    let mut expanded = module.entries.clone();
    let mut extra = expanded[0].clone();
    extra.name = "pass32".to_string();
    expanded.push(extra);
    let error =
        trame_gpu::audit::check_module(&module.words, &module.bindings, &expanded).unwrap_err();
    assert!(error.contains("stage count"));

    let duplicate = input.replace("'pass31'", "'pass1'");
    assert!(trame_gpu::compile(duplicate.as_bytes()).is_err());
    assert!(trame_gpu::audit::translation(duplicate.as_bytes(), &module.words).is_err());
    let mut altered = module.entries.clone();
    altered[31].reads.clear();
    assert!(trame_gpu::audit::check_module(&module.words, &module.bindings, &altered).is_err());
}

fn validate(bytes: &[u8]) {
    let mut child = Command::new("spirv-val")
        .args(["--target-env", "vulkan1.2", "-"])
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Vulkan SDK spirv-val");
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
#[test]
fn independent_bounds_checker_rejects_well_typed_unguarded_access() {
    use spirv::Op;
    use trame_gpu::{Resource, audit::check_storage};
    let module = compile(SOURCE.as_bytes()).unwrap();
    let expected = [Resource::Words(512), Resource::Image];
    let evidence = check_storage(&module.words, &expected).unwrap();
    assert_eq!(evidence.descriptors, 2);
    assert_eq!(evidence.word_accesses, 1);
    assert_eq!(evidence.samples, 1);
    assert!(check_storage(&module.words, &[Resource::Words(511), Resource::Image]).is_err());
    let mut offset = 5;
    let mut unchecked = None;
    while offset < module.words.len() {
        let word = module.words[offset];
        let len = (word >> 16) as usize;
        if word as u16 == Op::ULessThan as u16 {
            unchecked = Some(module.words[offset + 3]);
            let mut mutated = module.words.clone();
            mutated[offset] = (word & 0xffff0000) | (Op::SLessThan as u32);
            let raw = mutated
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>();
            validate(&raw);
            assert!(check_storage(&mutated, &expected).is_err());
        }
        if word as u16 == Op::AccessChain as u16 {
            let mut mutated = module.words.clone();
            mutated[offset + 5] = unchecked.unwrap();
            let raw = mutated
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>();
            validate(&raw);
            assert!(check_storage(&mutated, &expected).is_err());
            return;
        }
        offset += len;
    }
    panic!("expected word access")
}
#[test]
fn binary_rejects_misdirected_resources_and_lost_numeric_guards() {
    use spirv::Op;
    use trame_gpu::audit::check_module;
    let input = SOURCE
        .replace("[image b]", "[image b] [image c]")
        .replace("[get a i]", "[get a [lsr i 2]]")
        .replace(
            "[let p [eval position instance]]",
            "[let p [eval position [int position.x]]]",
        );
    let module = compile(input.as_bytes()).unwrap();
    validate(&module.bytes());
    let check = |w: &[u32]| check_module(w, &module.bindings, &module.entries);
    let facts = check(&module.words).unwrap();
    assert_eq!((facts.shifts, facts.guarded_conversions), (1, 1));
    let mut entries = module.entries.clone();
    entries[1].reads.remove("a");
    assert!(check_module(&module.words, &module.bindings, &entries).is_err());
    let mut instructions = vec![];
    let mut i = 5;
    while i < module.words.len() {
        instructions.push((Op::from_u32(module.words[i] & 65535).unwrap(), i));
        i += (module.words[i] >> 16) as usize;
    }
    let at = |op| instructions.iter().find(|row| row.0 == op).unwrap().1;
    let rejected = |i, value| {
        let mut words = module.words.clone();
        assert_ne!(words[i], value);
        words[i] = value;
        let bytes = words
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>();
        validate(&bytes);
        assert!(check(&words).is_err(), "accepted mutation at {i}");
    };
    let shift = at(Op::ShiftRightLogical);
    rejected(shift + 4, module.words[shift + 3]);
    let conv = at(Op::ConvertFToS);
    let guard = instructions
        .iter()
        .rev()
        .find(|(op, i)| *op == Op::FOrdLessThan && *i < conv)
        .unwrap()
        .1;
    assert_eq!(
        conv - guard,
        16,
        "the upper bound belongs to this conversion"
    );
    rejected(
        guard,
        (module.words[guard] & 0xffff0000) | (Op::FOrdLessThanEqual as u32),
    );
    rejected(conv + 3, module.words[guard + 3]);
    let sample = at(Op::ImageSampleExplicitLod);
    let next = instructions
        .iter()
        .filter(|(op, i)| {
            *op == Op::Variable
                && module.words[*i + 3] == spirv::StorageClass::UniformConstant as u32
        })
        .nth(1)
        .unwrap()
        .1;
    let load = sample - 4;
    assert_eq!(module.words[load] as u16, Op::Load as u16);
    rejected(load + 3, module.words[next + 2]);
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
