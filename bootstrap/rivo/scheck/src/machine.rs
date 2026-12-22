//! Closed x64 + trap-monitor development profile. Parse whole cuts including both arms.
//! No host CPU execution, OS calls, arbitrary effective addresses or implicit fallthrough.
use super::*;
use Ty::*;
const TMP: u32 = 4096;
const TICK: &[u8] = &[0x48, 0xff, 0x4f, 16, 0x48, 0xff, 0x47, 32];
#[derive(Debug)]
enum Action {
    Calc(u8, Ty, Ty, usize),
    Branch(Transfer, Transfer),
    Jump(Transfer),
    Enter(usize, usize, usize),
    Leave,
}
#[derive(Debug)]
struct Transfer {
    args: Vec<Read>,
    to: usize,
}
#[derive(Debug)]
enum Read {
    Frame(usize),
    Immediate(u128),
}
#[derive(Debug)]
struct Cut {
    args: Vec<Read>,
    action: Action,
}
pub struct Image {
    cuts: Vec<Cut>,
    entry: usize,
    results: usize,
}
struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
    end: usize,
    labels: &'a Map<usize, usize>,
}
fn encoding() -> Diagnostic {
    invalid("encoding", "unknown, truncated or changed x64 cut")
}
impl Cursor<'_> {
    fn read(&mut self, n: usize) -> Result<&[u8]> {
        let end = self.at + n;
        ensure(end <= self.end, "truncated")?;
        let s = &self.bytes[self.at..end];
        self.at = end;
        Ok(s)
    }
    fn take(&mut self, pattern: &[u8]) -> Result<()> {
        ensure(self.read(pattern.len())? == pattern, "encoding")
    }
    fn dword(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.read(4)?.try_into().unwrap()))
    }
    fn number(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.read(8)?.try_into().unwrap()))
    }
    fn relative(&mut self, op: &[u8]) -> Result<usize> {
        self.take(op)?;
        let displacement = self.dword()? as i32;
        self.at
            .checked_add_signed(displacement as isize)
            .filter(|x| *x <= self.bytes.len())
            .ok_or_else(encoding)
    }
    fn label(&mut self, op: u8) -> Result<usize> {
        let offset = self.relative(&[op])?;
        self.labels
            .get(&offset)
            .copied()
            .ok_or_else(|| invalid("branch", "not a site start"))
    }
    fn service(&mut self) -> Result<(u32, usize)> {
        self.take(&[0xb8])?;
        let id = self.dword()?;
        self.take(&[0xba])?;
        let d = self.dword()? as usize;
        self.take(&[0x0f, 0x0b])?;
        Ok((id, d))
    }
    fn args(&mut self, operands: &[Arg]) -> Result<Vec<Read>> {
        let mut out = vec![];
        for (i, arg) in operands.iter().enumerate() {
            let mut value = 0;
            let mut source = None;
            for half in [0u32, 8] {
                let mut op = [0; 2];
                op.copy_from_slice(self.read(2)?);
                match (&op, arg) {
                    ([0x48, 0xb8], Arg::Const(..)) => {
                        value |= u128::from(self.number()?) << (8 * half)
                    }
                    ([0x48, 0x8b], Arg::Slot(n, _)) => {
                        self.take(&[0x87])?;
                        let d = self.dword()?;
                        ensure(d == 48 + 16 * (*n as u32) + half, "displacement")?;
                        source = Some(((d - half - 48) / 16) as usize);
                    }
                    _ => return Err(encoding()),
                }
                self.take(&[0x48, 0x89, 0x87])?;
                ensure(self.dword()? == TMP + i as u32 * 16 + half, "scratch")?;
            }
            if let Arg::Const(x, _) = arg {
                ensure(*x == value, "immediate")?
            }
            out.push(source.map_or(Read::Immediate(value), Read::Frame));
        }
        Ok(out)
    }
    fn edge(&mut self, e: &Edge) -> Result<Transfer> {
        let args = self.args(&e.args)?;
        self.take(TICK)?;
        ensure(self.service()? == (0x80, args.len()), "rebind")?;
        let to = self.label(0xe9)?;
        ensure(to == e.pc, "edge")?;
        Ok(Transfer { args, to })
    }
    fn compute(&mut self, n: &Node, name: &str) -> Result<Action> {
        let t = n.args[0].ty();
        let u = if name == "store" {
            n.args[1].ty()
        } else {
            n.out[0]
        };
        let dst = 48 + 16 * n.dest;
        let k = if matches!(name, "eq" | "lt" | "le" | "and" | "or" | "xor")
            && !t.signed()
            && t.width() <= 64
        {
            // RAX <- staged lhs. The following instruction consumes the staged rhs.
            self.take(&[0x48, 0x8b, 0x87])?;
            ensure(self.dword()? == TMP, "lhs")?;
            self.take(&[0x48])?;
            let op = self.read(1)?[0];
            self.take(&[0x87])?;
            ensure(self.dword()? == TMP + 16, "rhs")?;
            let code = match op {
                0x3b => {
                    self.take(&[0x0f])?;
                    let cc = self.read(1)?[0];
                    self.take(&[0xc0, 0x0f, 0xb6, 0xc0])?;
                    match cc {
                        0x94 => 15,
                        0x92 => 16,
                        0x96 => 17,
                        _ => return Err(encoding()),
                    }
                }
                0x23 => 9,
                0x0b => 10,
                0x33 => 11,
                _ => return Err(encoding()),
            };
            self.take(&[0x48, 0x89, 0x87])?;
            ensure(self.dword()? as usize == dst, "write-slot")?;
            code
        } else {
            let (id, offset) = self.service()?;
            ensure(
                offset == dst
                    && id >> 24 == 0
                    && ty((id >> 8) as u8)? == t
                    && ty((id >> 16) as u8)? == u,
                "abi",
            )?;
            id as u8
        };
        let tag = match k {
            1 => "add",
            2 => "sub",
            3 => "mul",
            4 => "addw",
            5 => "subw",
            6 => "mulw",
            7 => "div",
            8 => "rem",
            9 => "and",
            10 => "or",
            11 => "xor",
            12 => "inv",
            13 => "shl",
            14 => "lsr",
            15 => "eq",
            16 => "lt",
            17 => "le",
            18 => "asr",
            19 => "cast",
            20 => "bits",
            21 => "select",
            22 => "off",
            23 => "pos",
            24 => "load",
            25 => "store",
            _ => return Err(unresolved("service", "unknown monitor call")),
        };
        ensure(name == tag, "operation")?;
        Ok(Action::Calc(k, t, u, n.dest))
    }
    fn cut(&mut self, pc: usize, n: &Node, fuel: usize) -> Result<Cut> {
        self.take(&[0x48, 0x83, 0x7f, 0x10, 0])?;
        ensure(self.relative(&[0x0f, 0x84])? == fuel, "fuel-guard")?;
        let args = self.args(&n.args)?;
        let action = match &n.op {
            Op::Core(name) => {
                let action = self.compute(n, name)?;
                self.take(TICK)?;
                ensure(self.label(0xe9)? == pc + 1, "next")?;
                action
            }
            Op::If(a, b) => {
                self.take(&[0x80, 0xbf])?;
                ensure(self.dword()? == TMP, "predicate")?;
                self.take(&[0])?;
                let no = self.relative(&[0x0f, 0x84])?;
                let yes = self.edge(a)?;
                ensure(no == self.at, "false-edge")?;
                Action::Branch(yes, self.edge(b)?)
            }
            Op::Go(e) => Action::Jump(self.edge(e)?),
            Op::Call(to) => {
                self.take(TICK)?;
                let (id, dst) = self.service()?;
                ensure(
                    id == 0x81 + ((args.len() as u32) << 8) + ((n.out.len() as u32) << 16)
                        && dst == 48 + n.dest * 16,
                    "call-frame",
                )?;
                let callee = self.label(0xe8)?;
                let resume = self.label(0xe9)?;
                ensure(callee == *to && resume == pc + 1, "call-target")?;
                Action::Enter(callee, resume, n.out.len())
            }
            Op::Ret => {
                self.take(TICK)?;
                ensure(self.service()? == (0x82, args.len()), "return-frame")?;
                self.take(&[0xc3])?;
                Action::Leave
            }
        };
        ensure(self.at == self.end, "trailing")?;
        Ok(Cut { args, action })
    }
}
fn ty(n: u8) -> Result<Ty> {
    match n {
        0 => Ok(Bool),
        1 => Ok(Ptr),
        2..=6 => Ok(U(8 << (n - 2))),
        7..=11 => Ok(I(8 << (n - 7))),
        _ => Err(encoding()),
    }
}
pub fn decode(image: &[u8], code: &[u8], p: &Program, manifest: &[u8]) -> Result<Image> {
    let root = compact::parse(image)?;
    let m = root.fields(&["abi", "base", "code", "entry", "format", "sites", "source"])?;
    ensure(
        m["format"].string()? == "rivo.sys-image/1"
            && m["abi"].string()? == "rivo.sys-x64/1"
            && m["base"].string()? == "0000000000010000",
        "abi",
    )?;
    ensure(
        m["code"].string()? == hash(code) && m["source"].string()? == hash(manifest),
        "digest",
    )?;
    ensure(number(&m["entry"])? == 0, "entry")?;
    let rows = m["sites"].array()?;
    if rows.len() != p.code.len() + 2 {
        return Err(unresolved("profile", "requires complete monitor site map"));
    }
    let mut distinct = Set::new();
    let mut labels = Map::new();
    let mut ranges = vec![];
    let mut end = 0;
    for (i, r) in rows.iter().enumerate() {
        let [a, b, c, x, y] = row(r)?;
        let site = [id(a)?, id(b)?, id(c)?];
        ensure(distinct.insert(site), "duplicate-site")?;
        let start = number(x)?;
        let stop = number(y)?;
        ensure(start == end && start < stop && stop <= code.len(), "layout")?;
        if i == 0 {
            ensure(site == ["host", "host", "entry"], "wrapper")?
        } else if i + 1 == rows.len() {
            ensure(site == ["host", "host", "fuel"], "fuel")?
        } else {
            let s = &p.code[i - 1].site;
            ensure(
                site == [s[0].as_str(), s[1].as_str(), s[2].as_str()],
                "site",
            )?;
            labels.insert(start, i - 1);
        }
        ranges.push((start, stop));
        end = stop;
    }
    ensure(end == code.len(), "coverage")?;
    let cursor = |i: usize| Cursor {
        bytes: code,
        at: ranges[i].0,
        end: ranges[i].1,
        labels: &labels,
    };
    let mut entry = cursor(0);
    entry.take(&[0x48, 0xc7, 7, 0, 0, 0, 0])?;
    let target = entry.label(0xe8)?;
    ensure(
        target == p.entry && entry.relative(&[0xe9])? == end && entry.at == entry.end,
        "wrapper",
    )?;
    let mut tail = cursor(rows.len() - 1);
    let fuel = tail.at;
    tail.take(&[0x48, 0xc7, 7, 1, 0, 0, 0])?;
    ensure(tail.at == end, "fuel")?;
    let mut cuts = vec![];
    for (pc, node) in p.code.iter().enumerate() {
        cuts.push(cursor(pc + 1).cut(pc, node, fuel)?)
    }
    Ok(Image {
        cuts,
        entry: target,
        results: p.outputs.len(),
    })
}

