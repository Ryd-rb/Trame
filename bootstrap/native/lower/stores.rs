//! Combine short runs of checked word stores. A failed preflight leaves
//! both the credit and all destinations intact for the precise slow path.
use super::*;

// Each field is a nonnegative constant offset from the same base. The
// optional leading store is directly to that base. No temporary address
// can escape this void return or supply a word value to another store.
pub(super) struct Fields<'a> {
    pub base: &'a Value,
    pub writes: Vec<(u64, &'a Value)>,
}

pub(super) fn describe(tail: &[Step]) -> Option<Fields<'_>> {
    if !(3..=16).contains(&tail.len()) {
        return None;
    }
    let base = tail[0].args.first()?;
    let mut fields = Vec::new();
    let mut next = tail.iter();
    if matches!(tail[0].op, Op::Store(_)) {
        fields.push((0, &next.next()?.args[1]));
    }
    while let Some(off) = next.next() {
        let store = next.next()?;
        if !matches!(&off.op,Op::Simple(op) if op=="off")
            || &off.args[0] != base
            || !matches!(store.op, Op::Store(_))
            || store.args[0] != shift::result(off, &Type::Ptr)?
        {
            return None;
        }
        let Value::Int(_, delta) = &off.args[1] else {
            return None;
        };
        let bytes = u64::try_from(delta).ok()?;
        if !bytes.is_multiple_of(8) || bytes >= 512 {
            return None;
        }
        fields.push((bytes / 8, &store.args[1]));
    }
    Some(Fields {
        base,
        writes: fields,
    })
}

pub(super) fn fields(out: &mut String, tail: &[Step], prior: usize) -> Option<()> {
    let Fields { base, writes } = describe(tail)?;
    let span = writes.iter().map(|(i, _)| i + 1).max()?;
    let base = value(base);
    let debit = prior + tail.len();
    writeln!(
        out,
        "if let Some(row)=words[{base}..].first_chunk_mut::<{span}>()
        && fuel.try_pay({debit}) {{"
    )
    .unwrap();
    for (i, x) in writes {
        writeln!(out, "row[{i}]={}.to_le_bytes();", value(x)).unwrap();
    }
    out.push_str("fuel.defer(1);return Ok(());}\nloan::separate(||{\n");
    Some(())
}

// Canonical writer calls define no local values. Guard every index before
// paying through the last store. Keep one tick owed for its return, and
// preserve source order even for repeated writes to the very same slot.
pub(super) fn columns(out: &mut String, m: &Module, steps: &[Step], prior: &mut usize) -> usize {
    let writes: Vec<_> = steps
        .iter()
        .take(8)
        .map_while(|s| {
            let Op::Call(id) = &s.op else { return None };
            (s.out.is_empty() && shift::access(m, id, true)).then_some((s, id))
        })
        .collect();
    let count = writes.len();
    if count < 2 {
        return 0;
    }
    out.push_str("if ");
    for (s, _) in &writes {
        write!(
            out,
            "{}<{}.len() as u64 && ",
            value(&s.args[1]),
            value(&s.args[0])
        )
        .unwrap();
    }
    writeln!(out, "fuel.try_pay({}) {{", *prior + 8 * count - 1).unwrap();
    for (s, _) in &writes {
        writeln!(
            out,
            "{}[{} as usize]={}.to_le_bytes();",
            value(&s.args[0]),
            value(&s.args[1]),
            value(&s.args[2])
        )
        .unwrap();
    }
    out.push_str("}else{loan::separate(||{\n");
    for (s, id) in writes {
        assert!(columns::access(out, m, s, id, prior));
    }
    assert_eq!(*prior, 1);
    out.push_str("Ok(())})?;}\n");
    count
}
