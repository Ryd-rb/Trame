# check_edges: connected prefix and first error

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Conditional package for source pin `6080ea2d874b780df47a1633ca994de011b37029`:
**five roots, 143 nodes, Nat induction**. These mathematical contracts are not
a whole-compiler, generated source-correspondence, or release certificate.

## Exact common context

Variables, oldest first: count:Int, direct:Map Nat Bool, target:Map Nat Int,
ret:Map Nat Bool, outcome:Map Nat (Tuple Int Int), stop:Nat. Below, i in
integer arithmetic means toZ(i); O(i)=outcome[i]; V(i) means
(i<target[i] and target[i]<count); L(i) means i+1=count.

All roots retain these ordered assumptions:

1. 1<=count.
2. count<=64.
3. stop<count.
4. For every Nat i<count:
   O(i) = if direct[i]
     then (if V(i) then O(succ(i)) else (6,i))
     else (if L(i) then (if ret[i] then (0,0) else (7,i))
           else O(succ(i))).
5. For every Nat i<stop: (direct[i] and V(i)) or not direct[i].

Assumption 5 is a successful decoded-word prefix, NOT an assumed scan
invariant or final outcome; ret[i] is unrestricted. Assumption 4 supplies
continuation semantics for visit/target/advance/next/terminal. Establishing
that the real execution satisfies it remains a caller/linkage obligation.

## Statements and composition

* `edge-scan.continuation-progress`: for every i<count, either a valid direct
  word or a non-direct word with i+1<count implies O(i)=O(succ(i)),
  1<=count-toZ(succ(i)), and strict decrease of count-toZ(i). The direct arm
  DERIVES i+1<count from both target inequalities; the other refutes L(i).
* `edge-scan.prefix-first-error-invariant`: Nat induction proves for EVERY
  k<=stop that O(0)=O(k) and 1<=count-toZ(k). Its successor instantiates the
  decoded prefix at k, composes the continuation theorem, and transports the
  accumulated equality. No assumed cursor trace or skipped indices.
* `edge-scan.first-invalid-target`: additionally direct[stop] and either
  target[stop]<=stop or count<=target[stop] imply O(0)=(6,stop). Both invalid
  regions refute V(stop); the result composes with the entire earlier prefix.
* `edge-scan.first-invalid-fallthrough`: additionally not direct[stop],
  stop+1=count, and not ret[stop] imply O(0)=(7,stop).
* `edge-scan.all-words-final-ret`: additionally not direct[stop],
  stop+1=count, and ret[stop] imply O(0)=(0,0).

The shared induction feeds all three endpoint roots. Earlier ret values are
arbitrary: a nonfinal ret continues scanning, including EVERY later word.
This extends the encoder/steps single-transition results; it duplicates
neither packing/word_at arithmetic nor generic scanner-growth induction.

## Nonvacuity and boundaries

Satisfying examples (unmentioned out-of-range map entries are unrestricted):

* Success: count=3, stop=2, direct[0]=true, target[0]=2,
  direct[1]=direct[2]=false, ret[1]=ret[2]=true, O(0)=O(1)=O(2)=(0,0).
* Error AFTER ret: count=3, stop=1, direct[0]=false, ret[0]=true,
  direct[1]=true, target[1]=1, O(0)=O(1)=(6,1), direct[2]=false,
  ret[2]=true, O(2)=(0,0).
* Fallthrough: count=3, stop=2, all direct=false, ret[0]=true,
  ret[2]=false, O(0)=O(1)=O(2)=(7,2).

Independently establish direct[i] iff the decoded low byte is 17 or 16,
ret[i] iff it is 18, and target[i] as the unsigned high 16-bit immediate.
A jump does not change the scan cursor: continuation is always pc+1.
The caller must supply the actual successful prefix/endpoint facts and
exhaustive branch decisions. Also open: existence of this outcome summary
(including real termination), source-to-term correspondence, Nat/Word casts
and nonwrap, 1..64 completed words, live initialized aligned readable loads,
allocation extent/ownership/permissions, and actual UM16 successor semantics
(including br0 fallthrough). The proved mathematical rank does not alone
establish these. Count=0 is outside the compile caller contract; check_edges
itself does not guard its first load. No unreachable-edge exemption follows.

The problem retains the exact ordered prefix of bytes/problem.trc, inserts
`encoder-interface` for
`progress/provisional/self-host/encoder-01/work/INTERFACE.md`, and replaces
only the final goals reference. Other role paths are in the encoder/steps/
bytes READMEs. The derivation binds the actual problem bytes.

## Replay / rejection control

From the repository root, using a separately selected read-only checker:

```text
recovery-verify derivation proofs/compiler/edge-scan/problem.trc proofs/compiler/edge-scan/goals.trc proofs/compiler/edge-scan/derivation.trc
```

Require exit 0, `format trame.derivation-result/1`, `status checked`,
`released ~`.

For the negative control, copy the derivation to scratch outside this frozen
folder. In zero-based node **13** (`lin`, premises `[11 12]`), change ONLY
arguments `['1' '1' '0']` to `['1' '1' '1']`. Keep sequent, roots and problem
binding. Replay against the same problem/goals must reject with `proof.lin`:
the extra slack does not match the successor-rank bound. This step feeds
induction and every endpoint, not an unused node. Keep the original unchanged.

Files are UTF-8/no BOM, LF-only; compact records are canonical single-space
with no final newline.
