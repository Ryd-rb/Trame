# Trame examples

[Trame](https://github.com/Ryd-rb/Trame) is a low-level language for AI-written software. These examples pair source code with results you can check yourself. No compiler is needed for the first exercise.

Start with [split.trame](split.trame). Its [objective](split.objective.trc) asks for two shares that add up to 2,048. Its [contract](split.contract.trc) gives the exact answer for every 16-bit input, forbids external effects and sets a budget of 16 logical ticks.

## Try every input

With Node.js 24, run this in the unpacked example folder. **In a source checkout**, run it at the repository root and change `'binary.wasm'` to `'progress/provisional/wasm/module-03/work/results/binary.wasm'`.

```sh
node --input-type=module -e "
import { readFileSync } from 'node:fs';
import { deepStrictEqual } from 'node:assert';
const { instance } = await WebAssembly.instantiate(readFileSync('binary.wasm'));
const { run } = instance.exports;
for (let k = 0; k < 65536; k++) {
  const expected = k <= 2048 ? [0, k, 2048 - k, 6] : [1, 0, 0, 5];
  deepStrictEqual(run(k), expected, 'Unexpected result at input ' + k);
}
console.log('65,536 inputs passed');
"
```

The module returns three values and a tick count. Add `console.log(run(2048), run(2049));` after the loop to see the branch change. The second input skips the subtraction and returns an error in five ticks instead of six.

This tests a prebuilt WebAssembly example. Editing the source will not change the module. The accompanying `split-replay.trc` records a separate five-stage check of the original program. Neither check authorizes a release.

## Build a native program

`calendar.trame` counts leap years from 2000 up to, but not including, 2400. In the full repository it lives in `progress/provisional/self-host/compiler-01/work/cases/native/`.

For this step you need Windows x64 and a separately verified **Trame development kit**. Copy `calendar.trame` into a fresh private working directory outside the installation. Open PowerShell there. Set `$dev` to the absolute path of `trame-dev.exe` and `$pin` to the installation SHA-256 from the independent installation report, not from the kit itself.

```powershell
& $dev --verify-installation --installation-pin $pin
if ($LASTEXITCODE -ne 0) { throw 'Installation check failed' }

& $dev --source calendar.trame --target windows-x64 --product calendar-out --evidence calendar-checks --installation-pin $pin
if ($LASTEXITCODE -ne 0) { throw 'Development build failed' }

& .\calendar-out\program.exe
$LASTEXITCODE
```

The program returns **97** as its exit code. Of 100 multiples of four, the century years 2100, 2200 and 2300 are not leap years. Keep the product and evidence together for review. Use fresh output paths for another build.

## Read the other examples

| Source | Question to trace |
| --- | --- |
| [rgb565.trame](rgb565.trame) | How does `F800` expand into red, green and blue values of 255, 0 and 0? |
| [put.trame](put.trame) | Why can the program store a byte at offset 2,047 but not 2,048? |
| [palette.trame](palette.trame) | What happens when a second copy request arrives before the first one finishes? |
