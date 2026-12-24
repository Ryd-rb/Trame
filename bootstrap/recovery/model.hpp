#pragma once
#include "wide.hpp"
#include <set>

namespace recovery {
struct Operand { Type type; uint64_t local = UINT64_MAX; Wide value; };
struct Binding { std::string name; Type type; };
struct Edge { uint64_t block; std::vector<Operand> arguments; };
struct Instruction {
    std::string site;
    uint64_t begin = 0, end = 0, word = 0, qualifier = 0, destination = 0;
    uint8_t opcode = 0;
    std::vector<Binding> results;
    std::vector<Operand> arguments;
    std::vector<Edge> edges;
};
struct Block {
    std::string name;
    uint64_t ordinal = 0;
    std::vector<Binding> parameters;
    std::vector<Instruction> instructions;
    size_t registers = 0;
};
struct Function {
    std::string name, contract;
    uint64_t part = 0, begin = 0, end = 0, joined = 0;
    std::vector<Type> inputs, outputs;
    std::vector<Block> blocks;
    const Node* declaration = nullptr;
};
struct Module {
    std::string bytes, name, entry;
    Node root;
    std::map<std::string, const Node*> declarations;
};
struct Program {
    std::vector<Module> modules;
    std::vector<Function> functions;
    uint64_t entry = 0;
    std::string linked;
    std::vector<uint64_t> words;
    std::string sites;
};
// These are the independent closed-compiler output grants, not a bound
// inferred from the number of source bytes or modules.
inline void closed_image_budget(uint64_t words,uint64_t sites,uint64_t functions) {
    if(words>524288)unsupported(0,words,"TCODE01 exceeds 524288-word output grant");
    if(sites>4194304)unsupported(0,sites,"sites exceed 4MiB output grant");
    if(functions>4194304/32)unsupported(0,functions,"origins exceed 4MiB output grant");
}
inline std::vector<Binding> bindings(const Node& n, uint64_t part) {
    std::vector<Binding> result; std::set<std::string> seen;
    for (const auto& pair : list(n, part)) {
        arity(pair, 2, part);
        Binding b{name(pair.items[0], part), type(pair.items[1], part)};
        if (!seen.insert(b.name).second) reject(part, pair.begin, "duplicate parameter binding");
        result.push_back(std::move(b));
    }
    return result;
}
inline std::vector<Type> binding_types(const std::vector<Binding>& bs) {
    std::vector<Type> result;
    for (const auto& b : bs) result.push_back(b.type);
    return result;
}
inline void require_types(const std::vector<Type>& actual, const std::vector<Type>& wanted, uint64_t p, uint64_t at) {
    if (actual != wanted) reject(p, at, "ordered type signature mismatch");
}
inline std::vector<Type> operand_types(const std::vector<Operand>& args) {
    std::vector<Type> result;
    for (auto a : args) result.push_back(a.type);
    return result;
}
class SourceDecoder {
    Program program;
    std::map<std::string, uint64_t> function_names;
    uint64_t global_block = 0;
    static Operand operand(const Node& n, const std::map<std::string, std::pair<Type,uint64_t>>& locals, uint64_t p) {
        if (n.kind == Node::String) {
            std::string id = name(n, p); auto it = locals.find(id);
            if (it == locals.end()) reject(p, n.begin, "unavailable local " + id);
            return {it->second.first, it->second.second, {}};
        }
        arity(n, 2, p); Type t = type(n.items[0], p);
        return {t, UINT64_MAX, literal(t, n.items[1], p)};
    }
    static std::vector<Operand> operands(const Node& n, const std::map<std::string, std::pair<Type,uint64_t>>& locals, uint64_t p) {
        std::vector<Operand> result;
        for (const auto& a : list(n, p)) result.push_back(operand(a, locals, p));
        if (result.size()>256) unsupported(p,n.begin,"transfer exceeds 256 values");
        return result;
    }
    uint64_t callee(const Node& n, const Function& f) {
        auto id = name(n, f.part);
        auto local = program.modules.at(static_cast<size_t>(f.part)).declarations.find(id);
        if (local == program.modules.at(static_cast<size_t>(f.part)).declarations.end())
            reject(f.part, n.begin, "call lacks local declaration or procedure import");
        auto found = function_names.find(id);
        if (found == function_names.end()) reject(f.part, n.begin, "unresolved function");
        return found->second;
    }
    void check_step(Instruction& ins, const Node& op, const Function& f) {
        uint64_t p = f.part;
        const auto& q = list(op, p);
        if (q.empty()) reject(p, op.begin, "empty operation");
        std::string opcode = string(q[0], p);
        static const char* names[] = {"add","sub","mul","div","rem","addw","subw","mulw","shl","lsr","asr","and","inv","xor","or","lt","eq","le","select","off","pos","cast","bits","load","store","call"};
        for (uint8_t i = 0; i < 26; ++i) if (opcode == names[i]) ins.opcode = static_cast<uint8_t>(8 + i);
        if (!ins.opcode) unsupported(p, op.begin, "operation outside closed compiler subset: " + opcode);
        bool qualified = ins.opcode >= 29;
        if (q.size() != (qualified ? 2u : 1u)) reject(p, op.begin, "incorrect operation qualifier count");
        auto args = operand_types(ins.arguments); std::vector<Type> result;
        auto count = [&](size_t n) { if (args.size() != n) reject(p, ins.begin, "incorrect operand count"); };
        auto ints = [&]() { if (!args[0].integer()) reject(p, ins.begin, "integer operand required"); };
        auto same = [&]() { if (args[0] != args[1]) reject(p, ins.begin, "operands have different types"); };
        if (ins.opcode >= 8 && ins.opcode <= 15) {
            count(2); ints(); same(); result = {args[0]};
        } else if (ins.opcode >= 16 && ins.opcode <= 18) {
            count(2); ints();
            if (args[1].code != 3 || (ins.opcode == 18 && !args[0].signed_integer())) reject(p, ins.begin, "invalid shift signature");
            result = {args[0]};
        } else if (ins.opcode >= 19 && ins.opcode <= 22) {
            count(ins.opcode == 20 ? 1 : 2);
            if (!args[0].scalar()) reject(p, ins.begin, "bitwise operation requires integer or bool");
            if (args.size() == 2) same(); result = {args[0]};
        } else if (ins.opcode >= 23 && ins.opcode <= 25) {
            count(2); same();
            if (ins.opcode == 24 ? !(args[0].scalar() || args[0].code == 2) : !args[0].integer())
                reject(p, ins.begin, "invalid comparison type");
            result = {{1}};
        } else if (ins.opcode == 26) {
            count(3);
            if (args[0].code != 1 || args[1] != args[2]) reject(p, ins.begin, "invalid select signature");
            result = {args[1]};
        } else if (ins.opcode == 27) {
            count(2); require_types(args, {{2},{12}}, p, ins.begin); result = {{2}};
        } else if (ins.opcode == 28) {
            count(1); require_types(args, {{2}}, p, ins.begin); result = {{6}};
        } else if (ins.opcode == 29 || ins.opcode == 30) {
            count(1); ints(); Type target = type(q[1], p);
            if (!target.integer() || (ins.opcode == 30 && target.width() != args[0].width())) reject(p, op.begin, "invalid conversion type");
            ins.qualifier = target.code; result = {target};
        } else if (ins.opcode == 31 || ins.opcode == 32) {
            Type target = type(q[1], p); ins.qualifier = target.code;
            if (!target.scalar()) reject(p, op.begin, "memory element must be integer or bool");
            if (ins.opcode == 31) { count(1); require_types(args, {{2}}, p, ins.begin); result = {target}; }
            else { count(2); require_types(args, {{2},target}, p, ins.begin); }
        } else if (ins.opcode == 33) {
            ins.qualifier = callee(q[1], f);
            const auto& target = program.functions.at(static_cast<size_t>(ins.qualifier));
            require_types(args, target.inputs, p, ins.begin); result = target.outputs;
        }
        require_types(binding_types(ins.results), result, p, ins.begin);
    }
    void body(Function& f) {
        const auto& body = list(f.declaration->items[5], f.part);
        if (body.empty()) reject(f.part, f.begin, "function has no blocks");
        std::map<std::string, size_t> labels; std::set<std::string> sites;
        for (const auto& bn : body) {
            arity(bn, 4, f.part); Block block;
            block.name = name(bn.items[0], f.part); block.ordinal = global_block++;
            if (!labels.emplace(block.name, f.blocks.size()).second) reject(f.part, bn.begin, "duplicate block name");
            block.parameters = bindings(bn.items[1], f.part);
            if (block.parameters.size()>256) unsupported(f.part,bn.begin,"block tuple exceeds transfer bound");
            f.blocks.push_back(std::move(block));
        }
        // Chapter13 validator order indexes every decoded site before
        // operand/type checking, including cold steps and terminators.
        // Occurrence identity is function-local, with the original part
        // and opening bracket retained for a repeated declaration.
        auto index_site = [&](const Node& n) {
            const auto& tuple=list(n,f.part);
            if(tuple.empty())reject(f.part,n.begin,"malformed site");
            if(!sites.insert(name(tuple[0],f.part)).second)reject(f.part,n.begin,"duplicate site in function");
        };
        for(const auto& bn:body){
            for(const auto& sn:list(bn.items[2],f.part)){arity(sn,4,f.part);index_site(sn);}
            const Node& tn=bn.items[3];if(list(tn,f.part).size()<2)reject(f.part,tn.begin,"malformed terminator");index_site(tn);
        }
        require_types(binding_types(f.blocks[0].parameters), f.inputs, f.part, body[0].begin);
        for (size_t bi = 0; bi < body.size(); ++bi) {
            Block& block = f.blocks[bi]; const auto& bn = body[bi];
            std::map<std::string, std::pair<Type,uint64_t>> locals;
            uint64_t next = 0;
            for (const auto& b : block.parameters) locals.emplace(b.name, std::make_pair(b.type, next++));
            auto head = [&](const Node& n) {
                Instruction i; i.begin = n.begin; i.end = n.end; i.site = name(n.items[0], f.part);
                return i;
            };
            for (const auto& sn : list(bn.items[2], f.part)) {
                arity(sn, 4, f.part); Instruction ins = head(sn);
                ins.results = bindings(sn.items[1], f.part); ins.destination = next;
                if (ins.results.size()>256) unsupported(f.part,sn.begin,"result tuple exceeds transfer bound");
                ins.arguments = operands(sn.items[3], locals, f.part);
                check_step(ins, sn.items[2], f);
                for (const auto& b : ins.results)
                    if (!locals.emplace(b.name, std::make_pair(b.type, next++)).second)
                        reject(f.part, sn.begin, "duplicate block local");
                block.instructions.push_back(std::move(ins));
            }
            const Node& tn = bn.items[3]; const auto& ts = list(tn, f.part);
            if (ts.size() < 2) reject(f.part, tn.begin, "malformed terminator");
            Instruction term = head(tn); std::string tag = string(ts[1], f.part);
            auto edge = [&](const Node& en) {
                arity(en, 2, f.part); auto id = name(en.items[0], f.part); auto found = labels.find(id);
                if (found == labels.end()) reject(f.part, en.begin, "unknown successor block");
                Edge e{static_cast<uint64_t>(found->second), operands(en.items[1], locals, f.part)};
                require_types(operand_types(e.arguments), binding_types(f.blocks[found->second].parameters), f.part, en.begin);
                term.edges.push_back(std::move(e));
            };
            if (tag == "ret") {
                arity(tn, 3, f.part); term.opcode = 3; term.arguments = operands(ts[2], locals, f.part);
                require_types(operand_types(term.arguments), f.outputs, f.part, tn.begin);
            } else if (tag == "go") { arity(tn, 3, f.part); term.opcode = 4; edge(ts[2]); }
            else if (tag == "if") {
                arity(tn, 5, f.part); term.opcode = 5; term.arguments.push_back(operand(ts[2], locals, f.part));
                require_types(operand_types(term.arguments), {{1}}, f.part, tn.begin); edge(ts[3]); edge(ts[4]);
            } else unsupported(f.part, tn.begin, "terminator outside closed compiler subset");
            block.instructions.push_back(std::move(term)); block.registers = static_cast<size_t>(next);
            if (next > 65536) unsupported(f.part, bn.begin, "block register bound exceeded");
        }
    }
    void bind_words() {
        auto& words = program.words;
        closed_image_budget(2,0,program.functions.size());
        words = {UINT64_C(0x00313045444f4354), program.entry};
        auto word = [&](uint64_t value) { closed_image_budget(words.size()+1,program.sites.size(),program.functions.size());words.push_back(value); };
        auto site = [&](const std::string& value) { closed_image_budget(words.size(),program.sites.size()+value.size(),program.functions.size());program.sites+=value; };
        auto type_words = [&](const std::vector<Type>& ts) { for (auto t : ts) word(t.code); word(0); };
        auto value = [&](Operand v) {
            if (v.local != UINT64_MAX) { word(v.local + 16); return; }
            word(v.type.code); Wide bits = extended(v.value, v.type);
            word(bits.lo); if (v.type.integer() && v.type.width() == 128) word(bits.hi);
        };
        auto values = [&](const std::vector<Operand>& vs) { for (auto v : vs) value(v); word(0); };
        for (size_t fi = 0; fi < program.functions.size(); ++fi) {
            auto& f = program.functions[fi]; word(1 | (static_cast<uint64_t>(fi) << 8));
            type_words(f.inputs); type_words(f.outputs); site("F\t" + f.name + "\n");
            for (auto& b : f.blocks) {
                word(2 | (b.ordinal << 8)); type_words(binding_types(b.parameters));
                site("B\t" + b.name + "\n");
                for (auto& i : b.instructions) {
                    i.word = words.size();
                    site("S\t" + std::to_string(i.word) + "\t" + i.site + "\n");
                    word(i.opcode | (i.qualifier << 8));
                    if (i.opcode >= 8) { type_words(binding_types(i.results)); values(i.arguments); }
                    else if (i.opcode == 3) values(i.arguments);
                    else {
                        if (i.opcode == 5) value(i.arguments[0]);
                        for (const auto& e : i.edges) { word(f.blocks.at(static_cast<size_t>(e.block)).ordinal); values(e.arguments); }
                    }
                }
            }
        }
        word(0);
    }
public:
    Program decode(const std::string& concatenated, const std::vector<uint64_t>& lengths) {
        if (concatenated.size() > 4194304 || lengths.empty()) reject(0, 0, "invalid bounded source partition");
        uint64_t total = 0;
        for (auto n : lengths) {
            if (!n || n > concatenated.size() - total) reject(0, total, "invalid positive source length");
            total += n;
        }
        if (total != concatenated.size()) reject(0, total, "source partition does not consume all bytes");
        program.modules.reserve(lengths.size()); size_t cursor = 0; std::set<std::string> module_names;
        for (size_t p = 0; p < lengths.size(); ++p) {
            Module m; m.bytes = concatenated.substr(cursor, static_cast<size_t>(lengths[p])); cursor += static_cast<size_t>(lengths[p]);
            m.root = Parser(m.bytes, p).source();
            if (m.root.items.size() != 6) reject(p, m.root.begin, "source requires exactly name, entry, decls");
            m.name = name(m.root.field("name", p), p); m.entry = name(m.root.field("entry", p), p);
            if (!module_names.insert(m.name).second) reject(p, m.root.begin, "duplicate module name");
            const auto& decls = list(m.root.field("decls", p), p);
            if (decls.empty()) reject(p, m.root.begin, "module has no declarations");
            program.modules.push_back(std::move(m));
            Module& saved = program.modules.back();
            for (const auto& d : saved.root.field("decls", p).items) {
                const auto& ds = list(d, p);
                if (ds.size() < 2) reject(p, d.begin, "malformed declaration");
                std::string tag = string(ds[0], p), id = name(ds[1], p);
                if (!saved.declarations.emplace(id, &d).second) reject(p, d.begin, "duplicate declaration name");
                if (tag == "fn") {
                    arity(d, 6, p); Function f; f.part = p; f.begin = d.begin; f.end = d.end;
                    f.name = id; f.inputs = types(ds[2], p); f.outputs = types(ds[3], p); f.contract = name(ds[4], p); f.declaration = &d;
                    if (f.inputs.size()>256 || f.outputs.size()>256) unsupported(p,d.begin,"function tuple exceeds transfer bound");
                    if (!function_names.emplace(id, program.functions.size()).second) reject(p, d.begin, "duplicate global function");
                    program.functions.push_back(std::move(f));
                } else if (tag == "import") { arity(d, 4, p); name(ds[3], p); if (string(ds[2], p) != "procedure") unsupported(p, d.begin, "service imports are not permitted"); }
                else unsupported(p, d.begin, "declaration outside closed compiler subset");
            }
        }
        for (size_t p = 0; p < program.modules.size(); ++p) {
            const auto& m = program.modules[p]; auto ep = m.declarations.find(m.entry);
            if (ep == m.declarations.end() || ep->second->items[0].text != "fn") reject(p, m.root.begin, "entry is not a local defined function");
            for (const auto& d : m.root.field("decls", p).items) {
                if (d.items[0].text != "import") continue;
                const auto& id = d.items[1].text; auto found = function_names.find(id);
                if (found == function_names.end()) reject(p, d.begin, "unresolved procedure import");
                const auto& f = program.functions[static_cast<size_t>(found->second)];
                if (f.part >= p) reject(p, d.begin, "procedure import must resolve in an earlier part");
                if (f.contract != d.items[3].text) reject(p, d.begin, "procedure contract mismatch");
            }
        }
        program.entry = function_names.at(program.modules.back().entry);
        // Preserve the last module's envelope and every retained declaration's original bytes.
        const auto& last = program.modules.back(); const auto& final_decls = last.root.field("decls", lengths.size() - 1).items;
        program.linked = last.bytes.substr(0, static_cast<size_t>(final_decls.front().begin));
        bool first = true;
        for (auto& f : program.functions) {
            if (!first) program.linked.push_back(' '); first = false; f.joined = program.linked.size();
            program.linked += program.modules[static_cast<size_t>(f.part)].bytes.substr(static_cast<size_t>(f.begin), static_cast<size_t>(f.end - f.begin));
        }
        program.linked += last.bytes.substr(static_cast<size_t>(final_decls.back().end));
        if (program.linked.size() > 4194304) unsupported(lengths.size(), program.linked.size(), "joined source exceeds capacity");
        for (auto& f : program.functions) body(f);
        bind_words();
        return std::move(program);
    }
};
} // namespace recovery
