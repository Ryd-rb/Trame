//! Development fixtures only. There are no signing keys or fixture signers in
//! the production alignment service. All instances use fresh temporary vaults.
use ring::signature::{Ed25519KeyPair, KeyPair};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use tempfile::TempDir;
use trame_alignment::{Authority, Decision, Isolation, Report, RoleReview, retain_transcript};
use trame_intake::{Authority as Intake, Change, Frozen, document};
use trame_jobs::{
    Binding, Budget, Job, Role as Actor, SealedContext, frame, output_name, parse_job, reply_name,
};
use trame_platform::{Broker, Mode, Role, Run};
use trame_process::Installed;
use trame_wire::compact::{Value, value};
use trame_wire::{Artifact, Contract};

pub const TEXT: &str = "For every u16 k, return (k, 0, k) within 16 logical ticks.";
pub const POLICY: &[u8] = b"development-only policy with no publishing credentials";
pub const SEMANTICS: &[u8] = trame_alignment::UM16_SEMANTICS;

pub fn installed() -> Installed {
    static FILE: OnceLock<(PathBuf, String)> = OnceLock::new();
    let (path, digest) = FILE.get_or_init(|| {
        let here = std::env::current_exe().unwrap();
        let target = here
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("pair-target");
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("alignment/checker/Cargo.toml");
        let result = std::process::Command::new(env!("CARGO"))
            .args([
                "build",
                "--offline",
                "--locked",
                "--quiet",
                "--manifest-path",
            ])
            .arg(manifest)
            .arg("--target-dir")
            .arg(&target)
            .status()
            .unwrap();
        assert!(result.success());
        let path = target
            .join("debug")
            .join(format!("trame-pair{}", std::env::consts::EXE_SUFFIX));
        let identity = Artifact::from_bytes("pair", &std::fs::read(&path).unwrap()).unwrap();
        (path, identity.sha256)
    });
    Installed::open(path, digest).unwrap()
}

pub fn anchor(name: &str, bytes: &[u8]) -> Artifact {
    Artifact::from_bytes(name, bytes).unwrap()
}
pub fn put(run: &Run, name: &str, bytes: &[u8]) {
    run.workspace(Role::Coordinator, &[], &[name])
        .unwrap()
        .put_once(name, bytes)
        .unwrap();
}

