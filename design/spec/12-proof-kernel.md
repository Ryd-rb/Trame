# 12. Proof kernel and replay contract

This chapter fixes the checker interface for the obligations in [chapter 04](04-proof-and-evidence.md). The release checker generates the statements. Independent workers may supply proofs. An untrusted search process can be replaced without changing what is accepted. A certificate proves exactly the generated statement, subject to the installed semantics and explicitly enumerated assumptions. Human intent, empirical performance and model validity have separate gates.

## 1. Bind the problem before accepting evidence

1. Authenticate and resolve the immutable input closure. Decode the actual subjects, contract, machine, environment, assumptions, allowed changes, stages and fault scenarios. Derive all execution, resource, alignment, coverage, refinement, progress and non-vacuity obligations before inspecting claimed hits. Use the independent checker implementation. A candidate cannot supply its own transition relation.
2. In [M1](07-protocol.md) use the finite rule in chapter 04. Replay every original input independently at each required stage. Recompute domain completion, paths, observations and time, including stage correspondences. Reject missing or duplicate inputs and missing executed outcomes. No symbolic certificate substitutes for this proof. A solver may propose test inputs. A solver verdict has no inference rule.
3. In a symbolic profile the checker produces an ordered list of pairs `[id,sequent]`. IDs are unique ASCII names matching `[a-z][a-z0-9._-]*`. Identify a goal by the profile, stage, site, scenario, claim kind and local ordinal in the installed generator's fixed order. Bind each to all subject, semantics, assumption and checker revisions that created it. Regenerate on every changed dependency. A cache entry needs identical validated dependencies and an identical sequent.
4. The symbolic attachment is a closed JSON object with fields `format` equal to `trame.derivation/1`, `problem` an Artifact reference, and `body` an object with exactly `nodes` and `roots`. The problem is an immutable ordered array of Artifact references to the frozen inputs above followed by a reference to the generated goal list. Its order is part of the installed profile. Exclude the derivation, verdict and any container that references them to avoid circular identities. Require the exact checker-resolved problem and independently regenerated goals. In a distributed run preserve the coordinator's exact problem bytes, decode them independently and compare every ordered field. Never choose a different encoding by reserializing an identity.
5. Apply [the transport rules](07-protocol.md), including exact integers and duplicate-key rejection. Use zero-based unsigned 32-bit indices. Each node is `[rule,premises,arguments,sequent]`. Every premise is a strictly earlier node index. Check every node, including unused ones. Roots are ordered `[id,nodeIndex]` pairs in exact goal order. Require one per generated goal, matching context and conclusion exactly. Reject unreferenced nodes outside their transitive closure. No extensions, omitted arguments, free names or implicit premises are permitted.

Keep the attachment outside the six M1 records. Use the surrounding profile's versioned Request for machine and deployment identities. A profile without approved machine semantics, objective binding or a complete obligation generator cannot produce a positive release decision.

## 2. Typed expressions

A sequent is `[D,H,B]`. D lists variable sorts from oldest to newest. H lists Boolean assumptions in introduction order. B is a Boolean formula. Semantically, for every valuation of D satisfying every entry of H, B must hold. The root context is fixed by the checker. A local context is valid only where a rule discharges it.

| Sort or term | Meaning and checks |
|---|---|
| `"Bool"`, `"Nat"`, `"Int"` | Truth values, natural numbers including zero, mathematical integers |
| `["Word",w]` | Bit vector of width w in 8, 16, 32, 64 or 128. Signed interpretation is explicit. |
| `["Tuple",S,...]`, `["Map",K,V]` | Nonempty ordered product, total function from K to V |
| `true`, `false`, `["v",i]` | Boolean constants and variable at depth i. Zero refers to the newest variable. |
| `["z",s]`, `["n",s]`, `["word",w,s]` | Exact signed decimal string for Int, unsigned decimal string for Nat or a word in range. Forbid leading zeros except zero, negative zero, whitespace, exponents and plus signs. |
| `["succ",n]`, `["toZ",n]` | Natural successor and exact natural to integer conversion |
| `["add",x,y]`, `["sub",x,y]`, `["mul",x,y]`, `["lt",x,y]`, `["le",x,y]` | Two Int inputs. First three return Int, last two return Bool. |
| `["uint",x]`, `["sint",x]`, `["wrap",w,z]` | Unsigned or two's-complement interpretation as Int. Wrap returns the word with residue z modulo 2^w. |
| `["eq",x,y]`, `["ite",p,x,y]` | Equality on the same sort, or Boolean selection between equal sorts |
| `["and",p,q]`, `["or",p,q]`, `["imp",p,q]` | Binary Boolean connectives. Express negation as implication to false. |
| `["all",S,p]`, `["some",S,p]` | Quantification over S. Check p as Bool under D extended by S. |
| `["tuple",x,...]`, `["get",x,i]` | Product introduction and zero-based projection with static index |
| `["read",m,k]`, `["put",m,k,v]` | Typed map lookup and functional update, with exact key and value sorts |

