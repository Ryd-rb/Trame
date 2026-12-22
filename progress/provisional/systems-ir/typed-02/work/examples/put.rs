use trame_systems_ir_provisional::{
    machine::{Data, Effect},
    put,
};
use trame_wire::compact::{self, Value, value};

fn datum(data: &Data) -> Value {
    match data {
        Data::Int(t, n) => value!([
            format!("{}{}", if t.signed { "i" } else { "u" }, t.width),
            n.to_string()
        ]),
        Data::Bool(b) => value!(["bool", b]),
        Data::Ptr(p) => value!(["ptr", p.allocation, p.offset]),
        Data::Task(id, _) => value!(["task", id]),
    }
}
fn effect(effect: &Effect) -> Value {
    match effect {
        Effect::None => value!(["none"]),
        Effect::Branch(b) => value!(["branch", b]),
        Effect::Load(p, bytes) | Effect::Store(p, bytes) => {
            let tag = if matches!(effect, Effect::Load(..)) {
                "load"
            } else {
                "store"
            };
            let hex = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
            value!([tag, p.allocation, p.offset, bytes.len(), hex])
        }
        Effect::Call(name) => value!(["call", name]),
        Effect::Spawn(id) => value!(["spawn", id]),
        Effect::Join(id) => value!(["join", id]),
        Effect::Return(data) | Effect::Exit(data) => {
            let tag = if matches!(effect, Effect::Exit(_)) {
                "exit"
            } else {
                "return"
            };
            value!([tag, data.iter().map(datum).collect::<Vec<_>>()])
        }
        Effect::Io(name, bytes) => value!(["io", name, bytes]),
    }
}
fn replay() -> Result<Value, Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 2 {
        return Err("usage: cargo run --example put -- INDEX BYTE".into());
    }
    let index = args[0].parse::<u64>()?;
    let byte = args[1].parse::<u8>()?;
    let source = include_bytes!("../../../../../../implementation/wire/vectors/put.trame");
    let machine = put::replay(source, index, byte, vec![0xa5; 2048])?;
    let events = machine
        .trace()
        .iter()
        .map(|event| {
            value!({
                "tick": event.tick, "actor": event.actor, "function": event.function,
                "site": event.site, "effect": effect(&event.effect)
            })
        })
        .collect::<Vec<_>>();
    Ok(value!({"format":"trame.systems-replay/1", "status":"development-replay", "events":events}))
}
fn main() -> std::process::ExitCode {
    let (record, exit) = match replay() {
        Ok(record) => (record, std::process::ExitCode::SUCCESS),
        Err(error) => (
            value!({"format":"trame.systems-replay/1", "status":"refused", "detail":error.to_string()}),
            std::process::ExitCode::FAILURE,
        ),
    };
    match compact::to_string(&record) {
        Ok(text) => println!("{text}"),
        Err(error) => {
            eprintln!("{error}");
            return std::process::ExitCode::FAILURE;
        }
    }
    exit
}
