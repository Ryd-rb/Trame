//! Emit the actual flat kernel for the stand-alone regression and timing driver.
#![forbid(unsafe_code)]
fn main() {
    let source = include_bytes!("stream/recurrence.trame");
    let (_, native) = trame_kernel::compile(source).unwrap();
    print!("{native}");
}
