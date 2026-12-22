//! Derive control obligations from source before running the application.
//! Include both arms and every referenced callee regardless of actual hits.
use super::*;

fn calls(expr: &Expression, pending: &mut Vec<usize>) {
    for token in expr {
        if let Token::Invoke(index) = token {
            pending.push(*index)
        }
    }
}
fn visit(body: &Body, pending: &mut Vec<usize>, sites: &mut BTreeSet<usize>) {
    use Statement::*;
    for step in body {
        match step {
            Let(_, expr) | Set(_, expr) | Eval(expr) | Return(expr) => calls(expr, pending),
            If(id, test, left, right, _) => {
                sites.insert(*id);
                calls(test, pending);
                visit(left, pending, sites);
                visit(right, pending, sites);
            }
            While(id, test, body) => {
                sites.insert(*id);
                calls(test, pending);
                visit(body, pending, sites);
            }
            For(id, _, lo, hi, body) => {
                sites.insert(*id);
                calls(lo, pending);
                calls(hi, pending);
                visit(body, pending, sites);
            }
        }
    }
}

impl Source {
    /// This subset identifies the CPU decisions that can affect live play.
    /// Source-only tests, proofs and benchmarks still appear in the full
    /// inventory. Only use this as a development regression diagnostic.
    pub fn live_sites(&self) -> BTreeSet<usize> {
        let mut pending = Vec::new();
        let mut functions = BTreeSet::new();
        let mut sites = BTreeSet::new();
        for key in ["init", "loop"] {
            for cmd in self.actions.get(key).into_iter().flatten() {
                match cmd {
                    Command::Call(i, _) => pending.push(*i),
                    Command::Test(i, _, _, _) => {
                        sites.insert(*i);
                    }
                }
            }
        }
        while let Some(index) = pending.pop() {
            if functions.insert(index) {
                visit(&self.functions[index].body, &mut pending, &mut sites);
            }
        }
        sites
    }
}
