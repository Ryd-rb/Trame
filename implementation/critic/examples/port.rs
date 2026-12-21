//! Non-scored development port. Reads data from stdin only, never provider credentials.
mod support;
use serde::Deserialize;
use std::io::{Read, Write};
use trame_jobs::ModelAdapter;
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Input {
    objective_text: String,
    completion: Option<String>,
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = vec![];
    std::io::stdin()
        .take((trame_jobs::MAX_RECORD + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > trame_jobs::MAX_RECORD {
        return Err("input too large".into());
    }
    let value = trame_wire::parse_attachment(&bytes)?;
    if value.get("completion").is_none() {
        return Err("completion must be explicit null or exact raw JSON string".into());
    }
    let input: Input = serde_json::from_value(value)?;
    let dev = support::development(&input.objective_text);
    let profile = support::profile();
    let _run_identity = dev.run.id();
    let output = if let Some(raw) = input.completion {
        let mut adapter =
            trame_critic::CriticAdapter::new(profile, move |_: &[u8]| Ok(raw.as_bytes().to_vec()));
        let result = adapter.generate(&dev.job, &dev.context);
        serde_json::to_vec(
            &serde_json::json!({"developmentOnly":true,"accepted":result.is_ok(),"attempts":adapter.attempts()}),
        )?
    } else {
        trame_critic::prompt_bytes(&dev.job, &dev.context, &profile)?
    };
    std::io::stdout().write_all(&output)?;
    Ok(())
}
