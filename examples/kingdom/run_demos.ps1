$ErrorActionPreference = "Stop"
$Root = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$Cuni = if ($env:CUNI) { $env:CUNI } elseif (Test-Path "$Root\target\release\cuni.exe") { "$Root\target\release\cuni.exe" } elseif (Test-Path "$Root\target\debug\cuni.exe") { "$Root\target\debug\cuni.exe" } else { "cuni" }
$Tmp = Join-Path $env:TEMP ("cuni-kingdom-demo-" + $PID)
New-Item -ItemType Directory -Force -Path $Tmp | Out-Null
Write-Host "== Demo 1: ingest =="
& $Cuni in "$Root\examples\kingdom\add.py" -o "$Tmp\add.cuni"
Write-Host "== Demo 2: refuse =="
& $Cuni in "$Root\examples\kingdom\refuse_import.py"; Write-Host "refuse_exit=$LASTEXITCODE"
Write-Host "== Demo 3: check py,js (may fail without toolchains) =="
& $Cuni check "$Tmp\add.cuni" --only py,js; Write-Host "check_exit=$LASTEXITCODE"
Write-Host "demos ok -> $Tmp"
