//! Bind the adapters to the actual functions, exact coordinate components,
//! signed indices, flat varyings, locations and fragment execution mode.
use super::*;
use spirv::{BuiltIn, ExecutionModel};

impl Reader<'_> {
    fn port(
        &mut self,
        id: u32,
        class: Class,
        kind: Kind,
        tag: Option<BuiltIn>,
        flat: bool,
    ) -> Result<()> {
        require(self.used_ports.insert(id), "aliased stage interface")?;
        let &(ptr, c) = self.facts.vars.get(&id).ok_or("missing interface global")?;
        let &(storage, t) = self
            .facts
            .ptrs
            .get(&ptr)
            .ok_or("missing interface pointer")?;
        require(
            c == class as u32 && storage == c && self.dict.kind(t)? == kind,
            "port direction or type",
        )?;
        let mut expected = Set::new();
        expected.insert(match tag {
            Some(b) => vec![id, D::BuiltIn as u32, b as u32],
            None => vec![id, D::Location as u32, 0],
        });
        if flat {
            expected.insert(vec![id, D::Flat as u32]);
        }
        let actual = self
            .facts
            .decorations
            .iter()
            .filter(|v| v.first() == Some(&id))
            .cloned()
            .collect::<Set<_>>();
        require(
            actual == expected,
            "interface location, builtin or interpolation",
        )
    }
    pub(super) fn wrapper(&mut self, spec: &[Value]) -> Result<()> {
        let [kind, key] = spec else {
            return Err("stage declaration".into());
        };
        let name = text(key)?;
        let (model, wrapper, ports) = self.dict.entries.remove(name).ok_or("unmatched export")?;
        let (id, _) = self.begin(Unit, &[])?;
        require(id == wrapper, "entry bound to another function")?;
        let (first, second, output) = match (text(kind)?, ports.as_slice()) {
            ("vertex", [index, instance, position, vary]) => {
                require(model == ExecutionModel::Vertex as u32, "vertex model")?;
                self.port(
                    *index,
                    Class::Input,
                    Word,
                    Some(BuiltIn::VertexIndex),
                    false,
                )?;
                self.port(
                    *instance,
                    Class::Input,
                    Word,
                    Some(BuiltIn::InstanceIndex),
                    false,
                )?;
                self.port(
                    *position,
                    Class::Output,
                    Real(4),
                    Some(BuiltIn::Position),
                    false,
                )?;
                self.port(*vary, Class::Output, Word, None, true)?;
                let vertex = self.value(Op::Load, Word, &[*index])?;
                let item = self.value(Op::Load, Word, &[*instance])?;
                self.effect(Op::Store, &[*vary, item.id])?;
                (vertex, item, *position)
            }
            ("fragment", [coords, vary, target]) => {
                require(
                    model == ExecutionModel::Fragment as u32 && self.dict.modes.remove(&wrapper),
                    "fragment origin or model",
                )?;
                self.port(
                    *coords,
                    Class::Input,
                    Real(4),
                    Some(BuiltIn::FragCoord),
                    false,
                )?;
                self.port(*vary, Class::Input, Word, None, true)?;
                self.port(*target, Class::Output, Real(4), None, false)?;
                let v = self.value(Op::Load, Real(4), &[*coords])?;
                let xy = self.value(Op::VectorShuffle, Real(2), &[v.id, v.id, 0, 1])?;
                let instance = self.value(Op::Load, Word, &[*vary])?;
                (xy, instance, *target)
            }
            _ => return Err("unexpected entry interface".into()),
        };
        let r = self.call(name, &[first, second])?;
        require(r.kind == Real(4), "entry result")?;
        self.effect(Op::Store, &[output, r.id])?;
        self.effect(Op::Return, &[])?;
        self.effect(Op::FunctionEnd, &[])?;
        self.summary.entries += 1;
        Ok(())
    }
}
