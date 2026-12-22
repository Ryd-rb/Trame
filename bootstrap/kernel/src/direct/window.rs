//! Combine masked reads at constant offsets into a set. Recognize the
//! entire single-return block, including every dependency. Neither the name
//! of the entry nor the values of the offsets are special.
use super::*;

#[cfg(test)]
mod tests;

fn output(s: &Step) -> Value {
    Value::Local(s.out[0].0.clone())
}
fn simple(s: &Step, op: &str) -> bool {
    matches!(&s.op, Op::Simple(v) if v == op)
}
fn literal(v: &Value) -> Option<i32> {
    let Value::Int(_, x) = v else { return None };
    i32::try_from(x).ok()
}

// All inputs are freshly validated structured expansions. A match accounts
// for six steps per word, two per bit, n-1 unions and the return.
pub(super) fn guard(f: &Function) -> Option<String> {
    let [b] = f.blocks.as_slice() else {
        return None;
    };
    let [(buf, Type::Ptr), (base, word)] = b.params.as_slice() else {
        return None;
    };
    let ticks = b.steps.len() + 1;
    let n = ticks / 9;
    if *word != Type::integer("i32") || !ticks.is_multiple_of(9) || !(2..=32).contains(&n) {
        return None;
    }
    let (loads, bits) = b.steps.split_at(6 * n);
    let mut reads = Vec::new();
    for [idx, cast, scale, off, load, mask] in loads.as_chunks::<6>().0 {
        if !matches!(&idx.op, Op::Simple(q) if q=="addw" || q=="subw")
            || idx.args[0] != Value::Local(base.clone())
            || !matches!(&cast.op,Op::Cast(t) if t.signed && t.width==128)
            || cast.args != [output(idx)]
            || !simple(scale, "mulw")
            || scale.args[0] != output(cast)
            || literal(&scale.args[1]) != Some(4)
            || !simple(off, "off")
            || off.args != [Value::Local(buf.clone()), output(scale)]
            || !matches!(&load.op,Op::Load(t) if t==word)
            || load.args != [output(off)]
            || !simple(mask, "and")
            || mask.args[0] != output(load)
        {
            return None;
        }
        let m = literal(&mask.args[1]).filter(|m| (0..32).contains(m))?;
        let d = i64::from(literal(&idx.args[1])?);
        reads.push((if simple(idx, "subw") { -d } else { d }, m, output(mask)));
    }
    let mut bits = bits.iter();
    let mut union = None;
    for (_, _, pos) in &reads {
        let cast = bits.next()?;
        let shift = bits.next()?;
        if !matches!(&cast.op,Op::Cast(t) if !t.signed && t.width==8)
            || cast.args.as_slice() != std::slice::from_ref(pos)
            || !simple(shift, "shl")
            || literal(&shift.args[0]) != Some(1)
            || shift.args[1] != output(cast)
        {
            return None;
        }
        union = Some(if let Some(prev) = union {
            let combine = bits.next()?;
            if !simple(combine, "or") || combine.args != [prev, output(shift)] {
                return None;
            }
            output(combine)
        } else {
            output(shift)
        });
    }
    let Term::Ret(results) = &b.term else {
        return None;
    };
    if bits.next().is_some() || *results != [union?] {
        return None;
    }

    // Only the no-wrap, all-in-bounds case can take this path. Each bit
    // position is in 0..31, so neither the cast nor the shift can fail.
    let lo = reads.iter().map(|r| r.0).min()?;
    let hi = reads.iter().map(|r| r.0).max()?;
    if hi - lo > i64::from(i32::MAX) {
        return None;
    }
    let expr = reads
        .iter()
        .map(|(d, m, _)| format!("(1i32<<(i32::from_le_bytes(window[{}])&{m}))", d - lo))
        .collect::<Vec<_>>()
        .join("|");
    Some(format!(
        "let lo=i64::from(v_{base})+({lo}i64);
         let hi=i64::from(v_{base})+({hi}i64);
         if *r.fuel>={ticks} && lo>=0 && hi<=2147483647 && (hi as usize)<r.buffers[v_{buf}].len(){{
             let window=&r.buffers[v_{buf}][lo as usize..=hi as usize];
             *r.fuel-={ticks};
             return Ok(({expr},));
         }}\n"
    ))
}