// Machine-side service arithmetic uses bounded register bit patterns, including signed MIN.
fn signed(bits: u128, t: Ty) -> i128 {
    let k = 128 - t.width();
    ((bits << k) as i128) >> k
}
fn checked_signed(n: i128, t: Ty) -> Option<u128> {
    let bits = n as u128 & t.mask();
    (signed(bits, t) == n).then_some(bits)
}
fn arithmetic(k: u8, t: Ty, x: u128, y: u128) -> Option<u128> {
    if t.signed() {
        let a = signed(x, t);
        let b = signed(y, t);
        let v = match k {
            1 => a.checked_add(b),
            2 => a.checked_sub(b),
            3 => a.checked_mul(b),
            7 => a.checked_div(b),
            8 => {
                checked_signed(a.checked_div(b)?, t)?;
                a.checked_rem(b)
            }
            _ => None,
        }?;
        checked_signed(v, t)
    } else {
        match k {
            1 => x.checked_add(y),
            2 => x.checked_sub(y),
            3 => x.checked_mul(y),
            7 => x.checked_div(y),
            8 => x.checked_rem(y),
            _ => None,
        }
        .filter(|z| *z <= t.mask())
    }
}
fn access(write: bool, u: Ty, address: u128, value: u128, regions: &mut [Buffer]) -> Transition {
    let key = address as u64;
    let offset = (address >> 64) as u64;
    let region = regions.get_mut(key as usize).ok_or("identity")?;
    let bytes = (u.width() / 8).max(1) as u64;
    if offset
        .checked_add(bytes)
        .is_none_or(|end| end > region.bytes.len() as u64)
    {
        return Err("bounds");
    }
    if offset & (bytes - 1) != 0 {
        return Err("alignment");
    }
    let grant = if write { region.write } else { region.read };
    let base = offset as usize;
    let count = bytes as usize;
    if grant.saturating_sub(base) < count {
        return Err("grant");
    }
    let mut data = vec![];
    let mut result = 0;
    for j in 0..count {
        let i = base + j;
        let b = if write {
            let b = (value >> (8 * j)) as u8;
            region.bytes[i] = b;
            region.init[i] = true;
            b
        } else {
            if !region.init[i] {
                return Err("uninitialized");
            }
            region.bytes[i]
        };
        data.push(b);
        result |= u128::from(b) << (j * 8);
    }
    if u == Bool && result > 1 {
        return Err("boolean");
    }
    let values = if write { vec![] } else { vec![result] };
    Ok((
        values,
        Some(Event {
            write,
            ptr: address,
            bytes: data,
        }),
    ))
}
fn calculate(k: u8, t: Ty, u: Ty, v: &[u128], buf: &mut [Buffer]) -> Transition {
    let x = v[0];
    let y = v.get(1).copied().unwrap_or(0);
    let z = match k {
        7 | 8 if y == 0 => return Err("division-by-zero"),
        1..=3 | 7 | 8 => arithmetic(k, t, x, y).ok_or("overflow")?,
        4 => x.wrapping_add(y),
        5 => x.wrapping_sub(y),
        6 => x.wrapping_mul(y),
        9 => x & y,
        10 => x | y,
        11 => x ^ y,
        12 => !x,
        13 | 14 | 18 if y >= u128::from(t.width()) => return Err("shift"),
        13 => x << y,
        14 => x >> y,
        18 => (signed(x, t) >> y) as u128,
        15 => u128::from(x == y),
        16 | 17 => {
            let flip = if t.signed() {
                1u128 << (t.width() - 1)
            } else {
                0
            };
            let carry = (x ^ flip) < (y ^ flip);
            u128::from(carry || (k == 17 && x == y))
        }
        19 => {
            if t.signed() && signed(x, t) < 0 {
                if !u.signed() {
                    return Err("cast");
                }
                checked_signed(signed(x, t), u).ok_or("cast")?
            } else {
                if x > u.mask() >> u32::from(u.signed()) {
                    return Err("cast");
                }
                x
            }
        }
        20 => x,
        21 => {
            if x == 1 {
                y
            } else {
                v[2]
            }
        }
        22 => {
            let object = x as u64;
            let base = (x >> 64) as i128;
            let cap = buf.get(object as usize).ok_or("identity")?.bytes.len() as i128;
            let offset = base
                .checked_add(y as i128)
                .filter(|n| (0..=cap).contains(n))
                .ok_or("bounds")?;
            ((offset as u128) << 64) | u128::from(object)
        }
        23 => x >> 64,
        24 | 25 => return access(k == 25, u, x, y, buf),
        _ => unreachable!("decoded service"),
    };
    Ok((vec![z & u.mask()], None))
}
fn stage(args: &[Read], frame: &[u128]) -> Vec<u128> {
    args.iter()
        .map(|op| match op {
            Read::Immediate(x) => *x,
            Read::Frame(i) => frame[*i],
        })
        .collect()
}
pub fn execute(image: &Image, job: &Job) -> Result<Run> {
    // Frame[0..3] is status, fuel, completed. The monitor keeps continuations disjoint.
    let mut frame = vec![0, u128::from(job.fuel), 0];
    frame.extend(&job.args);
    frame.resize(frame.len() + image.results, 0);
    let mut bank = job.args.clone();
    let mut ip = image.entry;
    let mut stack: Vec<(usize, Vec<u128>, usize)> = vec![];
    let mut r = Run::start(job);
    loop {
        if frame[1] == 0 {
            frame[0] = 1;
            return Ok(r.stop(ip, "fuel"));
        }
        let cut = &image.cuts[ip];
        let args = stage(&cut.args, &bank);
        let mut s = Step {
            pc: ip,
            branch: None,
            memory: None,
            values: vec![],
        };
        let mut exit = false;
        match &cut.action {
            Action::Calc(k, t, u, dest) => {
                ensure(*dest == bank.len(), "bank")?;
                match calculate(*k, *t, *u, &args, &mut r.buffers) {
                    Err(fault) => return Ok(r.stop(ip, fault)),
                    Ok((result, event)) => {
                        bank.extend_from_slice(&result);
                        s.values = result;
                        s.memory = event;
                        ip += 1
                    }
                }
            }
            Action::Branch(..) | Action::Jump(_) => {
                let jump = match &cut.action {
                    Action::Branch(t, f) => {
                        let zero = args[0] == 0;
                        s.branch = Some(!zero);
                        if zero { f } else { t }
                    }
                    Action::Jump(edge) => edge,
                    _ => unreachable!(),
                };
                let fresh = stage(&jump.args, &bank);
                s.values = fresh.clone();
                bank = fresh;
                ip = jump.to
            }
            Action::Enter(target, resume, count) => {
                limit(stack.len() < 128)?;
                stack.push((*resume, bank, *count));
                bank = args;
                s.values = bank.clone();
                ip = *target;
            }
            Action::Leave => {
                s.values = args.clone();
                if let Some((resume, mut old, count)) = stack.pop() {
                    ensure(args.len() == count, "continuation")?;
                    old.extend(args);
                    bank = old;
                    ip = resume;
                } else {
                    ensure(args.len() == image.results, "result-slots")?;
                    let start = 3 + job.args.len();
                    frame[start..].copy_from_slice(&args);
                    r.returns = frame[start..].to_vec();
                    exit = true
                }
            }
        }
        frame[1] -= 1;
        frame[2] += 1;
        r.steps.push(s);
        r.remaining = frame[1] as u64;
        if exit {
            ensure(
                frame[0] == 0
                    && frame[2] == r.steps.len() as u128
                    && frame[3..3 + job.args.len()] == job.args,
                "exit",
            )?;
            return Ok(r);
        }
    }
}
