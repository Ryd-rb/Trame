use crate::{Result, fail};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Block,
    End,
    Br(u32),
    BrIf(u32),
    Return,
    Get(u32),
    Set(u32),
    Const(u32),
    Eqz,
    Eq,
    Lt,
    Le,
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    Shl,
    Shr,
}
#[derive(Clone, Debug)]
pub struct Instruction {
    pub offset: usize,
    pub op: Op,
    pub(crate) target: Option<usize>,
    pub(crate) target_height: usize,
}
#[derive(Clone, Debug)]
pub struct Module {
    pub(crate) bytes: Vec<u8>,
    pub(crate) instructions: Vec<Instruction>,
}
impl Module {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }
}
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    base: usize,
}
impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8> {
        let b = *self
            .data
            .get(self.pos)
            .ok_or_else(|| fail("wasm.truncated", "unexpected end").offset(self.base + self.pos))?;
        self.pos += 1;
        Ok(b)
    }
    fn bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| fail("wasm.length", "overflow"))?;
        let b = self
            .data
            .get(self.pos..end)
            .ok_or_else(|| fail("wasm.truncated", "length exceeds subject"))?;
        self.pos = end;
        Ok(b)
    }
    fn u32(&mut self) -> Result<u32> {
        let start = self.pos;
        let mut value = 0u32;
        for i in 0..5 {
            let b = self.byte()?;
            if i == 4 && b & 0xf0 != 0 {
                return Err(fail("wasm.leb", "u32 overflow"));
            }
            value |= u32::from(b & 0x7f) << (7 * i);
            if b & 0x80 == 0 {
                if self.pos - start > 1 && b == 0 {
                    return Err(fail("wasm.leb", "noncanonical unsigned LEB"));
                }
                return Ok(value);
            }
        }
        Err(fail("wasm.leb", "unterminated unsigned LEB"))
    }
    fn i32(&mut self) -> Result<u32> {
        let mut bytes = Vec::new();
        let mut value = 0i64;
        let mut shift = 0;
        loop {
            let b = self.byte()?;
            bytes.push(b);
            value |= i64::from(b & 127) << shift;
            shift += 7;
            if bytes.len() > 5 {
                return Err(fail("wasm.leb", "signed LEB overflow"));
            }
            if b & 128 == 0 {
                if b & 64 != 0 {
                    value |= !0i64 << shift;
                }
                let x = i32::try_from(value).map_err(|_| fail("wasm.leb", "i32 overflow"))?;
                let mut canonical = Vec::new();
                let mut y = x;
                loop {
                    let c = (y & 127) as u8;
                    y >>= 7;
                    let done = (y == 0 && c & 64 == 0) || (y == -1 && c & 64 != 0);
                    canonical.push(if done { c } else { c | 128 });
                    if done {
                        break;
                    }
                }
                if canonical != bytes {
                    return Err(fail("wasm.leb", "noncanonical signed LEB"));
                }
                return Ok(x as u32);
            }
        }
    }
    fn done(&self) -> Result<()> {
        if self.pos == self.data.len() {
            Ok(())
        } else {
            Err(fail("wasm.trailing", "unconsumed section/body bytes"))
        }
    }
    fn expect(&mut self, bytes: &[u8]) -> Result<()> {
        if self.bytes(bytes.len())? == bytes {
            Ok(())
        } else {
            Err(fail("wasm.abi", "wrong section shape or ABI"))
        }
    }
}

