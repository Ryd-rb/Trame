//! Optional local review of a user-requested application frame. No desktop
//! access, permanent readback, or editor launch from a scripted probe.
use super::{Event, Renderer, Window, Word, report};
use crate::vulkan::FeedbackFrame;
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};

#[cfg(trame_feedback)]
const BINDING: &[u8] = include_bytes!(env!("TRAME_FEEDBACK"));
#[cfg(not(trame_feedback))]
const BINDING: &[u8] = &[];

fn bound_editor() -> std::io::Result<(PathBuf, std::fs::File)> {
    let path = std::env::current_exe()?
        .with_file_name("Feedback")
        .join("Review.exe");
    // Match the exact trusted build input, not just a neighbouring filename.
    // Deny writes and deletion while validating and starting the companion.
    let mut file = OpenOptions::new().read(true).share_mode(1).open(&path)?;
    let mut bytes = vec![0; BINDING.len()];
    file.read_exact(&mut bytes)?;
    if bytes != BINDING || file.read(&mut [0])? != 0 || bytes.is_empty() {
        return Err(std::io::Error::other(
            "Feedback editor does not match this player",
        ));
    }
    Ok((path, file))
}

#[derive(Default)]
struct Gate {
    gesture: u8,
    handled: bool,
    completed: bool,
}

impl Gate {
    fn packet(&mut self, events: &[Event], available: bool) -> i32 {
        // Allow for retirement of the input packet through the frame ring.
        self.gesture = self.gesture.saturating_sub(1);
        if events
            .iter()
            .any(|e| matches!(e, Event::Begin(..) | Event::Key(119, true)))
        {
            self.gesture = 8;
        }
        let done = std::mem::take(&mut self.completed);
        (2 * i32::from(available)) | (4 * i32::from(done))
    }

    fn request(&mut self, requested: bool) -> bool {
        if !requested {
            self.handled = false;
        }
        if requested && !self.handled && self.gesture == 0 {
            self.finish(); // expired during suspension: unblock without a frame
        }
        requested && !self.handled
    }

    fn finish(&mut self) {
        self.completed = true;
        self.handled = true;
        self.gesture = 0;
    }
}

pub(super) struct Editor {
    enabled: bool,
    gate: Gate,
}

impl Editor {
    pub fn new(probe: bool) -> Self {
        Self {
            enabled: !probe && !BINDING.is_empty() && bound_editor().is_ok(),
            gate: Gate::default(),
        }
    }

    pub fn poll(&mut self, renderer: &Renderer, events: &[Event], input: &mut [Word]) {
        if self.enabled {
            let flags = self.gate.packet(events, renderer.feedback_available());
            input[13] = (i32::from_le_bytes(input[13]) | flags).to_le_bytes();
        }
    }

    pub fn arm(&mut self, renderer: &mut Renderer, size: [u32; 2]) -> bool {
        if !self.enabled || !self.gate.request(renderer.feedback_requested()) {
            return false;
        }
        match renderer.arm_feedback(size) {
            Ok(armed) => armed,
            Err(e) => {
                self.gate.finish();
                report(&e);
                false
            }
        }
    }

    pub fn show(&mut self, frame: FeedbackFrame<'_>) {
        self.gate.finish();
        if let Err(e) = open(frame) {
            report(&format!("Could not open feedback: {e}"));
        }
    }
}

fn open(frame: FeedbackFrame<'_>) -> std::io::Result<()> {
    let (path, binding) = bound_editor()?;
    let mut editor = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    drop(binding);
    let mut stream = editor.stdin.take().unwrap();
    // Pump our own window while the editor owns input. Never run the
    // application's clock, and don't count this modal interval later.
    let sent = std::thread::scope(|scope| {
        let writer = scope.spawn(move || -> std::io::Result<()> {
            stream.write_all(b"TRMREP01")?;
            for n in [
                frame.size[0],
                frame.size[1],
                u32::from(frame.rgba),
                frame.words.len() as u32,
            ] {
                stream.write_all(&n.to_le_bytes())?;
            }
            for n in frame.words {
                stream.write_all(&n.to_le_bytes())?;
            }
            stream.write_all(&frame.bytes)
        });
        while editor.try_wait()?.is_none() {
            if !Window::dispatch_pending() {
                super::post(Event::Close);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        writer.join().unwrap()
    });
    let status = editor.wait()?;
    sent?;
    if !status.success() {
        return Err(std::io::Error::other(format!("editor exited: {status}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gesture_and_retired_request_are_both_required() {
        let mut gate = Gate::default();
        assert_eq!(gate.packet(&[Event::Move(3, [0, 0])], true), 2);
        assert!(!gate.request(true));
        assert_eq!(gate.packet(&[], true), 6);
        gate.packet(&[Event::Begin(3, [0, 0], false)], true);
        assert!(!gate.request(false));
        for _ in 0..3 {
            gate.packet(&[], true);
        }
        assert!(gate.request(true));
        assert!(gate.request(true)); // failed acquire can retry before completion
        gate.finish();
        assert_eq!(gate.packet(&[], true), 6);
        assert_eq!(gate.packet(&[Event::Key(119, true)], true), 2);
        assert!(!gate.request(true));
        assert!(!gate.request(false));
        for _ in 0..9 {
            gate.packet(&[], true);
        }
        assert!(!gate.request(true));
    }
}
