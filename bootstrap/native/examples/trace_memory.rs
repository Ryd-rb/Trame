//! Run each mode in a fresh process. For comparing space only, not a proof.
//! Correctness of the entire event sequence is checked in tests/stream.rs.
#![forbid(unsafe_code)]
use std::{env, hint::black_box, time::Instant};
use trame_native_bootstrap::{Site, TRACE_WINDOW, scan_record, stream_record};

fn main() {
    // Identical input and output buffers, same event consumer for both modes.
    let mode = env::args().nth(1).expect("retained or streamed");
    let source = format!("!s1 (items [{}])", "123 ".repeat(512));
    let sizing = scan_record::<false>(source.as_bytes(), &mut [], u64::MAX).unwrap();
    assert_eq!(sizing.status, 15);
    let mut scratch = vec![0u8; usize::try_from(sizing.value).unwrap() * 8];
    let mut events = 0usize;
    let mut consume = |chunk: &[Site]| {
        events += black_box(chunk).len();
        true
    };
    let start = Instant::now();
    let (ticks, values, slots) = match mode.as_str() {
        "retained" => {
            let r = scan_record::<true>(source.as_bytes(), &mut scratch, u64::MAX).unwrap();
            assert_eq!(r.status, 0);
            for chunk in r.trace.chunks(TRACE_WINDOW) {
                assert!(consume(chunk));
            }
            (r.ticks, r.value, r.trace.capacity())
        }
        "streamed" => {
            let r = stream_record(source.as_bytes(), &mut scratch, u64::MAX, consume).unwrap();
            assert_eq!(r.status, 0);
            (r.ticks, r.value, TRACE_WINDOW)
        }
        _ => panic!("expected retained or streamed"),
    };
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(ticks as usize, events);
    let bytes = size_of::<Site>();
    println!("mode,input_bytes,values,events,site_bytes,slots,trace_payload_bytes,elapsed_ns");
    println!(
        "{mode},{},{values},{events},{bytes},{slots},{},{elapsed}",
        source.len(),
        slots * bytes
    );
    // Let an external sampler read the live process high-water mark. The
    // handshake happens after the timed region and after dropping storage.
    if env::args().nth(2).as_deref() == Some("--hold") {
        std::io::stdin().read_line(&mut String::new()).unwrap();
    }
}