pub fn decode(bytes: &[u8]) -> Result<Module> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(fail("wasm.limit", "module exceeds 4 MiB"));
    }
    let mut r = Reader {
        data: bytes,
        pos: 0,
        base: 0,
    };
    r.expect(b"\0asm\x01\0\0\0")?;
    let mut code = None;
    for id in [1, 3, 7, 10] {
        if r.byte()? != id {
            return Err(fail(
                "wasm.section",
                "only type/function/export/code in that order",
            ));
        }
        let len = r.u32()? as usize;
        let base = r.pos;
        let data = r.bytes(len)?;
        let mut s = Reader { data, pos: 0, base };
        match id {
            1 => {
                s.expect(&[1, 0x60, 1, 0x7f, 4, 0x7f, 0x7f, 0x7f, 0x7f])?;
            }
            3 => {
                s.expect(&[1, 0])?;
            }
            7 => {
                s.expect(&[1, 3, b'r', b'u', b'n', 0, 0])?;
            }
            10 => {
                if s.u32()? != 1 {
                    return Err(fail("wasm.functions", "exactly one body required"));
                }
                let len = s.u32()? as usize;
                let body_base = base + s.pos;
                let body = s.bytes(len)?;
                code = Some(decode_body(Reader {
                    data: body,
                    pos: 0,
                    base: body_base,
                })?);
            }
            _ => unreachable!(),
        }
        s.done()?;
    }
    r.done()?;
    Ok(Module {
        bytes: bytes.to_vec(),
        instructions: code.expect("code section visited"),
    })
}
struct Frame {
    start: usize,
    height: usize,
    unreachable: bool,
}
fn pop(stack: &mut usize, frames: &[Frame]) -> Result<()> {
    let f = frames.last().expect("active frame");
    if *stack == f.height && f.unreachable {
        return Ok(());
    }
    if *stack <= f.height {
        return Err(fail("wasm.stack", "operand stack underflow"));
    }
    *stack -= 1;
    Ok(())
}
fn decode_body(mut r: Reader<'_>) -> Result<Vec<Instruction>> {
    let groups = r.u32()?;
    if groups > 16 {
        return Err(fail("wasm.locals", "too many local groups"));
    }
    let mut locals = 0u32;
    for _ in 0..groups {
        let n = r.u32()?;
        if n == 0 || r.byte()? != 0x7f {
            return Err(fail("wasm.locals", "expected nonempty i32 locals"));
        }
        locals = locals
            .checked_add(n)
            .ok_or_else(|| fail("wasm.locals", "overflow"))?;
    }
    if locals != 16 {
        return Err(fail(
            "wasm.locals",
            "exactly sixteen zero initialized i32 locals required",
        ));
    }
    let mut ops: Vec<Instruction> = Vec::new();
    loop {
        if ops.len() >= 65536 {
            return Err(fail("wasm.limit", "instruction limit"));
        }
        let offset = r.base + r.pos;
        let op = match r.byte()? {
            0x02 => {
                if r.byte()? != 0x40 {
                    return Err(fail("wasm.block", "only empty blocks"));
                }
                Op::Block
            }
            0x0b => Op::End,
            0x0c => Op::Br(r.u32()?),
            0x0d => Op::BrIf(r.u32()?),
            0x0f => Op::Return,
            0x20 => Op::Get(r.u32()?),
            0x21 => Op::Set(r.u32()?),
            0x41 => Op::Const(r.i32()?),
            0x45 => Op::Eqz,
            0x46 => Op::Eq,
            0x49 => Op::Lt,
            0x4d => Op::Le,
            0x6a => Op::Add,
            0x6b => Op::Sub,
            0x6c => Op::Mul,
            0x71 => Op::And,
            0x72 => Op::Or,
            0x73 => Op::Xor,
            0x74 => Op::Shl,
            0x76 => Op::Shr,
            b => {
                return Err(
                    fail("wasm.opcode", format!("unsupported opcode {b:02x}")).offset(offset)
                );
            }
        };
        ops.push(Instruction {
            offset,
            op,
            target: None,
            target_height: 0,
        });
        if r.pos == r.data.len() {
            break;
        }
    }
    r.done()?;
    validate_ops(ops)
}
pub(crate) fn validate_ops(mut ops: Vec<Instruction>) -> Result<Vec<Instruction>> {
    if ops.is_empty() || ops.len() > 65536 {
        return Err(fail("wasm.limit", "instruction count"));
    }
    let mut stack = 0;
    let mut frames = vec![Frame {
        start: usize::MAX,
        height: 0,
        unreachable: false,
    }];
    let mut targets = Vec::new();
    for index in 0..ops.len() {
        let op = ops[index].op.clone();
        if frames.is_empty() {
            return Err(fail("wasm.trailing", "operations after function end"));
        }
        let mut target_height = 0;
        match op {
            Op::Block => {
                if frames.len() >= 1024 {
                    return Err(fail("wasm.limit", "block depth"));
                }
                frames.push(Frame {
                    start: index,
                    height: stack,
                    unreachable: false,
                });
            }
            Op::End => {
                let f = frames.last().expect("frame");
                let results = if frames.len() == 1 { 4 } else { 0 };
                for _ in 0..results {
                    pop(&mut stack, &frames)?;
                }
                if stack != f.height {
                    return Err(fail("wasm.stack", "unbalanced block result"));
                }
                let f = frames.pop().expect("frame");
                stack = f.height + results;
                if f.start != usize::MAX {
                    targets.push((f.start, index + 1));
                }
            }
            Op::Br(depth) | Op::BrIf(depth) => {
                if depth as usize >= frames.len() - 1 {
                    return Err(fail(
                        "wasm.branch",
                        "branch must target a forward empty block",
                    ));
                }
                if matches!(op, Op::BrIf(_)) {
                    pop(&mut stack, &frames)?;
                }
                let start = frames[frames.len() - 1 - depth as usize].start;
                target_height = frames[frames.len() - 1 - depth as usize].height;
                targets.push((index, start));
                if matches!(op, Op::Br(_)) {
                    let f = frames.last_mut().expect("frame");
                    stack = f.height;
                    f.unreachable = true;
                }
            }
            Op::Return => {
                for _ in 0..4 {
                    pop(&mut stack, &frames)?;
                }
                let f = frames.last_mut().expect("frame");
                stack = f.height;
                f.unreachable = true;
            }
            Op::Get(n) => {
                if n > 16 {
                    return Err(fail("wasm.local", "invalid local index"));
                }
                stack += 1;
            }
            Op::Set(n) => {
                if n > 16 {
                    return Err(fail("wasm.local", "invalid local index"));
                }
                pop(&mut stack, &frames)?;
            }
            Op::Const(_) => stack += 1,
            Op::Eqz => {
                pop(&mut stack, &frames)?;
                stack += 1;
            }
            _ => {
                if matches!(op, Op::Shl | Op::Shr)
                    && !matches!(
                        index.checked_sub(1).and_then(|n| ops.get(n)).map(|i| &i.op),
                        Some(Op::Const(0..=15))
                    )
                {
                    return Err(fail("wasm.shift", "shift count must be immediate 0..15"));
                }
                pop(&mut stack, &frames)?;
                pop(&mut stack, &frames)?;
                stack += 1;
            }
        }
        ops[index].target_height = target_height;
    }
    if !frames.is_empty() {
        return Err(fail("wasm.block", "unclosed function/block"));
    }
    // Resolve each branch through its lexical label after all end offsets exist.
    for &(i, label) in &targets {
        if matches!(ops[i].op, Op::Br(_) | Op::BrIf(_)) {
            let end = targets
                .iter()
                .find(|(start, _)| *start == label && matches!(ops[*start].op, Op::Block))
                .map(|(_, end)| *end)
                .ok_or_else(|| fail("wasm.branch", "unclosed block"))?;
            ops[i].target = Some(end);
        }
    }
    Ok(ops)
}
