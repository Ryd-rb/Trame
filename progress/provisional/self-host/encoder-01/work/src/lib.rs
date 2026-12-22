//! Development bootstrap only. This host links installed UM-S modules and
//! manages their buffer capabilities. It does not interpret UM16 text or words.
#![forbid(unsafe_code)]
use num_traits::ToPrimitive;
use std::collections::{BTreeMap, BTreeSet};
use trame_systems_ir_provisional::{
    Error, Module, Result, Type,
    ir::{Contract, Contracts, Decl, Kind},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

pub const COMPILER: &[u8] = include_bytes!("../encoder.trame");
pub const SCANNER: &[u8] = include_bytes!("../../../../../../stdlib/bytes/scan.trame");
pub const IMAGE_CAPACITY: usize = 264;
pub const RECORD_LIMIT: usize = 4 * 1024 * 1024;
const INTERPRETER_LIMIT: usize = 32 * 1024;
const STEP_LIMIT: u64 = 250_000;

pub const LEX: &[u8] = include_bytes!("../../../../../../stdlib/bytes/lex.trame");
pub const DECODE: &[u8] = include_bytes!("../../../../../../stdlib/bytes/decode.trame");
pub const SYMBOLS: &[u8] = include_bytes!("../symbols.trame");
pub const LAYOUT: &[u8] = include_bytes!("../layout.trame");

fn registry() -> Contracts {
    signatures(&[
        ("byte_at", "ptr u64 u64", "u16"),
        ("line_end", "ptr u64 u64", "bool u64"),
        ("skip_horizontal", "ptr u64 u64", "u64"),
        ("short_word", "ptr u64 u64", "u64 u64"),
        ("decimal16", "ptr u64 u64", "bool u64 u16"),
        ("opcode", "u64", "u8"),
        ("operand", "ptr u64 u64", "bool u64 u16"),
        ("arguments", "ptr u64 u64 u8", "u8 u64 u32"),
        ("instruction", "ptr u64 u64", "u8 u64 u32"),
        ("word_at", "ptr u64", "ptr"),
        ("check_edges", "ptr u64", "u8 u64"),
        ("compile", "ptr u64 ptr u64", "u8 u64"),
    ])
}

fn signatures(entries: &[(&str, &str, &str)]) -> Contracts {
    let parse = |types: &str| {
        types
            .split_whitespace()
            .map(|ty| match ty {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(ty),
            })
            .collect()
    };
    entries
        .iter()
        .copied()
        .map(|(name, ins, outs)| {
            (
                format!("{name}_contract"),
                Contract {
                    inputs: parse(ins),
                    outputs: parse(outs),
                    ..Contract::default()
                },
            )
        })
        .collect()
}

/// The structural parser and its lexer see only the read-only byte reader.
/// Their type environment contains no write, device or foreign declarations.
pub fn frontend() -> Result<(Module, Contracts)> {
    let contracts = signatures(&[
        ("byte_at", "ptr u64 u64", "u16"),
        ("lex_space", "u16", "bool"),
        ("lex_initial", "u16", "bool"),
        ("lex_continue", "u16", "bool"),
        ("lex_delimiter", "u16", "bool"),
        ("lex_hex", "u16", "u32"),
        ("lex_scalar", "u32", "bool"),
        ("lex_utf8", "ptr u64 u64", "bool u64"),
        ("lex_escape", "ptr u64 u64", "bool u64"),
        ("lex_quoted", "ptr u64 u64", "u8 u64"),
        ("lex_number", "ptr u64 u64", "u8 u64"),
        ("lex_bare", "ptr u64 u64", "u8 u64"),
        ("next_token", "ptr u64 u64", "u8 u8 u64 u64"),
        ("key_scalar", "ptr u64 u64", "u32 u64"),
        ("decode_utf8", "ptr u64 u64 u32 u8", "u32 u64"),
        ("decode_escape", "ptr u64 u64", "u32 u64"),
        ("decode_hex", "u16", "u32"),
        ("decode_hex_scalar", "ptr u64 u64", "u32 u64"),
        ("key_equal", "ptr u64 u64 u64 u64", "bool"),
        ("decode_word", "ptr u64 u64 u64", "bool"),
        ("key_reserved", "ptr u64 u64", "bool"),
        ("layout", "ptr u64", "u8 u64"),
    ]);
    let mut layout = Module::decode(LAYOUT)?;
    let lex = Module::decode(LEX)?;
    let decoder = Module::decode(DECODE)?;
    let scan = Module::decode(SCANNER)?;
    if layout.name != "CompactLayout"
        || layout.entry != "layout"
        || decoder.name != "CompactDecode"
        || decoder.entry != "key_scalar"
        || lex.name != "CompactLex"
        || lex.entry != "next_token"
        || scan.name != "Scan"
        || scan.entry != "byte_at"
    {
        return Err(Error("frontend.module".into()));
    }
    scan.validate(&registry())?;
    lex.validate(&contracts)?;
    decoder.validate(&contracts)?;
    layout.validate(&contracts)?;
    let mut declarations = vec![Decl::Function(scan.function("byte_at")?.clone())];
    for (m, expected) in [
        (&lex, &["byte_at"][..]),
        (&decoder, &["byte_at"][..]),
        (&layout, &["byte_at", "next_token"][..]),
    ] {
        import_functions(m, expected, &mut declarations)?;
    }
    if declarations.len() != contracts.len() {
        return Err(Error("frontend.closure".into()));
    }
    layout.decls = declarations;
    layout.validate(&contracts)?;
    Ok((layout, contracts))
}

fn import_functions(m: &Module, expected: &[&str], declarations: &mut Vec<Decl>) -> Result<()> {
    let mut imports = BTreeSet::new();
    for d in &m.decls {
        match d {
            Decl::Import(name, Kind::Procedure, contract)
                if contract == &format!("{name}_contract") && imports.insert(name.as_str()) => {}
            Decl::Function(f) if f.contract == format!("{}_contract", f.name) => {
                declarations.push(d.clone())
            }
            _ => return Err(Error("frontend.authority".into())),
        }
    }
    if imports != expected.iter().copied().collect() {
        return Err(Error("frontend.import".into()));
    }
    Ok(())
}

pub const KEYS: &[u8] = include_bytes!("../keys.trame");
const WORD_TABLE: &[u8] = include_bytes!("../../../../../../stdlib/hash/hash_map.trame");

/// Structural parser plus a private, caller-granted table of source offsets.
/// The host must give the guest disjoint input and exclusive scratch.
pub fn record_frontend() -> Result<(Module, Contracts)> {
    let (layout, mut contracts) = frontend()?;
    contracts.extend(signatures(&[
        ("slot", "ptr u64", "ptr"),
        ("get_word", "ptr u64", "u64"),
        ("set_word", "ptr u64 u64", ""),
        ("bucket", "u64 u64", "u64"),
        ("content", "u8 u64 u64", "u64 u64"),
        ("key_hash", "ptr u64 u64 u64", "u64"),
        ("remember", "ptr u64 ptr u64 u64 u64 u64 u64", "u8"),
        ("check_record", "ptr u64 ptr u64", "u8 u64"),
    ]));
    let helpers = Module::decode(WORD_TABLE)?;
    let mut keys = Module::decode(KEYS)?;
    if keys.name != "CompactKeys"
        || keys.entry != "check_record"
        || helpers.name != "hash_map"
        || helpers.entry != "put"
    {
        return Err(Error("frontend.module".into()));
    }
    keys.validate(&contracts)?;
    let mut declarations = layout.decls;
    for name in ["slot", "get_word", "set_word", "bucket"] {
        let f = helpers.function(name)?;
        if f.contract != format!("{name}_contract") {
            return Err(Error("frontend.import".into()));
        }
        declarations.push(Decl::Function(f.clone()));
    }
    import_functions(
        &keys,
        &[
            "layout",
            "next_token",
            "key_scalar",
            "key_equal",
            "key_reserved",
            "bucket",
            "get_word",
            "set_word",
        ],
        &mut declarations,
    )?;
    if declarations.len() != contracts.len() {
        return Err(Error("frontend.closure".into()));
    }
    keys.decls = declarations;
    keys.validate(&contracts)?;
    Ok((keys, contracts))
}

/// Link the declaration indexer to the closed, validated record reader.
/// The guest recognizes names and signature syntax. No host callback
/// resolves or supplies missing contracts for the input module.
pub fn module_frontend() -> Result<(Module, Contracts)> {
    let (reader, mut contracts) = record_frontend()?;
    contracts.extend(signatures(&[
        ("tag_char", "u32 bool", "bool"),
        ("punctuation", "ptr u64 u64 u8", "bool u64"),
        ("text_span", "ptr u64 u64", "bool u64 u64 u64"),
        ("identifier", "ptr u64 u64", "bool u128 u64 u64 u64"),
        ("after_list", "ptr u64 u64", "bool u64"),
        ("int_tag", "u128", "bool"),
        ("primitive", "u128", "bool"),
        ("types", "ptr u64 u64", "bool u64"),
        ("hex_bytes", "ptr u64 u64", "bool u64"),
        ("span", "u64 u64", "u64"),
        ("root_fields", "ptr u64", "u8 u64 u64 u64 u64"),
        ("decl_body", "ptr u64 u64 u64", "u8 u64"),
        ("decl_header", "ptr u64 u64", "u8 u64 u64 u64 u64 u64"),
        ("store_entry", "ptr u64 u64 u64 u64 u64", ""),
        ("index_decls", "ptr u64 ptr u64 u64 u64 u64", "u8 u64"),
        ("check_headers", "ptr u64 ptr u64", "u8 u64"),
    ]));
    let mut index = Module::decode(SYMBOLS)?;
    if index.name != "ModuleIndex" || index.entry != "check_headers" {
        return Err(Error("frontend.module".into()));
    }
    index.validate(&contracts)?;
    let mut declarations = reader.decls;
    import_functions(
        &index,
        &[
            "check_record",
            "next_token",
            "content",
            "key_scalar",
            "key_equal",
            "remember",
            "get_word",
            "set_word",
        ],
        &mut declarations,
    )?;
    if declarations.len() != contracts.len() {
        return Err(Error("frontend.closure".into()));
    }
    index.decls = declarations;
    index.validate(&contracts)?;
    Ok((index, contracts))
}

pub const BLOCKS: &[u8] = include_bytes!("../blocks.trame");

/// Read function bodies into source-bound block, binding and site indices.
pub fn block_frontend() -> Result<(Module, Contracts)> {
    let (reader, mut contracts) = module_frontend()?;
    contracts.extend(signatures(&[
        ("body_parts", "ptr u64 u64", "u64 u64 u64"),
        ("type_at", "ptr u64 u64", "bool u64"),
        ("mark_body", "ptr u64 ptr u64 u64 u64 u8", "u8 u64"),
        ("body_bindings", "ptr u64 ptr u64 u64 u64", "u8 u64"),
        ("body_value", "ptr u64 u64", "bool u64"),
        ("body_values", "ptr u64 u64", "u8 u64 u64"),
        ("body_edge", "ptr u64 u64", "u8 u64"),
        ("body_term", "ptr u64 ptr u64 u64", "u8 u64"),
        ("body_steps", "ptr u64 ptr u64 u64 u64", "u8 u64"),
        ("body_function", "ptr u64 ptr u64", "u8 u64"),
        ("check_blocks", "ptr u64 ptr u64", "u8 u64"),
    ]));
    let mut index = Module::decode(BLOCKS)?;
    if index.name != "ModuleBlocks" || index.entry != "check_blocks" {
        return Err(Error("frontend.module".into()));
    }
    index.validate(&contracts)?;
    let mut declarations = reader.decls;
    import_functions(
        &index,
        &[
            "next_token",
            "types",
            "punctuation",
            "identifier",
            "primitive",
            "int_tag",
            "get_word",
            "remember",
            "span",
            "set_word",
            "after_list",
            "check_headers",
        ],
        &mut declarations,
    )?;
    if declarations.len() != contracts.len() {
        return Err(Error("frontend.closure".into()));
    }
    index.decls = declarations;
    index.validate(&contracts)?;
    Ok((index, contracts))
}

pub const FLOW: &[u8] = include_bytes!("../flow.trame");

/// Check use-before-definition, scalar ranges and complete control-flow signatures.
pub fn flow_frontend() -> Result<(Module, Contracts)> {
    let (reader, mut contracts) = block_frontend()?;
    contracts.extend(signatures(&[
        ("body_lookup", "ptr u64 ptr u64 u64", "bool u64 u64"),
        ("scalar_limit", "u128 bool", "u128 bool"),
        ("decimal_in_range", "ptr u64 u64 u128", "bool"),
        ("value_ref", "ptr u64 ptr u64 u64 u64", "u8 u64 u64"),
        ("type_tag", "ptr u64 u64", "u128"),
        ("same_type", "ptr u64 u64 u64", "bool"),
        ("sig_field", "ptr u64 u64 bool", "u64 u64"),
        (
            "tuple_check",
            "ptr u64 ptr u64 u64 u64 u64 bool bool u8",
            "u8 u64",
        ),
        ("body_tagged", "ptr u64 ptr u64 u64 u64 u128 u8", "u8 u64"),
        ("flow_edge", "ptr u64 ptr u64 u64 u64 u64 u128", "u8 u64"),
        ("flow_term", "ptr u64 ptr u64 u64 u64 u64 u64", "u8 u64"),
        ("after_group", "ptr u64 u64", "u64"),
        ("flow_args", "ptr u64 ptr u64 u64 u64", "u8 u64"),
        ("flow_sites", "ptr u64 ptr u64 u64 u64 u64", "u8 u64"),
        ("check_flow", "ptr u64 ptr u64", "u8 u64"),
    ]));
    let mut index = Module::decode(FLOW)?;
    if index.name != "ModuleFlow" || index.entry != "check_flow" {
        return Err(Error("frontend.module".into()));
    }
    index.validate(&contracts)?;
    let mut declarations = reader.decls;
    import_functions(
        &index,
        &[
            "identifier",
            "get_word",
            "key_hash",
            "bucket",
            "text_span",
            "key_equal",
            "key_scalar",
            "punctuation",
            "next_token",
            "type_at",
            "content",
            "after_list",
            "body_parts",
            "check_blocks",
        ],
        &mut declarations,
    )?;
    if declarations.len() != contracts.len() {
        return Err(Error("frontend.closure".into()));
    }
    index.decls = declarations;
    index.validate(&contracts)?;
    Ok((index, contracts))
}

pub const OPS: &[u8] = include_bytes!("../ops.trame");

/// Check operation signatures and result bindings.
pub fn ops_frontend() -> Result<(Module, Contracts)> {
    let (reader, mut contracts) = flow_frontend()?;
    contracts.extend(signatures(&[
        ("is_linear", "u128", "bool"),
        ("decl_kind", "ptr u64", "u64"),
        ("op_inner", "ptr u64 u64", "u64"),
        ("slot_type", "ptr u64 ptr u64 u64 u64 bool", "u128 u64 u64"),
        ("type_list_eq", "ptr u64 u64 u64", "bool"),
        ("parsed_count", "ptr u64 u64", "bool u64 u64"),
        ("stack_qual", "ptr u64 u64", "bool"),
        (
            "fits",
            "u128 u128 u128 u128 u128 u128 u128 u128 u128 u128",
            "bool",
        ),
        (
            "scalar_op",
            "ptr u64 u128 u128 u128 u128 u128 u128 u64 u64 u64 u64",
            "u8",
        ),
        (
            "typed_op",
            "ptr u64 u128 u64 u128 u128 u128 u128 u128 u64",
            "u8",
        ),
        ("declared_service", "ptr u64 ptr u64 u128", "bool"),
        ("ticket_name", "ptr u64 u64 u64", "bool"),
        (
            "device_op",
            "ptr u64 ptr u128 u64 u128 u128 u128 u128 u128 u64 u64",
            "u8",
        ),
        (
            "memory_op",
            "ptr u64 ptr u128 u64 u128 u128 u128 u128 u128",
            "u8",
        ),
        ("invoke_op", "ptr u64 ptr u64 u64 u128 u64 u64 u64", "u8"),
        ("channel_op", "ptr u64 ptr u64 u64 u64 u64 u64", "u8"),
        ("payload_op", "ptr u64 ptr u64 u64 u128 u64 u64 u64", "u8"),
        ("fixed_op", "ptr u64 ptr u64 u64 u128 u64 u64 u64", "u8"),
        ("step_parts", "ptr u64 u64", "u64 u64 u64"),
        ("step_op", "ptr u64 ptr u64 u64", "u8"),
        ("root_returns", "ptr u64 ptr", "bool"),
        ("root_result", "ptr u64 ptr", "u8 u64"),
        ("check_ops", "ptr u64 ptr u64", "u8 u64"),
    ]));
    let mut index = Module::decode(OPS)?;
    if index.name != "ModuleOps" || index.entry != "check_ops" {
        return Err(Error("frontend.module".into()));
    }
    index.validate(&contracts)?;
    let mut declarations = reader.decls;
    import_functions(
        &index,
        &[
            "get_word",
            "punctuation",
            "next_token",
            "sig_field",
            "value_ref",
            "type_tag",
            "same_type",
            "type_at",
            "text_span",
            "decimal_in_range",
            "key_scalar",
            "int_tag",
            "primitive",
            "identifier",
            "body_lookup",
            "key_equal",
            "tuple_check",
            "types",
            "after_group",
            "body_parts",
            "check_flow",
        ],
        &mut declarations,
    )?;
    if declarations.len() != contracts.len() {
        return Err(Error("frontend.closure".into()));
    }
    index.decls = declarations;
    index.validate(&contracts)?;
    Ok((index, contracts))
}

pub const MOVES: &[u8] = include_bytes!("../moves.trame");

/// Check every linear transfer and nested ticket declaration.
pub fn moves_frontend() -> Result<(Module, Contracts)> {
    let (reader, mut contracts) = ops_frontend()?;
    contracts.extend(signatures(&[
        ("check_tickets", "ptr u64 ptr u64 u64", "u8 u64"),
        ("signature_tickets", "ptr u64 ptr", "u8 u64"),
        ("binding_record", "ptr u64 ptr u64", "u64"),
        ("move_list", "ptr u64 ptr u64 u64 u64 u64 u64", "u8 u64 u64"),
        ("move_exit", "ptr u64 ptr u64 u64 u64 u64 u64", "u8 u64"),
        ("move_edge", "ptr u64 ptr u64 u64 u64 u64 u64", "u8 u64"),
        ("move_term", "ptr u64 ptr u64 u64 u64", "u8 u64"),
        ("move_bind", "ptr u64 ptr u64 u64", "u8 u64 u64"),
        ("clear_moves", "ptr u64 u64", ""),
        ("move_blocks", "ptr u64 ptr", "u8 u64"),
        ("check_moves", "ptr u64 ptr u64", "u8 u64"),
    ]));
    let mut index = Module::decode(MOVES)?;
    if index.name != "ModuleMoves" || index.entry != "check_moves" {
        return Err(Error("frontend.module".into()));
    }
    index.validate(&contracts)?;
    let mut declarations = reader.decls;
    import_functions(
        &index,
        &[
            "next_token",
            "identifier",
            "declared_service",
            "get_word",
            "body_parts",
            "types",
            "punctuation",
            "slot_type",
            "is_linear",
            "set_word",
            "value_ref",
            "after_group",
            "type_tag",
            "type_at",
            "step_parts",
            "check_ops",
        ],
        &mut declarations,
    )?;
    if declarations.len() != contracts.len() {
        return Err(Error("frontend.closure".into()));
    }
    index.decls = declarations;
    index.validate(&contracts)?;
    Ok((index, contracts))
}

pub const STATICS: &[u8] = include_bytes!("../statics.trame");

/// Check static initializers and their exact UM-S layouts.
pub fn statics_frontend() -> Result<(Module, Contracts)> {
    let (reader, mut contracts) = moves_frontend()?;
    contracts.extend(signatures(&[
        ("static_width", "u128", "u64"),
        ("abi_round", "u64 u64", "u64"),
        ("abi_pack", "u64 u64 u64 u64", "u64"),
        ("abi_parts", "u64", "u64 u64 u64 u64"),
        ("field_start", "ptr u64 ptr u64 u64", "u8 u64"),
        (
            "abi_fields",
            "ptr u64 u64 u64 u64 u64 u64",
            "u8 u64 u64 u64",
        ),
        ("static_layout", "ptr u64 ptr u64", "u8 u64"),
        ("static_run", "ptr u64 u64 u64 u64", "u8 u64"),
        ("static_bytes", "ptr u64 ptr u64", "u8 u64"),
        ("validate_statics", "ptr u64 ptr", "u8 u64"),
        ("check_statics", "ptr u64 ptr u64", "u8 u64"),
    ]));
    let mut index = Module::decode(STATICS)?;
    if index.name != "ModuleStatics" || index.entry != "check_statics" {
        return Err(Error("frontend.module".into()));
    }
    index.validate(&contracts)?;
    let mut declarations = reader.decls;
    import_functions(
        &index,
        &[
            "punctuation",
            "identifier",
            "get_word",
            "remember",
            "int_tag",
            "parsed_count",
            "set_word",
            "key_scalar",
            "text_span",
            "next_token",
            "check_moves",
        ],
        &mut declarations,
    )?;
    if declarations.len() != contracts.len() {
        return Err(Error("frontend.closure".into()));
    }
    index.decls = declarations;
    index.validate(&contracts)?;
    Ok((index, contracts))
}

pub const LINKER: &[u8] = include_bytes!("../linker.trame");

/// Link the installed Trame compiler modules and check their service names.
pub fn linker_frontend() -> Result<(Module, Contracts)> {
    let (reader, mut contracts) = statics_frontend()?;
    contracts.extend(signatures(&[
        ("join_equal", "ptr u64 u64 ptr u64 u64", "bool"),
        ("link_target", "ptr u64 u64 ptr u64 ptr", "u64"),
        ("link_contract", "ptr u64 u64 ptr u64 ptr", "u8"),
        ("link_imports", "ptr u64 ptr u64 ptr", "u8 u64"),
        ("link_bind", "ptr ptr u64 ptr u64 ptr", "u8 u64 u64"),
        ("batch_root", "ptr u64 u64", "u8 u64 u64"),
        ("copy_range", "ptr u64 u64 ptr u64 u64", "u8 u64"),
        ("emit_decls", "ptr u64 ptr u64 ptr u64 u64 u64", "u8 u64"),
        ("link_prefix", "ptr u64 ptr u64 ptr u64", "u8 u64 u64"),
        ("link_core", "ptr u64 ptr u64 ptr u64 ptr u64", "u8 u64 u64"),
    ]));
    let mut index = Module::decode(LINKER)?;
    if index.name != "CoreLinker" || index.entry != "link_core" {
        return Err(Error("frontend.module".into()));
    }
    index.validate(&contracts)?;
    let mut declarations = reader.decls;
    import_functions(
        &index,
        &[
            "key_scalar",
            "get_word",
            "key_hash",
            "bucket",
            "text_span",
            "decl_kind",
            "identifier",
            "types",
            "root_fields",
            "punctuation",
            "next_token",
            "decl_header",
            "check_statics",
            "check_headers",
        ],
        &mut declarations,
    )?;
    if declarations.len() != contracts.len() {
        return Err(Error("frontend.closure".into()));
    }
    index.decls = declarations;
    index.validate(&contracts)?;
    Ok((index, contracts))
}

/// Installed development inputs in linker order. Retain every definition
/// from every module. The linker module provides the final entry.
pub const CORE_MODULES: &[(&str, &[u8])] = &[
    ("Scan", SCANNER),
    ("CompactLex", LEX),
    ("CompactDecode", DECODE),
    ("hash_map", WORD_TABLE),
    ("Um16Encoder", COMPILER),
    ("CompactLayout", LAYOUT),
    ("CompactKeys", KEYS),
    ("ModuleIndex", SYMBOLS),
    ("ModuleBlocks", BLOCKS),
    ("ModuleFlow", FLOW),
    ("ModuleOps", OPS),
    ("ModuleMoves", MOVES),
    ("ModuleStatics", STATICS),
    ("CoreLinker", LINKER),
];

fn link(compiler: &[u8], scanner: &[u8]) -> Result<(Module, Contracts)> {
    let contracts = registry();
    let mut m = Module::decode(compiler)?;
    let scan = Module::decode(scanner)?;
    if m.name != "Um16Encoder"
        || m.entry != "compile"
        || scan.name != "Scan"
        || scan.entry != "byte_at"
    {
        return Err(Error("bootstrap.module".into()));
    }
    m.validate(&contracts)?;
    scan.validate(&contracts)?;
    let mut imports = BTreeSet::new();
    for d in &mut m.decls {
        match d {
            Decl::Import(name, Kind::Procedure, contract) => {
                let target = scan.function(name)?;
                if target.contract != *contract || !imports.insert(name.clone()) {
                    return Err(Error("bootstrap.import".into()));
                }
                *d = Decl::Function(target.clone());
            }
            Decl::Function(_) => (),
            _ => return Err(Error("bootstrap.authority".into())),
        }
    }
    if imports.len() != scan.decls.len() || m.decls.len() != contracts.len() {
        return Err(Error("bootstrap.closure".into()));
    }
    m.validate(&contracts)?;
    Ok((m, contracts))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translation {
    pub status: u8,
    /// Success length, source position, failing PC or required capacity.
    pub position: u64,
    pub ticks: u64,
    pub image: Option<Vec<u8>>,
}
impl Translation {
    pub fn diagnostic(&self) -> &'static str {
        match self.status {
            0 => "ok",
            1 => "source.header",
            2 => "source.opcode",
            3 => "source.operands",
            4 => "source.register",
            5 => "source.count",
            6 => "program.successor",
            7 => "program.fallthrough",
            8 => "destination.capacity",
            9 => "transport.size",
            10 => "schema.invalid",
            _ => "unresolved.bootstrap",
        }
    }
}

pub struct Bootstrap {
    module: Module,
    contracts: Contracts,
}
impl Bootstrap {
    pub fn installed() -> Result<Self> {
        let (module, contracts) = link(COMPILER, SCANNER)?;
        Ok(Self { module, contracts })
    }
    /// Only the installed, fully linked program and its explicit signature registry.
    pub fn linked(&self) -> (&Module, &Contracts) {
        (&self.module, &self.contracts)
    }
    pub fn interpret(&self, input: &[u8], capacity: usize) -> Result<Translation> {
        let machine = self.execute(input, capacity, STEP_LIMIT)?;
        let Some([Data::Int(_, code), Data::Int(_, pos)]) = machine.result(0) else {
            return Err(Error("bootstrap.results".into()));
        };
        let status = code
            .to_u8()
            .filter(|c| *c <= 10)
            .ok_or_else(|| Error("bootstrap.code".into()))?;
        let position = pos
            .to_u64()
            .ok_or_else(|| Error("bootstrap.position".into()))?;
        let image = if status == 0 {
            let buffer = machine
                .allocation(2)
                .ok_or_else(|| Error("bootstrap.output".into()))?;
            if position == 0 || position > capacity as u64 {
                return Err(Error("bootstrap.length".into()));
            }
            Some(buffer.bytes()[..position as usize].to_vec())
        } else {
            None
        };
        Ok(Translation {
            status,
            position,
            ticks: machine.tick(),
            image,
        })
    }
    pub fn execute(&self, input: &[u8], capacity: usize, budget: u64) -> Result<Machine> {
        if input.len() > RECORD_LIMIT {
            return Err(Error("unresolved.transport.size".into()));
        }
        if input.len() > INTERPRETER_LIMIT || capacity > IMAGE_CAPACITY || budget > STEP_LIMIT {
            return Err(Error("unresolved.interpreter-budget".into()));
        }
        let len = input.len() as u64;
        let size = capacity as u64;
        let ptr = |allocation| {
            Data::Ptr(Pointer {
                allocation,
                offset: 0,
            })
        };
        // Each pointer is live even for an empty slice. The spare byte is
        // inaccessible because its effect interval is empty.
        let source = if input.is_empty() {
            vec![0]
        } else {
            input.to_vec()
        };
        let mut machine = Machine::new(
            self.module.clone(),
            &self.contracts,
            vec![
                ptr(1),
                Data::integer("u64", len)?,
                ptr(2),
                Data::integer("u64", size)?,
            ],
            BTreeMap::from([
                (1, Allocation::owned(source, true, 1, 0)?),
                (
                    2,
                    Allocation::owned(vec![0xa5; capacity.max(1)], false, 8, 0)?,
                ),
            ]),
            Effects {
                reads: vec![
                    Range {
                        allocation: 1,
                        start: 0,
                        end: len,
                    },
                    Range {
                        allocation: 2,
                        start: 8,
                        end: size.max(8),
                    },
                ],
                writes: vec![Range {
                    allocation: 2,
                    start: 0,
                    end: size,
                }],
            },
        )?;
        machine.run_isolated(budget)?;
        Ok(machine)
    }
}

/// Execute the complete compact UM-S record grammar with explicit scratch.
/// Word capacity is measured in u64s. The returned status is grammatical
/// only. Module decoding, type checking and proof are separate gates.
pub fn record_model(source: &[u8], words: usize, budget: u64) -> Result<Machine> {
    run_reader(record_frontend, source, words, budget)
}

/// Run the Trame declaration and type-list reader. An index is valid
/// only on status zero. Full validation still requires the source model.
pub fn header_model(source: &[u8], words: usize, budget: u64) -> Result<Machine> {
    run_reader(module_frontend, source, words, budget)
}

pub fn block_model(source: &[u8], words: usize, budget: u64) -> Result<Machine> {
    run_reader(block_frontend, source, words, budget)
}

pub fn flow_model(source: &[u8], words: usize, budget: u64) -> Result<Machine> {
    run_reader(flow_frontend, source, words, budget)
}

pub fn ops_model(source: &[u8], words: usize, budget: u64) -> Result<Machine> {
    run_reader(ops_frontend, source, words, budget)
}

pub fn moves_model(source: &[u8], words: usize, budget: u64) -> Result<Machine> {
    run_reader(moves_frontend, source, words, budget)
}

pub fn statics_model(source: &[u8], words: usize, budget: u64) -> Result<Machine> {
    run_reader(statics_frontend, source, words, budget)
}

/// Interpret one bounded batch of immutable source bytes. The separate
/// length table is untrusted. Only a successful link publishes output.
pub fn linker_model(
    source: &[u8],
    lengths: &[u64],
    words: usize,
    capacity: usize,
    budget: u64,
) -> Result<Machine> {
    if source.len() > INTERPRETER_LIMIT
        || lengths.len() > INTERPRETER_LIMIT
        || words > 2 * INTERPRETER_LIMIT + 129
        || capacity > INTERPRETER_LIMIT
        || budget > STEP_LIMIT
    {
        return Err(Error("unresolved.interpreter-budget".into()));
    }
    let (module, contracts) = linker_frontend()?;
    let ptr = |allocation| {
        Data::Ptr(Pointer {
            allocation,
            offset: 0,
        })
    };
    let number = |n: usize| Data::integer("u64", n as u64);
    let range = |allocation, n: usize| Range {
        allocation,
        start: 0,
        end: n as u64,
    };
    let mut input = source.to_vec();
    if input.is_empty() {
        input.push(0)
    }
    let mut sizes: Vec<_> = lengths.iter().copied().flat_map(u64::to_le_bytes).collect();
    if sizes.is_empty() {
        sizes.resize(8, 0)
    }
    let scratch = range(3, 8 * words);
    let output = range(4, capacity);
    let mut machine = Machine::new(
        module,
        &contracts,
        vec![
            ptr(1),
            number(source.len())?,
            ptr(2),
            number(lengths.len())?,
            ptr(3),
            number(words)?,
            ptr(4),
            number(capacity)?,
        ],
        BTreeMap::from([
            (1, Allocation::owned(input, true, 1, 0)?),
            (2, Allocation::owned(sizes, true, 8, 0)?),
            (
                3,
                Allocation::owned(vec![0xa5; (8 * words).max(8)], false, 8, 0)?,
            ),
            (
                4,
                Allocation::owned(vec![0xa5; capacity.max(1)], false, 1, 0)?,
            ),
        ]),
        Effects {
            reads: vec![
                range(1, source.len()),
                range(2, 8 * lengths.len()),
                scratch.clone(),
                output.clone(),
            ],
            writes: vec![scratch, output],
        },
    )?;
    machine.run_isolated(budget)?;
    Ok(machine)
}

fn run_reader(
    link: fn() -> Result<(Module, Contracts)>,
    source: &[u8],
    words: usize,
    budget: u64,
) -> Result<Machine> {
    if source.len() > INTERPRETER_LIMIT
        || words > 2 * INTERPRETER_LIMIT + 129
        || budget > STEP_LIMIT
    {
        return Err(Error("unresolved.interpreter-budget".into()));
    }
    let (module, contracts) = link()?;
    let n = source.len() as u64;
    let size = words * 8;
    let ptr = |allocation| {
        Data::Ptr(Pointer {
            allocation,
            offset: 0,
        })
    };
    let scratch = Range {
        allocation: 2,
        start: 0,
        end: size as u64,
    };
    let mut machine = Machine::new(
        module,
        &contracts,
        vec![
            ptr(1),
            Data::integer("u64", n)?,
            ptr(2),
            Data::integer("u64", words as u64)?,
        ],
        BTreeMap::from([
            (
                1,
                Allocation::owned(
                    if source.is_empty() {
                        vec![0]
                    } else {
                        source.to_vec()
                    },
                    true,
                    1,
                    0,
                )?,
            ),
            (2, Allocation::owned(vec![0xa5; size.max(8)], false, 8, 0)?),
        ]),
        Effects {
            reads: vec![
                Range {
                    allocation: 1,
                    start: 0,
                    end: n,
                },
                scratch.clone(),
            ],
            writes: vec![scratch],
        },
    )?;
    machine.run_isolated(budget)?;
    Ok(machine)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_public_program() {
        let b = Bootstrap::installed().unwrap();
        let source = include_bytes!("../../../../../../examples/split.trame");
        let result = b.interpret(source, IMAGE_CAPACITY).unwrap();
        let trame_wire::Record::Program(program) =
            trame_wire::parse_record(trame_wire::Kind::Program, source)
                .unwrap()
                .record()
                .clone()
        else {
            panic!()
        };
        assert_eq!(result.status, 0, "{result:?}");
        assert_eq!(result.image.unwrap(), trame_encode::emit(&program).unwrap());
    }
}
