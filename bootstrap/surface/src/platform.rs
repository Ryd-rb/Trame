//! Win32 message translation. No device borrows live in the event queue.
use crate::{Options, plan::*, stats, vulkan::Renderer};
#[cfg(trame_device)]
mod feedback;
#[cfg(trame_device)]
pub(crate) mod loading;
const MOUSE: u32 = 65536;
#[derive(Default)]
struct Pad {
    buttons: u16,
    sticks: [i16; 4],
    trigger: [u8; 2],
}
use std::{
    cell::RefCell,
    mem::zeroed,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use winapi::{
    shared::{minwindef::*, windef::*},
    um::{libloaderapi::GetModuleHandleW, winuser::*, xinput::*},
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn report(reason: &str) {
    // SAFETY: null owner, both NUL-terminated strings live through the call.
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(reason).as_ptr(),
            wide(TITLE).as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}
#[derive(Clone, Copy)]
enum Event {
    Begin(u32, [i32; 2], bool),
    Move(u32, [i32; 2]),
    End(u32),
    Wheel(i32),
    Key(i32, bool),
    Cancel,
    Focus(bool),
    Close,
    Leave,
}
thread_local! {
    static QUEUE: RefCell<Vec<Event>> = const {RefCell::new(Vec::new())};
}
fn post(e: Event) {
    QUEUE.with_borrow_mut(|v| {
        if v.len() >= 1024 {
            v.clear();
            v.push(Event::Cancel);
        }
        v.push(e)
    });
}
fn client(lp: LPARAM) -> [i32; 2] {
    [lp as i16 as i32, (lp >> 16) as i16 as i32]
}

unsafe extern "system" fn dispatch(h: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    #[cfg(trame_device)]
    if let Some(result) = loading::message(h, msg, wp, lp) {
        return result;
    }
    // SAFETY: all messages are processed on the creating thread. Capture
    // and pointer queries use this window and only the current message ID.
    unsafe {
        match msg {
            WM_CLOSE => post(Event::Close),
            WM_DESTROY => PostQuitMessage(0),
            WM_ACTIVATEAPP => post(Event::Focus(wp != 0)),
            WM_CANCELMODE => post(Event::Cancel),
            WM_CAPTURECHANGED => post(Event::End(MOUSE)),
            WM_POINTERCAPTURECHANGED => post(Event::End(wp as u16 as u32)),
            WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP => {
                let id = wp as u16 as u32;
                let mut info: POINTER_INFO = zeroed();
                let valid = GetPointerInfo(id, &mut info) != 0;
                let mut pt = if valid {
                    info.ptPixelLocation
                } else {
                    POINT {
                        x: lp as i16 as i32,
                        y: (lp >> 16) as i16 as i32,
                    }
                };
                if valid && info.pointerFlags & POINTER_FLAG_CANCELED != 0
                    || ScreenToClient(h, &mut pt) == 0
                {
                    post(Event::End(id));
                    return 0;
                }
                let p = [pt.x, pt.y];
                if msg == WM_POINTERDOWN {
                    post(Event::Begin(id, p, false));
                } else {
                    post(Event::Move(id, p));
                }
                if msg == WM_POINTERUP {
                    post(Event::End(id));
                }
            }
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_MOUSEMOVE => {
                // Ignore mouse messages synthesized for a touch or pen
                // already delivered through the pointer path.
                if (GetMessageExtraInfo() as u32 & 0xffffff00) == 0xff515700 {
                    return 0;
                }
                let p = client(lp);
                match msg {
                    WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
                        SetCapture(h);
                        post(Event::Begin(MOUSE, p, msg == WM_RBUTTONDOWN));
                    }
                    WM_MOUSEMOVE => {
                        let mut watch = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: h,
                            dwHoverTime: 0,
                        };
                        TrackMouseEvent(&mut watch);
                        post(Event::Move(MOUSE, p));
                    }
                    _ => {
                        post(Event::Move(MOUSE, p));
                        post(Event::End(MOUSE));
                        ReleaseCapture();
                    }
                }
            }
            WM_MOUSELEAVE => post(Event::Leave),
            WM_MOUSEWHEEL => post(Event::Wheel((wp >> 16) as i16 as i32)),
            WM_KEYDOWN if lp & (1 << 30) == 0 => post(Event::Key(wp as i32, true)),
            WM_KEYUP => post(Event::Key(wp as i32, false)),
            WM_ERASEBKGND => return 1,
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
    }
    0
}

struct Window(HWND);
impl Window {
    fn new(windowed: bool, fixed_probe: bool) -> Result<Self, String> {
        // SAFETY: one UI thread owns both the class and its HWND. The class
        // and title strings remain alive until Windows has copied them.
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let name = wide("TrameSurface1");
            let hinst = GetModuleHandleW(null());
            let mut class: WNDCLASSW = zeroed();
            class.lpfnWndProc = Some(dispatch);
            class.hInstance = hinst;
            class.lpszClassName = name.as_ptr();
            class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            if RegisterClassW(&class) == 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            let (style, width, height) = if fixed_probe {
                (WS_POPUP, 1920, 1080)
            } else if windowed {
                (
                    WS_OVERLAPPEDWINDOW,
                    (w * 3 / 4).min(1440),
                    (h * 3 / 4).min(900),
                )
            } else {
                (WS_POPUP, w, h)
            };
            let hwnd = CreateWindowExW(
                WS_EX_APPWINDOW,
                name.as_ptr(),
                wide(TITLE).as_ptr(),
                style,
                (w - width) / 2,
                (h - height) / 2,
                width,
                height,
                null_mut(),
                null_mut(),
                hinst,
                null_mut(),
            );
            if hwnd.is_null() {
                return Err(std::io::Error::last_os_error().to_string());
            }
            Ok(Self(hwnd))
        }
    }
    fn size(&self) -> [u32; 2] {
        // SAFETY: self owns a live HWND and writes into a local RECT.
        unsafe {
            let mut r: RECT = zeroed();
            if IsIconic(self.0) != 0 || GetClientRect(self.0, &mut r) == 0 {
                return [0, 0];
            }
            [r.right.max(0) as u32, r.bottom.max(0) as u32]
        }
    }
    fn dispatch_pending() -> bool {
        // SAFETY: messages and callbacks belong to this window's UI thread.
        unsafe {
            let mut msg: MSG = zeroed();
            for _ in 0..512 {
                if PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) == 0 {
                    break;
                }
                if msg.message == WM_QUIT {
                    return false;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        true
    }
    fn pump(&self, events: &mut Vec<Event>) -> bool {
        if !Self::dispatch_pending() {
            return false;
        }
        QUEUE.with_borrow_mut(|v| std::mem::swap(events, v));
        true
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: renderer and event dispatch have released the window.
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

#[derive(Default)]
struct Controller {
    slot: Option<u32>,
    retry: Option<Instant>,
}
impl Controller {
    fn read(id: u32) -> Option<Pad> {
        // SAFETY: API takes a slot from 0 to 3 and a live output struct.
        let p = unsafe {
            let mut state: XINPUT_STATE = zeroed();
            if XInputGetState(id, &mut state) != 0 {
                return None;
            }
            state.Gamepad
        };
        Some(Pad {
            buttons: p.wButtons,
            sticks: [p.sThumbLX, p.sThumbLY, p.sThumbRX, p.sThumbRY],
            trigger: [p.bLeftTrigger, p.bRightTrigger],
        })
    }
    fn poll(&mut self) -> Pad {
        if let Some(i) = self.slot {
            if let Some(p) = Self::read(i) {
                return p;
            }
            self.slot = None;
        }
        let now = Instant::now();
        if self.retry.is_none_or(|t| t <= now) {
            for i in 0..4 {
                if let Some(p) = Self::read(i) {
                    self.slot = Some(i);
                    return p;
                }
            }
            self.retry = Some(now + Duration::from_secs(1));
        }
        Pad::default()
    }
}

impl Event {
    fn words(self) -> [i32; 6] {
        match self {
            Self::Begin(id, [x, y], right) => [1, id as i32, x, y, right as i32, 0],
            Self::Move(id, [x, y]) => [2, id as i32, x, y, 0, 0],
            Self::End(id) => [3, id as i32, 0, 0, 0, 0],
            Self::Wheel(amount) => [4, amount, 0, 0, 0, 0],
            Self::Key(k, down) => [if down { 5 } else { 6 }, k, 0, 0, 0, 0],
            Self::Cancel => [7, 0, 0, 0, 0, 0],
            Self::Focus(active) => [8, active as i32, 0, 0, 0, 0],
            Self::Close => [9, 0, 0, 0, 0, 0],
            Self::Leave => [10, MOUSE as i32, 0, 0, 0, 0],
        }
    }
}

struct Device {
    pad: Controller,
    events: Vec<Event>,
    active: bool,
    then: Instant,
    ordinal: i32,
}
impl Device {
    fn poll(&mut self, window: &Window, input: &mut [Word], probe: bool) -> bool {
        self.events.clear();
        if !window.pump(&mut self.events) {
            return false;
        }
        let size = window.size();
        let now = Instant::now();
        let micros = now.duration_since(self.then).as_micros().min(250000) as i32;
        self.then = now;
        let mut count = 0;
        for event in &self.events {
            if let Event::Focus(active) = event {
                self.active = *active;
            }
            // A hidden device probe must not consume physical input as
            // application actions. Device discovery still exercises XInput.
            if !probe || matches!(event, Event::Close) {
                put(input, 16 + count * 6, &event.words());
                count += 1;
            }
        }
        let pad = self.pad.poll();
        let p = if !probe && self.active {
            pad
        } else {
            Pad::default()
        };
        let [lx, ly, rx, ry] = p.sticks.map(i32::from);
        put(input, 0, &[size[0] as i32, size[1] as i32, micros]);
        put(
            input,
            4,
            &[
                i32::from(p.buttons),
                lx,
                ly,
                rx,
                ry,
                i32::from(p.trigger[0]),
                i32::from(p.trigger[1]),
                i32::from(self.active || probe),
                count as i32,
                i32::from(self.pad.slot.is_some()),
                self.ordinal,
            ],
        );
        self.ordinal = self.ordinal.wrapping_add(1);
        true
    }
}
pub fn run(opt: &Options, seed: i32) -> Result<(), String> {
    let probe = opt.probe.is_some();
    let mut memory = allocate(seed, opt.case);
    let window = Window::new(opt.windowed, probe && COMPUTE.is_some() && !opt.windowed)?;
    let size = window.size();
    let launch = Instant::now();
    #[cfg(trame_device)]
    let loading = (!probe)
        .then(|| loading::Launch::show(&window))
        .transpose()?;
    put(&mut memory[EVENTS], 0, &[size[0] as i32, size[1] as i32]);
    let atlas = crate::font::build(&mut memory)?;
    #[cfg(not(trame_device))]
    checked(|f| start(&mut memory, f), START_FUEL)?;
    // SAFETY: HWND and module handle remain live until after Renderer drops.
    let renderer = unsafe {
        Renderer::new(
            window.0 as isize,
            GetModuleHandleW(null()) as isize,
            size,
            atlas,
            opt,
        )
    };
    #[cfg(trame_device)]
    {
        if let Some(loading) = loading {
            loading::update(COMPUTE.unwrap().kernels.len());
            if loading.cancelled() {
                return Ok(());
            }
        }
    }
    let renderer = renderer?;
    if probe {
        // SAFETY: read-only system capabilities for the current desktop.
        let (digitizer, touches) = unsafe {
            (
                GetSystemMetrics(SM_DIGITIZER),
                GetSystemMetrics(SM_MAXIMUMTOUCHES),
            )
        };
        println!(
            "{}: {}x{} seed={seed} initialization={:?} digitizer={digitizer:#x} contacts={touches}",
            TITLE,
            size[0],
            size[1],
            launch.elapsed()
        );
    } else {
        #[cfg(not(trame_device))]
        // SAFETY: created above, owned by this thread.
        unsafe {
            ShowWindow(window.0, SW_SHOW);
        }
    }
    let mut device = Device {
        pad: Controller::default(),
        events: Vec::with_capacity(1024),
        // SAFETY: the live device window belongs to this thread. It may
        // have lost focus while the driver was compiling.
        active: probe || COMPUTE.is_none() || unsafe { GetActiveWindow() == window.0 },
        then: Instant::now(),
        ordinal: 0,
    };
    #[cfg(trame_device)]
    return device_run(&mut device, &window, &mut memory, renderer, opt);
    #[cfg(not(trame_device))]
    {
        let mut renderer = renderer;
        let mut cpu = Vec::new();
        let mut wall = Vec::new();
        let mut submitted = 0;
        let mut retries = 0;
        let mut total = 0i64;
        let mut pending = false;
        let mut prior_cpu = Duration::ZERO;
        let mut prior_wall = Duration::ZERO;
        while device.poll(&window, &mut memory[EVENTS], probe) {
            let size = [0, 1].map(|i| u32::from_le_bytes(memory[EVENTS][i]));
            let begin = Instant::now();
            if opt.workload {
                // Advance exactly one application-defined benchmark per submitted
                // frame. A surface retry redraws that state without a second step.
                put(&mut memory[EVENTS], 14, &[submitted as i32]);
                if !pending {
                    put(&mut memory[EVENTS], 2, &[8333]);
                    let result = checked(|f| bench(&mut memory, f), FRAME_FUEL)?;
                    total += i64::from(result);
                    pending = true;
                }
                put(&mut memory[EVENTS], 2, &[0]);
            }
            let action = checked(|f| frame(&mut memory, f), FRAME_FUEL)?;
            let elapsed = begin.elapsed();
            match action {
                Action::Quit => break,
                Action::Idle => std::thread::sleep(Duration::from_millis(16)),
                Action::Present if size.contains(&0) => {
                    std::thread::sleep(Duration::from_millis(16))
                }
                Action::Present => {
                    if renderer.draw(&memory, size)? {
                        if let Some(n) = opt.probe {
                            submitted += 1;
                            cpu.push((prior_cpu + elapsed).as_micros() as u64);
                            wall.push((prior_wall + begin.elapsed()).as_micros() as u64);
                            prior_cpu = Duration::ZERO;
                            prior_wall = Duration::ZERO;
                            pending = false;
                            if submitted == n {
                                break;
                            }
                        }
                        continue;
                    }
                }
            }
            if probe {
                prior_cpu += elapsed;
                prior_wall += begin.elapsed();
                retries += 1;
                if retries > 240 {
                    return Err("no surface progress".into());
                }
            }
        }
        renderer.finish(None)?;
        if let Some(n) = opt.probe {
            if submitted != n {
                return Err(format!("only {submitted}/{n} submissions"));
            }
            println!("presented={submitted} controller={:?}", device.pad.slot);
            if opt.workload {
                println!("workload case={} sum={total} retries={retries}", opt.case);
            }
            stats("CPU program", &mut cpu);
            stats("update through present", &mut wall);
        }
        Ok(())
    }
}

#[cfg(trame_device)]
fn device_run(
    device: &mut Device,
    window: &Window,
    memory: &mut Memory,
    mut renderer: Renderer,
    opt: &Options,
) -> Result<(), String> {
    let probe = opt.probe.is_some();
    let mut wall = Vec::with_capacity(opt.probe.unwrap_or(0) as usize);
    let mut submitted = 0u32;
    let mut retries = 0u32;
    let mut consecutive = 0u32;
    let session_start = probe.then(Instant::now);
    let mut feedback = feedback::Editor::new(probe);
    let mut pending = false;
    let mut began = Instant::now();
    loop {
        if renderer.quit_requested() {
            break;
        }
        if !pending {
            if !device.poll(window, &mut memory[EVENTS], probe) {
                break;
            }
            feedback.poll(&renderer, &device.events, &mut memory[EVENTS]);
            began = Instant::now();
            if opt.workload {
                // Three successive packets span exactly 25 ms.
                put(
                    &mut memory[EVENTS],
                    2,
                    &[if submitted.is_multiple_of(3) {
                        8334
                    } else {
                        8333
                    }],
                );
            }
            put(&mut memory[EVENTS], 14, &[submitted as i32]);
        }
        let mut size = window.size();
        if opt.lifecycle {
            // Exercise the real minimized and resize paths without sending
            // window events or changing the application's scripted packet.
            match submitted {
                1 | 4 => size = [0, 0],
                3 => size[0] = size[0].saturating_sub(1).max(1),
                _ => {}
            }
        }
        let reviewing = feedback.arm(&mut renderer, size);
        let accepted = if opt.compute_only || size.contains(&0) {
            renderer.advance(memory)?;
            if size.contains(&0) {
                std::thread::sleep(Duration::from_millis(16));
            }
            true
        } else {
            renderer.draw(memory, size)?
        };
        if accepted {
            consecutive = 0;
            if reviewing {
                feedback.show(renderer.take_feedback()?);
                device.then = Instant::now();
            }
            submitted = submitted.wrapping_add(1);
            pending = false;
            if let Some(n) = opt.probe {
                wall.push(began.elapsed().as_micros() as u64);
                if submitted == n {
                    break;
                }
            }
        } else {
            pending = true;
            retries += 1;
            consecutive += 1;
            if consecutive > 240 {
                return Err("no surface progress".into());
            }
        }
    }
    renderer.finish(session_start)?;
    if let Some(n) = opt.probe {
        if n != submitted {
            return Err(format!("only {submitted}/{n} submissions"));
        }
        println!("submitted={submitted} retries={retries}");
        stats(
            if opt.compute_only {
                "host compute submission"
            } else {
                "host submit through present"
            },
            &mut wall,
        );
    }
    Ok(())
}
