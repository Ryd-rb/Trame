# Checked local development · Windows x64

This separate installation produces private development outputs. It
does not approve, sign or publish releases. Use the protected client
for release requests. Never substitute this command for a refused build.

Use an absolute path to the externally verified `trame-dev.exe` and the
installation SHA-256 from the independent installation report (PIN).
Do not take PIN from the kit. Use fresh, disjoint evidence and product
paths outside the source and kit. Keep all inputs immutable.

```text
trame-dev --verify-installation --installation-pin PIN
trame-dev --source SOURCE --target windows-x64 --product NEW --evidence CHECKS --installation-pin PIN
trame-dev --source SOURCE --target kernel/1 --product NEW --evidence CHECKS --installation-pin PIN
trame-dev --application DIRECTORY --output-file NEW.exe --evidence CHECKS --installation-pin PIN
```

For Windows products, SOURCE is a file or ordered source list. Use
`--effects POLICY` for required effect contracts. Surface applications
use a directory of modules; add `--device` for device applications.
Preserve the checks, original inputs, installation identity and receipts.
A nonzero exit is not a usable result. Only the named checked product
is a development output. Internal tools are not application entry points.
