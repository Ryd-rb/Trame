//! Exact UM16 encoding by the installed Trame compiler. The bootstrap
//! and typed execution must agree, including the cost and rejected offsets.
use super::{Result, pending, reject};
use trame_bootstrap::{Bootstrap, IMAGE_CAPACITY};
use trame_native_bootstrap::{Machine, Region, encoder};
use trame_vm::Program;

fn incomplete() -> super::Error {
    pending("driver.encoder", "no complete encoder agreement")
}
pub fn translate(input: &[u8]) -> Result<(Vec<u8>, u64)> {
    if !input.starts_with(b"!u1\n") && !input.starts_with(b"!u1\r\n") {
        return Err(reject("driver.source", "expected compact UM16 source"));
    }
    let source = Bootstrap::installed().map_err(|_| incomplete())?;
    let actual = source
        .interpret(input, IMAGE_CAPACITY)
        .map_err(|e| pending("driver.model", e.0))?;
    let mut bytes = [0xa5; IMAGE_CAPACITY];
    let mut init = [false; IMAGE_CAPACITY];
    let mut regions = [
        Region::input(input, 1).map_err(|_| incomplete())?,
        Region::uninitialized(&mut bytes, &mut init, 8)
            .map_err(|_| incomplete())?
            .restrict(8..IMAGE_CAPACITY, 0..IMAGE_CAPACITY)
            .map_err(|_| incomplete())?,
    ];
    let mut vm = Machine::<false>::new(&mut regions, 250_000).map_err(|_| incomplete())?;
    let a = vm.base(0).map_err(|_| incomplete())?;
    let b = vm.base(1).map_err(|_| incomplete())?;
    let (code, pos) = encoder::v_compile(&mut vm, a, input.len() as u64, b, IMAGE_CAPACITY as u64)
        .map_err(|_| incomplete())?;
    if (code, pos, vm.ticks()) != (actual.status, actual.position, actual.ticks) {
        return Err(incomplete());
    }
    if code != 0 {
        return Err(reject(
            "driver.source",
            format!("UM16 encoder diagnostic {code} at {pos}"),
        ));
    }
    let compiled = actual.image.ok_or_else(incomplete)?;
    if vm.bytes(1).map_err(|_| incomplete())?.get(..compiled.len()) != Some(&compiled) {
        return Err(incomplete());
    }
    let original =
        Program::from_source(input).map_err(|e| reject("driver.source", e.to_string()))?;
    let decoded = Program::from_image(&compiled).map_err(|_| incomplete())?;
    if original.instructions() != decoded.instructions() {
        return Err(incomplete());
    }
    Ok((compiled, actual.ticks))
}

#[cfg(test)]
mod tests {
    #[test]
    fn exact_words_and_late_errors() {
        let src = b"!u1\nret 0 0 0\n";
        let (raw, ticks) = super::translate(src).unwrap();
        assert_eq!(ticks, 512);
        assert_eq!(raw, b"UM16\x01\x00\x01\x00\x12\x00\x00\x00");
        assert!(super::translate(b"!u1\nret 0 0 0\njmp 0").is_err());
    }
}
