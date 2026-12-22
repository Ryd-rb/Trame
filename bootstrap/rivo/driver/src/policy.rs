//! Only independently checked alternatives enter this pure guest.
//! Equal costs preserve the earlier proposal. No weighted scalar score.
use super::{Result, digest, pending};
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts},
    machine::{Data, Machine},
};
pub const RAW: &[u8] = include_bytes!("../policy.trame");
fn invalid() -> super::Error {
    pending(
        "driver.policy",
        "installed choice program or result differs",
    )
}
pub fn prefer(old: [u64; 2], new: [u64; 2]) -> Result<bool> {
    if digest(RAW) != "347badefc77fe10bab9d40205c53233c65c9c362d29293a44458434fb7b4ccb6" {
        return Err(invalid());
    }
    let m = Module::decode(RAW).map_err(|_| invalid())?;
    let contracts = Contracts::from([(
        "prefer_contract".to_owned(),
        Contract {
            inputs: vec![Type::integer("u64"); 4],
            outputs: vec![Type::Bool],
            ..Contract::default()
        },
    )]);
    let args = old
        .into_iter()
        .chain(new)
        .map(|i| Data::integer("u64", i).map_err(|_| invalid()))
        .collect::<Result<Vec<_>>>()?;
    let mut machine = Machine::new(m, &contracts, args, Default::default(), Default::default())
        .map_err(|_| invalid())?;
    machine.run_isolated(8).map_err(|_| invalid())?;
    match machine.result(0) {
        Some([Data::Bool(v)]) if machine.tick() == 8 => Ok(*v),
        _ => Err(invalid()),
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn exact_order_including_ties_and_u64_bounds() {
        let pairs = [
            [0, 0],
            [1, 1],
            [1, 2],
            [2, 1],
            [12, 65536],
            [u64::MAX, 0],
            [u64::MAX, u64::MAX],
        ];
        for a in pairs {
            for b in pairs {
                assert_eq!(
                    super::prefer(a, b).unwrap(),
                    b[0] <= a[0] && b[1] <= a[1] && a != b
                )
            }
        }
    }
}
