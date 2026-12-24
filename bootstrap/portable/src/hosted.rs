//! Source-only bootstrap of a single, installed Trame compiler. The
//! predecessor receives the expanded source as data. No machine-code input
//! is accepted by the portable runner.
use super::{
    Buffers, Event, Fault, Frame, Program, Region, Run, Slot, Stop, Workspace, base, difference,
    mapping, natural, work,
};
use std::io::{self, Write};

#[cfg(test)]
#[path = "../../../progress/provisional/self-host/compiler-01/work/cases/zuno/mod.rs"]
mod zuno;

#[cfg(test)]
#[path = "../../../progress/provisional/self-host/compiler-01/work/cases/driver.rs"]
mod regression;

pub const SOURCES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/driver.sources"));
pub const LENGTHS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/driver.lengths"));
pub const LINKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/driver.trame"));
pub const WORDS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/driver.words"));
pub const SITES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/driver.tsv"));
pub const INPUT: &[u8] = include_bytes!("../../../compiler.trc");
pub const LIMIT: u64 = 100_000_000_000;
pub const FILES: [&str; 7] = [
    "linked.trame",
    "code.words",
    "sites.tsv",
    "origins.bin",
    "map.bin",
    "program.exe",
    "build.bin",
];
const MIB: usize = 1 << 20;
/// Byte bounds in pure-entry order from scratch through evidence.
pub const CAPACITIES: [usize; 8] = [
    12_583_104 * 8,
    4 * MIB,
    4 * MIB,
    4 * MIB,
    4 * MIB,
    16 * MIB,
    64 * MIB,
    256,
];
const ALIGN: [usize; 8] = [8, 1, 8, 1, 8, 8, 8, 8];

fn stack() -> (Vec<Frame>, Vec<Slot>, Vec<Slot>) {
    (
        vec![Frame::default(); 256],
        vec![Slot::default(); 65_536],
        vec![Slot::default(); 256],
    )
}

pub struct Driver<'a>(Program<'a>);
impl<'a> Driver<'a> {
    pub fn checked(words: &[u8], sites: &'a [u8]) -> Result<Self, Fault> {
        Program::admit(words, sites, WORDS, SITES, "build_exe").map(Self)
    }

    pub fn program(&self) -> &Program<'a> {
        &self.0
    }

    /// Package the seven initialized products of this exact installed
    /// compiler. Descriptor bytes enter as a separate read-only loan.
    /// The installed Trame writer owns the entire manifest, including
    /// member order, lengths, digests and compact syntax.
    pub fn package(&self, files: &[Vec<u8>]) -> Result<(u64, Vec<u8>), Stop> {
        if files.len() != FILES.len() || INPUT.len() > 4 * MIB {
            return Err(Fault::Storage.into());
        }
        let mut ctl = vec![0; 0x420000];
        let mut marks = vec![0; ctl.len() / 8];
        let mut regions = vec![Region::input(SOURCES, 1), Region::input(LENGTHS, 8)];
        for (i, file) in files.iter().enumerate() {
            if file.len() > CAPACITIES[i + 1] {
                return Err(Fault::Storage.into());
            }
            regions.push(Region::input(file, ALIGN[i + 1]));
        }
        regions.push(Region::input(INPUT, 1));
        regions.push(work(&mut ctl, &mut marks, 8)?);
        let mut inputs = vec![
            base(0),
            natural(SOURCES.len()),
            base(1),
            natural(LENGTHS.len() / 8),
        ];
        inputs.extend((2..=9).map(base));
        inputs.extend([natural(INPUT.len()), base(10)]);
        let (mut frames, mut registers, mut transfer) = stack();
        let mut ws = Workspace {
            frames: &mut frames,
            registers: &mut registers,
            transfer: &mut transfer,
        };
        let (ticks, count) = self.0.run(
            "pack_installed",
            &inputs,
            &mut regions,
            ws.loan(),
            LIMIT,
            |_| {},
        )?;
        let run = ws.result(ticks, count, false)?;
        drop(regions);
        let fail = |fault| Stop {
            fault,
            completed: ticks,
            word: None,
        };
        if run.status != 0 || !(1..=4096).contains(&run.value) {
            return Err(fail(Fault::Image));
        }
        let bytes = 32768..32768 + run.value as usize;
        if bytes.clone().any(|i| marks[i / 8] & (1 << (i % 8)) == 0) {
            return Err(fail(Fault::Uninitialized));
        }
        Ok((ticks, ctl[bytes].to_vec()))
    }

    /// The caller receives no mutable output loans on failure. The seven
    /// returned vectors have their exact initialized lengths on success.
    pub fn build(
        &self,
        source: &[u8],
        sizes: &[u8],
        capacities: [usize; 8],
        fuel: u64,
        observe: impl FnMut(Event<'_>),
    ) -> Result<(Run, Vec<Vec<u8>>), Stop> {
        if !sizes.len().is_multiple_of(8)
            || sizes.len() > 256 * 8
            || source.len() > 4 * MIB
            || fuel > LIMIT
            || capacities.iter().zip(CAPACITIES).any(|(&n, max)| n > max)
        {
            return Err(Fault::Storage.into());
        }
        let (mut frames, mut registers, mut transfer) = stack();
        let mut ws = Workspace {
            frames: &mut frames,
            registers: &mut registers,
            transfer: &mut transfer,
        };
        let mut data = capacities.map(|n| vec![0; n]);
        let mut flags = capacities.map(|n| vec![0; n.div_ceil(8)]);
        let mut args = vec![
            base(0),
            natural(source.len()),
            base(1),
            natural(sizes.len() / 8),
        ];
        let mut regions = vec![Region::input(source, 1), Region::input(sizes, 8)];
        for (i, (buf, marks)) in data.iter_mut().zip(&mut flags).enumerate() {
            args.push(base(i + 2));
            args.push(natural(buf.len() / if i == 0 || i == 2 { 8 } else { 1 }));
            regions.push(work(buf, marks, ALIGN[i])?);
        }
        let (ticks, n) = self
            .0
            .run("build_exe", &args, &mut regions, ws.loan(), fuel, observe)?;
        let result = ws.result(ticks, n, true)?;
        if result.status != 0 {
            return Ok((result, vec![]));
        }
        let fail = |fault| Stop {
            fault,
            completed: ticks,
            word: None,
        };
        regions[9].initialized(56).map_err(fail)?;
        drop(regions);
        let mut lengths = [0usize; 7];
        for (length, value) in lengths.iter_mut().zip(data[7][..56].chunks_exact(8)) {
            *length = usize::try_from(u64::from_le_bytes(value.try_into().unwrap()))
                .map_err(|_| fail(Fault::Storage))?;
        }
        if lengths[6] != 1
            || lengths[5] as u64 != result.value
            || result.part != Some((sizes.len() / 8) as u64)
        {
            return Err(fail(Fault::Image));
        }
        lengths[1] = lengths[1]
            .checked_mul(8)
            .ok_or_else(|| fail(Fault::Storage))?;
        lengths[6] = 56;
        let mut files = Vec::new();
        for ((mut buf, marks), len) in data.into_iter().zip(flags).skip(1).zip(lengths) {
            if len > buf.len() || (0..len).any(|i| marks[i / 8] & (1 << (i % 8)) == 0) {
                return Err(fail(Fault::Uninitialized));
            }
            buf.truncate(len);
            files.push(buf);
        }
        Ok((result, files))
    }
}

