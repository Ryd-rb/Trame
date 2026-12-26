# P134: actual scalar callers, decision-first numerical obligations

Author source freeze only. No builds/tests, derivations, producer/expected-verdict
inspection, ISA execution or release. Sole writes are this directory; earlier
components remain unchanged. No root or external obligation is optional.

## Inputs, captures and authority

The frozen compiler.trc SHA256 is
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Static author inspection found 250 original parts, all matching their pins, and
exactly two calls to lex_scalar. No actual CODE was supplied to the author.

Both calls are in stdlib/bytes/lex.trame, CompactLex:
- lex_utf8 finish: site143, original half-open byte span [4529,4571).
- lex_escape finish: site171, original half-open byte span [6528,6570).
Both take x:u32 at block local1 and return Bool. Both execute UNCONDITIONALLY in
finish, before the final conjunction/branch. minimum, closing brace and positive
count are not call guards. These source facts do not certify physical activation.

r_read_frozen reads/hash-checks every original file and retains exact bytes,
ordered lengths and original manifest. sc_capture compares separately supplied
complete raw TCODE01 against the independently reconstructed full stream before
reusing P33's typed binary reader on EVERY original function/block/instruction,
including cold instructions, all terminals and EOF. It checks signatures,
qualifiers, operand/local/literal identity, result types and destinations. This
is not an execution interpreter. Whole-stream comparison also binds exact edge
payloads, not merely selected call rows. No supplied fragment is accepted.

capture.trc keeps every instruction and terminal of byte_at, lex_hex, lex_scalar,
lex_utf8 and lex_escape. It also enumerates ALL actual calls targeting lex_scalar
across the entire compiler, rejecting missing/extra/reordered/changed call sites.
A row is:
[part function-index function-name function-begin block-index instruction-index
 original-site original-begin original-end first-code-word opcode qualifier
 destination exact-original-instruction actual-result-types actual-operands].
Original source spans and original bytes remain bound; canonical display of the
instruction does not replace them. Calls require exact source x local1:u32 and
Bool result. All complementary rows remain in complete originals/CODE; no cold
path waiver or whole-compiler verification claim follows from capture.

## Public root schema and exact order

Notation: Z(k)=[z 'k'], N(k)=[n 'k'], T(i)=[toZ [v i]], U(t)=[uint t],
E(a,b)=[and [le a b] [le b a]]. Every conjunction of a clause list is balanced,
recursively splitting floor(count/2), using P59 si_join. No E becomes literal eq.
Each goals-j.trc is bare !1 [[id [D H B]]], singleton, in this order:

0 caller.nat.nonnegative: D=[], H=[], B=all Nat. 0<=T(0).
1 caller.nat.add: D=[], H=[], B=all Nat a. all Nat b. some Nat c.
  E(toZ(c),toZ(a)+toZ(b)). Inside some, a,b,c have indices2,1,0.
2 caller.nat.order: D=[],H=[], B=all Nat a. all Nat b.
  or(lt(toZ(a),toZ(b)),le(toZ(b),toZ(a))).
3 caller.nat.scale-r16, 4 caller.nat.scale-r64: D=[],H=[],
  B=all Nat a. some Nat c. E(toZ(c),r*toZ(a)).

5 caller.byte.nat: D=[],H=[], B=all Word8 b. some Nat n.
  eq(toZ(n),uint(b)). This byte-sized exact equality is NOT Word32 enumeration.
6 caller.byte.widen: D=[],H=[], B=all Word8 b.
  E(uint(wrap16(uint(b))),uint(b)).

Let C=uint(wrap16(uint(b))), Dlt=uint(wrap16(C-128)),
V=lt(Dlt,64), R=and(le(128,uint(b)),le(uint(b),191)).
7 caller.byte.continuation: D=[],H=[], B=all Word8 b.
  and(imp(V,R),imp(R,V)).
8 caller.byte.continuation-nat: D=[],H=[], B=all Word8 b.
  imp(V,some Nat n. E(toZ(n),Dlt)).

9..11 caller.byte.seed-w2,w3,w4: D=[],H=[], B=all Word8 b.
  imp(and(low<=uint(b),uint(b)<=high),some Nat n. E(toZ(n),uint(b)-base)).
  Ordered triples (low,high,base): (194,223,192),(224,239,224),(240,244,240).
  These prove represented mathematical seeds, NOT execution of AND16 masks.
12 caller.eof.continuation-denied: D=[],H=[],
  B=imp(lt(uint(wrap16(256-128)),64),false).

Define Hex(c) by exact nested ite, outermost decimal then uppercase then lowercase:
  if 48<=c<=57 then c-48
  else if 65<=c<=70 then c-55
  else if 97<=c<=102 then c-87
  else 16.
13 caller.byte.hex-table-nat: D=[],H=[], B=all Word8 b. some Nat n.
  and(eq(toZ(n),Hex(uint(b))),le(toZ(n),16)).
