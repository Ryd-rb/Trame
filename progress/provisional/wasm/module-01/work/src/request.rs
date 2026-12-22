//! W1 request binding. Authentication, proof checking and admission remain external.
use super::{Candidate, error, json};
use serde::{Deserialize, Serialize};
use trame_wire::{Artifact, Diagnostic, parse_attachment, valid_id};

pub const CIRCUIT_EXCLUSION: &str = "W1 virtual computation has no delivered circuit";
pub const FAULTS_EXCLUSION: &str = "W1 healthy virtual execution without injected faults";
pub const ABI: &[u8] = br#"{"format":"trame.w1-abi/1","export":"run","parameter":"i32","domain":[0,65535],"results":["i32","i32","i32","i32"],"registerLocals":[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15],"tickLocal":16}"#;
pub const LOADER: &[u8] = br#"{"format":"trame.w1-loader/1","imports":false,"start":false,"memory":false,"typedInput":"finite primitive integral number in 0..65535","publication":"withheld"}"#;
pub const MODEL: &[u8] = include_bytes!("../../../../../../design/spec/11-browser.md");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub name: String,
    pub artifact: Option<Artifact>,
    pub exclusion: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub format: String,
    pub profile: String,
    pub run: String,
    pub objective: Artifact,
    pub history: Artifact,
    pub contract: Artifact,
    pub review: Artifact,
    pub source: Artifact,
    pub stages: Vec<Stage>,
    pub maps: Artifact,
    pub model: Artifact,
    pub tools: Artifact,
    pub evidence: Vec<Artifact>,
    pub bundle: Artifact,
    pub environment: Artifact,
    pub policy: Artifact,
}
/// Bytes supplied through the coordinator's approved registry, never fetched by path/URL.
pub struct Attachment {
    reference: Artifact,
    bytes: Vec<u8>,
}
impl Attachment {
    pub fn new(reference: Artifact, bytes: Vec<u8>) -> Result<Self, Diagnostic> {
        reference.verify(&bytes)?;
        Ok(Self { reference, bytes })
    }
    pub fn from_bytes(name: &str, bytes: &[u8]) -> Result<Self, Diagnostic> {
        Self::new(Artifact::from_bytes(name, bytes)?, bytes.into())
    }
    pub fn reference(&self) -> &Artifact {
        &self.reference
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Caller-owned registry with exact Artifact identity lookup; no implicit name aliases.
pub fn resolve<'a>(
    registry: &'a [Attachment],
    reference: &Artifact,
) -> Result<&'a [u8], Diagnostic> {
    let mut matching = registry.iter().filter(|a| &a.reference == reference);
    let found = matching
        .next()
        .ok_or_else(|| error(format!("missing {}", reference.name)))?;
    if matching.next().is_some() {
        return Err(error("duplicate registry reference"));
    }
    reference.verify(&found.bytes)?;
    Ok(&found.bytes)
}
impl Request {
    /// Validates complete producer bindings against the sealed candidate. This is not a verdict.
    pub fn bind(&self, candidate: &Candidate, registry: &[Attachment]) -> Result<(), Diagnostic> {
        candidate.verify()?;
        if self.format != "trame.web-request/1"
            || self.profile != "web-um16/1"
            || !valid_id(&self.run)
        {
            return Err(error("expected W1 request profile and valid run"));
        }
        let refs = candidate.references()?;
        if self.source != refs[0] || self.stages.len() != 7 {
            return Err(error("source or stage count mismatch"));
        }
        for (stage, reference) in self.stages[..5].iter().zip(&refs) {
            if stage.name != reference.name
                || stage.artifact.as_ref() != Some(reference)
                || stage.exclusion.is_some()
            {
                return Err(error("ordered computation stage mismatch"));
            }
        }
        for (stage, (name, reason)) in self.stages[5..]
            .iter()
            .zip([("circuit", CIRCUIT_EXCLUSION), ("faults", FAULTS_EXCLUSION)])
        {
            if stage.name != name
                || stage.artifact.is_some()
                || stage.exclusion.as_deref() != Some(reason)
            {
                return Err(error("unsupported exclusion"));
            }
        }
        let dependencies = [
            &self.objective,
            &self.history,
            &self.contract,
            &self.review,
            &self.source,
            &self.maps,
            &self.model,
            &self.tools,
            &self.bundle,
            &self.environment,
            &self.policy,
        ];
        for reference in dependencies.into_iter().chain(&self.evidence).chain(&refs) {
            resolve(registry, reference)?;
        }
        let objective = trame_wire::parse_record(
            trame_wire::Kind::Objective,
            resolve(registry, &self.objective)?,
        )?;
        let contract = trame_wire::parse_record(
            trame_wire::Kind::Contract,
            resolve(registry, &self.contract)?,
        )?;
        let review =
            trame_wire::parse_record(trame_wire::Kind::Review, resolve(registry, &self.review)?)?;
        let history_refs = trame_wire::parse_history_refs(resolve(registry, &self.history)?)?;
        let history = history_refs
            .iter()
            .map(|reference| {
                trame_wire::parse_record(trame_wire::Kind::Objective, resolve(registry, reference)?)
            })
            .collect::<Result<Vec<_>, Diagnostic>>()?;
        trame_wire::validate_history(&history, &objective)?;
        let (
            trame_wire::Record::Objective(o),
            trame_wire::Record::Contract(c),
            trame_wire::Record::Review(r),
        ) = (objective.record(), contract.record(), review.record())
        else {
            unreachable!()
        };
        c.bind_objective(o)?;
        if r.objective != self.objective
            || r.contract != self.contract
            || r.outcome != trame_wire::Status::Aligned
        {
            return Err(error("review does not align exact objective and contract"));
        }
        for reference in [&r.independent, &r.challenge_log] {
            resolve(registry, reference)?;
        }
        let independent = trame_wire::parse_record(
            trame_wire::Kind::Contract,
            resolve(registry, &r.independent)?,
        )?;
        r.bind_subjects(&objective, &contract, &independent)?;
        trame_wire::parse_challenges(resolve(registry, &r.challenge_log)?)?;
        if self.evidence.len() < 3 || self.evidence.len() > 1_000_000 {
            return Err(error("require at least three evidence references"));
        }
        if resolve(registry, &self.model)? != MODEL {
            return Err(error("unsupported producer model"));
        }
        for (reference, bytes) in refs.iter().zip([
            candidate.source(),
            candidate.source(),
            candidate.source(),
            candidate.target(),
            candidate.binary(),
        ]) {
            if resolve(registry, reference)? != bytes {
                return Err(error("stage bytes changed"));
            }
        }
        let maps = parse_attachment(resolve(registry, &self.maps)?)?;
        let links: Vec<Artifact> =
            serde_json::from_value(maps).map_err(|e| error(e.to_string()))?;
        if links.len() != 4 {
            return Err(error("require four ordered adjacent-stage maps"));
        }
        for (index, link) in links.iter().enumerate() {
            let actual = parse_attachment(resolve(registry, link)?)?;
            let expected = serde_json::json!({"format":"trame.w1-refinement/1","before":refs[index],"after":refs[index+1],"rule":if index<2 {"exact-identity"} else if index==2 {"um16-forward-blocks/1"} else {"wasm-canonical-encoding/1"},"map":Artifact::from_bytes("lowering-map",candidate.map())?});
            if actual != expected {
                return Err(error("refinement identity or rule mismatch"));
            }
        }
        let map_ref = Artifact::from_bytes("lowering-map", candidate.map())?;
        if resolve(registry, &map_ref)? != candidate.map() {
            return Err(error("lowering map mismatch"));
        }
        let bundle = parse_attachment(resolve(registry, &self.bundle)?)?;
        let expected = serde_json::json!({"format":"trame.web-bundle/1","profile":"web-um16/1","entry":"module.wasm","abi":Artifact::from_bytes("abi",ABI)?,"files":[{"path":"module.wasm","mediaType":"application/wasm","artifact":refs[4]}],"loader":Artifact::from_bytes("loader",LOADER)?});
        if bundle != expected {
            return Err(error("bundle profile, files or loader mismatch"));
        }
        for (name, bytes) in [("abi", ABI), ("loader", LOADER)] {
            resolve(registry, &Artifact::from_bytes(name, bytes)?)?;
        }
        let tools = trame_wire::parse_tools(resolve(registry, &self.tools)?)?;
        if tools.environment != self.environment || tools.policy != self.policy {
            return Err(error("tools/environment/policy mismatch"));
        }
        for tool in [
            &tools.compiler,
            &tools.generator,
            &tools.runner,
            &tools.checker,
            &tools.environment,
            &tools.policy,
        ] {
            resolve(registry, tool)?;
        }
        Ok(())
    }
    pub fn parse(bytes: &[u8]) -> Result<Self, Diagnostic> {
        let value = parse_attachment(bytes)?;
        if !value.is_object() {
            return Err(error("request must be an object"));
        }
        let request: Self =
            serde_json::from_value(value.clone()).map_err(|e| error(e.to_string()))?;
        if serde_json::to_value(&request).map_err(|e| error(e.to_string()))? != value {
            return Err(error(
                "request objects require every named field with exact shape",
            ));
        }
        if request.format != "trame.web-request/1" || request.profile != "web-um16/1" {
            return Err(error("cross-profile request"));
        }
        Ok(request)
    }
}

