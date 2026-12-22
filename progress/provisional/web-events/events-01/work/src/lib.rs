//! Independent development reference semantics for the finite web-app/1 rules profile.
//! This is not a UM-S lowering, proof checker, browser adapter or release authority.
use serde::{
    Deserialize, Deserializer,
    de::{self, MapAccess, SeqAccess, Visitor},
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
pub mod mailbox;

pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);
fn err<T>(s: impl Into<String>) -> Result<T> {
    Err(Error(s.into()))
}

// Reject duplicate decoded keys at every depth, before serde constructs a manifest.
struct Strict(Value);
impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Strict;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("strict JSON")
            }
            fn visit_bool<E: de::Error>(self, v: bool) -> std::result::Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> std::result::Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> std::result::Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_f64<E: de::Error>(self, _: f64) -> std::result::Result<Strict, E> {
                Err(E::custom("non-integer number"))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> std::result::Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_string<E: de::Error>(self, v: String) -> std::result::Result<Strict, E> {
                Ok(Strict(v.into()))
            }
            fn visit_unit<E: de::Error>(self) -> std::result::Result<Strict, E> {
                Ok(Strict(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut a: A,
            ) -> std::result::Result<Strict, A::Error> {
                let mut out = Vec::new();
                while let Some(Strict(v)) = a.next_element()? {
                    out.push(v)
                }
                Ok(Strict(out.into()))
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut a: A,
            ) -> std::result::Result<Strict, A::Error> {
                let mut out = serde_json::Map::new();
                while let Some(k) = a.next_key::<String>()? {
                    if out.contains_key(&k) {
                        return Err(de::Error::custom("duplicate decoded key"));
                    }
                    let Strict(v) = a.next_value()?;
                    out.insert(k, v);
                }
                Ok(Strict(out.into()))
            }
        }
        d.deserialize_any(V)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bounds {
    pub pages: u16,
    pub queue: u16,
    pub input: u32,
    pub output: u32,
    pub commands: u16,
    pub tickets: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Input,
    Button,
    Output,
    Status,
    Canvas,
    Group,
    List,
    Item,
    Check,
}
impl Kind {
    fn focusable(self) -> bool {
        matches!(self, Self::Input | Self::Button | Self::Check)
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub kind: Kind,
    pub parent: Option<String>,
    pub label: String,
    pub width: u16,
    pub height: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Trigger {
    #[serde(rename = "commitHex4")]
    Hex,
    #[serde(rename = "inputU16")]
    Decimal,
    #[serde(rename = "activate")]
    Activate,
    #[serde(rename = "toggle")]
    Toggle,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub from: String,
    pub trigger: Trigger,
    pub ok: String,
    pub bad: Option<String>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    pub id: String,
    pub kind: String,
    pub scope: String,
    pub result: String,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lifecycle {
    suspend: String,
    overflow: String,
    failure: String,
    stale: String,
    dispose: String,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Logic {
    kind: String,
    pub initial: Vec<(String, Expr)>,
    pub steps: Vec<Rule>,
    pub view: Vec<(String, String, Expr)>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub on: String,
    pub guard: Expr,
    pub writes: Vec<(String, Expr)>,
    pub emit: Vec<(String, String, Expr)>,
    pub redraw: bool,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct App {
    format: String,
    profile: String,
    abi: String,
    pub bounds: Bounds,
    pub nodes: Vec<Node>,
    pub routes: Vec<Route>,
    pub capabilities: Vec<Capability>,
    lifecycle: Lifecycle,
    logic: Logic,
    observables: Vec<String>,
    progress: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scalar {
    Bool(bool),
    Word(u16),
    Text(String),
    Color([u8; 3]),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ty {
    Bool,
    Word,
    Text,
    Color,
}
impl Scalar {
    fn ty(&self) -> Ty {
        match self {
            Self::Bool(_) => Ty::Bool,
            Self::Word(_) => Ty::Word,
            Self::Text(_) => Ty::Text,
            Self::Color(_) => Ty::Color,
        }
    }
    fn boolean(&self) -> Result<bool> {
        if let Self::Bool(v) = self {
            Ok(*v)
        } else {
            err("expected bool")
        }
    }
    fn word(&self) -> Result<u16> {
        if let Self::Word(v) = self {
            Ok(*v)
        } else {
            err("expected u16")
        }
    }
    fn text(&self) -> Result<String> {
        match self {
            Self::Text(v) => Ok(v.clone()),
            Self::Color([r, g, b]) => Ok(format!("#{r:02X}{g:02X}{b:02X}")),
            _ => err("expected text or color"),
        }
    }
}
pub fn rgb565(w: u16) -> [u8; 3] {
    let r = (w >> 11) as u8;
    let g = ((w >> 5) & 63) as u8;
    let b = (w & 31) as u8;
    [
        (r << 3) | (r >> 2),
        (g << 2) | (g >> 4),
        (b << 3) | (b >> 2),
    ]
}
fn ident(s: &str) -> bool {
    let mut b = s.bytes();
    matches!(b.next(), Some(b'A'..=b'Z' | b'a'..=b'z' | b'_'))
        && b.all(|v| v.is_ascii_alphanumeric() || v == b'_')
}

/// Decoder-independent semantic tree; this is not a new source syntax.
#[derive(Clone, Debug)]
pub enum Expr {
    Constant(Scalar),
    Cell(String),
    Unary(Unary, Box<Expr>),
    Binary(Binary, Box<Expr>, Box<Expr>),
}
#[derive(Clone, Copy, Debug)]
pub enum Unary {
    Not,
    Hex4,
    Decimal,
    Rgb565,
}
#[derive(Clone, Copy, Debug)]
pub enum Binary {
    Eq,
    Lt,
    And,
    Or,
    Addw,
    Subw,
    Xor,
}
impl Expr {
    fn legacy(v: Value) -> Result<Self> {
        match v {
            Value::Bool(v) => Ok(Self::Constant(Scalar::Bool(v))),
            Value::Number(v) => v
                .as_u64()
                .and_then(|v| u16::try_from(v).ok())
                .map(|v| Self::Constant(Scalar::Word(v)))
                .ok_or_else(|| Error("word literal out of range".into())),
            Value::String(v) => Ok(Self::Cell(v)),
            Value::Array(a) => {
                let op = a
                    .first()
                    .and_then(Value::as_str)
                    .ok_or_else(|| Error("operator missing".into()))?;
                if op == "literal" && a.len() == 2 {
                    return a[1]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(|s| Self::Constant(Scalar::Text(s.into())))
                        .ok_or_else(|| Error("invalid literal".into()));
                }
                let unary = match op {
                    "not" => Some(Unary::Not),
                    "hex4" => Some(Unary::Hex4),
                    "decimal" => Some(Unary::Decimal),
                    "rgb565" => Some(Unary::Rgb565),
                    _ => None,
                };
                if let Some(op) = unary {
                    if a.len() != 2 {
                        return err("unary arity");
                    };
                    return Ok(Self::Unary(op, Box::new(Self::legacy(a[1].clone())?)));
                }
                let op = match op {
                    "eq" => Binary::Eq,
                    "lt" => Binary::Lt,
                    "and" => Binary::And,
                    "or" => Binary::Or,
                    "addw" => Binary::Addw,
                    "subw" => Binary::Subw,
                    "xor" => Binary::Xor,
                    _ => return err("unsupported expression"),
                };
                if a.len() != 3 {
                    return err("binary arity");
                }
                Ok(Self::Binary(
                    op,
                    Box::new(Self::legacy(a[1].clone())?),
                    Box::new(Self::legacy(a[2].clone())?),
                ))
            }
            _ => err("invalid legacy expression"),
        }
    }
}
impl<'de> Deserialize<'de> for Expr {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        Self::legacy(Value::deserialize(d)?).map_err(|e| de::Error::custom(e.0))
    }
}
fn expression(v: &Expr, cells: &BTreeMap<String, Scalar>, arg: Option<&Scalar>) -> Result<Scalar> {
    match v {
        Expr::Constant(v) => Ok(v.clone()),
        Expr::Cell(s) => {
            if s == "arg" {
                arg.cloned().ok_or_else(|| Error("arg absent".into()))
            } else {
                cells
                    .get(s)
                    .cloned()
                    .ok_or_else(|| Error(format!("unknown cell {s}")))
            }
        }
        Expr::Unary(op, x) => {
            let x = expression(x, cells, arg)?;
            Ok(match op {
                Unary::Not => Scalar::Bool(!x.boolean()?),
                Unary::Hex4 => Scalar::Text(format!("{:04X}", x.word()?)),
                Unary::Decimal => Scalar::Text(x.word()?.to_string()),
                Unary::Rgb565 => Scalar::Color(rgb565(x.word()?)),
            })
        }
        Expr::Binary(op, x, y) => {
            let x = expression(x, cells, arg)?;
            let y = expression(y, cells, arg)?;
            Ok(match op {
                Binary::Eq => {
                    if x.ty() != y.ty() {
                        return err("eq type mismatch");
                    };
                    Scalar::Bool(x == y)
                }
                Binary::Lt => Scalar::Bool(x.word()? < y.word()?),
                Binary::And => Scalar::Bool(x.boolean()? & y.boolean()?),
                Binary::Or => Scalar::Bool(x.boolean()? | y.boolean()?),
                Binary::Addw => Scalar::Word(x.word()?.wrapping_add(y.word()?)),
                Binary::Subw => Scalar::Word(x.word()?.wrapping_sub(y.word()?)),
                Binary::Xor => Scalar::Word(x.word()? ^ y.word()?),
            })
        }
    }
}
impl Logic {
    pub fn rules(
        initial: Vec<(String, Expr)>,
        steps: Vec<Rule>,
        view: Vec<(String, String, Expr)>,
    ) -> Self {
        Self {
            kind: "rules".into(),
            initial,
            steps,
            view,
        }
    }
}

impl App {
    /// Constructs the semantic contract without interpreting a source representation.
    pub fn from_rules(
        bounds: Bounds,
        nodes: Vec<Node>,
        routes: Vec<Route>,
        capabilities: Vec<Capability>,
        logic: Logic,
    ) -> Result<Self> {
        let app = Self {
            format: "trame.web-app/1".into(),
            profile: "web-app/1".into(),
            abi: "web-mailbox/1".into(),
            bounds,
            nodes,
            routes,
            capabilities,
            logic,
            lifecycle: Lifecycle {
                suspend: "pause".into(),
                overflow: "reject-new".into(),
                failure: "visible-stop".into(),
                stale: "ignore".into(),
                dispose: "revoke".into(),
            },
            observables: [
                "state",
                "tree",
                "accessibility",
                "effects",
                "focus",
                "commands",
                "logicalTicks",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            progress: "fair-drain".into(),
        };
        app.validate()?;
        Ok(app)
    }

    /// Legacy frozen-fixture decoder only; never use for live source admission.
    pub fn parse_legacy(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 4 * 1024 * 1024 {
            return err("manifest exceeds transport bound");
        }
        let Strict(v) = serde_json::from_slice(bytes).map_err(|e| Error(e.to_string()))?;
        let app: Self = serde_json::from_value(v).map_err(|e| Error(e.to_string()))?;
        app.validate()?;
        Ok(app)
    }
    fn initial(&self) -> Result<BTreeMap<String, Scalar>> {
        let mut out = BTreeMap::new();
        for (n, v) in &self.logic.initial {
            if !matches!(v, Expr::Constant(Scalar::Bool(_) | Scalar::Word(_))) {
                return err("initial cells require bool or u16 literals");
            }
            let x = expression(v, &BTreeMap::new(), None)?;
            if !matches!(x, Scalar::Bool(_) | Scalar::Word(_)) || out.insert(n.clone(), x).is_some()
            {
                return err("duplicate or non-scalar initial cell");
            }
        }
        Ok(out)
    }
    pub fn validate(&self) -> Result<()> {
        if self.format != "trame.web-app/1"
            || self.profile != "web-app/1"
            || self.abi != "web-mailbox/1"
            || self.logic.kind != "rules"
        {
            return err("unsupported profile or logic");
        }
        let b = &self.bounds;
        if b.pages == 0
            || b.queue == 0
            || b.input < 8
            || b.output < 8
            || b.commands == 0
            || u64::from(b.input) + u64::from(b.output) >= u64::from(b.pages) * 65536
        {
            return err("invalid mailbox or resource bounds");
        }
        let l = &self.lifecycle;
        if l.suspend != "pause"
            || l.overflow != "reject-new"
            || l.failure != "visible-stop"
            || l.stale != "ignore"
            || l.dispose != "revoke"
            || self.progress != "fair-drain"
        {
            return err("unsupported lifecycle");
        }
        let required = [
            "state",
            "tree",
            "accessibility",
            "effects",
            "focus",
            "commands",
            "logicalTicks",
        ];
        if self.observables.len() != required.len()
            || required
                .iter()
                .any(|r| !self.observables.iter().any(|s| s == r))
        {
            return err("missing or duplicate mandatory observation");
        }
        if self.nodes.is_empty()
            || self.logic.initial.is_empty()
            || self.logic.steps.is_empty()
            || self.routes.len() > 32640
            || self.capabilities.len() > 65535
        {
            return err("empty or excessive declarations");
        }
        let mut names = BTreeSet::new();
        let mut nodes = BTreeMap::new();
        for n in &self.nodes {
            if !ident(&n.id) || n.id == "arg" || n.label.is_empty() || !names.insert(n.id.clone()) {
                return err("invalid or duplicate node");
            }
            if (n.kind == Kind::Canvas && (n.width == 0 || n.height == 0))
                || (n.kind != Kind::Canvas && (n.width != 0 || n.height != 0))
            {
                return err("node dimensions");
            }
            if let Some(p) = &n.parent {
                match nodes.get(p) {
                    Some(Kind::List) if n.kind == Kind::Item => {}
                    Some(Kind::Group | Kind::Item) => {}
                    _ => return err("invalid parent or list child"),
                }
            }
            nodes.insert(n.id.clone(), n.kind);
        }
        let cells = self.initial()?;
        for n in cells.keys() {
            if !ident(n) || n == "arg" || !names.insert(n.clone()) {
                return err("invalid or duplicate state name");
            }
        }
        let mut events: BTreeMap<String, Option<Scalar>> = BTreeMap::new();
        let mut pairs = BTreeSet::new();
        for r in &self.routes {
            if !pairs.insert((r.from.clone(), format!("{:?}", r.trigger))) {
                return err("duplicate route");
            }
            let k = nodes
                .get(&r.from)
                .ok_or_else(|| Error("unknown route node".into()))?;
            let arg = match (k, r.trigger) {
                (Kind::Input, Trigger::Hex | Trigger::Decimal) => Some(Scalar::Word(0)),
                (Kind::Button, Trigger::Activate) => None,
                (Kind::Check, Trigger::Toggle) => Some(Scalar::Bool(false)),
                _ => return err("trigger/control mismatch"),
            };
            let fallible = matches!(r.trigger, Trigger::Hex | Trigger::Decimal);
            if fallible != (r.bad.is_some()) || r.bad.as_ref() == Some(&r.ok) {
                return err("bad route must be distinct for fallible input");
            }
            add_event(&mut events, &r.ok, arg)?;
            if let Some(b) = &r.bad {
                add_event(&mut events, b, None)?
            }
        }
        for c in &self.capabilities {
            if !ident(&c.id)
                || c.id == "arg"
                || !names.insert(c.id.clone())
                || c.kind != "copy"
                || c.scope.is_empty()
            {
                return err("invalid or unsupported capability");
            }
            add_event(&mut events, &c.result, Some(Scalar::Word(0)))?;
        }
        for r in &self.logic.steps {
            let arg = events
                .get(&r.on)
                .ok_or_else(|| Error("handler for undeclared event".into()))?;
            expression(&r.guard, &cells, arg.as_ref())?.boolean()?;
            let mut written = BTreeSet::new();
            for (n, v) in &r.writes {
                let target = cells
                    .get(n)
                    .ok_or_else(|| Error("unknown write cell".into()))?;
                if !written.insert(n) || expression(v, &cells, arg.as_ref())?.ty() != target.ty() {
                    return err("duplicate or mistyped write");
                }
            }
            self.commands(&r.emit, &cells)?;
        }
        for e in events.keys() {
            if !self.logic.steps.iter().any(|r| &r.on == e) {
                return err("missing handler");
            }
        }
        if self
            .commands(&self.logic.view, &cells)?
            .iter()
            .any(|c| c.op == "copy")
        {
            return err("view must preserve state and emit display commands only");
        }
        Ok(())
    }
    fn commands(
        &self,
        commands: &[(String, String, Expr)],
        cells: &BTreeMap<String, Scalar>,
    ) -> Result<Vec<Command>> {
        let mut out = Vec::new();
        for (op, dst, v) in commands {
            let v = expression(v, cells, None)?;
            let kind = self.nodes.iter().find(|n| &n.id == dst).map(|n| n.kind);
            let good = match op.as_str() {
                "text" => {
                    matches!(kind, Some(Kind::Output | Kind::Status))
                        && matches!(v, Scalar::Text(_) | Scalar::Color(_))
                }
                "value" => kind == Some(Kind::Input) && v.ty() == Ty::Text,
                "invalid" => kind == Some(Kind::Input) && v.ty() == Ty::Bool,
                "checked" => kind == Some(Kind::Check) && v.ty() == Ty::Bool,
                "focusIf" => kind.is_some_and(Kind::focusable) && v.ty() == Ty::Bool,
                "fill" => kind == Some(Kind::Canvas) && v.ty() == Ty::Color,
                "copy" => {
                    self.capabilities.iter().any(|c| &c.id == dst)
                        && matches!(v, Scalar::Text(_) | Scalar::Color(_))
                }
                _ => false,
            };
            if !good {
                return err("command type or destination");
            }
            out.push(Command {
                op: op.clone(),
                destination: dst.clone(),
                value: v,
            });
        }
        Ok(out)
    }
}
fn add_event(
    events: &mut BTreeMap<String, Option<Scalar>>,
    name: &str,
    arg: Option<Scalar>,
) -> Result<()> {
    if !ident(name) {
        return err("invalid event identifier");
    }
    if let Some(old) = events.get(name) {
        if old.as_ref().map(Scalar::ty) != arg.as_ref().map(Scalar::ty) {
            return err("event payload conflict");
        }
    } else {
        events.insert(name.into(), arg);
    }
    Ok(())
}

/// JS-like boundary values are tagged explicitly; no coercion is performed.
#[derive(Clone, Debug)]
pub enum Input {
    Number(f64),
    Text(String),
    Bool(bool),
    BoxedNumber(f64),
    Null,
}
pub fn numeric_u16(input: &Input) -> Result<u16> {
    match input {
        Input::Number(n) if n.is_finite() && n.fract() == 0.0 && (0.0..=65535.0).contains(n) => {
            Ok(*n as u16)
        }
        _ => err("invalid numeric u16 port"),
    }
}
pub fn text_u16(s: &str, hex: bool) -> Result<u16> {
    if hex {
        if s.len() != 4 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
            return err("invalid hex4 spelling");
        }
        u16::from_str_radix(s, 16).map_err(|_| Error("hex4 range".into()))
    } else {
        if s.is_empty()
            || !s.bytes().all(|c| c.is_ascii_digit())
            || (s.len() > 1 && s.starts_with('0'))
        {
            return err("invalid canonical decimal");
        }
        s.parse().map_err(|_| Error("decimal u16 range".into()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub op: String,
    pub destination: String,
    pub value: Scalar,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Starting,
    Active,
    Suspended,
    Closing,
    Disposed,
    Failed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ticket {
    pub instance: u64,
    pub generation: u64,
    pub capability: usize,
    pub number: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Command(Command),
    Request {
        ticket: Ticket,
        bytes: Vec<u8>,
        granted: bool,
    },
    Revoke(String),
    Unmount,
    Rejected(String),
    Failure(String),
}
#[derive(Clone, Debug)]
struct Pending {
    bytes: Vec<u8>,
    canceled: bool,
    completion_queued: bool,
}
#[derive(Clone, Debug)]
struct Event {
    arrival: u64,
    name: String,
    arg: Option<Scalar>,
    ticket: Option<Ticket>,
}
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub state: BTreeMap<String, Scalar>,
    pub phase: Phase,
    pub effects: Vec<Effect>,
    pub external_ticks: u64,
    pub delivered: Vec<u64>,
    pub tree: Vec<SemanticNode>,
    pub focus: Option<String>,
}
/// Owned semantic tree state, independent of any DOM or raster implementation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticNode {
    pub id: String,
    pub kind: Kind,
    pub parent: Option<String>,
    pub label: String,
    pub width: u16,
    pub height: u16,
    pub value: String,
    pub text: String,
    pub invalid: bool,
    pub checked: bool,
}

/// Per-instance immutable grants. `true` means an externally checked policy granted
/// this capability's exact scope; the manifest's scope text grants no authority.
#[derive(Clone, Debug)]
pub struct Runtime {
    app: App,
    instance: u64,
    generation: u64,
    next_ticket: u32,
    next_arrival: u64,
    external_ticks: u64,
    phase: Phase,
    cells: BTreeMap<String, Scalar>,
    grants: Vec<bool>,
    pending: BTreeMap<Ticket, Pending>,
    users: VecDeque<Event>,
    completions: VecDeque<Event>,
    effects: Vec<Effect>,
    delivered: Vec<u64>,
    tree: Vec<SemanticNode>,
    focus: Option<String>,
}
impl Runtime {
    pub fn new(app: App, instance: u64, grants: Vec<bool>) -> Result<Self> {
        app.validate()?;
        if instance == 0 || grants.len() != app.capabilities.len() {
            return err("instance or grant vector");
        }
        let cells = app.initial()?;
        Ok(Self {
            app,
            instance,
            generation: 1,
            next_ticket: 1,
            next_arrival: 1,
            external_ticks: 0,
            phase: Phase::Starting,
            cells,
            grants,
            pending: BTreeMap::new(),
            users: VecDeque::new(),
            completions: VecDeque::new(),
            effects: Vec::new(),
            delivered: Vec::new(),
            tree: Vec::new(),
            focus: None,
        })
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            state: self.cells.clone(),
            phase: self.phase,
            effects: self.effects.clone(),
            external_ticks: self.external_ticks,
            delivered: self.delivered.clone(),
            tree: self.tree.clone(),
            focus: self.focus.clone(),
        }
    }
    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }
    pub fn pending_tickets(&self) -> Vec<Ticket> {
        self.pending.keys().copied().collect()
    }
    /// Pure semantic view. No host calls, state mutation or pixel observations.
    pub fn render(&self) -> Result<Vec<Command>> {
        let commands = self.app.commands(&self.app.logic.view, &self.cells)?;
        if commands.len() > usize::from(self.app.bounds.commands)
            || commands.iter().any(|c| c.op == "copy")
        {
            return err("invalid view command batch");
        }
        Ok(commands)
    }
    pub fn initialize(&mut self) -> Result<()> {
        if self.phase != Phase::Starting {
            return err("init exactly once");
        }
        self.tree = self
            .app
            .nodes
            .iter()
            .map(|n| SemanticNode {
                id: n.id.clone(),
                kind: n.kind,
                parent: n.parent.clone(),
                label: n.label.clone(),
                width: n.width,
                height: n.height,
                value: String::new(),
                text: String::new(),
                invalid: false,
                checked: false,
            })
            .collect();
        let commands = self.app.commands(&self.app.logic.view, &self.cells)?;
        if commands.iter().any(|c| c.op == "copy") {
            return self.fail("view cannot request services");
        }
        if let Err(e) = self.commit_commands(commands) {
            return self.fail(&e.0);
        }
        self.phase = Phase::Active;
        self.tick()?;
        Ok(())
    }
    fn tick(&mut self) -> Result<()> {
        self.external_ticks = self
            .external_ticks
            .checked_add(1)
            .ok_or_else(|| Error("logical event counter exhausted".into()))?;
        Ok(())
    }
    fn arrival(&mut self) -> Result<u64> {
        let n = self.next_arrival;
        self.next_arrival = n
            .checked_add(1)
            .ok_or_else(|| Error("arrival counter exhausted".into()))?;
        Ok(n)
    }
    fn open(&self) -> Result<()> {
        if matches!(self.phase, Phase::Active | Phase::Suspended) {
            Ok(())
        } else {
            err("runtime does not admit events")
        }
    }
    /// Admission is separate from execution, allowing reentrant host delivery to queue.
    pub fn admit(&mut self, route: usize, input: Input) -> Result<()> {
        self.open()?;
        let r = self
            .app
            .routes
            .get(route)
            .ok_or_else(|| Error("unknown route".into()))?;
        if let Input::Text(s) = &input
            && s.len() as u64 + 8 > u64::from(self.app.bounds.input)
        {
            return err("input byte capacity");
        }
        let parsed = match r.trigger {
            Trigger::Hex => match &input {
                Input::Text(s) => text_u16(s, true).map(Scalar::Word),
                _ => err("hex text port"),
            },
            Trigger::Decimal => match &input {
                Input::Text(s) => text_u16(s, false).map(Scalar::Word),
                _ => err("decimal text port"),
            },
            Trigger::Activate => {
                if matches!(input, Input::Null) {
                    Ok(Scalar::Bool(false))
                } else {
                    err("activation must be empty")
                }
            }
            Trigger::Toggle => match input {
                Input::Bool(b) => Ok(Scalar::Bool(b)),
                _ => err("toggle bool"),
            },
        };
        let (name, arg) = match parsed {
            Ok(v) => (
                r.ok.clone(),
                if r.trigger == Trigger::Activate {
                    None
                } else {
                    Some(v)
                },
            ),
            Err(e) => {
                if matches!(input, Input::Text(_)) {
                    if let Some(b) = &r.bad {
                        (b.clone(), None)
                    } else {
                        return Err(e);
                    }
                } else {
                    return Err(e);
                }
            }
        };
        if self.users.len() >= usize::from(self.app.bounds.queue) {
            self.effects
                .push(Effect::Rejected("queue overflow: reject-new".into()));
            return err("queue overflow");
        }
        let arrival = self.arrival()?;
        self.users.push_back(Event {
            arrival,
            name,
            arg,
            ticket: None,
        });
        self.tick()
    }
    pub fn suspend(&mut self) -> Result<()> {
        if self.phase != Phase::Active {
            return err("suspend requires active");
        };
        self.phase = Phase::Suspended;
        self.tick()
    }
    pub fn resume(&mut self) -> Result<()> {
        if self.phase != Phase::Suspended {
            return err("resume requires suspended");
        };
        self.phase = Phase::Active;
        self.tick()?;
        self.drain()
    }
    /// Cancellation suppresses application effects, but retains the immutable device
    /// copy and ticket until completion proves conflicting device activity ended.
    pub fn cancel(&mut self, ticket: Ticket) -> Result<()> {
        self.open()?;
        self.pending
            .get_mut(&ticket)
            .ok_or_else(|| Error("unknown ticket".into()))?
            .canceled = true;
        self.tick()
    }
    pub fn complete(&mut self, ticket: Ticket, status: u16) -> Result<bool> {
        if matches!(self.phase, Phase::Disposed | Phase::Failed | Phase::Closing)
            || ticket.instance != self.instance
            || ticket.generation != self.generation
        {
            return Ok(false);
        }
        if status > 5 {
            return err("unknown completion status");
        }
        let Some(p) = self.pending.get(&ticket) else {
            return Ok(false);
        };
        if p.completion_queued {
            return Ok(false);
        }
        let name = self
            .app
            .capabilities
            .get(ticket.capability)
            .ok_or_else(|| Error("capability range".into()))?
            .result
            .clone();
        let arrival = self.arrival()?;
        self.pending
            .get_mut(&ticket)
            .expect("validated pending")
            .completion_queued = true;
        self.completions.push_back(Event {
            arrival,
            name,
            arg: Some(Scalar::Word(status)),
            ticket: Some(ticket),
        });
        self.tick()?;
        Ok(true)
    }
    pub fn drain(&mut self) -> Result<()> {
        while self.phase == Phase::Active && self.step_one()? {}
        Ok(())
    }
    pub fn step_one(&mut self) -> Result<bool> {
        if self.phase != Phase::Active {
            return Ok(false);
        }
        let user = self.users.front().map(|e| e.arrival);
        let completion = self.completions.front().map(|e| e.arrival);
        let ev = match (user, completion) {
            (None, None) => return Ok(false),
            (Some(_), None) => self.users.pop_front(),
            (None, Some(_)) => self.completions.pop_front(),
            (Some(a), Some(b)) => {
                if a < b {
                    self.users.pop_front()
                } else {
                    self.completions.pop_front()
                }
            }
        }
        .expect("nonempty queue");
        if let Some(t) = ev.ticket {
            let p = self
                .pending
                .remove(&t)
                .ok_or_else(|| Error("completion without pending right".into()))?;
            if p.canceled {
                self.delivered.push(ev.arrival);
                return Ok(true);
            }
        }
        let matches: Vec<_> = self
            .app
            .logic
            .steps
            .iter()
            .filter(|r| r.on == ev.name)
            .map(|r| {
                Ok((
                    r,
                    expression(&r.guard, &self.cells, ev.arg.as_ref())?.boolean()?,
                ))
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .filter(|(_, b)| *b)
            .map(|(r, _)| r)
            .collect();
        if matches.len() != 1 {
            return self.fail("event requires exactly one true guard");
        }
        let r = matches[0];
        let mut cells = self.cells.clone();
        for (n, v) in &r.writes {
            cells.insert(n.clone(), expression(v, &self.cells, ev.arg.as_ref())?);
        }
        let mut commands = self.app.commands(&r.emit, &cells)?;
        if r.redraw {
            commands.extend(self.app.commands(&self.app.logic.view, &cells)?)
        }
        if let Err(e) = self.commit_commands(commands) {
            return self.fail(&e.0);
        }
        self.cells = cells;
        self.delivered.push(ev.arrival);
        Ok(true)
    }
    fn commit_commands(&mut self, commands: Vec<Command>) -> Result<()> {
        if commands.len() > usize::from(self.app.bounds.commands) {
            return err("command capacity");
        }
        let copies = commands.iter().filter(|c| c.op == "copy").count();
        if self.pending.len() + copies > usize::from(self.app.bounds.tickets) {
            return err("ticket capacity: conflicting operation remains live");
        }
        if copies > 0 && u64::from(self.next_ticket) + copies as u64 > u64::from(u32::MAX) {
            return err("ticket namespace exhausted; turnover proof required");
        }
        let mut bytes = 0u64;
        for c in &commands {
            let payload = match &c.value {
                Scalar::Text(s) => s.len() as u64,
                Scalar::Color(_) => {
                    if c.op == "fill" {
                        3
                    } else {
                        7
                    }
                }
                Scalar::Bool(_) => 1,
                Scalar::Word(_) => return err("word command unsupported"),
            };
            bytes = bytes
                .checked_add(12 + payload + if c.op == "copy" { 4 } else { 0 })
                .ok_or_else(|| Error("command bytes overflow".into()))?;
        }
        if bytes > u64::from(self.app.bounds.output) {
            return err("output byte capacity");
        }
        for c in commands {
            if c.op == "copy" {
                let capability = self
                    .app
                    .capabilities
                    .iter()
                    .position(|v| v.id == c.destination)
                    .ok_or_else(|| Error("copy capability".into()))?;
                let ticket = Ticket {
                    instance: self.instance,
                    generation: self.generation,
                    capability,
                    number: self.next_ticket,
                };
                self.next_ticket += 1;
                let bytes = c.value.text()?.into_bytes();
                let granted = self.grants[capability];
                self.pending.insert(
                    ticket,
                    Pending {
                        bytes: bytes.clone(),
                        canceled: false,
                        completion_queued: false,
                    },
                );
                self.effects.push(Effect::Request {
                    ticket,
                    bytes,
                    granted,
                });
                if !granted {
                    self.complete(ticket, 1)?;
                }
            } else {
                let n = self
                    .tree
                    .iter_mut()
                    .find(|n| n.id == c.destination)
                    .ok_or_else(|| Error("display destination not mounted".into()))?;
                match c.op.as_str() {
                    "text" => n.text = c.value.text()?,
                    "value" => n.value = c.value.text()?,
                    "invalid" => n.invalid = c.value.boolean()?,
                    "checked" => n.checked = c.value.boolean()?,
                    "focusIf" => {
                        if c.value.boolean()? {
                            self.focus = Some(c.destination.clone())
                        }
                    }
                    "fill" => {}
                    _ => return err("unsupported display effect"),
                }
                self.effects.push(Effect::Command(c))
            }
        }
        Ok(())
    }
    pub fn retained_request_bytes(&self, ticket: Ticket) -> Option<&[u8]> {
        self.pending.get(&ticket).map(|p| p.bytes.as_slice())
    }
    fn cleanup(&mut self) {
        for c in &self.app.capabilities {
            self.effects.push(Effect::Revoke(c.id.clone()))
        }
        self.effects.push(Effect::Unmount);
        self.users.clear();
        self.completions.clear();
        self.pending.clear();
        self.tree.clear();
        self.focus = None;
    }
    fn fail<T>(&mut self, reason: &str) -> Result<T> {
        self.effects.push(Effect::Failure(reason.into()));
        self.phase = Phase::Closing;
        self.cleanup();
        self.phase = Phase::Failed;
        err(reason)
    }
    /// Terminal disposal retires the entire instance namespace; no resource reuse is
    /// exposed, and callbacks are suppressed before state access.
    pub fn dispose(&mut self) -> Result<()> {
        self.open()?;
        self.phase = Phase::Closing;
        self.cleanup();
        self.phase = Phase::Disposed;
        self.tick()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Unresolved(Vec<String>),
    Counterexample {
        prefix: Vec<usize>,
        cycle: Vec<usize>,
    },
}
/// Bounded replays never establish LIVE-01. Positive proofs require upstream UM-S
/// induction, fairness and temporal evidence, deliberately unavailable here.
pub fn bounded_progress_report() -> Progress {
    Progress::Unresolved(vec![
        "inductive prefix coverage".into(),
        "safety invariant".into(),
        "deadlock freedom".into(),
        "per-request progress under repeated arrivals".into(),
        "consistent fairness and eventual resumption".into(),
        "temporal specification over infinite traces".into(),
    ])
}

/// A concrete, finite reachable product supplied by a caller, not an abstraction.
/// Edge labels are fairness sets visited on that edge. A cycle witness is returned
/// only for a supplied repeating schedule that keeps the SAME request outstanding.
#[derive(Clone, Debug)]
pub struct ProductEdge {
    pub from: usize,
    pub to: usize,
    pub fairness: BTreeSet<String>,
}
#[derive(Clone, Debug)]
pub struct ProductState {
    pub pending_request: Option<u64>,
    pub active: bool,
}
/// Searches an explicitly complete finite transition graph for reachable sinks.
/// External waiting must be represented by real external successors. This routine
/// does not establish that the caller supplied every permitted source transition.
pub fn find_deadlock(
    state_count: usize,
    edges: &[ProductEdge],
    terminal: &BTreeSet<usize>,
) -> Result<Option<Vec<usize>>> {
    if state_count == 0 || state_count > 1_000_000 || terminal.iter().any(|n| *n >= state_count) {
        return err("invalid finite product bounds");
    }
    let mut outgoing = vec![Vec::new(); state_count];
    for (i, e) in edges.iter().enumerate() {
        if e.from >= state_count || e.to >= state_count {
            return err("product edge range");
        };
        outgoing[e.from].push(i);
    }
    let mut seen = vec![false; state_count];
    let mut parent: Vec<Option<usize>> = vec![None; state_count];
    let mut queue = VecDeque::from([0]);
    seen[0] = true;
    while let Some(at) = queue.pop_front() {
        if outgoing[at].is_empty() && !terminal.contains(&at) {
            let mut prefix = Vec::new();
            let mut n = at;
            while let Some(i) = parent[n] {
                prefix.push(i);
                n = edges[i].from;
            }
            prefix.reverse();
            return Ok(Some(prefix));
        }
        for &i in &outgoing[at] {
            let to = edges[i].to;
            if !seen[to] {
                seen[to] = true;
                parent[to] = Some(i);
                queue.push_back(to)
            }
        }
    }
    Ok(None)
}
pub fn check_starvation_witness(
    states: &[ProductState],
    edges: &[ProductEdge],
    prefix: &[usize],
    cycle: &[usize],
    required: &BTreeSet<String>,
) -> Result<Progress> {
    if states.is_empty() || cycle.is_empty() || required.is_empty() {
        return err("missing concrete product or explicit fairness");
    }
    let mut at = 0;
    for &i in prefix {
        let e = edges
            .get(i)
            .ok_or_else(|| Error("prefix edge range".into()))?;
        if e.from != at || e.to >= states.len() {
            return err("disconnected prefix");
        };
        at = e.to;
    }
    let start = at;
    let request = states[at]
        .pending_request
        .ok_or_else(|| Error("no accepted request at cycle".into()))?;
    let mut fairness = BTreeSet::new();
    for &i in cycle {
        let e = edges
            .get(i)
            .ok_or_else(|| Error("cycle edge range".into()))?;
        if e.from != at || e.to >= states.len() {
            return err("disconnected cycle");
        };
        if !states[at].active || states[at].pending_request != Some(request) {
            return err("cycle is not active starvation of one request");
        };
        fairness.extend(e.fairness.iter().cloned());
        at = e.to;
    }
    if at != start || !required.is_subset(&fairness) {
        return err("cycle not closed or not fair");
    }
    Ok(Progress::Counterexample {
        prefix: prefix.to_vec(),
        cycle: cycle.to_vec(),
    })
}
