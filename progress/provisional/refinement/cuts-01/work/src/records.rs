use crate::Artifact;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub format: String,
    pub run: String,
    pub objective: Artifact,
    pub history: Artifact,
    pub contract: Artifact,
    pub review: Artifact,
    pub model: Artifact,
    pub tools: Artifact,
    pub plan: Artifact,
    pub package: Artifact,
    pub maps: Artifact,
    pub stages: Vec<Stage>,
    pub evidence: Vec<Artifact>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub stage: String,
    pub artifact: Option<Artifact>,
    pub exclusion: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub format: String,
    pub profile: String,
    pub source: Artifact,
    pub abi: Artifact,
    pub environment: Artifact,
    pub observations: Artifact,
    pub features: Artifact,
    pub limits: Artifact,
    pub pins: Vec<Pin>,
    pub faults: Option<Artifact>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub asset: String,
    pub offset: u32,
    pub bytes: Artifact,
    pub contract: Artifact,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub format: String,
    pub profile: String,
    pub assets: Vec<Asset>,
    pub entry: String,
    pub loader: Artifact,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub id: String,
    pub kind: String,
    pub content: Artifact,
    pub base: Option<String>,
    pub alignment: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Maps {
    pub format: String,
    pub relations: Vec<Relation>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    pub from: Artifact,
    pub to: Artifact,
    pub cuts: Artifact,
    pub proof: Artifact,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proof {
    pub format: String,
    pub from: Artifact,
    pub to: Artifact,
    pub cuts: Artifact,
    pub method: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Abi {
    pub format: String,
    pub input: u8,
    pub outputs: [u8; 3],
    pub clobbers: Vec<u8>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub format: String,
    pub max_ticks: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinContract {
    pub format: String,
    pub package: Artifact,
    pub source: Artifact,
    pub abi: Artifact,
    pub asset: String,
    pub offset: u32,
    pub length: u32,
}