Lower other machine operations to these terms in the installed semantics. For example, split a word into bounded bits with an equality to their weighted sum. Prove existence and uniqueness of witnesses, including for quotient and remainder. A valid shift needs an explicit count bound. A machine read requires a separate validity judgment. Every partial operation generates a definedness obligation before its result can justify an observation. Model an invalid operation as a violation and preserve its reachability. Never filter invalid states away by inserting the operation's own safety condition into its transition guard.

Expand acyclic named definitions before kernel entry. Encode recursion through an indexed transition relation and prove its invariant and progress. Reject recursive textual expansion. Use structural comparison of decoded terms after expansion. Arithmetic equivalences require proof. For a binder at depth d, lifting increments free indices at or above d and increases d inside each nested binder. Opening a body at depth d with t replaces index d by t lifted d times, decrements higher indices, and keeps smaller indices. Instantiating a binder discharges it. In a successor context the replacement may refer to a freshly introduced variable.

## 3. Inference table

Each row specifies exact premise order. Arguments are empty unless given in parentheses. Square brackets here denote JSON data, not optional arguments. Reconstruct the stated shapes from premises and supplied parameters, checking any claimed template such as an implication or universal conclusion by decomposition. Type-check every sequent before inference. Except where explicitly extended, D and H must agree in order and contents across premises and conclusion. A fresh variable extends D at the end and lifts every old hypothesis. A local hypothesis appends to H. Keep each proof node scoped to its exact sequent.

| Rule | Required premises and reconstructed conclusion |
|---|---|
| `hyp(i)` | No premises. Conclude H[i] in the stated context. |
| `weak` | From a proof in H, append one well-typed hypothesis and preserve the conclusion. |
| `lift` | From a proof in D extend D by one sort, lifting H and the conclusion. |
| `impI`, `impE` | From Q under added P derive P implies Q. From P implies Q and P, derive Q. |
| `andI`, `andL`, `andR` | Pair proofs of P and Q, or select the indicated component of a conjunction. |
| `orL`, `orR`, `orE` | Prove the indicated arm of the claimed disjunction. For elimination require the disjunction and two proofs of the same B under the corresponding added assumptions. |
| `absurd` | From false derive any well-typed B. |
| `allI`, `allE(t)` | Generalize a premise under one fresh variable with only lifted assumptions. Instantiate a universal premise by opening its body with a matching typed t. |
| `someI(t)`, `someE` | Require the body opened at t. For elimination require the existential and a proof of lifted B under a fresh variable and the added body. Neither the outer B nor outer H may mention that variable. |
| `refl`, `subst(F)` | Reflexive equality has no premises. From x = y and F opened at x derive F opened at y. Check F under D extended by the common sort. |
| `proj`, `branch` | With no premises prove projection from a tuple equals its component. For selection, a proof of p or p implies false gives the equality of ite(p,x,y) to x or y respectively. |
| `lookup` | For read(put(m,k,v),j), a proof k = j yields equality to v. A proof (k = j) implies false yields equality to read(m,j). |
| `eval` | No premises. Evaluate a closed quantifier-free formula over scalar and tuple literals exactly. Require true. Reject any unsupported equality or operation. |
| `lin(c0,...,cn-1,s)` | Require n premises of integer order and n nonnegative decimal coefficients plus nonnegative constant slack s. Apply the exact rule below. |
| `ind` | Two premises for a universal Nat conclusion. Check base and successor as specified below. |
| `enum` | For a universal Word(w) conclusion, require exactly 2^w premises, the body opened at each literal in ascending unsigned order. No sampling. |

**Linear certificates.** Convert x ≤ y to the nonnegative form y − x and x < y to y − x − 1. Expand add, sub, multiplication by a literal and toZ(succ(n)) as toZ(n) + 1. Convert natural literals exactly. Treat any residual integer expression as an opaque atom keyed by its full typed tree and context. Combine identical atoms. Compute the weighted sum of premise forms plus slack using unbounded integers. The result must coincide coefficient by coefficient, including the constant, with the claimed form. To conclude false, require every variable coefficient zero and a strictly negative constant. A fractional rounding step, negative weight or unchecked solver status cannot justify this rule.

**Natural induction.** Given a claimed universal predicate P in D extended by Nat, require a proof of P(0) under D,H. Extend D by a fresh Nat variable k. Under lifted H followed by P(k), demand a proof of P(succ(k)). To form that goal, first lift free variables of the original universal formula to the extended context, then open its binder with succ(k). Discharge only the last assumption and the fresh variable. No simultaneous fixed point or recursive proof reference is allowed. For example, toZ(k) ≥ 0 implies toZ(succ(k)) ≥ 0 by coefficient 1 and slack 1.