pub fn report() -> Report {
    let actor = |id: &str| RoleReview {
        actor: id.into(),
        session: format!("{id}-session"),
        isolation_domain: format!("{id}-sandbox"),
    };
    Report{
        isolation:Isolation{author:actor("author"),critic:actor("critic"),probe_id:"synthetic-marker".into(),
            author_read_critic:false,critic_read_author:false,accessed_holdout:false,shared_context:false,
            sealed_before_comparison:true,supervision_complete:true},
        author_model:trame_author::ModelEvidence{model:"rule-author".into(),version:"1".into(),sampling:"none".into(),lineage:"development".into()},
        critic_model:trame_critic::ModelProfile{model:"rule-critic".into(),family:"development".into(),sampling:"none".into(),prompt_revision:"1".into()},
        decision:Decision::Grounded{rationale:"Synthetic meaning check on the total domain, ordered outputs, no effects and explicit deadline.".into(),assumptions:vec![]},
    }
}
pub struct Fixture {
    pub run: Run,
    pub frozen: Frozen,
    pub authority: Authority,
    pub report: Report,
    pub reviewer: Ed25519KeyPair,
    pub broker: Broker,
    pub dir: TempDir,
}
impl Fixture {
    pub fn new(text: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let broker = Broker::create(dir.path().join("service.db"), [67; 32]).unwrap();
        let human = Ed25519KeyPair::from_seed_unchecked(&[12; 32]).unwrap();
        let reviewer = Ed25519KeyPair::from_seed_unchecked(&[99; 32]).unwrap();
        let intake = Intake::new(
            "synthetic-human",
            human.public_key().as_ref().try_into().unwrap(),
            broker
                .reserve("registry", "registry", Mode::Ordinary, 1)
                .unwrap(),
        )
        .unwrap();
        let run = broker
            .reserve("test-run", "candidate", Mode::Ordinary, 1)
            .unwrap();
        let proposal = intake
            .propose(
                &run,
                &document("human-1", None, text).unwrap(),
                Change::Root,
            )
            .unwrap();
        let signature = human.sign(&proposal.message().unwrap());
        let frozen = intake.accept(proposal, signature.as_ref()).unwrap();
        for (name, data) in [
            ("policy", POLICY),
            ("semantics", SEMANTICS),
            ("constraints", b"!1 []"),
            ("regressions", b"!1 []"),
        ] {
            put(&run, name, data);
        }
        let authority = Authority::new(
            "reviewer",
            reviewer.public_key().as_ref().try_into().unwrap(),
            anchor("policy", POLICY),
            anchor("semantics", SEMANTICS),
            installed(),
        )
        .unwrap();
        Self {
            run,
            frozen,
            authority,
            report: report(),
            reviewer,
            broker,
            dir,
        }
    }
    pub fn signature(&self) -> Vec<u8> {
        self.reviewer
            .sign(
                &self
                    .authority
                    .message(&self.run, &self.frozen, &self.report)
                    .unwrap(),
            )
            .as_ref()
            .to_vec()
    }
    pub fn decide(&self) -> trame_alignment::Result<trame_alignment::Agreement> {
        self.authority.decide(
            &self.run,
            &self.frozen,
            None,
            &self.report,
            &self.signature(),
        )
    }
    pub fn responses(&self, a: Value, b: Value) {
        self.respond(Actor::Author, a, false);
        self.respond(Actor::Critic, b, false);
    }
    pub fn respond(&self, role: Actor, answer: Value, stale_prompt: bool) {
        let actor = match role {
            Actor::Author => Role::Author,
            Actor::Critic => Role::Critic,
            _ => unreachable!(),
        };
        let grant = self.frozen.translator(actor).unwrap();
        let snapshot = grant.snapshot().unwrap();
        let job = Job {
            format: "trame.job/1".into(),
            run: self.run.id().into(),
            job: if role == Actor::Author {
                "a".into()
            } else {
                "b".into()
            },
            role,
            attempt: 1,
            profile: "um16".into(),
            policy: anchor("policy", POLICY),
            inputs: role
                .inputs()
                .iter()
                .map(|name| Binding {
                    port: name.to_string(),
                    value: anchor(name, snapshot.get(name).unwrap()),
                })
                .collect(),
            limit: Budget {
                input_tokens: 4096,
                output_tokens: 2048,
                tool_calls: 0,
                wall_ms: 10000,
                memory_mi_b: 128,
            },
        };
        let job = parse_job(&frame(&trame_wire::compact::to_vec(&job).unwrap()).unwrap()).unwrap();
        let context = SealedContext::new(job.record(), snapshot, &[]).unwrap();
        let raw = trame_wire::compact::to_vec(&answer).unwrap();
        let (mut prompt, proposal) = if role == Actor::Author {
            (
                trame_author::prompt(job.record(), &context, &self.report.author_model).unwrap(),
                trame_author::parse_completion(job.record(), &context, &raw).unwrap(),
            )
        } else {
            (
                trame_critic::prompt_bytes(&job, &context, &self.report.critic_model).unwrap(),
                trame_critic::parse_completion(&job, &context, &raw).unwrap(),
            )
        };
        if stale_prompt {
            prompt.push(b' ');
        }
        retain_transcript(&self.run, &job, &prompt, &raw).unwrap();
        for output in proposal.artifacts {
            grant
                .put_once(output_name(role, &output.port).unwrap(), &output.bytes)
                .unwrap();
        }
        grant
            .put_once(reply_name(role).unwrap(), &proposal.reply_frame)
            .unwrap();
    }
    pub fn answer(&self, role: Actor, outputs: Value, ticks: u8) -> Value {
        let c: Contract = trame_wire::compact::from_value(
            value!({"format":"um.contract/1","profile":"UM16","objective":self.frozen.current().id,
            "revision":1,"input":"u16","outputs":outputs,"maxTicks":ticks,"effects":[]}),
        )
        .unwrap();
        let claims = if role == Actor::Author {
            value!([
                "domain",
                "outputs.0",
                "outputs.1",
                "outputs.2",
                "ticks",
                "effects"
            ])
        } else {
            value!(["/input", "/outputs", "/effects", "/maxTicks"])
        };
        let maps = value!([{"objective":self.frozen.reference(),"clauses":[{"start":0,"end":self.frozen.current().text.len(),"claims":claims}]}]);
        if role == Actor::Author {
            value!({"format":"trame.author-completion/1","state":"proposed","contract":c,"clauses":maps,
                  "diagnostics":[],"conflict":null,"ambiguity":null})
        } else {
            let terms = c.terms().unwrap();
            let tests=trame_critic::challenge_inputs(&c).unwrap().into_iter().map(|k|{
                let witness=value!({"k":k,"outputs":terms.evaluate(k).unwrap(),"maxTicks":ticks});
                value!({"actor":"critic","claim":"/outputs","method":"expectation","witness":trame_wire::compact::to_string(&witness).unwrap(),"finding":"Checked ordered total result."})
            }).collect::<Vec<_>>();
            value!({"format":"trame.critic-response/1","state":"proposed","contract":c,"clauses":maps,"challenges":tests,"diagnostics":[]})
        }
    }
    pub fn ordinary(&self) {
        self.responses(
            self.answer(Actor::Author, value!(["k", 0, "k"]), 16),
            self.answer(Actor::Critic, value!([["add", "k", 0], 0, "k"]), 16),
        );
    }
}
