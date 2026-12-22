//! Independent development-review probes. Compile with rustc --test using the review build rlibs.
use trame_adversary::{challenge, check_proof, check_revision, Status, transport};
use trame_checker_core as core;
use trame_checker_data::{Value, value};
const C: &[u8] = include_bytes!("implementation/adversary/checker/fixtures/contract.trc");
const S: &[u8] = include_bytes!("implementation/adversary/checker/fixtures/split.trame");
fn image(s: &[u8]) -> Vec<u8> {
 let code=core::parse_program(s).unwrap();
 let mut b=b"UM16\x01\x00".to_vec();
 b.extend((code.instructions().len() as u16).to_le_bytes());
 for i in code.instructions(){b.extend(i.fields());} b
}
fn serialize(v:&Value)->Vec<u8>{trame_checker_data::to_vec(v).unwrap()}
#[test]
fn reordered_complete_proof_cannot_change_canonical_replay() {
 let b=image(S); let checked=challenge(C,S,&b).unwrap();
 let stream=&checked.streams()[1];
 let mut shuffled=stream.clone();
 shuffled[..21].copy_from_slice(&stream[21..42]);
 shuffled[21..42].copy_from_slice(&stream[..21]);
 let f=check_proof(C,&b,Some(&shuffled),"um16-finite/1").unwrap_err();
 assert_eq!((f.status,f.code.as_str(),f.input),(Status::Reject,"stream.record",Some(0)));
}
#[test]
fn malformed_unreachable_bytes_precede_identity_and_execution() {
 let mut b=image(b"!u1\nret 0 15 15\nret 0 15 15\n");
 b[12]=255;
 let f=match challenge(C,S,&b){Err(f)=>f,Ok(_)=>panic!("malformed image passed")};
 assert_eq!((f.status,f.code.as_str(),f.stage.as_deref()),(Status::Reject,"code.opcode",Some("binary")));
}
#[test]
fn legal_spelling_binds_original_and_canonical_proof_survives() {
 let b=image(S); let checked=challenge(C,S,&b).unwrap();
 let tabbed=String::from_utf8(S.to_vec()).unwrap().replace(' ',"\t");
 assert!(checked.require_current([C,tabbed.as_bytes(),&b]).is_err());
 let fresh=challenge(C,tabbed.as_bytes(),&b).unwrap();
 assert_eq!(fresh.originals()[1],tabbed.as_bytes());
 assert_eq!(fresh.streams(),checked.streams());
 assert_ne!(fresh.report().inputs[1],checked.report().inputs[1]);
}
#[test]
fn contract_compact_hostility_rejects_without_repair() {
 let raw=String::from_utf8(C.to_vec()).unwrap(); let b=image(S);
 let variants=[raw.replace("maxTicks 16","maxTicks 016"),raw.replace("maxTicks 16","maxTicks 18446744073709551616"),raw.replace("effects []","effects [] '\\u{65}ffects' []"),format!("{raw} ~")];
 for bad in variants {
  let f=match challenge(bad.as_bytes(),S,&b){Err(f)=>f,Ok(_)=>panic!("hostile contract accepted")};
  assert_eq!(f.status,Status::Reject);
 }
}
#[test]
fn revised_equivalent_mathematical_wide_cancellation_is_valid() {
 let mut c:Value=trame_checker_data::from_slice(C).unwrap();
 c["revision"]=value!(2);
 c["outputs"][1]=value!(["if",["le","k",2048],["sub",["add","k",65535],65535],0]);
 let equivalent=serialize(&c);
 check_revision(C,&equivalent).unwrap();
 challenge(&equivalent,S,&image(S)).unwrap();
 c["maxTicks"]=value!(15);
 let f=check_revision(C,&serialize(&c)).unwrap_err();
 assert_eq!((f.status,f.code.as_str()),(Status::Reject,"objective.timing"));
}
#[test]
fn framed_duplicate_request_is_trailing_data() {
 let b=image(S); let mut one=Vec::new(); transport::write_frame(&mut one,[C,S,&b]).unwrap();
 let mut repeated=one.clone();repeated.extend(&one);
 let f=transport::read_frame(&repeated[..]).unwrap_err();
 assert_eq!((f.status,f.code.as_str()),(Status::Reject,"transport.trailing"));
}
