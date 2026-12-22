use trame_encode::*;
use trame_wire::compact::Value;
use trame_wire::{Artifact, Instruction, Kind, Program, Record, StageName, parse_record};

const SOURCE: &[u8] = include_bytes!("../../wire/vectors/split.trame");
const REQUEST: &[u8] = include_bytes!("../../wire/vectors/request.trc");
fn hex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
fn program(code: Vec<Instruction>) -> Program {
    Program {
        format: "um.program/1".into(),
        profile: "UM16".into(),
        code,
    }
}
fn bytes(v: Value) -> Vec<u8> {
    trame_wire::compact::to_vec(&v).unwrap()
}

#[test]
fn public_image_and_all_seven_dispositions_are_byte_exact() {
    let p = IdentityPipeline::new(SOURCE).unwrap();
    let expected: Value =
        trame_wire::compact::from_slice(include_bytes!("../../wire/vectors/expected.trc")).unwrap();
    assert_eq!(p.binary(), hex(expected["binaryHex"].as_str().unwrap()));
    assert_eq!(p.binary().len(), 40);
    for (i, s) in p.subjects().iter().enumerate() {
        assert_eq!(s.reference().name, stage_name(s.stage()));
        s.reference().verify(s.bytes()).unwrap();
        assert_eq!(s.bytes(), if i < 4 { SOURCE } else { p.binary() });
    }
    assert_eq!(p.stages().len(), 7);
    assert!(p.subject(StageName::Circuit).is_none());
    assert!(p.subject(StageName::Faults).is_none());
    assert_eq!(p.stages()[5].exclusion.as_deref(), Some(CIRCUIT_EXCLUSION));
    assert_eq!(p.stages()[6].exclusion.as_deref(), Some(FAULTS_EXCLUSION));
    let request = parse_record(Kind::Request, REQUEST).unwrap();
    let Record::Request(r) = request.record() else {
        panic!()
    };
    assert_eq!(p.stages().as_slice(), r.stages);
    p.bind_request(r).unwrap();
}
#[test]
fn all_sixteen_opcodes_have_exact_word_encodings() {
    use Instruction::*;
    let cases = [
        (Const(15, 0x1234), [0x01, 15, 0x34, 0x12]),
        (Mov(15, 0), [0x02, 15, 0, 0]),
        (Addw(1, 2, 3), [0x03, 1, 2, 3]),
        (Subw(1, 2, 3), [0x04, 1, 2, 3]),
        (Ule(1, 2, 3), [0x05, 1, 2, 3]),
        (Eq(1, 2, 3), [0x06, 1, 2, 3]),
        (And(1, 2, 3), [0x07, 1, 2, 3]),
        (Xor(1, 2, 3), [0x08, 1, 2, 3]),
        (Or(1, 2, 3), [0x09, 1, 2, 3]),
        (Shr(1, 2, 15), [0x0a, 1, 2, 15]),
        (Shl(1, 2, 0), [0x0b, 1, 2, 0]),
        (Mulw(1, 2, 3), [0x0c, 1, 2, 3]),
        (Ult(1, 2, 3), [0x0d, 1, 2, 3]),
        (Br0(15, 1), [0x10, 15, 1, 0]),
        (Jmp(1), [0x11, 0, 1, 0]),
        (Ret(15, 0, 15), [0x12, 15, 0, 15]),
    ];
    for (instruction, expected) in cases {
        let image = emit(&program(vec![instruction, Ret(0, 0, 0)])).unwrap();
        assert_eq!(&image[..8], b"UM16\x01\0\x02\0");
        assert_eq!(&image[8..12], &expected);
        assert_eq!(&image[12..], &[0x12, 0, 0, 0]);
    }
}
#[test]
fn immediate_and_instruction_count_boundaries_preserve_little_endian_layout() {
    for w in [0, 1, 255, 256, 32768, 65535] {
        let image = emit(&program(vec![
            Instruction::Const(0, w),
            Instruction::Ret(0, 0, 0),
        ]))
        .unwrap();
        assert_eq!(&image[10..12], &w.to_le_bytes());
    }
    let minimal = emit(&program(vec![Instruction::Ret(0, 0, 0)])).unwrap();
    assert_eq!(minimal, hex("554d31360100010012000000"));
    let mut code = vec![Instruction::Mov(15, 0); 63];
    code.push(Instruction::Ret(15, 0, 15));
    let image = emit(&program(code)).unwrap();
    assert_eq!(image.len(), 264);
    assert_eq!(&image[6..8], &[64, 0]);
    let mut code = vec![Instruction::Mov(0, 0); 63];
    code[0] = Instruction::Jmp(63);
    code.push(Instruction::Ret(0, 0, 0));
    assert_eq!(&emit(&program(code)).unwrap()[8..12], &[0x11, 0, 63, 0]);
}
#[test]
fn emission_validates_every_operand_and_successor_before_producing_bytes() {
    use Instruction::*;
    for invalid in [
        Const(16, 0),
        Mov(0, 16),
        Addw(0, 0, 16),
        Subw(16, 0, 0),
        Ule(0, 16, 0),
        Eq(0, 0, 16),
        And(0, 0, 16),
        Xor(0, 16, 0),
        Or(16, 0, 0),
        Shr(0, 0, 16),
        Shl(0, 0, 255),
        Mulw(0, 16, 0),
        Ult(0, 0, 16),
        Br0(16, 2),
        Br0(0, 0),
        Br0(0, 3),
        Jmp(0),
        Jmp(65535),
        Ret(0, 0, 16),
    ] {
        assert!(emit(&program(vec![Ret(0, 0, 0), invalid, Ret(0, 0, 0)])).is_err());
    }
    for invalid in [vec![], vec![Const(0, 0)], vec![Ret(0, 0, 0); 65]] {
        assert!(emit(&program(invalid)).is_err());
    }
    let mut p = program(vec![Ret(0, 0, 0)]);
    p.profile = "UM-S".into();
    assert!(emit(&p).is_err());
}
#[test]
fn raw_identity_retains_horizontal_spacing_and_line_endings() {
    let raw = b"!u1\r\n\tret 0  0 0\t\r\n";
    let p = IdentityPipeline::new(raw).unwrap();
    for s in &p.subjects()[..4] {
        assert_eq!(s.bytes(), raw);
    }
    assert_eq!(p.binary(), hex("554d31360100010012000000"));
    let canonical = bytes(trame_wire::compact::from_slice(raw).unwrap());
    assert_eq!(
        IdentityPipeline::new(&canonical).unwrap().binary(),
        p.binary()
    );
    assert!(
        p.verify_subjects([raw, &canonical, raw, raw, p.binary()])
            .is_err()
    );
}
#[test]
fn nonidentity_passes_are_blocked_even_when_results_would_match() {
    let a = parse_record(Kind::Program, b"!u1\nret 0 1 2\n").unwrap();
    let changed = parse_record(Kind::Program, b"!u1\nret 0 2 1\n").unwrap();
    for stage in [StageName::Preopt, StageName::Postopt, StageName::Target] {
        assert_eq!(
            require_identity(&a, &changed, stage).unwrap_err().code,
            "encode.nonidentity"
        );
        require_identity(&a, &a, stage).unwrap();
    }
    assert_eq!(
        require_identity(&a, &a, StageName::Binary)
            .unwrap_err()
            .code,
        "encode.stage"
    );
    let objective = parse_record(
        Kind::Objective,
        include_bytes!("../../wire/vectors/objective.trc"),
    )
    .unwrap();
    assert_eq!(
        require_identity(&a, &objective, StageName::Target)
            .unwrap_err()
            .code,
        "encode.profile"
    );
}
#[test]
fn importing_subjects_requires_all_four_original_records_and_exact_binary() {
    let p = IdentityPipeline::new(SOURCE).unwrap();
    IdentityPipeline::from_subjects(
        Model::um16().unwrap(),
        [SOURCE, SOURCE, SOURCE, SOURCE, p.binary()],
    )
    .unwrap();
    let mut changed = SOURCE.to_vec();
    changed.insert(4, b' ');
    for i in 1..4 {
        let mut stages = [SOURCE, SOURCE, SOURCE, SOURCE, p.binary()];
        stages[i] = &changed;
        let e = IdentityPipeline::from_subjects(Model::um16().unwrap(), stages).unwrap_err();
        assert_eq!(e.code, "subject.mismatch");
        assert!(e.path.contains(stage_name(p.subjects()[i].stage())));
    }
}
#[test]
fn evidence_tamper_detects_each_single_bit_change_truncation_and_trailing_data() {
    let p = IdentityPipeline::new(SOURCE).unwrap();
    let s = p.subject(StageName::Binary).unwrap();
    for i in 0..p.binary().len() {
        for bit in 0..8 {
            let mut altered = p.binary().to_vec();
            altered[i] ^= 1 << bit;
            assert_eq!(s.verify(&altered).unwrap_err().code, "subject.mismatch");
        }
    }
    for len in 0..p.binary().len() {
        assert!(s.verify(&p.binary()[..len]).is_err());
    }
    let mut altered = p.binary().to_vec();
    altered.push(0);
    assert!(s.verify(&altered).is_err());
    let mut reference = s.reference().clone();
    reference.sha256.replace_range(..1, "0");
    assert!(reference.verify(s.bytes()).is_err());
}
#[test]
fn model_identity_and_exclusions_are_bound_to_installed_um16_scope() {
    let model = Model::um16().unwrap();
    model.reference().verify(MODEL_BYTES).unwrap();
    Model::bind(model.reference(), MODEL_BYTES).unwrap();
    let altered = b"unmodeled physical target";
    let reference = Artifact::from_bytes("model", altered).unwrap();
    assert_eq!(
        Model::bind(&reference, altered).unwrap_err().code,
        "encode.model"
    );
    assert!(Model::bind(model.reference(), altered).is_err());
    let p = IdentityPipeline::new(SOURCE).unwrap();
    let request = parse_record(Kind::Request, REQUEST).unwrap();
    let Record::Request(r) = request.record() else {
        panic!()
    };
    let mut changed = r.clone();
    changed.stages[5].exclusion = Some("omit arbitrary circuit".into());
    assert_eq!(
        p.bind_request(&changed).unwrap_err().code,
        "request.exclusion"
    );
    let mut changed = r.clone();
    changed.model = reference;
    assert_eq!(
        p.bind_request(&changed).unwrap_err().code,
        "subject.mismatch"
    );
    let mut changed = r.clone();
    changed.stages[0].artifact.as_mut().unwrap().bytes += 1;
    assert_eq!(
        p.bind_request(&changed).unwrap_err().code,
        "subject.mismatch"
    );
    let mut changed = r.clone();
    changed.stages.swap(0, 1);
    assert!(p.bind_request(&changed).is_err());
}
#[test]
fn malformed_or_wrong_profile_sources_stop_before_pipeline_creation() {
    for raw in [
        include_bytes!("../../../design/examples/split/split.trame").as_slice(),
        b"!u2\nret 0 0 0\n",
        b"!u1\nret 0 0 16\n",
        b"!1 (format um.program/1 profile UM16 code [[ret 0 0 0]])",
        b"!u1\nret 0 0 0\nmov 0 1\n",
        b"!u1\nret 0 0 0\n!u1\nret 0 0 0\n",
    ] {
        assert!(IdentityPipeline::new(raw).is_err());
    }
    for raw in [b"{}".as_slice(),b"{",br#"{"format":"trame.systems/1"}"#,br#"{"format":"um.program/1","profile":"UM16","code":[["ret",0,0,16]]}"#,br#"{"format":"um.program/1","profile":"UM16","code":[["ret",0,0,0]],"\u0063ode":[["ret",0,0,0]]}"#]{assert!(IdentityPipeline::new(raw).is_err());}
}

#[test]
fn observable_commands_and_effectful_profiles_are_not_silently_lowered() {
    for raw in [
        b"!u1\ncommand A\ncommand B\nret 0 0 0\n".as_slice(),
        b"!u1\neffects A B\nret 0 0 0\n",
        b"!s1 (effects [A B])",
    ] {
        assert!(IdentityPipeline::new(raw).is_err());
    }
    let commands = br#"{"format":"um.program/1","profile":"UM16","code":[["command","A"],["command","B"],["ret",0,0,0]]}"#;
    assert!(IdentityPipeline::new(commands).is_err());
    let effects =
        br#"{"format":"um.program/1","profile":"UM16","effects":["A","B"],"code":[["ret",0,0,0]]}"#;
    assert!(IdentityPipeline::new(effects).is_err());
    let systems = include_bytes!("../../wire/vectors/put.trame");
    assert_eq!(
        IdentityPipeline::new(systems).unwrap_err().code,
        "record.tag"
    );
}
