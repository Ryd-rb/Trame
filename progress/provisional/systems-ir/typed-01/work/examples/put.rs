use trame_systems_ir_provisional::put;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 2 {
        return Err("usage: cargo run --example put -- INDEX BYTE".into());
    }
    let index = args[0].parse::<u64>()?;
    let byte = args[1].parse::<u8>()?;
    let source = include_bytes!("../../../../../../design/examples/systems/put.trame");
    let machine = put::replay(source, index, byte, vec![0xa5; 2048])?;
    for event in machine.trace() {
        println!("{event:?}");
    }
    Ok(())
}
