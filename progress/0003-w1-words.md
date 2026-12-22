# Decision 0003. W1 instruction constants

Ordinary compact transport has exact unsigned integers. An i32 constant field in a W1 target description carries its entire unsigned 32-bit pattern, from 0 through 4294967295. For example, 4294967295 denotes the pattern of the signed value −1. A negative numeric spelling, a quoted numeral or a value outside that interval fails shape or range checking. The consumer must check the range before interpreting the pattern.

This applies only to the i32 constant field of the target description. The actual WebAssembly instruction uses its canonical signed LEB128 representation, decoded independently from the module. Neither a source operand nor a contract expression gains any new spelling or range. The emitter and verifier must agree on every bit and enforce the original instruction and coverage rules.
