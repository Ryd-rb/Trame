$ErrorActionPreference='Stop'
$probeLibs=@('trame_adversary','trame_checker_core','trame_checker_data')
$probeArgs=@('--edition=2024','--test','review-probes.rs','-L','dependency=build/debug/deps','-o','build/review-probes.exe')
foreach($probeName in $probeLibs){
 $probeMatches=@(Get-ChildItem -LiteralPath 'build/debug/deps' -Filter "${probeName}-*.rlib")
 if($probeMatches.Count -eq 0){$probeMatches=@(Get-ChildItem -LiteralPath 'build/debug/deps' -Filter "lib${probeName}-*.rlib")}
 if($probeMatches.Count -ne 1){throw "Expected one $probeName rlib, got $($probeMatches.Count)"}
 $probeArgs+=@('--extern',"$probeName=$($probeMatches[0].FullName)")
}
& rustc @probeArgs
if($LASTEXITCODE -ne 0){throw 'Probe compilation failed'}
& ./build/review-probes.exe --nocapture
if($LASTEXITCODE -ne 0){throw 'Probes failed'}