14 caller.eof.hex-table-invalid: D=[],H=[],B=eq(Hex(256),16).
The table is an independently specified denotation; connecting it to original
lex_hex OR/subw/branches/casts/add remains OPEN, not an assumed callee contract.

15 caller.index.increment: D=[Int Int] oldest i,n. H in order:
[0<=i, i<n, n<=18446744073709551615]. B balanced clauses in order:
[0<=i+1, i+1<=n, i+1<=18446744073709551615].
This is the successful-read guard's arithmetic, not memory access permission or
a proof that a Word64 index, load, or native increment implements that denotation.

16..18 caller.utf8.w2,w3,w4; 19..25 caller.escape.n0,...,n6:
D is Nat per input contribution, oldest first. UTF8 has w entries (seed then
w-1 continuation digits); escape has k entries (digits only). No final value,
loop invariant, supplied decomposition or Nat representation of an accumulator
is an H premise. Contributions must be independently instantiated via byte
roots and the still-open operation/CFG bridges.

H is constructed in input order: each contribution <= its maximum; additionally
2<=seed immediately after seed<=31 for UTF8 w2. UTF8 seed maxima are31,15,4;
continuation maximum63. Escape digit maximum15. Nonnegativity is NOT added to H:
it must follow by the independently emitted Nat nonnegativity theorem.

Exact chronological B clause list:
Start UTF8 X=seed, max=seedMaximum, min=2 for w2 else0.
Start escape X=Z(0), max=min=0.
For each contribution in order:
- UTF8 seed: append min<=X, X<=max.
- Otherwise P=X*r (r=64 UTF8,16 escape); update max=max*r,min=min*r;
  append 0<=P,P<=max; set X=P+digit,max=max+digitMaximum;
  append min<=X,X<=max.
Finally append X<=4294967295, some Nat n. E(toZ(n),X), and Decisions(X).
The existential lifts EVERY free input index by1. Expressions expand each real
arithmetic predecessor; no accumulator recurrence equality is an assumption.
Zero-digit escape has D=[],H=[] and still emits the three final clauses.

Decisions(X) is exactly the balanced conjunction of these three disjunctions:
[lt(X,55296) OR le(55296,X),
 le(X,57343) OR lt(57343,X),
 le(X,1114111) OR lt(1114111,X)].
Nat order and constructive sum/scale can establish these via explicit witnesses
and lin transport through E. No unrestricted Int excluded middle is assumed.

26 caller.word32.seed-cast: D=[Word16 d], H=[0<=uint(d),uint(d)<=31].
B=E(uint(wrap32(uint(d))),uint(d)). OPEN Word conversion obligation.
27 caller.word32.append-r64: D=[Word32 x,Word16 d].
28 caller.word32.append-r16: D=[Word32 x,Word32 d].
H ordered [0<=uint(x),uint(x)<=bound,0<=uint(d),uint(d)<=digitMaximum], with
(bound,digitMaximum)=(20479,63) or (1048575,15), respectively.
P=wrap32(uint(x)*r). L=wrap32(uint(d)) for UTF8, but L=d for escape.
B=E(uint(wrap32(uint(P)+uint(L))),uint(x)*r+uint(d)).
These keep EXACT nested machine-width result terms and actual digit types.
They are not assumed as facts. Current public kernel rules offer no evident
generic symbolic uint/wrap cancellation proof; all three remain mandatory OPEN
until independently proved, not replaced by a mathematical-bounds certificate.

## Real path distinctions, semantics and uncovered obligations

UTF8 admits lead194..223/224..239/240..244; actual masks at site130 are31/15/7.
Under those lead guards, independently required AND16 denotations are c-192,
c-224,c-240. The seed representation roots do not prove these AND statements.
Widths2/3/4 consume exactly1/2/3 valid continuations. Bounds after all appends are
[128,2047],[0,65535],[0,1310719], respectively. Three/four-byte overlong values,
surrogates55296..57343 and values1114112..1310719 are retained at site143.
Minimums128/2048/65536 are checked before the scalar call but do NOT gate it.
Actual left:u8 decrement/equality and edge argument substitution remain explicit
CFG/typed-execution obligations; no infinite-loop omission is claimed.

Every scan attempts byte_at BEFORE testing a continuation. A read may fault
before any classification. Byte values0..255 and EOF256 are distinct; EOF fails
the continuation test. Noncontinuations go bad without scalar activation.
byte_at's i<n branch performs i128 widening, offset, load, then u16 widening;
EOF only takes the other branch. Lifetime, offsets, initialization, rights,
load effects and those calls' physical success are not arithmetic assumptions.

