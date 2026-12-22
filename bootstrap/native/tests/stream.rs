#![forbid(unsafe_code)]
use trame_native_bootstrap::{
    Fault, ScanSummary, Site, StreamError, TRACE_WINDOW, scan_headers, scan_record, stream_headers,
    stream_record,
};

const EXAMPLE: &[u8] = b"!s1 (name m entry f decls [[fn f [] [] c [[b [] [] [r ret []]]]]])";

fn exercise(input: &[u8], capacity: usize, headers: bool) {
    let mut work = vec![0x5a; capacity];
    let full = if headers {
        scan_headers::<true>
    } else {
        scan_record::<true>
    };
    let original = full(input, &mut work, u64::MAX).unwrap();
    let n = original.ticks;
    assert_eq!(n as usize, original.trace.len());
    let k = TRACE_WINDOW as u64;
    let mut limits = vec![0, 1, k - 1, k, k + 1, n / 2, n - 1, n, u64::MAX];
    // Include a batch boundary at every possible remainder for the small case.
    if input == EXAMPLE && capacity != 0 {
        limits.extend(k..=2 * k);
    }
    for limit in limits {
        let mut target = vec![0x5a; capacity];
        let mut delivered = 0;
        let mut compare = |batch: &[Site]| {
            assert!(!batch.is_empty() && batch.len() <= TRACE_WINDOW);
            let end = delivered + batch.len();
            assert_eq!(batch, &original.trace[delivered..end]);
            delivered = end;
            true
        };
        let outcome = if headers {
            stream_headers(input, &mut target, limit, &mut compare)
        } else {
            stream_record(input, &mut target, limit, &mut compare)
        };
        assert_eq!(delivered as u64, n.min(limit));
        if limit < n {
            assert_eq!(outcome, Err(StreamError::Guest(Fault::Limit)));
            let mut reference = vec![0x5a; capacity];
            assert_eq!(
                full(input, &mut reference, limit).unwrap_err(),
                Fault::Limit
            );
            assert_eq!(target, reference);
        } else {
            assert_eq!(
                outcome.unwrap(),
                ScanSummary {
                    ticks: n,
                    status: original.status,
                    value: original.value,
                }
            );
            assert_eq!(target, work);
        }
    }
}

#[test]
fn streamed_events_and_failed_prefixes_match_full_history() {
    for s in [
        EXAMPLE,
        b"!s1 (a 1 '\\u{61}' 2)",
        b"!s1 (name m decls [)",
        b"",
        b"!s1 (k '\xff')",
    ] {
        for capacity in [0, 2049] {
            for headers in [false, true] {
                exercise(s, capacity, headers);
            }
        }
    }
}

#[test]
fn a_consumer_can_reject_the_first_middle_or_final_chunk_without_retry() {
    let scan = scan_headers::<true>(EXAMPLE, &mut [0; 2048], u64::MAX).unwrap();
    assert_eq!(scan.status, 0);
    let last = (scan.trace.len() - 1) / TRACE_WINDOW;
    assert!(last >= 2);
    for stop in [0, 1, last] {
        let mut seen = 0;
        let r = stream_headers(EXAMPLE, &mut [0; 2048], u64::MAX, |sites| {
            assert_eq!(sites, scan.trace.chunks(TRACE_WINDOW).nth(seen).unwrap());
            seen += 1;
            seen <= stop
        });
        assert_eq!(
            r,
            Err(StreamError::Rejected {
                accepted: (stop * TRACE_WINDOW) as u64
            })
        );
        assert_eq!(seen, stop + 1);
    }
    // A real mismatch must be able to stop even on the last page of a fuel stop.
    let mut seen = 0;
    let r = stream_record(EXAMPLE, &mut [], 3, |sites| {
        seen += sites.len();
        false
    });
    assert_eq!(r, Err(StreamError::Rejected { accepted: 0 }));
    assert_eq!(seen, 3);
}
