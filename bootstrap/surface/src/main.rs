//! Devices provide clock, memory, raw input, text rasterization and Vulkan.
//! The program supplies the loop, commands, GPU stages and all state changes.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(windows)]
mod font;
// Device variants and entry points depend on the linked program.
#[allow(dead_code)]
mod plan;
#[cfg(windows)]
mod platform;
#[cfg(all(test, not(trame_device)))]
mod tests;
#[cfg(windows)]
mod vulkan;
#[cfg(not(trame_device))]
mod witness;
#[cfg(not(trame_device))]
use plan::*;
use std::{
    env,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Default, Debug)]
struct Options {
    seed: Option<i32>,
    case: i32,
    windowed: bool,
    check: bool,
    profile: Option<u32>,
    samples: bool,
    probe: Option<u32>,
    isa: Option<PathBuf>,
    validation: bool,
    workload: bool,
    #[cfg(trame_device)]
    compute_only: bool,
    #[cfg(trame_device)]
    frame_times: bool,
    #[cfg(trame_device)]
    kernel_totals: bool,
    #[cfg(trame_device)]
    fast_compile: bool,
    #[cfg(trame_device)]
    lifecycle: bool,
}
fn number(s: Option<String>) -> Result<u32, String> {
    s.and_then(|n| n.parse().ok())
        .filter(|&n| (1..=200000).contains(&n))
        .ok_or_else(|| "expected a run length in 1..=200000".into())
}
impl Options {
    fn parse() -> Result<Self, String> {
        Self::read(env::args().skip(1))
    }
    fn read(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut opt = Self::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--windowed" => opt.windowed = true,
                "--check" => opt.check = true,
                "--profile" => opt.profile = Some(number(args.next())?),
                "--samples" => opt.samples = true,
                "--probe" => opt.probe = Some(number(args.next())?),
                "--isa" => opt.isa = Some(args.next().ok_or("missing output directory")?.into()),
                "--validation" => opt.validation = true,
                "--workload" => opt.workload = true,
                #[cfg(trame_device)]
                "--compute-only" => opt.compute_only = true,
                #[cfg(trame_device)]
                "--frame-times" => opt.frame_times = true,
                #[cfg(trame_device)]
                "--kernel-totals" => opt.kernel_totals = true,
                #[cfg(trame_device)]
                "--fast-compile" => opt.fast_compile = true,
                #[cfg(trame_device)]
                "--lifecycle" => opt.lifecycle = true,
                "--seed" => {
                    opt.seed = Some(
                        args.next()
                            .and_then(|n| n.parse().ok())
                            .ok_or("expected an i32 seed")?,
                    )
                }
                "--case" => {
                    opt.case = args
                        .next()
                        .and_then(|n| n.parse().ok())
                        .ok_or("expected an i32 benchmark id")?
                }
                _ => return Err(format!("unknown option {arg}")),
            }
        }
        #[cfg(trame_device)]
        if opt.lifecycle
            && (opt.probe.unwrap_or(0) < 6 || !opt.workload || !opt.validation || opt.compute_only)
        {
            return Err(
                "--lifecycle requires --probe 6 or longer, --workload, --validation and rendering"
                    .into(),
            );
        }
        #[cfg(trame_device)]
        if opt.kernel_totals && opt.frame_times {
            return Err(
                "--kernel-totals and --frame-times select different timestamp scopes".into(),
            );
        }
        #[cfg(trame_device)]
        if (opt.compute_only
            || opt.frame_times
            || opt.samples
            || opt.fast_compile
            || opt.kernel_totals)
            && opt.probe.is_none()
        {
            return Err("device timing, samples and --fast-compile require --probe".into());
        }
        #[cfg(not(trame_device))]
        if opt.samples && opt.profile.is_none() {
            return Err("--samples requires --profile".into());
        }
        if [opt.profile.is_some(), opt.probe.is_some(), opt.check]
            .into_iter()
            .filter(|v| *v)
            .count()
            > 1
            || (opt.isa.is_some() || opt.validation || opt.workload) && opt.probe.is_none()
        {
            return Err(
                "select one mode, use --isa, --validation and --workload with --probe".into(),
            );
        }
        Ok(opt)
    }
    fn seed(&self) -> i32 {
        self.seed.unwrap_or_else(|| {
            if self.check || self.profile.is_some() || self.probe.is_some() {
                return 6221105;
            }
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as i32
        })
    }
}
fn stats(label: &str, times: &mut [u64]) {
    if times.is_empty() {
        return;
    }
    times.sort_unstable();
    let percentile =
        |p: usize| times[(times.len() * p).div_ceil(100).saturating_sub(1)] as f64 / 1000.;
    println!(
        "{label} n={} median={:.3}ms p95={:.3}ms p99={:.3}ms max={:.3}ms",
        times.len(),
        percentile(50),
        percentile(95),
        percentile(99),
        percentile(100)
    );
}
#[cfg(not(trame_device))]
fn write_samples(out: &mut impl std::io::Write, samples: &[i32]) -> std::io::Result<()> {
    for (row, group) in samples.chunks(64).enumerate() {
        write!(out, "steps {}", row * 64)?;
        for value in group {
            write!(out, " {value}")?;
        }
        writeln!(out)?;
    }
    out.flush()
}
#[cfg(not(trame_device))]
fn headless(opt: &Options, seed: i32) -> Result<(), String> {
    use std::time::Instant;
    let mut m = allocate(seed, opt.case);
    let t = Instant::now();
    checked(|f| start(&mut m, f), START_FUEL)?;
    let startup = t.elapsed();
    if opt.check {
        replay()?;
        println!("{}", include_str!(concat!(env!("OUT_DIR"), "/claims.txt")));
        println!(
            "Shader storage {}",
            include_str!(concat!(env!("OUT_DIR"), "/storage.txt"))
        );
        let code = checked(|f| check(&mut m, f), TEST_FUEL)?;
        if code != 0 {
            return Err(format!("{}: check failed at {code}", TITLE));
        }
        println!("{}: Trame checks passed, seed={seed}", TITLE);
    } else if let Some(n) = opt.profile {
        println!("{}: seed={seed} case={} init={startup:?}", TITLE, opt.case);
        let mut times = Vec::with_capacity(n as usize);
        let mut samples = opt.samples.then(|| Vec::with_capacity(n as usize));
        let mut total = 0i64;
        for i in 0..n {
            put(&mut m[EVENTS], 14, &[i as i32]);
            let t = Instant::now();
            let sample = checked(|f| bench(&mut m, f), FRAME_FUEL)?;
            times.push(t.elapsed().as_micros() as u64);
            total += i64::from(sample);
            if let Some(values) = &mut samples {
                values.push(sample);
            }
        }
        stats("CPU workload", &mut times);
        if let Some(values) = samples {
            let mut out = std::io::BufWriter::new(std::io::stdout().lock());
            write_samples(&mut out, &values).map_err(|e| format!("writing samples: {e}"))?;
        }
        println!("sum={total}");
    }
    Ok(())
}
fn run(opt: &Options) -> Result<(), String> {
    let seed = opt.seed();
    if opt.check || opt.profile.is_some() {
        #[cfg(not(trame_device))]
        return headless(opt, seed);
        #[cfg(trame_device)]
        return Err(
            "device programs require Vulkan; use --probe with the application's check case".into(),
        );
    }
    #[cfg(windows)]
    {
        platform::run(opt, seed)
    }
    #[cfg(not(windows))]
    {
        Err("This development surface requires Win32 and Vulkan 1.3".into())
    }
}
fn main() -> std::process::ExitCode {
    #[cfg(trame_device)]
    let result = Options::parse().and_then(|o| run(&o));
    #[cfg(not(trame_device))]
    let result = if env::args_os()
        .skip(1)
        .eq([std::ffi::OsStr::new("--witness")])
    {
        witness::send(false)
    } else if env::args_os()
        .skip(1)
        .eq([std::ffi::OsStr::new("--witness-runs")])
    {
        witness::send(true)
    } else {
        Options::parse().and_then(|o| run(&o))
    };
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            #[cfg(windows)]
            if env::args().len() == 1 {
                platform::report(&e);
            }
            std::process::ExitCode::FAILURE
        }
    }
}
