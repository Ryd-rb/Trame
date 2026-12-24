# Public authoring inputs and metamorphic cases. The native producer has
# to reparse everything it emits. The separate reader also compares values.
function Test-SourceText([string] $Label,[string] $File,[bool] $Valid) {
    $candidate = if ($Valid) { @(0) } else { @(4) }
    $independent = if ($Valid) { @(0) } else { @(2) }
    Invoke-Group "$Label-native" { Start-Stage "$Label-native" 'C2/program.exe' @('syntax',$File) $candidate }
    Invoke-Group "$Label-independent" { Start-Stage "$Label-independent" $checker @('syntax',$File) $independent }
}
function Test-Migrator {
    $values = [ordered]@{
        nested = "!k1 (name mix entry run const (x [hex '80000000']) decls [[fn mix [a i32 b buf c bool] i32 [[if c [[put b 0 a]] [[put b 0 2]]] [ret a]]] [fn run [] void [[mix 1 2 +] [ret]]]])"
        forward = '!k1 (decls [[fn a [] i32 [[ret [b 1]]]] [fn b [x i32] i32 [[ret x]]]] entry a name x const ())'
        arithmetic = "!k1 (decls [[fn run [s view i i32] i32 [[ret [muldiv [addw [get s i] 1] [asr [shl 2 3] 1] 2]]]]] text 's.i' name zero)"
        shader = "!g1 (decls [[fn zero [] f4 [[ret [f4 f0 f1 f.5 f-0.25]]]] [fn one [] f4 [[ret [zero]]]]] literals [zero one f0 f1 f.5 f0.5 f-1.25] swizzle x.y)"
        vector = '!g1 (expr [mix [f3 f0 f1 f.5] [f3 f1 f0 f.25] f.5])'
        calls = '!k1 (name sample entry run const () decls [[fn run [x i32] i32 [[ret [add [foreign x] [add [foreign x] [foreign x]]]]]]])'
        widths = '!k1 (decls [[fn run [x i32] i32 [[let first [foreign x]] [let other [foreign x 1]] [ret [foreign x]]]]])'
        data = '!k1 (data [[foreign 1] [foreign 1 2]])'
        rows = '!k1 (decls [[fn run [] void [[foreign 1] [foreign 1] [foreign 1] [ret]]]])'
        negative = '!k1 (data [[ret 1 2] [if + [] [] []]])'
        bits = '!k1 (name flags entry run const (bits 3 mask [bits 0 2 7]) decls [[fn run [] i32 [[ret [add [bits 0 2] [bits bits 7]]]]]])'
        escaped = "!b1 (z ~ a '\u{1f642}\n\t\\\'' 'é' [0 18446744073709551615 - + '\u{0}'])"
        ordered = '!a1 (' + ((35..1 | ForEach-Object { "entry$_ $_" }) -join ' ') + ')'
        scalar = "!b1 'two words'"
        flat = '!a1 [0 ~ - + () []]'
    }
    foreach ($profile in 'k','g','a','b') {
        $values["fields-$profile"] = "!$($profile)1 (name 'ret' data [[f4 f0 f1] [f4 [f2 f1] f0 f1]] nested (empty [] names [mix fn return vec4 f4]) bool + text 'literal [brackets]')"
    }
    $spellings = @{nested='fn mix i a b:m c:b :';calls="!k2 uses foreign:1`n";vector='mix v3 zero one .5 v3 one zero .25 .5';
        bits="add :3 bits 0 2 bits 'bits' 7"}
    foreach ($name in $values.Keys) {
        $id = "migration-$name"
        Invoke-Group $id {
            $old = "inputs/$id.trame"
            $new = "logs/$id.out"
            Write-Record "$scope/$old" $values[$name]
            $binding = Get-Pin "$scope/$old"
            Start-Stage $id 'C2/program.exe' @('migrate',$old)
            Start-Stage "$id-compare" $checker @('migration',$old,$new)
            Test-SourceText $id $new $true
            $text = [IO.File]::ReadAllText("$scope/$new",$utf8)
            if (!$text.EndsWith("`n") -or $text.Contains("`r")) { throw "Noncanonical line ending $id" }
            if ($spellings.ContainsKey($name) -and !$text.Contains($spellings[$name])) { throw "Lost source form $id" }
            if ($name -eq 'bits' -and !$text.Contains('mask bits 0 2 7')) { throw 'Counted tail' }
            if ($name -in 'data','rows','widths' -and $text.Contains('uses')) { throw 'Inferred width from data' }
            Start-Stage "$id-repeat" 'C3/program.exe' @('migrate',$old)
            if ((Get-Pin "$scope/logs/$id-repeat.out") -cne (Get-Pin "$scope/$new") -or
                (Get-Pin "$scope/$old") -cne $binding) { throw "Migration inputs or results changed $id" }
        }
    }
    Invoke-Group 'migration-change' {
        New-Mutation 'logs/migration-nested.out' 'inputs/migration-changed.trame' '80000000' '80000001'
        Start-Stage 'migration-change' $checker @('migration','inputs/migration-nested.trame','inputs/migration-changed.trame') @(2)
    }
    $i=0
    foreach ($bad in @('!k2 (name old)','!d1 ()','!c1 ()','!w1 ()','!s1 ()','!1 ()',
        "!k1 (x 1 '\u{78}' 2)",'!a1 (no)','!b1 [1+2]','!g1 [0] extra','!k1 (decls [[fn run [x m] m [[ret x]]]])',
        ('!k1 ' + '['*129 + '0' + ']'*129))) {
        Invoke-Group "migration-deny-$i" {
            $file = "inputs/legacy-$i.trame"
            Write-Record "$scope/$file" $bad
            Start-Stage "migration-deny-$i" 'C2/program.exe' @('migrate',$file) @(4)
        }
        ++$i
    }
    Invoke-Group 'migration-arity' { Start-Stage 'migration-arity' 'C2/program.exe' @('migrate','old','new') @(2) }
}
function Test-AuthoredSource {
    Test-Migrator
    $rows = (0..31 | ForEach-Object { "let v$_ $_" }) -join '; '
    $pass = @("!a2 (labels ::`n  return TITLE 16 bold`n)",
        "!k2 uses yes:2`n(name sample entry run const () decls :`n  fn run b yes ::`n    return yes 'yes' 1`n)",
        "!k2 (name packed entry run const () decls :`n  fn run i ::`n    $rows; otherwise + ::`n      set v0 3`n    ::`n      set v1 4`n    return add v0 v1`n)",
        '!g2 (x v3 zero one .75)','!c2 (x atomAdd out 0 1)','!d2 (x present)','!b2 (x neg 1)')
    $deny = @('!k1 (name old)','!k2 (x [])','!k2 (x :01 a)','!k2 (x :2 a)','!k2 (x 1 x 2)','!k2 (x 1) extra',
        '!k2 (x : a)',"!k2 (x :`na)","!k2 (x :`n  a b`n)","!k2 (x :`n  a`n   b`n)","!k2 (x`t1)","!k2 (x 'unterminated)",
        '!k2 (x :99999999999999999999999)','!k2 (x :+1 a)',"!k2 (x :1 a)`f","!k2 (x :`n  return add 1`n  2`n)",
        "!k2 (x 'bad\q')","!k2 (decls :`n  fn f i a: :0`n)",'!s2 :0',('!k2 ' + ':1 '*130 + '0'),
        '!k2 uses f:1 (name unused)','!k2 uses ret:0 (decls :1 fn run v :1 ret)',
        '!k2 uses muldiv:3 (decls :1 fn run i :1 return */ 1 1 1)','!k2 uses bits:2 (decls :1 fn run i :1 return :3 bits 0 1)',
        '!k2 uses f:01 (name bad)','!k2 uses f:1 f:1 (name duplicate)','!k2 uses f:1 (decls :1 fn f i x :0)',
        '!k2 uses f:2 (decls :1 fn run i :1 return f 1)','!g2 (x v3 zero one)',
        '!k2 (x bits)','!k2 (x add bits 0 1)','!k2 (x :3 bits 0)')
    foreach ($row in 'return','ret 1','otherwise + :0','if + :0 :0') {
        $deny += "!k2 (decls :`n  fn run v ::`n    $row`n)"
    }
    $i=0
    foreach ($text in $pass + $deny) {
        $file = "inputs/syntax-$i.trame"
        Write-Record "$scope/$file" $text
        Test-SourceText "syntax-$i" $file ($i -lt $pass.Count)
        ++$i
    }
    Write-Fresh "$scope/inputs/bad-utf8.trame" ([byte[]]@(33,107,50,32,39,255,39))
    Test-SourceText 'syntax-bad-utf8' 'inputs/bad-utf8.trame' $false
}
