# Build | checked local development, Windows x64

Prerequisite: a separately verified **development** installation and its
external installation SHA-256. A Git checkout or the SDK alone is not a
compiler. Do not derive the pin from the installation. Do not use the
protected UM16 release client, reconstruction tools or old Cargo recipes.

For a reviewed standalone source (card cpu or systems), work in a fresh
private directory outside the installation. Save as `main.trame`, UTF-8
without BOM. Set `$dev` to the approved absolute path of `trame-dev.exe`
and `$pin` to the independent report's installation pin. PowerShell:

```powershell
& $dev --verify-installation --installation-pin $pin
if ($LASTEXITCODE -ne 0) { throw 'Bad installation' }
& $dev --source main.trame --target windows-x64 --product out --evidence checks --installation-pin $pin
if ($LASTEXITCODE -ne 0) { throw 'Build failed; inspect checks' }
```

Only run a successful, authorized, reviewed product. Do not run unknown
code merely to see what it does. For the SDK sum example:

```powershell
& .\out\program.exe
if ($LASTEXITCODE -ne 55) { throw 'Wrong sum' }
```

A successful build exits 0; the **program** returns the computed value as
a process exit code. Use your own expected answer. Keep exact inputs and
evidence. Each retry needs new product and evidence paths.

- Replace main.trame with the ordered source list for linked code (card
  library). Include `--effects POLICY` for required effect contracts.
- Use `--target kernel/1` for a kernel, not a standalone Windows program.
- Applications instead use `--application DIRECTORY --output-file NEW.exe
  --evidence NEWCHECKS --installation-pin PIN`; add `--device` for device
  applications. Check capabilities and authorization separately.
- A failed check is a stop, never permission to bypass verification.
  Local products have no release authority. See
  `bootstrap/verify/DEVELOPMENT-KIT.md`.
