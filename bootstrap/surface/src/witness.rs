//! Private comparison with the actual candidate, using a fixed headless
//! schedule and a pipe. Also expose the exact SPIR-V module supplied to
//! Vulkan. No device or render result participates.
use super::plan::*;
use std::io::{self, Write};

fn sample(out: &mut impl Write, result: i32, left: u64) -> io::Result<()> {
    out.write_all(&result.to_le_bytes())?;
    out.write_all(&left.to_le_bytes())
}
fn emit(out: &mut impl Write, m: &Memory, result: i32, left: u64) -> io::Result<()> {
    sample(out, result, left)?;
    for &slot in STATE {
        out.write_all(m[slot].as_flattened())?;
    }
    Ok(())
}

fn trials(out: &mut impl Write) -> Result<(), String> {
    for &(seed, case, count, expected) in TRIALS {
        let mut m = allocate(seed, case);
        let mut left = START_FUEL;
        start(&mut m, &mut left).map_err(|e| format!("trial init: {e:?}"))?;
        emit(out, &m, 0, left).map_err(|e| e.to_string())?;
        let mut sum = 0i64;
        for i in 0..count {
            put(&mut m[EVENTS], 14, &[i as i32]);
            let mut left = FRAME_FUEL;
            let result = bench(&mut m, &mut left).map_err(|e| format!("trial step: {e:?}"))?;
            sum += i64::from(result);
            if (i + 1) % 120 == 0 || i + 1 == count {
                emit(out, &m, result, left)
            } else {
                sample(out, result, left)
            }
            .map_err(|e| e.to_string())?;
        }
        if sum != expected {
            return Err(format!(
                "workload seed={seed} case={case}: expected {expected}, got {sum}"
            ));
        }
        for dt in [0, 1000, 8333, 16667, 50000] {
            put(&mut m[EVENTS], 2, &[dt]);
            let mut left = FRAME_FUEL;
            let value = match frame(&mut m, &mut left).map_err(|e| format!("trial frame: {e:?}"))? {
                Action::Present => 1,
                Action::Idle => 2,
                Action::Quit => 3,
            };
            emit(out, &m, value, left).map_err(|e| e.to_string())?;
        }
    }
    out.flush().map_err(|e| e.to_string())
}

pub fn send(extended: bool) -> Result<(), String> {
    let mut pipe = io::stdout().lock();
    pipe.write_all(&(CODE.len() as u32).to_le_bytes())
        .and_then(|_| pipe.write_all(CODE))
        .map_err(|e| e.to_string())?;
    if extended {
        return trials(&mut pipe);
    }
    let mut m = allocate(6221105, 0);
    let mut left = START_FUEL;
    start(&mut m, &mut left).map_err(|e| format!("initialization: {e:?}"))?;
    emit(&mut pipe, &m, 0, left).map_err(|e| e.to_string())?;
    {
        let mut c = m.clone();
        let mut budget = TEST_FUEL;
        let result = check(&mut c, &mut budget).map_err(|e| format!("checks: {e:?}"))?;
        emit(&mut pipe, &c, result, budget).map_err(|e| e.to_string())?;
    }
    for i in 0..6 {
        if i < 4 {
            put(&mut m[EVENTS], 14, &[i, i % 3]);
            put(&mut m[EVENTS], 2, &[8334]);
            let mut left = FRAME_FUEL;
            let result = bench(&mut m, &mut left).map_err(|e| format!("benchmark: {e:?}"))?;
            emit(&mut pipe, &m, result, left).map_err(|e| e.to_string())?;
        } else if i == 4 {
            put(&mut m[EVENTS], 0, &[0, 0]);
        } else {
            put(&mut m[EVENTS], 0, &[1920, 1080]);
            put(&mut m[EVENTS], 4, &[16]);
            put(&mut m[EVENTS], 12, &[1]);
            put(&mut m[EVENTS], 16, &[9, 0, 0, 0, 0, 0]);
        }
        let mut left = FRAME_FUEL;
        let code = match frame(&mut m, &mut left).map_err(|e| format!("frame: {e:?}"))? {
            Action::Present => 1,
            Action::Idle => 2,
            Action::Quit => 3,
        };
        emit(&mut pipe, &m, code, left).map_err(|e| e.to_string())?;
    }
    pipe.flush().map_err(|e| e.to_string())
}
