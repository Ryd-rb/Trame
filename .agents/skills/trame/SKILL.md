---
name: trame
description: Write, debug, test or verify Trame language programs (.trame, TrameVM, trame-ai test). Use the repository SDK, not the unrelated Python package.
---

Open [the SDK router](../../../sdk/SKILL.md) relative to this file.
This shortcut is for the checkout. To install elsewhere, use the
[portable skill](../../../sdk/README.md#install-the-skill), not this file alone.
Read only the cards matching the task. For a first scalar program use
`sdk/cards/cpu.md`; for source tests use `sdk/cards/testing.md`.

With the reviewed Windows SDK CLI, run `trame-ai test sdk/examples --coverage`
from the checkout root to see a complete example. Use the actual project
directory for its own tests. If not on PATH, check for a reviewed local
build at `private/Trame-AI-1.2/trame-ai.exe` or see `sdk/README.md`.
Don't install tools or change PATH automatically.
Keep tests out of production inputs. Report actual checks and blockers;
source tests do not verify a compiled product or authorize publication.
