use super::*;

// A poll and a present enclose one invocation. CPU work must precede all
// GPU work. Every attachment is produced before it is sampled. The only
// implicit image is the final display surface.
impl Context {
    pub(super) fn frame(&mut self, app: &Value, gpu: &Module, events: usize) -> Result<()> {
        let [first, rows @ .., last] = list(&app["loop"])? else {
            return Err("empty loop".into());
        };
        let [poll, n] = list(first)? else {
            return Err("loop must begin with poll".into());
        };
        if name(poll)? != "poll"
            || self.words.get(name(n)?).map(|w| w.slot) != Some(events)
            || !matches!(list(last)?,[v] if v.as_str()==Some("present"))
            || rows.len() > 64
        {
            return Err("loop requires poll of event buffer, bounded body and present".into());
        }
        let mut available = BTreeSet::new();
        for row in list(&app["images"])? {
            if let [tag, n] = list(row)?
                && name(tag)? == "atlas"
            {
                available.insert(name(n)?);
            }
        }
        let mut code = String::new();
        let mut passes = 0;
        self.plan.push_str("pub const PASSES:&[Pass]=&[\n");
        for row in rows {
            let args = list(row)?;
            let op = name(args.first().ok_or("empty device operation")?)?;
            match (op, args) {
                ("call", _) if passes == 0 && self.private_words.is_none() => {
                    writeln!(code, "{};", self.call(row, "void")?).unwrap();
                }
                ("quit" | "idle", [_, arg]) if passes == 0 && self.private_words.is_none() => {
                    let (i, at) = self.word(list(arg)?)?;
                    let action = if op == "quit" { "Quit" } else { "Idle" };
                    writeln!(
                        code,
                        "if i32::from_le_bytes(b{i}[{at}])!=0{{return Ok(Action::{action})}}"
                    )
                    .unwrap();
                }
                ("draw", [_, vs, fs, target, vertices, instances, blend, cache]) => {
                    if passes == 32 {
                        return Err("at most 32 draw passes per frame".into());
                    }
                    let (vs, fs, target) = (name(vs)?, name(fs)?, name(target)?);
                    for (n, kind) in [(vs, Stage::Vertex), (fs, Stage::Fragment)] {
                        let stage = gpu
                            .entries
                            .iter()
                            .find(|e| e.name == n && e.kind == kind)
                            .ok_or_else(|| format!("bad stage {n}"))?;
                        for read in &stage.reads {
                            if self.images.contains_key(read)
                                && (!available.contains(read.as_str()) || target == read)
                            {
                                return Err(format!("{n}: image {read} unavailable or attached"));
                            }
                        }
                    }
                    let display = target == "display";
                    if !display && available.contains("display") {
                        return Err("offscreen draw after display".into());
                    }
                    let dest = if display {
                        None
                    } else {
                        Some(*self.images.get(target).ok_or("unknown target")?)
                    };
                    let blend = match name(blend)? {
                        "opaque" if !available.contains(target) => false,
                        "blend" if display && available.contains(target) => true,
                        _ => return Err("invalid attachment load or blend".into()),
                    };
                    let vertices = number(vertices, 3, 65535)?;
                    if !vertices.is_multiple_of(3) {
                        return Err("expected triangles".into());
                    }
                    let retain = cache.as_str() == Some("retain");
                    if retain && (self.private_words.is_none() || display || blend) {
                        return Err("retain requires an opaque device offscreen pass".into());
                    }
                    let (instances, limit) =
                        if let [n, at, max] = list(instances).unwrap_or_default() {
                            if !blend && !retain {
                                return Err("dynamic count needs a base pass".into());
                            }
                            (
                                Some(self.word(&[n.clone(), at.clone()])?),
                                number(max, 1, 65536)?,
                            )
                        } else {
                            (None, number(instances, 1, 65536)?)
                        };
                    if self.private_words.is_some() {
                        if retain && (instances.is_none() || limit != 1) {
                            return Err("retain requires a dynamic refresh bit".into());
                        }
                        if !retain && cache.as_str() != Some("always") {
                            return Err("compute draws cannot use host cache keys".into());
                        }
                        if let Some((slot, index)) = instances {
                            self.dynamic.push(trame_gpu::compute::Draw {
                                pass: self.dynamic.len() as u32,
                                slot,
                                index: index as u32,
                                vertices: vertices as u32,
                                limit: limit as u32,
                            });
                        }
                    }
                    let cache = if retain || cache.as_str() == Some("always") {
                        None
                    } else {
                        if display {
                            return Err("cannot cache a presentation image".into());
                        }
                        Some(self.word(list(cache)?)?)
                    };
                    writeln!(self.plan,"Pass{{vs:{vs:?},fs:{fs:?},target:{dest:?},vertices:{vertices},instances:{instances:?},limit:{limit},blend:{blend},retain:{retain},cache:{cache:?}}},").unwrap();
                    available.insert(target);
                    passes += 1;
                }
                _ => return Err(format!("invalid or misplaced loop operation {op}")),
            }
        }
        if !available.contains("display") {
            return Err("missing display pass".into());
        }
        self.plan.push_str("];\n");
        code.push_str("Ok(Action::Present)");
        if self.private_words.is_none() {
            self.entry("frame", &code, "Action");
        }
        Ok(())
    }
}
