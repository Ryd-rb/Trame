//! Bounded development host for real compact UM-S library source. No physical I/O.
pub mod checker;
pub mod evaluator;
pub mod model;
pub use trame_systems_ir_provisional as ir;
pub type Result<T> = std::result::Result<T, String>;
pub const SOURCE: &[u8] = include_bytes!("../library/hardware.trame");
pub const MODEL: &str = "ports-model/1";

/// Explicit, revision-bound fixture registry. Names confer no ambient authority.
pub fn contracts() -> ir::ir::Contracts {
    use ir::{Type, arithmetic::Int, ir::Contract};
    let mut c = ir::ir::Contracts::new();
    for (name, ports) in [
        (
            "gpio",
            vec![("input", false, "u32"), ("output", true, "u32")],
        ),
        ("uart", vec![("status", false, "u8"), ("tx", true, "u8")]),
        ("timer", vec![("counter", false, "u64")]),
        (
            "spi",
            vec![
                ("tx", true, "u8"),
                ("status", false, "u8"),
                ("rx", false, "u8"),
            ],
        ),
        (
            "i2c",
            vec![
                ("control", true, "u8"),
                ("address", true, "u8"),
                ("tx", true, "u8"),
                ("status", false, "u8"),
            ],
        ),
        (
            "adc",
            vec![
                ("channel", true, "u8"),
                ("control", true, "u8"),
                ("status", false, "u8"),
                ("sample", false, "u16"),
            ],
        ),
        ("dma", vec![]),
    ] {
        c.insert(
            format!("{name}_v1"),
            Contract {
                ports: ports
                    .into_iter()
                    .map(|(p, w, t)| (p.into(), (w, Int::parse(t).unwrap())))
                    .collect(),
                ..Contract::default()
            },
        );
    }
    for (name, inputs, outputs) in [
        ("gpio_update", vec!["u32", "u32"], vec!["u32"]),
        ("alarm", vec![], vec!["bool"]),
        ("uart_send", vec!["u8", "u32"], vec!["u16"]),
        ("timer_elapsed", vec!["u64"], vec!["u64"]),
        ("spi_exchange", vec!["u8"], vec!["u16", "u8"]),
        ("i2c_write", vec!["u8", "u8"], vec!["u16"]),
        ("adc_sample", vec!["u8"], vec!["u16", "u16"]),
        ("dma_receive", vec!["ptr", "u64"], vec!["u16", "u64"]),
        ("dma_send", vec!["ptr", "u64"], vec!["u16", "u64"]),
    ] {
        let ty = |s: &str| match s {
            "ptr" => Type::Ptr,
            "bool" => Type::Bool,
            _ => Type::integer(s),
        };
        c.insert(
            format!("{name}_v1"),
            Contract {
                inputs: inputs.into_iter().map(ty).collect(),
                outputs: outputs.into_iter().map(ty).collect(),
                ..Contract::default()
            },
        );
    }
    c
}
