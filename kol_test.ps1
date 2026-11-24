# Kol teşhisi: XInput yuvalarını ve Windows.Gaming.Input'u yoklar (oyundan bağımsız).
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class XIT {
  [StructLayout(LayoutKind.Sequential)] public struct State { public uint packet; public ushort buttons; public byte lt, rt; public short lx, ly, rx, ry; }
  [DllImport("xinput1_4.dll")] public static extern uint XInputGetState(uint i, out State s);
}
"@
foreach ($i in 0..3) {
  $s = New-Object XIT+State
  $r = [XIT]::XInputGetState($i, [ref]$s)
  "XInput yuva $i : " + $(if ($r -eq 0) { "BAGLI" } else { "yok ($r)" })
}
"15 saniye boyunca koldaki tuslara bas..."
$end = (Get-Date).AddSeconds(15); $seen = @{}
while ((Get-Date) -lt $end) {
  foreach ($i in 0..3) {
    $s = New-Object XIT+State
    if ([XIT]::XInputGetState($i, [ref]$s) -eq 0 -and $s.buttons -ne 0 -and -not $seen["$i-$($s.buttons)"]) {
      $seen["$i-$($s.buttons)"] = 1; "  yuva $i tus: $($s.buttons)"
    }
  }
  Start-Sleep -Milliseconds 30
}
"bitti"
