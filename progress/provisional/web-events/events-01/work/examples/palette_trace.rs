//! Development text trace only. The explicit legacy switch prevents this example
//! from being confused with live Trame source admission.
use trame_web_events::{App, Input, Runtime, Ticket};
fn show(r: &mut Runtime, event: &str) {
    let s = r.snapshot();
    println!(
        "{event}: state={:?}; phase={:?}; external_ticks={}; delivered={:?}; effects={:?}",
        s.state,
        s.phase,
        s.external_ticks,
        s.delivered,
        r.take_effects()
    );
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3, "--legacy-fixture PATH required");
    assert_eq!(args[1], "--legacy-fixture");
    let app = App::parse_legacy(&std::fs::read(&args[2]).expect("fixture bytes"))
        .expect("legacy fixture");
    let mut r = Runtime::new(app, 7, vec![true]).unwrap();
    r.initialize().unwrap();
    show(&mut r, "init");
    for s in ["F800", "G800", "07E0", "001F"] {
        r.admit(0, Input::Text(s.into())).unwrap();
        r.drain().unwrap();
        show(&mut r, s);
    }
    for _ in 0..2 {
        r.admit(1, Input::Null).unwrap();
        r.drain().unwrap();
        show(&mut r, "activate");
    }
    r.suspend().unwrap();
    show(&mut r, "suspend");
    let ticket = |number| Ticket {
        instance: 7,
        generation: 1,
        capability: 0,
        number,
    };
    r.complete(ticket(1), 1).unwrap();
    show(&mut r, "result 1 denied");
    r.resume().unwrap();
    show(&mut r, "resume");
    r.admit(1, Input::Null).unwrap();
    r.drain().unwrap();
    show(&mut r, "activate");
    r.complete(ticket(1), 0).unwrap();
    r.drain().unwrap();
    show(&mut r, "stale result 1");
    r.complete(ticket(2), 0).unwrap();
    r.drain().unwrap();
    show(&mut r, "result 2 success");
    r.admit(1, Input::Null).unwrap();
    r.drain().unwrap();
    show(&mut r, "activate");
    r.dispose().unwrap();
    show(&mut r, "dispose");
    r.complete(ticket(3), 0).unwrap();
    show(&mut r, "post-disposal result 3");
}