/// Materialize only candidate-derived attachments. Objective, review, tools and authority are caller inputs.
pub fn attachments(candidate: &Candidate) -> Result<Vec<Attachment>, Diagnostic> {
    candidate.verify()?;
    let refs = candidate.references()?;
    let mut out = Vec::new();
    for (name, bytes) in [
        ("source", candidate.source()),
        ("preopt", candidate.source()),
        ("postopt", candidate.source()),
        ("target", candidate.target()),
        ("binary", candidate.binary()),
        ("lowering-map", candidate.map()),
        ("abi", ABI),
        ("loader", LOADER),
        ("model", MODEL),
    ] {
        out.push(Attachment::from_bytes(name, bytes)?);
    }
    let mut links = Vec::new();
    for index in 0..4 {
        let bytes = json(
            &serde_json::json!({"format":"trame.w1-refinement/1","before":refs[index],"after":refs[index+1],"rule":if index<2 {"exact-identity"} else if index==2 {"um16-forward-blocks/1"} else {"wasm-canonical-encoding/1"},"map":Artifact::from_bytes("lowering-map",candidate.map())?}),
        )?;
        let attachment = Attachment::from_bytes(&format!("map-{index}"), &bytes)?;
        links.push(attachment.reference.clone());
        out.push(attachment);
    }
    out.push(Attachment::from_bytes("maps", &json(&links)?)?);
    let bytes = json(
        &serde_json::json!({"format":"trame.web-bundle/1","profile":"web-um16/1","entry":"module.wasm","abi":Artifact::from_bytes("abi",ABI)?,"files":[{"path":"module.wasm","mediaType":"application/wasm","artifact":refs[4]}],"loader":Artifact::from_bytes("loader",LOADER)?}),
    )?;
    out.push(Attachment::from_bytes("bundle", &bytes)?);
    Ok(out)
}
