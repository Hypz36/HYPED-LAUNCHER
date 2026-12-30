# Windows PowerShell 5.1. start-time.ps1 <old exe> <new exe>: how long each takes to show something and its first page.
param([string]$Old, [string]$New)
$ErrorActionPreference = 'Stop'
Add-Type -ReferencedAssemblies System.Drawing, System.Windows.Forms -TypeDefinition @'
using System; using System.Drawing; using System.Drawing.Imaging; using System.Runtime.InteropServices;
public static class Eye {
  static bool Near(byte[] b, int i, int r, int g, int l, int t) { return Math.Abs(b[i + 2] - r) + Math.Abs(b[i + 1] - g) + Math.Abs(b[i] - l) < t; }
  // The parts of the screen in per mille: the red, the dark metal, and the red in the middle, where the old logo is.
  public static int[] Look(string keep) {
    var s = System.Windows.Forms.Screen.PrimaryScreen.Bounds;
    using (var p = new Bitmap(s.Width, s.Height, PixelFormat.Format32bppRgb)) {
      using (var g = Graphics.FromImage(p)) g.CopyFromScreen(0, 0, 0, 0, s.Size);
      if (!String.IsNullOrEmpty(keep)) p.Save(keep);
      var d = p.LockBits(new Rectangle(0, 0, s.Width, s.Height), ImageLockMode.ReadOnly, PixelFormat.Format32bppRgb);
      var b = new byte[d.Stride * s.Height]; Marshal.Copy(d.Scan0, b, 0, b.Length); p.UnlockBits(d);
      int red = 0, iron = 0, mid = 0, all = 0, white = 0;
      for (int y = 0; y < s.Height; y += 4) for (int x = 0; x < s.Width; x += 4) {
        int i = y * d.Stride + x * 4; all++;
        bool hot = Near(b, i, 242, 69, 45, 40);
        if (hot) { red++; if (Math.Abs(x - s.Width / 2) < 60 && Math.Abs(y - s.Height / 2) < 40) mid++; }
        if (Near(b, i, 44, 23, 21, 12)) iron++;
        if (Near(b, i, 255, 255, 255, 12)) white++;
      }
      return new[] { red * 1000 / all, iron * 1000 / all, mid, white * 1000 / all };
    }
  }
}
'@
New-Item -ItemType Directory -Force proof | Out-Null
$data = Join-Path $env:LOCALAPPDATA 'com.hypz36.hyped.launcher'
function Gone { Get-Process HYPED-Launcher, old, new, msedgewebview2 -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep 2 }
function Start-One([string]$name, [string]$exe, [string]$kind, [int]$n) {
  Gone
  if ($kind -eq 'cold') { Get-ChildItem $env:LOCALAPPDATA -Recurse -Directory -Filter EBWebView -ErrorAction SilentlyContinue | Where-Object FullName -Match 'hyped|suspect' | ForEach-Object { Remove-Item -Recurse -Force $_.FullName -ErrorAction SilentlyContinue } }
  Start-Sleep 2
  $clock = [Diagnostics.Stopwatch]::StartNew()
  $program = Start-Process $exe -PassThru
  $some = $null; $page = $null; $seen = ''
  while ($null -eq $page -and $clock.ElapsedMilliseconds -lt 120000) {
    $look = [Eye]::Look($null); $now = $clock.ElapsedMilliseconds
    if ($n -eq 1) { $now3 = '{0}/{1}/{2}/{3}' -f [Math]::Round($look[0] / 20), [Math]::Round($look[1] / 20), $look[2], [Math]::Round($look[3] / 20); if ($now3 -ne $seen) { Write-Host "  $name $kind at $now ms: red $($look[0]) dark $($look[1]) middle $($look[2]) white $($look[3])"; $seen = $now3 } }
    if ($null -eq $some -and ($look[0] -ge 50 -or $look[2] -ge 8)) { $some = $now; if ($n -eq 1) { [void][Eye]::Look("$PWD\proof\$name-$kind-some.png") } }
    if ($look[0] -ge 50 -and $look[1] -ge 150) { $page = $now }
  }
  if ($n -eq 1) { [void][Eye]::Look("$PWD\proof\$name-$kind-page.png") }
  $wait = 10000 - $clock.ElapsedMilliseconds; if ($wait -gt 0) { Start-Sleep -Milliseconds $wait } else { Start-Sleep 4 }
  $all = @(Get-Process -Id $program.Id) + @(Get-Process msedgewebview2 -ErrorAction SilentlyContinue)
  $r = [pscustomobject]@{ name = $name; kind = $kind; some = $some; page = $page; mb = [Math]::Round(($all | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB); cpu = [Math]::Round(($all | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum); programs = $all.Count }
  Write-Host ("{0} {1}: something {2} ms, page {3} ms, {4} MB, {5} ms of processor, {6} programs" -f $name, $kind, $r.some, $r.page, $r.mb, $r.cpu, $r.programs)
  $r
}
function Median($list) { $s = @($list | Sort-Object); if ($s.Count % 2) { $s[($s.Count - 1) / 2] } else { ($s[$s.Count / 2 - 1] + $s[$s.Count / 2]) / 2 } }
$results = @()
# (The first of each only reads the program from the disk.)
[void](Start-One old $Old warm 0); [void](Start-One new $New warm 0)
foreach ($n in 1..3) { $results += Start-One old $Old cold $n; $results += Start-One new $New cold $n }
[void](Start-One old $Old warm 0)
foreach ($n in 1..9) { if ($n % 2) { $results += Start-One old $Old warm $n; $results += Start-One new $New warm $n } else { $results += Start-One new $New warm $n; $results += Start-One old $Old warm $n } }
Gone
foreach ($kind in 'cold', 'warm') { foreach ($name in 'old', 'new') { $of = $results | Where-Object { $_.kind -eq $kind -and $_.name -eq $name }
  Write-Host ("MEDIAN {0} {1} of {2}: something {3} ms, page {4} ms, {5} MB, {6} ms of processor, {7} programs" -f $name, $kind, @($of).Count, (Median $of.some), (Median $of.page), (Median $of.mb), (Median $of.cpu), (Median $of.programs)) } }
