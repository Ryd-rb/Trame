//! One alternative proposal for a separately charged job. The compiler does
//! no inference from test failures or examples. It enumerates the *contract*
//! predicates on their full domains, factors active expressions within each
//! interval, and reuses a temporary only after its last read. A proposal is
//! never sufficient by itself. Replay the frozen contract with preflight.
use trame_wire::compact;
use trame_wire::{Expr, Instruction as Op, ParsedRecord, Program, Record};

type Result<T> = std::result::Result<T, &'static str>;

// For a fixed AST the ordered dynamic choices determine the active arithmetic
// tree. Comparisons are mathematical even when an intermediate exceeds u16.
// Selected-arm traversal never evaluates the opposite branch.
fn choices(e: &Expr, k: u16, path: &mut Vec<bool>) {
    match e {
        Expr::If(p, a, b) => {
            let yes = p.evaluate(k);
            path.push(yes);
            choices(if yes { a } else { b }, k, path);
        }
        Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) => {
            choices(a, k, path);
            choices(b, k, path);
        }
        Expr::Input | Expr::Literal(_) => (),
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Math {
    Add,
    Sub,
    Mul,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Node {
    Input,
    Word(u16),
    Apply(Math, usize, usize),
}

#[derive(Default, PartialEq, Eq)]
struct Dag {
    nodes: Vec<Node>,
    roots: [usize; 3],
}

impl Dag {
    fn intern(&mut self, n: Node) -> usize {
        if let Some(i) = self.nodes.iter().position(|v| *v == n) {
            return i;
        }
        self.nodes.push(n);
        self.nodes.len() - 1
    }
    fn lower(&mut self, e: &Expr, k: u16) -> usize {
        match e {
            Expr::Input => self.intern(Node::Input),
            Expr::Literal(n) => self.intern(Node::Word(*n)),
            Expr::If(p, a, b) => self.lower(if p.evaluate(k) { a } else { b }, k),
            Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) => {
                let x = self.lower(a, k);
                let y = self.lower(b, k);
                let op = match e {
                    Expr::Add(..) => Math::Add,
                    Expr::Sub(..) => Math::Sub,
                    _ => Math::Mul,
                };
                // Residue laws are valid on the selected arithmetic result,
                // never on the inputs of a comparison.
                let node = match (self.nodes[x], self.nodes[y], op) {
                    (Node::Word(l), Node::Word(r), _) => Node::Word(match op {
                        Math::Add => l.wrapping_add(r),
                        Math::Sub => l.wrapping_sub(r),
                        Math::Mul => l.wrapping_mul(r),
                    }),
                    (_, Node::Word(0), Math::Add | Math::Sub) | (_, Node::Word(1), Math::Mul) => {
                        return x;
                    }
                    (Node::Word(0), _, Math::Add) | (Node::Word(1), _, Math::Mul) => return y,
                    (_, Node::Word(0), Math::Mul) | (Node::Word(0), _, Math::Mul) => Node::Word(0),
                    (_, _, Math::Sub) if x == y => Node::Word(0),
                    _ => Node::Apply(op, x, y),
                };
                self.intern(node)
            }
        }
    }
    fn build(outputs: &[Expr; 3], k: u16) -> Self {
        let mut dag = Self::default();
        dag.roots = outputs.each_ref().map(|e| dag.lower(e, k));
        dag
    }
    fn emit(&self, code: &mut Vec<Op>) -> Result<()> {
        // Mark only nodes reaching the return. A folded term can leave unused
        // children. Traverse reverse topological order to find each final use.
        let mut last = vec![None; self.nodes.len()];
        for r in self.roots {
            last[r] = Some(self.nodes.len());
        }
        for (i, node) in self.nodes.iter().enumerate().rev() {
            if last[i].is_some()
                && let Node::Apply(_, x, y) = *node
            {
                for j in [x, y] {
                    last[j].get_or_insert(i);
                }
            }
        }
        let mut held_until = [0; 15];
        let mut registers = vec![0u8; self.nodes.len()];
        for (i, node) in self.nodes.iter().enumerate() {
            let Some(end) = last[i] else { continue };
            match *node {
                Node::Input => registers[i] = 0,
                Node::Word(0) => registers[i] = 15,
                _ => {
                    // UM16 reads both operands before the destination write.
                    let d = (1u8..=14)
                        .find(|r| held_until[*r as usize] <= i)
                        .ok_or("live value limit")?;
                    registers[i] = d;
                    held_until[d as usize] = end;
                    code.push(match *node {
                        Node::Word(n) => Op::Const(d, n),
                        Node::Apply(op, x, y) => {
                            let (a, b) = (registers[x], registers[y]);
                            match op {
                                Math::Add => Op::Addw(d, a, b),
                                Math::Sub => Op::Subw(d, a, b),
                                Math::Mul => Op::Mulw(d, a, b),
                            }
                        }
                        Node::Input => return Err("unexpected input allocation"),
                    });
                }
            }
            if code.len() >= 64 {
                return Err("instruction limit");
            }
        }
        let [a, b, c] = self.roots.map(|x| registers[x]);
        code.push(Op::Ret(a, b, c));
        Ok(())
    }
}
struct Region {
    high: u16,
    dag: Dag,
}
fn emit(regions: &[Region], code: &mut Vec<Op>) -> Result<()> {
    if code.len() >= 64 {
        return Err("instruction limit");
    }
    if regions.len() == 1 {
        return regions[0].dag.emit(code);
    }
    let (a, b) = regions.split_at(regions.len() / 2);
    let high = a.last().ok_or("empty interval")?.high;
    let (first, second, r) = if high == 0 {
        (b, a, 0)
    } else {
        code.push(Op::Const(1, high));
        code.push(Op::Ule(1, 0, 1));
        (a, b, 1)
    };
    let pos = code.len();
    code.push(Op::Br0(r, 0));
    emit(first, code)?;
    code[pos] = Op::Br0(r, code.len() as u16);
    emit(second, code)
}

/// Return a complete proposed source only. No stream, certificate or
/// publication authority. A resource limitation leaves the goal unresolved.
pub fn partition(record: &ParsedRecord) -> Result<Vec<u8>> {
    let Record::Contract(contract) = record.record() else {
        return Err("expected contract");
    };
    let terms = contract.terms().map_err(|_| "invalid term")?;
    let mut previous = Vec::new();
    let mut path = Vec::new();
    let mut regions = Vec::<Region>::new();
    for k in 0..=u16::MAX {
        path.clear();
        for output in &terms.outputs {
            choices(output, k, &mut path);
        }
        if k == 0 || path != previous {
            let dag = Dag::build(&terms.outputs, k);
            if regions.last().is_none_or(|r| r.dag != dag) {
                // In this encoding 18 path returns and 17 splits (at most
                // one cheaper zero split) already need more than 64 slots.
                if regions.len() >= 17 {
                    return Err("partition limit");
                }
                regions.push(Region { high: k, dag });
            }
            std::mem::swap(&mut previous, &mut path);
        }
        regions.last_mut().ok_or("missing interval")?.high = k;
    }
    let mut code = Vec::new();
    emit(&regions, &mut code)?;
    if code.len() > 64 {
        return Err("instruction limit");
    }
    let program = Program {
        format: "um.program/1".into(),
        profile: "UM16".into(),
        code,
    };
    compact::to_vec(&program).map_err(|_| "cannot serialize program")
}