Escape's simple cases and u/brace tests precede its loop. It starts x=count=0,
accepts at most six digits, and has bounds0,15,255,4095,65535,1048575,16777215.
Each scan calls byte_at THEN lex_hex THEN tests d<16 THEN tests count<6.
A seventh valid digit takes bad before multiplication/call; a nonhex seventh
byte goes finish and DOES call lex_scalar. Zero digits, EOF, wrong closer,
overlong numeric escape, surrogate and out-of-range values all remain inputs.
Closing-brace and count>0 comparisons do not prevent site171. Actual lex_hex
OR16-with32, subw16 wrap, casts and add correspondence is independently OPEN.
Source/target faults at earlier reads/casts/index increments are not bypassed.

contract.trc is a mandatory uncovered-obligation record, not a proof root. Its
gates name actual sites and required mask, hex, Word32, index, block-edge,
read/fault/EOF, caller-state and native transport bridges independently of the
mathematical proofs. capture supplies exact operation/operand/edge attachments. applications.trc links
all three width profiles and all seven digit-count profiles to their exact call
IDs, masks/counts/minimums and chronological original site groups. Those groups
include alternative width/guard sites, not a claim that every group site executes
on every path; exact alternatives and fault order remain in captured CFG edges.
No unknown primitive is smuggled into the installed kernel to express AND/OR.
All five selected functions and all their original paths are retained there.
A kernel success on all numerical roots alone cannot close those gates.

For P124: use Decisions at X=uint(actualWord32) ONLY after the Word/CFG
accumulator bridge and per-byte/context instantiations have been proved. Then
root4 and region roots5..8 support decision-based composition. This component
does not inspect proof implementations, assume their conclusions, or emit a
native Post theorem. Root12's literal eq(toZ(n),uint(x)) is NOT discharged by
E, and native low-lane representation, high-zero, input-bank initialization,
load/store/commit/hook/fuel/return/physical activation/progress remain OPEN.

## Reproduction and bounded packaging

Copy local tools.trc only as scratch bootstrap/host/tools.trc; shared host wiring
stays unchanged. Use separate independently established program+manifest input
packet pins, not executable hashes, then independently admit both exact products:

```text
start build scalar_caller_obligations NEW.exe
start check scalar_caller_obligations NEW.exe SCALAR_CALLER_INPUT_PIN
start build scalar_caller_cases NEW_cases.exe
start check scalar_caller_cases NEW_cases.exe SCALAR_CALLER_CASES_INPUT_PIN
```

Run from the original frozen repository root:

```text
scalar_caller_obligations dependencies NEW_DEPS.trc
scalar_caller_obligations generate compiler.trc CODE NEW_DEPS.trc NEW_DIR
scalar_caller_obligations compare compiler.trc CODE NEW_DEPS.trc DIR
scalar_caller_cases compiler.trc CODE
```

CODE is the separately selected complete raw TCODE01; no reconstruction is
silently substituted. Dependencies re-read the actual local manifest, ALL
selected sources, this guide, P124/P33/P59 public guides, UM-S/kernel/compact
specifications. Each file has actual byte count/SHA256 in the exact generated
descriptor; generate/compare regenerate and byte-compare it. Generator executable
is captured separately. Tool/compiler/OS/kernel provenance remains external.

70 files: eleven common roles originals,partition,compiler-manifest,code,
dependencies,generator,capture,contract,applications,catalog,roles; 29 goals/problem pairs;
and sealing manifest. Every problem binds those eleven roles in order and its own
actual goal bytes under literal Artifact.name goals LAST. Role IDs are short
lowercase ASCII/digits/internal hyphens, not paths. roles.trc pins their separate
flat path mapping including its own and every pair. Manifest pins actual member
lengths/SHA256; no self/proof/verdict/problem circular input. No generated
class-specific files belong in Git. Original input bytes remain unchanged;
new compact records are canonical one-space/minimal quoting/sorted keys/no LF.

Generate requires an absent directory. Compare regenerates all files from
originals/CODE/dependencies/tool and verifies every byte and closed file count;
this is one-generator replay, not independent checking. Ordinary records and
original concatenation/CODE/capture/goals bounded4MiB, tool32MiB, parts32MiB,
output entries512. Existing depth128/arena/work/kernel limits stay unchanged;
resource exhaustion refuses unresolved rather than omitting a root. Byte enum
requires256 genuine cases, never Word32 enumeration. No proofs are generated.

Supplied UNRUN cases inspect every singleton sequent/root uniqueness/canonical
syntax, zero-digit D/H, exact escape digit type, complete real calls/masks/
append/return capture, all problem roles/counts/hashes/goals-last and canonical
problem bytes. Altered header, truncated EOF, both call opcodes and both append
opcodes must fail invalid-input, not resource/internal errors. Arithmetic-binder
lifting is refused. Owner must additionally independently type/prove all feasible
roots, retain OPEN denotation failures, mutate each mask/branch/byte/literal/
edge/qualifier/cold row and dependency pin in COPIES, and check compare rejection
of changed/missing/extra output files. No favorable sample closes a gate.
