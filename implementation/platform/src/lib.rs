//! Single-process immutable slot. Persistence and role authorization belong outside this primitive.
#![forbid(unsafe_code)]

use std::sync::OnceLock;

#[derive(Default)]
pub struct Slot(OnceLock<Box<[u8]>>);

impl Slot {
    /// Exactly one caller wins. The losing caller receives its own candidate back.
    pub fn publish(&self, bytes: Box<[u8]>) -> Result<(), Box<[u8]>> {
        self.0.set(bytes)
    }

    pub fn contents(&self) -> Option<&[u8]> {
        self.0.get().map(Box::as_ref)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::Barrier, thread};

    #[test]
    fn never_replaces_bytes() {
        let slot = Slot::default();
        assert_eq!(slot.contents(), None);
        slot.publish(Box::new([1, 2])).unwrap();
        assert!(slot.publish(Box::new([3])).is_err());
        assert_eq!(slot.contents(), Some([1, 2].as_slice()));
    }

    #[test]
    fn two_writers_one_winner() {
        let slot = Slot::default();
        let start = Barrier::new(2);
        let winners = thread::scope(|s| {
            let writers = [0u8, 1].map(|n| {
                let (start, slot) = (&start, &slot);
                s.spawn(move || {
                    start.wait();
                    slot.publish(Box::new([n])).is_ok()
                })
            });
            writers.map(|w| w.join().unwrap())
        });
        assert_ne!(winners[0], winners[1]);
        let expected = if winners[0] { 0 } else { 1 };
        assert_eq!(slot.contents(), Some([expected].as_slice()));
    }
}
