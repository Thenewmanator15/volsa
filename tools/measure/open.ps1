# open.ps1 -Exe measure_open.exe[,another.exe] -Path STUDY [-Runs 7] [-Cold] [-ReadThrough] [-No3D] [-IndexOnly]
# Times the opening of one made-up export several times with measure_open and prints the
# medians, in milliseconds: the first picture, the first slice of the series finally chosen,
# the finished index and the 3D view built. A run finds the export's files as the run before
# left them in Windows' file cache; with -Cold they are dropped from it before each run, and
# with -ReadThrough every file is read to its end before each run. One run is made first and
# not counted. -No3D leaves the 3D view unwanted, so no volume is built meanwhile; -IndexOnly
# reads the export through and shows nothing. Given two programs, as when one build is
# compared with another, each run is of the one and then of the other, so that both meet the
# same computer.
param([string[]]$Exe, [string]$Path, [int]$Runs = 7, [switch]$Cold, [switch]$ReadThrough, [switch]$No3D, [switch]$IndexOnly)

function Get-ExportFiles([string]$Target) {
  if (Test-Path $Target -PathType Container) { Get-ChildItem -Recurse -File $Target } else { Get-Item $Target }
}

function Clear-FileCache($Files) {
  $noBuffering = [System.IO.FileOptions]0x20000000
  foreach ($f in $Files) {
    $s = New-Object System.IO.FileStream($f.FullName, [System.IO.FileMode]::Open, [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]::ReadWrite, [int]4096, $noBuffering)
    $s.Dispose()
  }
}

function Read-Through($Files) {
  $buffer = New-Object byte[] (1MB)
  foreach ($f in $Files) {
    $s = [System.IO.File]::OpenRead($f.FullName)
    while ($s.Read($buffer, 0, $buffer.Length) -gt 0) { }
    $s.Dispose()
  }
}

function Get-Median([double[]]$Values) {
  $sorted = @($Values | Sort-Object)
  if ($sorted.Count -eq 0) { return [double]::NaN }
  $sorted[[int][math]::Floor(($sorted.Count - 1) / 2)]
}

function Get-Spread([double[]]$Values) {
  $ends = $Values | Measure-Object -Minimum -Maximum
  '{0:N1} (from {1:N1} to {2:N1})' -f (Get-Median $Values), $ends.Minimum, $ends.Maximum
}

if ($No3D) { $env:VOLSA_MEASURE_NO_3D = '1' } else { Remove-Item Env:VOLSA_MEASURE_NO_3D -ErrorAction SilentlyContinue }
if ($IndexOnly) { $env:VOLSA_MEASURE_INDEX_ONLY = '1' } else { Remove-Item Env:VOLSA_MEASURE_INDEX_ONLY -ErrorAction SilentlyContinue }
$words = @('first picture', 'chosen series', 'index finished', '3D view built', 'index alone')
$files = Get-ExportFiles $Path
$seen = @{}
foreach ($program in $Exe) { $seen[$program] = @{ same = @(); digests = @() }; foreach ($word in $words) { $seen[$program][$word] = @() } }
$loads = @()
for ($i = 0; $i -le $Runs; $i++) {
  foreach ($program in $Exe) {
    if ($Cold) { Clear-FileCache $files } elseif ($ReadThrough) { Read-Through $files }
    $loads += (Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average
    $out = & $program $Path
    if ($i -eq 0) { continue }
    foreach ($word in $words) {
      $line = ($out | Select-String -SimpleMatch $word | Select-Object -First 1).Line
      if ($line) { $seen[$program][$word] += [double](($line.Trim() -split '\s+')[0]) }
    }
    $pick = ($out | Select-String -SimpleMatch 'early pick' | Select-Object -First 1).Line
    if ($pick) { $seen[$program].same += ($pick -split ': ')[1] }
    $digest = ($out | Select-String -SimpleMatch 'index digest' | Select-Object -First 1).Line
    if ($digest) { $seen[$program].digests += ($digest -split ': ')[1] }
  }
}
Write-Host ("processor load before the runs: {0}" -f (Get-Spread $loads))
foreach ($program in $Exe) {
  Write-Host ("-- {0}" -f $program)
  foreach ($word in $words) {
    if ($seen[$program][$word].Count -gt 0) { Write-Host ("{0}, median ms: {1}" -f $word, (Get-Spread $seen[$program][$word])) }
  }
  if ($seen[$program].same.Count -gt 0) { Write-Host ("early pick is the final pick: " + (($seen[$program].same | Sort-Object -Unique) -join ', ')) }
  if ($seen[$program].digests.Count -gt 0) { Write-Host ("index digest: " + (($seen[$program].digests | Sort-Object -Unique) -join ', ')) }
}
Remove-Item Env:VOLSA_MEASURE_NO_3D, Env:VOLSA_MEASURE_INDEX_ONLY -ErrorAction SilentlyContinue
