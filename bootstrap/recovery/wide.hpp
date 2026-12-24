#pragma once
#include "compact.hpp"

namespace recovery {
// Two ordinary 64-bit limbs. No compiler-wide-integer extension or host arithmetic runtime.
struct Wide {
    uint64_t lo = 0, hi = 0;
    Wide() = default;
    Wide(uint64_t a, uint64_t b = 0) : lo(a), hi(b) {}
};
inline bool operator==(Wide a, Wide b) { return a.lo == b.lo && a.hi == b.hi; }
inline bool operator!=(Wide a, Wide b) { return !(a == b); }
inline bool less(Wide a, Wide b) { return a.hi < b.hi || (a.hi == b.hi && a.lo < b.lo); }
inline bool zero(Wide a) { return !a.lo && !a.hi; }
inline Wide both(Wide a, Wide b) { return {a.lo & b.lo, a.hi & b.hi}; }
inline Wide either(Wide a, Wide b) { return {a.lo | b.lo, a.hi | b.hi}; }
inline Wide exclusive(Wide a, Wide b) { return {a.lo ^ b.lo, a.hi ^ b.hi}; }
inline Wide inverse(Wide a) { return {~a.lo, ~a.hi}; }
inline Wide plus(Wide a, Wide b) { uint64_t low = a.lo + b.lo; return {low, a.hi + b.hi + (low < a.lo)}; }
inline Wide negative(Wide a) { return plus(inverse(a), Wide(1)); }
inline Wide minus(Wide a, Wide b) { return plus(a, negative(b)); }
inline Wide mask(unsigned width) {
    if (width > 128) throw std::logic_error("wide mask exceeds128 bits");
    if (width == 128) return {UINT64_MAX, UINT64_MAX};
    if (width > 64) return {UINT64_MAX,(uint64_t(1) << (width-64))-1};
    if (width == 64) return {UINT64_MAX, 0};
    return {(uint64_t(1) << width) - 1, 0};
}
inline Wide trim(Wide a, unsigned width) { return both(a, mask(width)); }
inline bool bit(Wide a, unsigned index) { return index < 64 ? ((a.lo >> index) & 1) != 0 : ((a.hi >> (index - 64)) & 1) != 0; }
inline Wide left(Wide a, unsigned count) {
    if (!count) return a;
    if (count >= 128) return {};
    if (count >= 64) return {0, a.lo << (count - 64)};
    return {a.lo << count, (a.hi << count) | (a.lo >> (64 - count))};
}
inline Wide right(Wide a, unsigned count) {
    if (!count) return a;
    if (count >= 128) return {};
    if (count >= 64) return {a.hi >> (count - 64), 0};
    return {(a.lo >> count) | (a.hi << (64 - count)), a.hi >> count};
}
inline Wide product(Wide a, Wide b) {
    constexpr uint64_t low32 = UINT64_C(0xffffffff);
    uint64_t a0 = a.lo & low32, a1 = a.lo >> 32;
    uint64_t b0 = b.lo & low32, b1 = b.lo >> 32;
    uint64_t w0 = a0*b0;
    uint64_t t = a1*b0 + (w0 >> 32);
    uint64_t w1 = (t & low32) + a0*b1;
    uint64_t high = a1*b1 + (t >> 32) + (w1 >> 32);
    return {a.lo*b.lo, high + a.hi*b.lo + a.lo*b.hi};
}
struct Division { Wide quotient, remainder; };
inline Division divide(Wide a, Wide b) {
    if (zero(b)) throw std::logic_error("internal division by zero");
    if (!a.hi && !b.hi) return {{a.lo/b.lo},{a.lo%b.lo}};
    Division out;
    for (unsigned i = 128; i-- > 0;) {
        bool carry = bit(out.remainder, 127);
        out.remainder = left(out.remainder, 1);
        if (bit(a, i)) out.remainder.lo |= 1;
        if (carry || !less(out.remainder, b)) {
            out.remainder = minus(out.remainder, b);
            if (i < 64) out.quotient.lo |= uint64_t(1) << i;
            else out.quotient.hi |= uint64_t(1) << (i - 64);
        }
    }
    return out;
}
struct Type {
    uint8_t code = 0;
    bool operator==(Type other) const { return code == other.code; }
    bool operator!=(Type other) const { return code != other.code; }
    bool integer() const { return code >= 3 && code <= 12; }
    bool signed_integer() const { return code >= 8 && code <= 12; }
    bool scalar() const { return code == 1 || integer(); }
    unsigned width() const {
        if (code == 1) return 1;
        if (!integer()) throw std::logic_error("noninteger width");
        return 8u << ((code - 3) % 5);
    }
    unsigned bytes() const { return code == 1 ? 1 : width() / 8; }
    std::string spelling() const {
        if (code == 1) return "bool";
        if (code == 2) return "ptr";
        if (!integer()) return "invalid";
        return std::string(signed_integer() ? "i" : "u") + std::to_string(width());
    }
};
inline Type type(const Node& n, uint64_t part) {
    if (n.kind != Node::String) unsupported(part, n.begin, "closed compiler types exclude handles and aggregates");
    if (n.text == "bool") return {1};
    if (n.text == "ptr") return {2};
    static const char* names[] = {"u8","u16","u32","u64","u128","i8","i16","i32","i64","i128"};
    for (uint8_t i = 0; i < 10; ++i) if (n.text == names[i]) return {static_cast<uint8_t>(i + 3)};
    reject(part, n.begin, "unknown type");
}
inline std::vector<Type> types(const Node& n, uint64_t part) {
    std::vector<Type> out;
    for (const auto& t : list(n, part)) out.push_back(type(t, part));
    return out;
}
inline bool sign(Wide a, Type t) { return t.signed_integer() && bit(a, t.width() - 1); }
inline Wide magnitude(Wide a, Type t) { return sign(a, t) ? trim(negative(a), t.width()) : trim(a, t.width()); }
inline Wide extended(Wide a, Type t) {
    if (t.code == 2) return a;
    a = trim(a, t.width());
    return sign(a, t) ? either(a, inverse(mask(t.width()))) : a;
}
inline bool signed_less(Wide a, Wide b, Type t) {
    bool sa = sign(a, t), sb = sign(b, t);
    if (sa != sb) return sa;
    return less(a, b);
}
inline Wide literal(Type t, const Node& n, uint64_t part) {
    if (t.code == 1) {
        if (n.kind != Node::Boolean) reject(part, n.begin, "boolean literal requires + or -");
        return {n.number};
    }
    if (!t.integer()) reject(part, n.begin, "no pointer literal");
    std::string digits = string(n, part);
    bool neg = !digits.empty() && digits.front() == '-';
    size_t i = neg ? 1 : 0;
    if (i == digits.size() || (digits.size() - i > 1 && digits[i] == '0') || (neg && digits.substr(i) == "0"))
        reject(part, n.begin, "noncanonical decimal literal");
    Wide value;
    Wide maximum = t.signed_integer() ? left(Wide(1), t.width() - 1) : mask(t.width());
    if (t.signed_integer() && !neg) maximum = minus(maximum, Wide(1));
    if (neg && !t.signed_integer()) reject(part, n.begin, "negative unsigned literal");
    auto bound = divide(maximum, Wide(10));
    for (; i < digits.size(); ++i) {
        unsigned char c = static_cast<unsigned char>(digits[i]);
        if (c < '0' || c > '9') reject(part, n.begin, "invalid decimal literal");
        Wide digit(c - '0');
        if (less(bound.quotient, value) || (value == bound.quotient && less(bound.remainder, digit)))
            reject(part, n.begin, "literal outside declared type");
        value = plus(product(value, Wide(10)), digit);
    }
    return neg ? trim(negative(value), t.width()) : value;
}
} // namespace recovery
