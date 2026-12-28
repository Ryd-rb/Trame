# Trame 1.5

Trame uses one text format for programs, objectives, contracts, proofs and service messages. The [compact specification](progress/0001-compact.md) supersedes the transport section in the archived kit. Program files end in `.trame`. Standalone records end in `.trc`.

## Read a program

The entire [split program](examples/split.trame) is eight instructions.

```text
!u1
const 1 2048
ule 2 0 1
br0 2 6
subw 3 1 0
mov 4 0
ret 6 4 3
const 5 1
ret 5 6 6
```

The header selects UM16. Instructions start at index 0. Register 0 holds the unsigned 16-bit input. Registers 1 through 15 start at zero.

1. Store the constant 2048 in register 1.
2. Set register 2 to one when the input is at most 2048, otherwise zero.
3. If register 2 is zero, continue at instruction 6.
4. On the first path, subtract the input from 2048, copy the input and return three registers. On the second path, return an error code with two zeros.

| Input | Result | Logical ticks |
|---:|---|---:|
| 0 | (0, 0, 2048) | 6 |
| 100 | (0, 100, 1948) | 6 |
| 2048 | (0, 2048, 0) | 6 |
| 2049 | (1, 0, 0) | 5 |
| 65535 | (1, 0, 0) | 5 |

The [human objective](examples/split.objective.trc) and the [formal contract](examples/split.contract.trc) are separate. A reader must reject old source syntax, extra fields, unknown opcodes, invalid register numbers and bad control flow. Every branch outcome must be exercised before approval. A structurally legal program can still fail verification.

## Read a record

Records start with `!1 `. Parentheses contain names and values. Square brackets contain ordered items. Bare words denote strings. Single quotes delimit other strings, including decimal strings. The tokens `+`, `-` and `~` mean true, false and null. Here is the contract with additional spacing for readability.

```text
!1 (format um.contract/1 profile UM16 revision 1 objective split-v1
    input u16 effects [] maxTicks 16
    outputs [[if [le k 2048] 0 1]
             [if [le k 2048] k 0]
             [if [le k 2048] [sub 2048 k] 0]])
```

The subtraction in a contract uses mathematical integers. The program instruction `subw` wraps at 16 bits. The two give the same answer because subtraction runs only after the successful bounds check. Checking that statement covers all 65,536 inputs.

Two spellings can mean the same thing and still have different byte identities. Bind approvals and signatures to the submitted bytes. Reformatting a signed artifact requires revalidation.

## What changed in size

The public split example preserves the operation, machine image and every logical tick. These counts include the header and any final newline.

| Artifact | Original UTF-8 bytes | Original minified bytes | Compact bytes |
|---|---:|---:|---:|
| Program | 456 | 163 | 84 |
| Contract | 517 | 230 | 185 |
| Objective | 308 | 286 | 270 |

The minified column removes optional layout from the archived records. Most of the objective is human prose, which remains intact. Actual model token counts depend on the tokenizer and on the complete prompt. This one example establishes no statistical result about generation quality or cost.

The [generation rules](implementation/profile/um16.trc) omit worked solutions. The [public model exercise](implementation/formalizer-demo/INTERFACE.md) shows two exact prompts and unedited replies, with separate clause maps and concrete critic challenges.

## Application authority

The [public command](bootstrap/verify/INSTALLED.md) accepts only
`build OBJECTIVE [--source FILE] --profile UM16 --out DEST`. Its protected
client has no configured service and exits 5 until an authenticated
operational host is supplied externally. That host owns the plan, current
requirements and approvals. A source file or public example cannot grant
those rights. Private reconstruction controls are not an application
fallback.

## Other source profiles

The [UM-S example](examples/put.trame) uses `!s1` for named values, typed blocks and an explicit memory store. The [application example](examples/palette.trame) uses `!w1` for a typed event-driven program. Both need independent profile-specific proofs. All examples are public test data and confer no approval.

For private reconstruction controls of closed Windows programs and structured CPU kernels, [effect contracts](bootstrap/verify/RECONSTRUCTION.md#checked-effect-contracts) bound reads, writes, returned pointer aliases and possible faults across calls. The separate `trame.effects/1` record neither changes the source grammar nor grants permissions.

The [development guide](DEVELOPMENT.md) explains how to check live implementation status. The historical design, event journal and review evidence preserve their original byte identities.
