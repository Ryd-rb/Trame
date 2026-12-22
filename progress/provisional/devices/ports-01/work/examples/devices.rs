use trame_devices_provisional::{
    SOURCE,
    evaluator::{self, Data},
    model::{Host, Port},
};
fn main() -> Result<(), String> {
    let mut host = Host::new(
        &["uart"],
        vec![
            Port::new("uart", "status", false, 8, 0),
            Port::new("uart", "status", false, 8, 1),
            Port::new("uart", "tx", true, 8, 65),
        ],
    );
    let report = evaluator::run(
        SOURCE,
        "uart_send",
        vec![Data::integer("u8", 65u8), Data::integer("u32", 2u32)],
        &mut host,
        100,
    )?;
    println!(
        "!1 (format trame.device-demo/1 model ports-model/1 scope modeled-only status ok ticks {} transitions {})",
        report.ticks,
        host.normal.len()
    );
    Ok(())
}
