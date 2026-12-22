//! Development replay only; no host services are performed.
use trame_web_events::replay::Replay;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("one compact session path required")?;
    if args.next().is_some() {
        return Err("one compact session path required".into());
    }
    let bytes = std::fs::read(path)?;
    let replay = Replay::parse(&bytes).map_err(|e| e.0)?;
    let observations = replay.run().map_err(|e| e.0)?;
    let report = trame_compact::value!({
        "format": "trame.web-event-replay/1", "eligible": false,
        "session": std::str::from_utf8(replay.original_bytes())?,
        "source": std::str::from_utf8(replay.source_bytes())?,
        "observations": observations
    });
    println!("{}", trame_compact::to_string(&report)?);
    Ok(())
}
