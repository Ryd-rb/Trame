use super::*;
use ring::signature::{ED25519, UnparsedPublicKey};
use trame_jobs::{
    Job, Parsed, Proposal, Role as Actor, SealedContext, State, output_name, parse_job,
    parse_reply, reply_name,
};
use trame_process::Installed;
use trame_wire::valid_id;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RoleReview {
    pub actor: String,
    pub session: String,
    pub isolation_domain: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Isolation {
    pub author: RoleReview,
    pub critic: RoleReview,
    pub probe_id: String,
    pub author_read_critic: bool,
    pub critic_read_author: bool,
    pub accessed_holdout: bool,
    pub shared_context: bool,
    pub sealed_before_comparison: bool,
    pub supervision_complete: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Decision {
    Grounded {
        rationale: String,
        assumptions: Vec<String>,
    },
    Question {
        words: String,
        question: String,
        alternatives: [String; 2],
        example: String,
    },
    Defect {
        detail: String,
    },
    Open {
        goal: String,
    },
}

/// Signed by a protected service outside both proposal channels. This records
/// the separate, fallible prose review. It can block, never bypass, replay.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Report {
    pub isolation: Isolation,
    pub author_model: trame_author::ModelEvidence,
    pub critic_model: trame_critic::ModelProfile,
    pub decision: Decision,
}

fn names(role: Actor) -> Result<[&'static str; 3]> {
    match role {
        Actor::Author => Ok([
            "job.author.request",
            "job.author.prompt",
            "job.author.completion",
        ]),
        Actor::Critic => Ok([
            "job.critic.request",
            "job.critic.prompt",
            "job.critic.completion",
        ]),
        _ => Err(Issue::reject("alignment.role", "Not a formalizer.")),
    }
}
/// Commit a selected transcript to protected coordinator slots before the
/// adapter's immutable reply seal. Other attempts stay in the jobs ledger.
pub fn retain_transcript(
    run: &Run,
    job: &Parsed<Job>,
    prompt: &[u8],
    completion: &[u8],
) -> Result<()> {
    if run.id() != job.record().run
        || prompt.len() > trame_jobs::MAX_RECORD
        || completion.len() > trame_jobs::MAX_RECORD
    {
        return Err(Issue::reject(
            "alignment.transcript",
            "Wrong run or oversized transcript.",
        ));
    }
    let slots = names(job.record().role)?;
    let writer = run.workspace(Role::Coordinator, &[], &slots)?;
    for (name, data) in slots.into_iter().zip([job.raw_bytes(), prompt, completion]) {
        store(run, &writer, name, data)?;
    }
    Ok(())
}

pub struct Authority {
    service: String,
    public: [u8; 32],
    policy: Artifact,
    semantics: Artifact,
    checker: Installed,
}
fn binding(run: &Run, name: &str) -> Result<Artifact> {
    let b = run.binding(name)?;
    if run.producer(&b)? != Role::Coordinator {
        return Err(Issue::reject(
            "alignment.producer",
            "Wrong transcript producer.",
        ));
    }
    let bytes = run.read_verified(&b)?;
    if bytes.is_empty() {
        return Err(Issue::open(
            "alignment.transcript",
            "Required evidence is empty.",
        ));
    }
    Ok(Artifact::from_bytes(name, &bytes)?)
}
fn read(run: &Run, name: &str) -> Result<Vec<u8>> {
    Ok(run.read_verified(&run.binding(name)?)?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Statement<'a> {
    format: &'static str,
    service: &'a str,
    run: &'a str,
    destination: &'a str,
    trial: bool,
    epoch: u32,
    checker: &'a str,
    policy: &'a Artifact,
    intake: &'a Artifact,
    inputs: Vec<Artifact>,
    transcripts: Vec<Artifact>,
    report: &'a Report,
}
struct Outcome {
    job: Job,
    state: State,
    diagnostics: Vec<trame_jobs::Finding>,
}
// Preserve the specific failure alongside any worker findings. Large worker
// replies retain their original individual byte limits and immutable seals.
fn secondary(issue: Issue) -> impl Iterator<Item = trame_jobs::Finding> {
    std::iter::once(trame_jobs::Finding {
        code: issue.code,
        detail: issue.detail,
        input: issue.input,
        witness: None,
    })
    .chain(issue.diagnostics)
}
struct SignedReview<'a> {
    report: &'a Report,
    signature: &'a [u8],
    message: &'a [u8],
    snap: &'a Snapshot,
}

// A signed objection affects the run, including capabilities already handed
// out before a disagreement was discovered. Keep the first stop (including
// its exact human question) and the original signed bytes. No provider can
// trigger this path by forging a signature. Cancel the writable store even
// if a recording error or a late publication requires operator recovery.
fn invalidate(run: &Run, frozen: &Frozen, error: &Issue, signed: &SignedReview<'_>) -> Result<()> {
    let recorded = (|| -> Result<()> {
        match run.binding("stop") {
            Ok(_) => {
                Stop::load(run)?;
            }
            Err(trame_platform::Error::Missing) => {
                let subject = frozen.reference().clone();
                let detail = if error.detail.trim().is_empty() {
                    "The protected review could not resolve the submitted meaning."
                } else {
                    &error.detail
                };
                let stop = match error.disposition {
                    Disposition::Reject => {
                        Stop::invalid(subject, &error.code, detail, error.input)?
                    }
                    _ => Stop::unresolved(subject, detail)?,
                };
                stop.save(run)?;
            }
            Err(e) => return Err(e.into()),
        }
        let names = ["job.meaning.objection", "job.meaning.signature"];
        let grant = run.workspace(Role::Coordinator, &[], &names)?;
        for (name, bytes) in names.into_iter().zip([signed.message, signed.signature]) {
            store(run, &grant, name, bytes)?;
        }
        Ok(())
    })();
    run.cancel()?;
    recorded
}

impl Authority {
    /// All trust anchors and model identities are installed independently
    /// of worker inputs. The host must also enforce current revocation policy.
    pub fn new(
        service: &str,
        public: [u8; 32],
        policy: Artifact,
        semantics: Artifact,
        checker: Installed,
    ) -> Result<Self> {
        if !valid_id(service)
            || policy.name != "policy"
            || semantics != Artifact::from_bytes("semantics", UM16_SEMANTICS)?
        {
            return Err(Issue::reject(
                "alignment.authority",
                "Invalid installed authority.",
            ));
        }
        Ok(Self {
            service: service.into(),
            public,
            policy,
            semantics,
            checker,
        })
    }

    /// Validate the installed grants before a model call. Only this snapshot's
    /// author or critic inputs can be copied into the supervised job.
    pub fn translator(
        &self,
        run: &Run,
        frozen: &Frozen,
        role: Role,
        record_fields: &[&str],
    ) -> Result<Workspace> {
        if !matches!(role, Role::Author | Role::Critic) {
            return Err(Issue::reject(
                "alignment.role",
                "Expected a formalizer role.",
            ));
        }
        screen(run, frozen, record_fields)?;
        let grant = frozen.translator(role)?;
        self.check_grants(run, &grant.snapshot()?)?;
        Ok(grant)
    }

    fn check_grants(&self, run: &Run, snap: &Snapshot) -> Result<()> {
        if binding(run, "policy")? != self.policy || binding(run, "semantics")? != self.semantics {
            return Err(Issue::reject(
                "alignment.policy",
                "The active policy or semantics are stale.",
            ));
        }
        self.semantics.verify(snap.get("semantics")?)?;
        // A capability from a different vault with the same run label cannot
        // supply a missing subject, change a producer or conceal a different reply.
        for r in snap.references() {
            if run.binding(&r.name)? != *r
                || run.producer(r)? != snap.producer(&r.name)?
                || run.read_verified(r)? != snap.get(&r.name)?
            {
                return Err(Issue::reject(
                    "alignment.snapshot",
                    "Different sealed role inputs.",
                ));
            }
        }
        Ok(())
    }

    fn statement(
        &self,
        run: &Run,
        frozen: &Frozen,
        report: &Report,
        snap: &Snapshot,
    ) -> Result<Vec<u8>> {
        verify_run(run, frozen)?;
        self.check_grants(run, snap)?;
        let inputs = snap
            .references()
            .map(|r| Artifact {
                name: r.name.clone(),
                bytes: r.bytes,
                sha256: r.sha256.clone(),
            })
            .collect();
        let transcripts = names(Actor::Author)?
            .into_iter()
            .chain(names(Actor::Critic)?)
            .map(|s| binding(run, s))
            .collect::<Result<_>>()?;
        Ok(trame_wire::compact::to_vec(&Statement {
            format: "trame.meaning-attestation/1",
            service: &self.service,
            run: run.id(),
            destination: run.destination(),
            trial: run.mode() == trame_platform::Mode::Trial,
            epoch: run.epoch(),
            checker: self.checker.digest(),
            policy: &self.policy,
            intake: frozen.log_ref(),
            inputs,
            transcripts,
            report,
        })?)
    }

    /// The external protected reviewer signs these exact bytes only after
    /// validating the probe, real actors, logs, resources and prose judgment.
    pub fn message(&self, run: &Run, frozen: &Frozen, report: &Report) -> Result<Vec<u8>> {
        let snap = frozen.alignment()?.snapshot()?;
        self.statement(run, frozen, report, &snap)
    }
    fn isolation(&self, p: &Isolation) -> Result<()> {
        let (a, b) = (&p.author, &p.critic);
        if [
            &a.session,
            &a.actor,
            &a.isolation_domain,
            &b.session,
            &b.actor,
            &b.isolation_domain,
            &p.probe_id,
        ]
        .iter()
        .any(|id| !valid_id(id))
        {
            return Err(Issue::open(
                "alignment.identity",
                "Independent context or probe identity missing.",
            ));
        }
        if p.author_read_critic
            || p.critic_read_author
            || p.accessed_holdout
            || p.shared_context
            || !p.sealed_before_comparison
            || a.actor == b.actor
            || a.actor == self.service
            || b.actor == self.service
            || a.session == b.session
            || a.isolation_domain == b.isolation_domain
        {
            return Err(Issue::reject(
                "intent.isolation",
                "Discard both readings and the trial. A new job identifier does not repair a shared view.",
            ));
        }
        if !p.supervision_complete {
            return Err(Issue::open(
                "alignment.supervision",
                "Independent supervision and resource evidence required.",
            ));
        }
        Ok(())
    }

    fn role(
        &self,
        run: &Run,
        frozen: &Frozen,
        snap: &Snapshot,
        report: &Report,
        role: Actor,
    ) -> Result<Outcome> {
        let [request, prompt, response] = names(role)?;
        let job = parse_job(&read(run, request)?)?;
        let j = job.record();
        if j.run != run.id() || j.policy != self.policy || j.profile != "um16" || j.role != role {
            return Err(Issue::reject(
                "alignment.job",
                "Wrong job subject or policy.",
            ));
        }
        let platform_role = if role == Actor::Author {
            Role::Author
        } else {
            Role::Critic
        };
        let granted = frozen.translator(platform_role)?.snapshot()?;
        let questions = granted
            .references()
            .filter(|r| r.name.starts_with("clarification."))
            .map(|r| Artifact {
                name: r.name.clone(),
                bytes: r.bytes,
                sha256: r.sha256.clone(),
            })
            .collect::<Vec<_>>();
        let ctx = SealedContext::new(j, granted, &questions)?;
        let exact_prompt = match role {
            Actor::Author => trame_author::prompt(j, &ctx, &report.author_model)?,
            Actor::Critic => trame_critic::prompt_bytes(&job, &ctx, &report.critic_model)?,
            _ => return Err(Issue::reject("alignment.role", "Wrong role.")),
        };
        if read(run, prompt)? != exact_prompt {
            return Err(Issue::reject(
                "alignment.prompt",
                "Stored prompt does not match the authenticated context.",
            ));
        }
        let raw = read(run, response)?;
        let proposal = if role == Actor::Author {
            trame_author::parse_completion(j, &ctx, &raw)?
        } else {
            trame_critic::parse_completion(&job, &ctx, &raw)?
        };
        verify_proposal(j, proposal, snap)
    }

    /// Recompute on every call, including after a lost acknowledgement.
    /// The final alignment binding is installed last. No partial transcript,
    /// candidate, or stored "aligned" field alone can create an Agreement.
    pub fn decide(
        &self,
        run: &Run,
        frozen: &Frozen,
        prior: Option<&ParsedRecord>,
        report: &Report,
        signature: &[u8],
    ) -> Result<Agreement> {
        screen(run, frozen, &[])?;
        let snap = frozen.alignment()?.snapshot()?;
        let message = self.statement(run, frozen, report, &snap)?;
        UnparsedPublicKey::new(&ED25519, self.public)
            .verify(&message, signature)
            .map_err(|_| {
                Issue::reject("alignment.signature", "Untrusted or stale review evidence.")
            })?;
        let signed = SignedReview {
            report,
            signature,
            message: &message,
            snap: &snap,
        };
        let result = self.decide_signed(run, frozen, prior, &signed);
        if let Err(issue) = &result {
            invalidate(run, frozen, issue, &signed)?;
        }
        result
    }

    fn replay_pair(
        &self,
        run: &Run,
        frozen: &Frozen,
        snap: &Snapshot,
        report: &Report,
    ) -> Result<(Outcome, Outcome)> {
        self.isolation(&report.isolation)?;
        // Never open contaminated readings. Where isolation is established,
        // replay both roles even if one draft or its prompt fails.
        let pair = (
            self.role(run, frozen, snap, report, Actor::Author),
            self.role(run, frozen, snap, report, Actor::Critic),
        );
        let (author, critic) = match pair {
            (Ok(a), Ok(b)) => (a, b),
            (Err(mut a), Err(b)) => {
                a.diagnostics.extend(secondary(b));
                return Err(a);
            }
            (Err(mut e), Ok(other)) | (Ok(other), Err(mut e)) => {
                e.diagnostics.extend(other.diagnostics);
                return Err(e);
            }
        };
        if author.job.job == critic.job.job
            || author.job.inputs.len() != critic.job.inputs.len()
            || author
                .job
                .inputs
                .iter()
                .any(|b| !critic.job.inputs.contains(b))
        {
            let mut issue = Issue::reject(
                "alignment.independence",
                "Distinct jobs with identical approved input bindings required.",
            );
            issue.diagnostics = author.diagnostics;
            issue.diagnostics.extend(critic.diagnostics);
            return Err(issue);
        }
        Ok((author, critic))
    }

    fn decide_signed(
        &self,
        run: &Run,
        frozen: &Frozen,
        prior: Option<&ParsedRecord>,
        signed: &SignedReview<'_>,
    ) -> Result<Agreement> {
        let SignedReview {
            report,
            signature,
            message,
            snap,
        } = *signed;
        let pair = self.replay_pair(run, frozen, snap, report);
        // A signed question about the human's own words is independent of
        // agreement or replay. It takes precedence over any draft failure.
        let mut problem = match &report.decision {
            Decision::Question {
                words,
                question,
                alternatives,
                example,
            } => {
                if words.trim().is_empty()
                    || question.trim().is_empty()
                    || !frozen.history().any(
                        |r| matches!(r.record(),Record::Objective(o) if o.text.contains(words)),
                    )
                {
                    return Err(Issue::open(
                        "intent.quote",
                        "Question must identify actual human words.",
                    ));
                }
                let stop = Stop::ambiguity(
                    frozen.reference().clone(),
                    &format!("“{words}” {question} {example}"),
                    [&alternatives[0], &alternatives[1]],
                    None,
                )?;
                stop.save(run)?;
                let mut issue = Issue::report(&stop);
                match pair {
                    Ok((a, b)) => {
                        issue.diagnostics = a.diagnostics;
                        issue.diagnostics.extend(b.diagnostics);
                    }
                    Err(e) => issue.diagnostics.extend(secondary(e)),
                }
                return Err(issue);
            }
            Decision::Open { goal } => Some(Issue::open("intent.disputed", goal)),
            Decision::Defect { detail } => Some(Issue::reject("intent.defect", detail)),
            Decision::Grounded {
                rationale,
                assumptions,
            } if rationale.trim().is_empty() || !assumptions.is_empty() => Some(Issue::open(
                "intent.assumptions",
                "Resolve all ungrounded assumptions and record the prose review.",
            )),
            Decision::Grounded { .. } => None,
        };
        let (author, critic) = pair?;
        let mut findings = author.diagnostics;
        findings.extend(critic.diagnostics);
        if problem.is_none()
            && (author.state != State::Proposed
                || critic.state != State::Proposed
                || !findings.is_empty())
        {
            problem = Some(Issue::open(
                "alignment.proposals",
                "No tie-break. Resolve all worker findings separately.",
            ));
        }
        if let Some(mut error) = problem {
            error.diagnostics = findings;
            return Err(error);
        }
        let raw_a = snap.get("translation")?;
        let raw_b = snap.get("independent")?;
        let contract = parse_record(Kind::Contract, raw_a)?;
        let independent = parse_record(Kind::Contract, raw_b)?;
        if frozen.governing_contract().is_some() && prior.is_none() {
            return Err(Issue::open(
                "alignment.prior",
                "The prior frozen contract is unavailable.",
            ));
        }
        frozen.check_evolution(prior, &contract)?;
        let comparison = Comparison::check(&self.checker, raw_a, raw_b)?;
        let review = grounding::review(frozen, snap, &contract, &independent, &self.service)?;
        let bundle = trame_wire::compact::to_vec(&trame_wire::compact::value!({
            "format":"trame.alignment/1","statement":trame_wire::parse_attachment(message)?,
            "signature":signature,"comparison":comparison,"contract":contract.artifact("contract")?,
            "review":review.artifact("review")?
        }))?;
        trame_wire::parse_attachment(&bundle)?;
        verify_run(run, frozen)?;
        let grant = run.workspace(Role::Alignment, &[], &["contract", "review", "alignment"])?;
        store(run, &grant, "contract", raw_a)?;
        store(run, &grant, "review", review.raw_bytes())?;
        let alignment = store(run, &grant, "alignment", &bundle)?;
        let result = Agreement {
            run: run.clone(),
            contract,
            independent,
            review,
            alignment,
            semantics: self.semantics.clone(),
            comparison,
        };
        result.ensure_current()?;
        Ok(result)
    }
}

fn verify_proposal(job: &Job, proposal: Proposal, snap: &Snapshot) -> Result<Outcome> {
    let role = job.role;
    if proposal.reply_frame != snap.get(reply_name(role)?)? {
        return Err(Issue::reject(
            "alignment.replay",
            "Reply differs from the deterministic replay of its retained completion.",
        ));
    }
    let reply = parse_reply(&proposal.reply_frame, job)?;
    let r = reply.record();
    let expected = if r.state == State::Proposed {
        role.outputs().len()
    } else {
        0
    };
    if proposal.artifacts.len() != expected || r.outputs.len() != expected {
        return Err(Issue::reject(
            "alignment.outputs",
            "Incomplete proposal group.",
        ));
    }
    for port in role.outputs() {
        let name = output_name(role, port)?;
        if expected == 0 {
            if snap.get(name).is_ok() {
                return Err(Issue::reject(
                    "alignment.draft",
                    "A diagnostic carried an unauthorized draft.",
                ));
            }
            continue;
        }
        let supplied = snap.get(name)?;
        let reference = Artifact::from_bytes(name, supplied)?;
        if !r
            .outputs
            .iter()
            .any(|b| b.port == *port && b.value == reference)
            || !proposal
                .artifacts
                .iter()
                .any(|o| o.port == *port && o.bytes == supplied)
        {
            return Err(Issue::reject(
                "alignment.outputs",
                "Role-local output differs from signed replay.",
            ));
        }
    }
    Ok(Outcome {
        job: job.clone(),
        state: r.state,
        diagnostics: r.diagnostics.clone(),
    })
}
