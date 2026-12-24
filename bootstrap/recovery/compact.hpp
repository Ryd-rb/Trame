#pragma once
#include <algorithm>
#include <cstdint>
#include <limits>
#include <map>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace recovery {
struct Error : std::runtime_error {
    std::string kind;
    uint64_t part, offset;
    Error(std::string k, uint64_t p, uint64_t at, std::string why)
        : std::runtime_error(std::move(why)), kind(std::move(k)), part(p), offset(at) {}
};
[[noreturn]] inline void reject(uint64_t part, uint64_t at, const std::string& why) {
    throw Error("invalid-input", part, at, why);
}
[[noreturn]] inline void unsupported(uint64_t part, uint64_t at, const std::string& why) {
    throw Error("unsupported", part, at, why);
}
struct Node {
    enum Kind { String, Unsigned, Boolean, Null, List, Record } kind;
    uint64_t begin = 0, end = 0, number = 0;
    bool quoted=false;
    std::string text;
    std::vector<Node> items;
    // Record items alternate decoded string key and value, retaining source order.
    const Node& field(const std::string& name, uint64_t part) const {
        if (kind != Record) reject(part, begin, "expected named record");
        for (size_t i = 0; i < items.size(); i += 2)
            if (items[i].text == name) return items[i + 1];
        reject(part, begin, "missing field " + name);
    }
};
inline bool white(unsigned char c) { return c == ' ' || c == '\t' || c == '\r' || c == '\n'; }
inline bool initial(unsigned char c) {
    return (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || c == '_' ||
        c == '.' || c == '$' || c == '/' || c == '@';
}
inline bool continued(unsigned char c) {
    return initial(c) || (c >= '0' && c <= '9') || c == ':' || c == '+' || c == '-';
}
inline bool identifier(const std::string& s) {
    if (s.empty()) return false;
    for (size_t i = 0; i < s.size(); ++i) {
        unsigned char c = static_cast<unsigned char>(s[i]);
        if (!((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || c == '_' ||
              (i && c >= '0' && c <= '9'))) return false;
    }
    return true;
}
class Parser {
    std::string_view bytes;
    uint64_t part;
    size_t cursor = 0;
    [[noreturn]] void bad(const std::string& reason) const { reject(part, cursor, reason); }
    unsigned char at(size_t n) const { return static_cast<unsigned char>(bytes[n]); }
    void spaces() { while (cursor < bytes.size() && white(at(cursor))) ++cursor; }
    uint32_t scalar() {
        if (cursor >= bytes.size()) bad("incomplete UTF-8 scalar");
        unsigned char a = at(cursor++);
        if (a < 0x80) return a;
        unsigned need; uint32_t value, minimum;
        if (a >= 0xc2 && a <= 0xdf) { need = 1; value = a & 31; minimum = 0x80; }
        else if (a >= 0xe0 && a <= 0xef) { need = 2; value = a & 15; minimum = 0x800; }
        else if (a >= 0xf0 && a <= 0xf4) { need = 3; value = a & 7; minimum = 0x10000; }
        else bad("invalid UTF-8 leading byte");
        for (unsigned i = 0; i < need; ++i) {
            if (cursor >= bytes.size() || (at(cursor) & 0xc0) != 0x80) bad("invalid UTF-8 continuation");
            value = (value << 6) | (at(cursor++) & 63);
        }
        if (value < minimum || value > 0x10ffff || (value >= 0xd800 && value <= 0xdfff))
            bad("invalid Unicode scalar");
        return value;
    }
    static void append(std::string& out, uint32_t c) {
        if (c < 0x80) out.push_back(static_cast<char>(c));
        else if (c < 0x800) { out.push_back(static_cast<char>(0xc0 | (c >> 6))); out.push_back(static_cast<char>(0x80 | (c & 63))); }
        else if (c < 0x10000) { out.push_back(static_cast<char>(0xe0 | (c >> 12))); out.push_back(static_cast<char>(0x80 | ((c >> 6) & 63))); out.push_back(static_cast<char>(0x80 | (c & 63))); }
        else { out.push_back(static_cast<char>(0xf0 | (c >> 18))); out.push_back(static_cast<char>(0x80 | ((c >> 12) & 63))); out.push_back(static_cast<char>(0x80 | ((c >> 6) & 63))); out.push_back(static_cast<char>(0x80 | (c & 63))); }
    }
    Node value(unsigned depth) {
        if (cursor == bytes.size()) bad("expected value");
        Node n; n.begin = cursor;
        unsigned char c = at(cursor);
        if (c == '[' || c == '(') {
            if (depth == 128) bad("container depth exceeds 128");
            n.kind = c == '[' ? Node::List : Node::Record;
            unsigned char close = c == '[' ? ']' : ')';
            ++cursor; spaces();
            std::map<std::string, bool> keys;
            while (cursor < bytes.size() && at(cursor) != close) {
                Node item = value(depth + 1);
                if (n.kind == Node::Record && !(n.items.size() & 1)) {
                    if (item.kind != Node::String) reject(part, item.begin, "record key is not a string");
                    if (!keys.emplace(item.text, true).second) reject(part, item.begin, "duplicate decoded record key");
                }
                n.items.push_back(std::move(item));
                if (cursor == bytes.size()) bad("unterminated container");
                if (at(cursor) == close) break;
                if (!white(at(cursor))) bad("separator required between values");
                spaces();
            }
            if (cursor == bytes.size()) bad("unterminated container");
            if (n.kind == Node::Record && (n.items.size() & 1)) bad("record key without value");
            ++cursor;
        } else if (c == '\'') {
            n.kind = Node::String; n.quoted=true; ++cursor;
            while (cursor < bytes.size() && at(cursor) != '\'') {
                if (at(cursor) == '\\') {
                    ++cursor;
                    if (cursor == bytes.size()) bad("incomplete escape");
                    unsigned char escape = at(cursor++);
                    if (escape == '\\' || escape == '\'') n.text.push_back(static_cast<char>(escape));
                    else if (escape == 'n') n.text.push_back('\n');
                    else if (escape == 'r') n.text.push_back('\r');
                    else if (escape == 't') n.text.push_back('\t');
                    else if (escape == 'u') {
                        if (cursor == bytes.size() || at(cursor++) != '{') bad("expected Unicode escape brace");
                        uint32_t cp = 0; unsigned digits = 0;
                        while (cursor < bytes.size() && at(cursor) != '}') {
                            unsigned char h = at(cursor++); unsigned d;
                            if (h >= '0' && h <= '9') d = h - '0';
                            else if (h >= 'a' && h <= 'f') d = h - 'a' + 10;
                            else if (h >= 'A' && h <= 'F') d = h - 'A' + 10;
                            else bad("invalid Unicode escape digit");
                            if (++digits > 6) bad("Unicode escape too long");
                            cp = cp * 16 + d;
                        }
                        if (!digits || cursor == bytes.size()) bad("incomplete Unicode escape");
                        ++cursor;
                        if (cp > 0x10ffff || (cp >= 0xd800 && cp <= 0xdfff)) bad("invalid escaped Unicode scalar");
                        append(n.text, cp);
                    } else bad("unknown string escape");
                } else {
                    size_t start = cursor; uint32_t cp = scalar();
                    if (cp < 32 || cp == 127) bad("unescaped control in string");
                    n.text.append(bytes.substr(start, cursor - start));
                }
            }
            if (cursor == bytes.size()) bad("unterminated string");
            ++cursor;
        } else if (c >= '0' && c <= '9') {
            n.kind = Node::Unsigned;
            while (cursor < bytes.size() && at(cursor) >= '0' && at(cursor) <= '9') {
                unsigned d = at(cursor++) - '0';
                if (n.number > (UINT64_MAX - d) / 10) bad("unsigned transport overflow");
                n.number = n.number * 10 + d;
            }
            if (cursor - n.begin > 1 && c == '0') bad("leading zero in unsigned token");
        } else if (c == '+' || c == '-' || c == '~') {
            ++cursor; n.kind = c == '~' ? Node::Null : Node::Boolean; n.number = c == '+';
        } else if (initial(c)) {
            n.kind = Node::String;
            size_t start = cursor++;
            while (cursor < bytes.size() && continued(at(cursor))) ++cursor;
            n.text = std::string(bytes.substr(start, cursor - start));
        } else bad("invalid compact token");
        n.end = cursor;
        return n;
    }
public:
    Parser(std::string_view source, uint64_t index) : bytes(source), part(index) {}
    Node source() {
        if (bytes.size() > 4194304 || bytes.substr(0, 4) != "!s1 ") bad("expected bounded !s1 source");
        cursor = 4; spaces(); Node root = value(0); spaces();
        if (cursor != bytes.size()) bad("trailing source data");
        if (root.kind != Node::Record) reject(part, root.begin, "source root must be a named record");
        return root;
    }
    Node data() {
        if (bytes.size() > 4194304 || bytes.substr(0, 3) != "!1 ") bad("expected bounded !1 record");
        cursor = 3; spaces(); Node root = value(0); spaces();
        if (cursor != bytes.size()) bad("trailing record data");
        return root;
    }
    Node record() {
        Node root=data();
        if (root.kind != Node::Record) reject(part, root.begin, "root must be a named record");
        return root;
    }
    Node web_source() {
        if(bytes.size()>4194304 || bytes.substr(0,4)!="!w1 ")bad("expected bounded !w1 source");
        cursor=4;spaces();Node root=value(0);spaces();if(cursor!=bytes.size())bad("trailing web source data");
        if(root.kind!=Node::Record)reject(part,root.begin,"web source root must be a named record");return root;
    }
};
inline const std::vector<Node>& list(const Node& n, uint64_t p) {
    if (n.kind != Node::List) reject(p, n.begin, "expected ordered tuple");
    return n.items;
}
inline const std::string& string(const Node& n, uint64_t p) {
    if (n.kind != Node::String) reject(p, n.begin, "expected string");
    return n.text;
}
inline std::string name(const Node& n, uint64_t p) {
    auto s = string(n, p);
    if (!identifier(s)) reject(p, n.begin, "invalid identifier");
    return s;
}
inline void arity(const Node& n, size_t count, uint64_t p) {
    if (list(n, p).size() != count) reject(p, n.begin, "incorrect tuple arity");
}
} // namespace recovery
