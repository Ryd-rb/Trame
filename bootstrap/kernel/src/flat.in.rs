// Support for a closed kernel with whole, initialized, disjoint word loans.
// The public wrappers construct all pointer ordinals. No guest operation can
// forge an ordinal. Aliases inside the guest keep their ordinal.
struct Run<'a, 'b, const N: usize> {
    buffers: &'a mut [&'b mut [[u8; 4]]; N],
    fuel: &'a mut u64,
}
impl<const N: usize> Run<'_, '_, N> {
    #[inline(always)]
    fn take(&mut self, n: u64) -> Result<(), Fault> {
        if *self.fuel < n {
            *self.fuel = 0;
            return Err(Fault::Limit);
        }
        *self.fuel -= n;
        Ok(())
    }
    #[inline(always)]
    fn checked<T>(&mut self, pure: u64, value: Option<T>, fault: Fault) -> Result<T, Fault> {
        // Arithmetic has no side effects and is evaluated with checked ops.
        self.take(pure + 1)?;
        match value {
            Some(x) => Ok(x),
            None => {
                *self.fuel += 1;
                Err(fault)
            }
        }
    }
    #[inline(always)]
    fn slot(&mut self, pure: u64, region: usize, index: i32) -> Result<&mut [u8; 4], Fault> {
        // Widening i32 to i128 and multiplying by four cannot overflow.
        // For a full loan a successful word lookup also proves off, alignment,
        // initialized bytes and effect range. Failures spend the exact prefix.
        let i = index as usize;
        let words = &mut self.buffers[region];
        if *self.fuel >= pure + 4 && i < words.len() {
            *self.fuel -= pure + 4;
            return Ok(&mut words[i]);
        }
        Err(Self::declined(self.fuel, pure, i, words.len()))
    }
    #[cold]
    fn declined(left: &mut u64, pure: u64, i: usize, len: usize) -> Fault {
        // off may produce a one-past pointer. Only the access then fails.
        let completed = pure + if i > len { 2 } else { 3 };
        if *left <= completed {
            *left = 0;
            Fault::Limit
        } else {
            *left -= completed;
            if i > len {
                Fault::Position
            } else {
                Fault::Access
            }
        }
    }
}
