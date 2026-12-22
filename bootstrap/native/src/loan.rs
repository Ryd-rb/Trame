//! A closed word graph can keep the allocation in a Rust borrow. Guest
//! pointers then need only a byte position. The caller has established the
//! identity, initialized contents, alignment and full rights for this loan.
#![allow(dead_code, reason = "a standalone module may have no eligible graph")]
use super::Fault;

pub(super) struct Fuel(pub(super) u64);

impl Fuel {
    // The failed instruction needs one more tick than its completed prefix.
    // A prior fuel stop always wins, even if a pure expression was evaluated
    // speculatively. No store or call can cross such a pending debit.
    #[cold]
    pub(super) fn fail(&mut self, completed: u64, fault: Fault) -> Fault {
        if self.0 <= completed {
            self.0 = 0;
            Fault::Limit
        } else {
            self.0 -= completed;
            fault
        }
    }

    #[inline(always)]
    pub(super) fn pay(&mut self, cost: u64) -> Result<(), Fault> {
        let Some(left) = self.0.checked_sub(cost) else {
            self.0 = 0;
            return Err(Fault::Limit);
        };
        self.0 = left;
        Ok(())
    }
}

#[inline(always)]
pub(super) fn offset(words: &[[u8; 8]], base: u64, delta: i128) -> Result<u64, Fault> {
    let next = i128::from(base)
        .checked_add(delta)
        .and_then(|n| u64::try_from(n).ok())
        .ok_or(Fault::Position)?;
    if next > words.len() as u64 * 8 {
        return Err(Fault::Position);
    }
    Ok(next)
}

#[inline(always)]
pub(super) fn index(words: &[[u8; 8]], pos: u64) -> Result<usize, Fault> {
    // Only whole allocations qualify. A one-past pointer is valid for off,
    // but even a misaligned access past the end must report Access first.
    if pos
        .checked_add(8)
        .is_none_or(|end| end > words.len() as u64 * 8)
    {
        return Err(Fault::Access);
    }
    if !pos.is_multiple_of(8) {
        return Err(Fault::Alignment);
    }
    Ok((pos / 8) as usize)
}
