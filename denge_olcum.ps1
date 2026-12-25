# Denge olcumu: her bolum x kahraman x tohum icin botlu bir kosu yapar, ozet tablo cikarir.
# Pencere acilmaz, ses calmaz, kayit dosyasina dokunulmaz (bkz. src\bot.rs).
#
#   .\denge_olcum.ps1                              # 3 bolum x 4 kahraman x 3 tohum, tek oyuncu
#   .\denge_olcum.ps1 -Players 3 -Heroes 0 -Ad uc  # 3 kisilik takim
#
# Sonuclar: target\denge\<Ad>\ozet.csv (kosu basina bir satir) ve her kosunun logu.
param(
    [int[]]$Stages = @(0, 1, 2),
    [int[]]$Heroes = @(0, 1, 2, 3),
    [int]$Seeds = 3,
    [int]$Players = 1,
    [int]$Len = 630,
    [int]$Parallel = 6,
    [string]$Ad = "son",
    # Ornek: "might:5,armor:3" (bos = guclendirmesiz yeni oyuncu)
    [string]$Guclendirme = "",
    # Kosu yapmadan onceki sonuclarin ozetini yeniden cikarir
    [switch]$Oku
)

$ErrorActionPreference = "Stop"
$kok = $PSScriptRoot
Set-Location $kok
if ($Oku) {
    $cikti = Join-Path $kok "target\denge\$Ad"
} else {
    # Uyarilar yalniz derleme basarisizsa gosterilir
    $derleme = cmd /c "cargo build --quiet 2>&1"
    if ($LASTEXITCODE -ne 0) { $derleme; throw "Derleme basarisiz" }

    $cikti = Join-Path $kok "target\denge\$Ad"
    if (Test-Path $cikti) { Remove-Item -Recurse -Force $cikti }
    New-Item -ItemType Directory -Force $cikti | Out-Null
    # Kopyayla calistir: kosular surerken yeniden derlenebilsin
    $exe = Join-Path $cikti "denge.exe"
    Copy-Item (Join-Path $kok "target\debug\redmoon-vigil.exe") $exe

    $isler = New-Object System.Collections.Queue
    foreach ($s in $Stages) {
        foreach ($h in $Heroes) {
            foreach ($t in 1..$Seeds) { $isler.Enqueue(@{ Bolum = $s; Kahraman = $h; Tohum = $t }) }
        }
    }
    $toplam = $isler.Count
    $surenler = @()
    $env:VAMPIR_BALANCE = "1"
    $env:VAMPIR_SKILLS = $Guclendirme
    $env:VAMPIR_PLAYERS = "$Players"
    $env:VAMPIR_LEN = "$Len"
    $env:BEVY_ASSET_ROOT = $kok
    $env:NO_COLOR = "1"
    try {
        while ($isler.Count -gt 0 -or $surenler.Count -gt 0) {
            while ($isler.Count -gt 0 -and $surenler.Count -lt $Parallel) {
                $is = $isler.Dequeue()
                $ad = "b$($is.Bolum)_k$($is.Kahraman)_t$($is.Tohum)"
                $env:VAMPIR_TEST = Join-Path $cikti $ad
                $env:VAMPIR_STAGE = "$($is.Bolum)"
                $env:VAMPIR_HERO = "$($is.Kahraman)"
                $env:VAMPIR_SEED = "$($is.Tohum)"
                $p = Start-Process -FilePath $exe -WorkingDirectory $kok -NoNewWindow -PassThru `
                    -RedirectStandardOutput (Join-Path $cikti "$ad.log") -RedirectStandardError (Join-Path $cikti "$ad.err")
                $surenler += @{ Surec = $p; Ad = $ad; Basladi = Get-Date }
            }
            Start-Sleep -Milliseconds 500
            $kalan = @()
            foreach ($r in $surenler) {
                if ($r.Surec.HasExited) { continue }
                if (((Get-Date) - $r.Basladi).TotalSeconds -gt 900) {
                    Write-Warning "$($r.Ad) 15 dakikayi asti, durduruldu"
                    Stop-Process -Id $r.Surec.Id -Force
                    continue
                }
                $kalan += $r
            }
            $surenler = $kalan
        }
    } finally {
        foreach ($r in $surenler) { if (-not $r.Surec.HasExited) { Stop-Process -Id $r.Surec.Id -Force } }
        Remove-Item Env:VAMPIR_TEST, Env:VAMPIR_BALANCE, Env:VAMPIR_PLAYERS, Env:VAMPIR_LEN, Env:VAMPIR_STAGE,
            Env:VAMPIR_HERO, Env:VAMPIR_SEED, Env:VAMPIR_SKILLS, Env:BEVY_ASSET_ROOT, Env:NO_COLOR -ErrorAction SilentlyContinue
    }
}

# Oyun logu hata akisina yazar
$satirlar = foreach ($log in Get-ChildItem $cikti -Filter *.err | Sort-Object Name) {
    $m = [regex]::Match($log.BaseName, "b(\d)_k(\d)_t(\d+)")
    $metin = (Get-Content $log.FullName -Raw -Encoding UTF8) -replace "\x1b\[[0-9;]*m", ""
    $denge = [regex]::Match($metin, "DENGE sure=(\d+)(?: altin=(\d+))? \| (.*)")
    if (-not $denge.Success) { Write-Warning "$($log.Name): sonuc satiri yok"; continue }
    $p1 = [regex]::Match($denge.Groups[3].Value, "P1 sv(\d+) oldurme(\d+) hasar(\d+) alinan(\d+) temas(\d+) mermi(\d+) alan(\d+)")
    $sv10 = [regex]::Match($metin, "SEVIYE P1 10 (\d+)")
    $dusus = [regex]::Matches($metin, "DUSTU P\d t(\d+)")
    $sure = [int]$denge.Groups[1].Value
    [pscustomobject]@{
        bolum       = [int]$m.Groups[1].Value
        kahraman    = [int]$m.Groups[2].Value
        tohum       = [int]$m.Groups[3].Value
        sure        = $sure
        bitirdi     = [int]($sure -ge $Len - 1)
        ilk_dusus   = if ($dusus.Count) { [int]$dusus[0].Groups[1].Value } else { "" }
        sv10_sn     = if ($sv10.Success) { [int]$sv10.Groups[1].Value } else { "" }
        seviye      = [int]$p1.Groups[1].Value
        altin       = [int]$denge.Groups[2].Value
        oldurme     = [int]$p1.Groups[2].Value
        alinan      = [int]$p1.Groups[4].Value
        temas       = [int]$p1.Groups[5].Value
        mermi       = [int]$p1.Groups[6].Value
        alan        = [int]$p1.Groups[7].Value
    }
}
$satirlar | Export-Csv (Join-Path $cikti "ozet.csv") -NoTypeInformation -Encoding UTF8

function Get-Orta($d) {
    $s = @($d | Where-Object { "$_" -ne "" } | Sort-Object { [double]$_ })
    if ($s.Count -eq 0) { return "-" }
    return $s[[int][math]::Floor(($s.Count - 1) / 2)]
}

"{0} kosu sonuc verdi" -f @($satirlar).Count
$satirlar | Group-Object bolum, kahraman | ForEach-Object {
    $g = $_.Group
    [pscustomobject]@{
        bolum       = $g[0].bolum + 1
        kahraman    = @("Avci", "Buyucu", "Sovalye", "Rahip")[$g[0].kahraman]
        bitirdi     = "{0}/{1}" -f @($g | Where-Object bitirdi -eq 1).Count, $g.Count
        sure_orta   = Get-Orta $g.sure
        sure_en_az  = ($g.sure | Measure-Object -Minimum).Minimum
        sv10_orta   = Get-Orta $g.sv10_sn
        seviye_orta = Get-Orta $g.seviye
        alinan_orta = Get-Orta $g.alinan
        altin_orta  = Get-Orta $g.altin
    }
} | Format-Table -AutoSize | Out-String -Width 160