/// Generate both products anew with the installed mapped predecessor.
/// Comparison uses the separate source-to-word traversal in build.rs.
pub fn prepare() -> Result<[Vec<u8>; 3], String> {
    let compiler = mapping::Compiler::checked(mapping::WORDS, mapping::SITES)
        .map_err(|e| format!("mapped predecessor {e:?}"))?;
    let (mut frames, mut registers, mut transfer) = stack();
    let mut scratch = vec![0; 8 * (130 + 3 * SOURCES.len())];
    let mut scratch_marks = vec![0; scratch.len() / 8];
    let mut files = [vec![], vec![], vec![]];
    let mut left = LIMIT;
    for (i, expected) in [LINKED, WORDS, SITES].into_iter().enumerate() {
        let stack = Workspace {
            frames: &mut frames,
            registers: &mut registers,
            transfer: &mut transfer,
        };
        let mut output = vec![0; expected.len()];
        let b = Buffers {
            scratch: &mut scratch,
            scratch_marks: &mut scratch_marks,
            output: &mut output,
            output_marks: &mut vec![0; expected.len().div_ceil(8)],
        };
        let run = match i {
            0 => compiler
                .program()
                .link(SOURCES, LENGTHS, b, stack, left, |_| {}),
            1 => compiler.program().emit(&files[0], b, stack, left, |_| {}),
            _ => compiler.sites(&files[0], b, stack, left, |_| {}),
        }
        .map_err(|e| format!("{}: {e:?}", FILES[i]))?;
        left -= run.ticks;
        if run.status != 0
            || run.value != (expected.len() / if i == 1 { 8 } else { 1 }) as u64
            || (i == 0 && run.part != Some((LENGTHS.len() / 8) as u64))
        {
            return Err(format!("{}: {run:?}", FILES[i]));
        }
        if let Some(diff) = difference(expected, &output) {
            return Err(format!("{}: {diff:?}", FILES[i]));
        }
        files[i] = output;
    }
    Driver::checked(&files[1], &files[2]).map_err(|e| format!("installation {e:?}"))?;
    Ok(files)
}

/// Ordered streaming format shared only by contract with the recovery
/// reader. Positions refer to the independently bound source/site table.
pub fn event(w: &mut impl Write, e: Event<'_>) -> io::Result<()> {
    use super::Observation::*;
    let kind = match e.observed {
        Step => 0u64,
        Branch(true) => 1,
        Branch(false) => 2,
        Load(..) => 3,
        Store(..) => 4,
    };
    w.write_all(&((kind << 56) | e.word as u64).to_le_bytes())?;
    if let Load(id, at, width, bits) | Store(id, at, width, bits) = e.observed {
        for v in [
            id as u64,
            at,
            width as u64,
            bits as u64,
            (bits >> 64) as u64,
        ] {
            w.write_all(&v.to_le_bytes())?;
        }
    }
    Ok(())
}

pub fn finish(w: &mut impl Write, outcome: Result<Run, Stop>) -> io::Result<()> {
    let (code, ticks, word, count) = match outcome {
        Ok(r) => (0, r.ticks, u64::MAX, 3),
        Err(s) => (
            s.fault as u64 + 1,
            s.completed,
            s.word.map_or(u64::MAX, |v| v as u64),
            0,
        ),
    };
    for v in [(255u64 << 56) | code, ticks, word, count] {
        w.write_all(&v.to_le_bytes())?;
    }
    if let Ok(r) = outcome {
        for v in [3, r.status as u64, 0, 6, r.part.unwrap(), 0, 6, r.value, 0] {
            w.write_all(&v.to_le_bytes())?;
        }
    }
    w.flush()
}
