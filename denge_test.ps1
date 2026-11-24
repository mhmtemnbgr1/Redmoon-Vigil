# Denge testi: botlarla birkaç oyun oynatır, her birinin özet satırını yazar.
# Kullanım: powershell -File .\denge_test.ps1 [etiket]
param([string]$Tag = "denge", [string]$Exe = ".\target\debug\redmoon-vigil.exe")
$S = Join-Path $env:TEMP "redmoon_test"
New-Item -ItemType Directory -Force $S | Out-Null
$runs = @(
    @{ p = "1"; s = "0"; h = "0" },
    @{ p = "3"; s = "0"; h = "1" },
    @{ p = "1"; s = "2"; h = "3" },
    @{ p = "3"; s = "2"; h = "1" }
)
foreach ($r in $runs) {
    $d = Join-Path $S "$Tag-p$($r.p)-s$($r.s)"
    $env:VAMPIR_TEST = $d
    $env:VAMPIR_PLAYERS = $r.p
    $env:VAMPIR_STAGE = $r.s
    $env:VAMPIR_HERO = $r.h
    $env:VAMPIR_SPEED = "4"
    $env:VAMPIR_LEN = "300"
    $env:VAMPIR_LANG = "tr"
    $line = & $Exe 2>&1 | Select-String -Pattern "DENGE sure|panicked" | Select-Object -First 1
    "oyuncu=$($r.p) bolum=$($r.s) :: " + ($line -replace '.*DENGE ', '')
}
