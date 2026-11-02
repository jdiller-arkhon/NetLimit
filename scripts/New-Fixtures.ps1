<#
.SYNOPSIS
  Generate a messy test folder for Librarian on Windows (run inside the test VM).
.DESCRIPTION
  Mixed file types, fake downloads with Zone.Identifier streams, exact
  duplicates, same-size/different-content files, in-progress downloads,
  a locked file, and long/unicode/reserved-looking names.
.EXAMPLE
  .\scripts\New-Fixtures.ps1 -Path C:\LibrarianFixtures -Count 1000 -HoldLock
#>
param(
  [string]$Path = "$env:TEMP\LibrarianFixtures",
  [int]$Count = 1000,
  [switch]$HoldLock
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $Path | Out-Null
$exts = 'pdf','docx','txt','xlsx','csv','jpg','png','mp4','mp3','zip','7z','exe','msi','py','json','xyz'
$hosts = 'https://github.com/x/y/releases','https://www.chase.com/statements','https://cdn.discordapp.com/a','https://store.steampowered.com/'
$rand = [System.Random]::new(42)

function Write-Zone($file, $url) {
  Set-Content -LiteralPath $file -Stream Zone.Identifier -Value "[ZoneTransfer]`r`nZoneId=3`r`nReferrerUrl=$url`r`nHostUrl=$url/download"
}

for ($i = 0; $i -lt $Count; $i++) {
  $ext = $exts[$i % $exts.Count]
  $name = switch ($i % 7) {
    0 { "Résumé café ünïcode $i.$ext" }
    1 { ('long-name-' * 12) + "$i.$ext" }
    3 { "CON $i.$ext" }
    default { "file_$i.$ext" }
  }
  $file = Join-Path $Path $name
  $bytes = New-Object byte[] ($rand.Next(64, 200000)); $rand.NextBytes($bytes)
  [IO.File]::WriteAllBytes($file, $bytes)
  if ($i % 3 -eq 0) { Write-Zone $file $hosts[$i % $hosts.Count] }
}

# Exact duplicates (Phase 2 dedupe) and same-size/different-content decoys.
$src = Join-Path $Path 'file_4.csv'
1..3 | ForEach-Object { Copy-Item $src (Join-Path $Path "file_4 copy $_.csv") }
$a = New-Object byte[] 65536; $b = New-Object byte[] 65536; $b[65535] = 1
[IO.File]::WriteAllBytes((Join-Path $Path 'same-size-a.bin'), $a)
[IO.File]::WriteAllBytes((Join-Path $Path 'same-size-b.bin'), $b)

# In-progress downloads: must never be touched.
'movie.mp4.crdownload','big.zip.part','setup.tmp','data.partial','~$report.docx' |
  ForEach-Object { Set-Content -LiteralPath (Join-Path $Path $_) -Value 'in progress' }

Write-Host "Wrote $Count+ fixtures to $Path"

if ($HoldLock) {
  $locked = Join-Path $Path 'locked-by-other-app.pdf'
  Set-Content -LiteralPath $locked -Value 'locked'
  $fs = [IO.File]::Open($locked, 'Open', 'ReadWrite', 'None')
  Write-Host "Holding an exclusive lock on $locked. Press Enter to release."
  [void][Console]::ReadLine()
  $fs.Close()
}
