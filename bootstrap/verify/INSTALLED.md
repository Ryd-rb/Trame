# Trame development tools for Windows x64

Keep this directory private and immutable. Retain the SHA-256 of
`install.trc` from the independent installation report outside it.
Trust the installer, Windows and the verification tools separately.

* `bin/tramec-native.exe` builds deterministic local products.
  `bin/player.trame` and `bin/emit.trame` belong beside it.
* `bin/tramec.exe` is the separate protected client. It has no service
  configured in this installation and must refuse protected requests.
* `verify/recovery-verify.exe` independently reads original source and
  checked products. The launcher restricts each process and records
  loaded modules. Compiler success alone does not establish correctness.
* `stdlib` contains the Trame library sources. Device imports require
  explicit grants and a suitable external model.

The compiler accepts a single source or an ordered, pinned module file.
Use the following commands in the directory containing the source.
Choose fresh output paths. Keep the original inputs for the independent
check. Run a product only after that check.

```powershell
$kit = 'C:\private\Trame'
$c = "$kit\bin\tramec-native.exe"
& $c build compiler.trc --target windows-x64 --out next
& "$kit\verify\recovery-verify.exe" generations compiler.trc prior next
& $c check next
& $c replay next --out replay
```

Here `prior` is an independently admitted compiler package from the
same source. The toolchain installation contains no compiler sources
apart from required runtime and library files. Use the original frozen
source revision for a self-build.

Use `syntax PATH` for a revision 2 grammar check. Convert older CPU,
shader, application or build source only by explicit request. Use a new
destination. PowerShell 7.4 and later preserve native stdout bytes.

```powershell
& $c migrate old.trame > new.trame
if ($LASTEXITCODE) { throw 'Conversion failed' }
& "$kit\verify\recovery-verify.exe" migration old.trame new.trame
if ($LASTEXITCODE) { throw 'Incorrect conversion' }
```

For a verified CPU or GPU application, use PowerShell 7.2 or newer.
Independently verify the script and installation pin before use.
The external Vulkan SDK validator checks the emitted SPIR-V.
The player requires Windows, the corresponding fonts and Vulkan 1.3
with dynamic rendering. New output and evidence paths must be outside
the application and installation.

```powershell
& "$kit\Export-Trame.ps1" -Application .\clock -OutputFile .\Clock.exe -Evidence .\clock-checks -InstallationPin $pin
& "$kit\Export-Trame.ps1" -Application .\scan -Device -OutputFile .\Scan.exe -Evidence .\scan-checks -InstallationPin $pin
```

Use `-Unit NAME` for a device root other than main.trame. To collect CPU
branch counts, add `-Tune 812,0,60,-124,1,245` to a surface export. Each
triple is a signed seed, signed case and positive step count. The tuned
application must reproduce each sum and pass the ordinary replays.
All builds use baseline x64 instructions, including `-Portable`.

The application executable is standalone. Keep its verification evidence
separate. Local development checks grant no protected or release authority.
Never run a monitored code.bin file as an operating-system executable.