## 4. Generate the missing premises

**State transitions.** Derive initial states Init and every admitted choice relation T from the decoded machine, environment and contract. For each reachability invariant I require Init implies I, then I and T imply I at the successor for every instruction, scheduler choice, device, timing and fault alternative. Prove I implies each required safety fact and each return contract. The natural induction rule establishes coverage of finite prefixes. Generate separate goals for total admitted mode coverage, valid enabled choices and no deadlock at any reachable nonterminal state. Check path partitions cover their parent and every leaf has a valid proof or complete replay. Retain the [concrete branch ledgers](05-coverage.md).

**Memory.** Translate the [UM-S ledger](03-systems.md) to indexed state facts. For every live ordinary byte check that all holdings including in-flight shares and devices are nonnegative and sum to one. Encode a dyadic as numerator m and exponent e with value m/2^e. For a finite certificate compare by exact scaling to a common exponent. In symbolic proofs choose a fixed sufficient exponent or prove the arithmetic translation separately. A failed bound leaves the goal open. Sum over the complete finite set of active holders or prove the finite-support representation. For an ordered transfer of q from A to B prove 0 < q ≤ holding(A), subtract q from A, add q to B, preserve other cells and establish the actual happens-before and visibility edges. Distinguish publication into transit from later acquisition. Logical weakening or use of an old fact never changes a successor ledger.

Require current identity, liveness, aligned nonwrapping ranges and initialized valid bytes on load. Reads need positive shares, writes full shares. Check conflicting events are ordered. Check disposal rights, complete recovery of grants and quiescence before reclamation. The separation micro-proof discharges only the impossibility of i < k and k ≤ i. [Borrow analysis](../memory-proposal.md) is one producer of such evidence.

**Refinement.** For each related initial state, check matching logical steps, authorized private state, trace projection, time, termination and error exits. Prove both coverage of required source choices and absence of additional observable behavior. For internal steps require a finite bound or decreasing well-founded rank to rule out divergence. Check transitions and branch witnesses separately on every actual stage.

## 5. Infinite behavior

Check the product of the actual transition system, approved fairness conditions and a checked violation monitor. For response, track one arbitrarily chosen accepted request until its matching acknowledgment or an explicitly allowed cancellation. The monitor may nondeterministically choose any occurrence. While tracking, later arrivals cannot reset the selection. A terminal state with a still-required response violates the finite exit condition. Test safety and deadlock before any fairness filtering.

For finite systems compute reachable states and strongly connected components from the independent successor relation. For recurring edge sets, a component qualifies when it contains a directed cycle and an internal edge from every required set. Include state acceptance by requiring a visit to an accepting state in that component. A strongly connected component can concatenate the required internal visits in a repeatable closed walk. Return a replayable prefix and such a walk on a violation. Do not equate infinitely many distinct completed requests with starvation of one request.

Separately, on the environment product without the violation requirement, prove an admissible fair continuation from every reachable state required to run indefinitely. In a finite system each such state must reach a qualifying fair component. A fair cycle reachable only from the initial state cannot cover an abandoned branch. For symbolic systems require a checked continuation construction, e.g. a permitted successor selector with a decreasing natural distance to each next fairness visit in cyclic order. Check realizability against the declared environmental choices. A scheduler assumption cannot guarantee a program action that the program never enables.

For an infinite product, combine the fairness and violation recurrence sets with a cyclic index and a pulse only on completing a round. Check every product successor, including nondeterministic monitor choices. Establish an inductive product invariant and a nonempty fixed-length lexicographic natural tuple. Require nonincrease on every transition and strict decrease on leaving a pulsed state. Infinite accepting runs would force an impossible infinite descent. This is a sufficient certificate. Failure to synthesize it leaves progress unresolved. Unsupported fairness or temporal operators require a verified translation or a new profile.

## 6. Negative controls and limitations

Run `node tools/test-proof.mjs` from the design directory. The [fixture](../fixtures/proof.json) supplies fixed test goals, a derivation body, mutations and tiny already constructed finite products. The [test oracle](../tools/test-proof.mjs) implements only hyp, closed arithmetic eval, a restricted lin and a single-binder ind. It checks all goal bindings, negative variants and fair-cycle examples. It has no production parser, problem authority, general solver, transition generator or release privilege. Use separate production implementations. Check the full rule table, nested capture, stale bindings and device cases independently.

Distinguish a checked program counterexample, malformed evidence, unavailable semantics, budget exhaustion and internal checker disagreement in diagnostics. An unknown rule is unsupported and cannot close a root. A malformed use of a known rule rejects that evidence. Never promote a rejected certificate to a proof of impossibility. Each missing or unsatisfied obligation blocks publication.
