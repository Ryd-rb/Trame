use trame_numbers_checks::{SCALAR, execute};
use trame_systems_ir_provisional::machine::Data;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 2 {
        return Err("usage: checked_mul A B".into());
    }
    let values = args
        .iter()
        .map(|arg| {
            let n = arg.parse::<u64>()?;
            Ok(Data::integer("u64", n)?)
        })
        .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
    let machine = execute(SCALAR, "checked_mul", values)?;
    match machine.result(0) {
        Some([Data::Int(_, value), Data::Bool(success)]) => {
            println!(
                "!1 (format trame.numbers-example/1 success {} value {value})",
                if *success { "+" } else { "-" }
            );
        }
        _ => return Err("unexpected result signature".into()),
    }
    Ok(())
}
