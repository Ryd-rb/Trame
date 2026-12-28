# Trame · protected UM16 command

The kit contains `tramec.exe`, the inventory `install.trc`, this `README.md`,
the sources under `stdlib` and `verify/recovery-verify.exe`. Verify the kit
against the independently supplied installation identity before use.

`tramec.exe` is the protected client selected by `client.trc`, not a
local compiler, queue or export tool. Its application interface is:

```text
tramec.exe build OBJECTIVE [--source FILE] --profile UM16 --out DEST
```

Only UM16 is supported by this interface. The operational host must own the
plan, current requirements and approvals, and authenticate the request and
its original inputs. Source supplied with `--source` is a candidate, not
an approval. The host checks all 65,536 inputs and branch outcomes, replays
the final bytes and requires current independent approvals for that exact
result. Ambiguity requires a human answer; unresolved or contradictory
requirements must not be weakened to produce an artifact.

**No service is configured in this kit.** The command exits with status
**5**. Only the operator can provision a new client bound to an
authenticated host. There is no runtime service selector.
Do not treat that refusal as a successful build or use another executable
as a fallback. This kit offers no local queue, producer or export path.

`verify/recovery-verify.exe` is a read-only checker, not a producer or an
approval service. The included library sources confer no authority.
Private reconstruction tools are not included here and are not supported
for application work.
