# Gathers the program, speech libraries and model into dist/.
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory dist | Out-Null
Copy-Item target/release/axel-pilot.exe dist
Copy-Item vendor/vosk/*.dll dist
Copy-Item vendor/model dist -Recurse
# The speech DLLs ship with debug symbols nobody needs.
$before = (Get-ChildItem dist/*.dll | Measure-Object Length -Sum).Sum
Get-ChildItem dist/*.dll | ForEach-Object { strip --strip-unneeded $_.FullName; if ($LASTEXITCODE) { throw "strip failed" } }
$after = (Get-ChildItem dist/*.dll | Measure-Object Length -Sum).Sum
"libraries: $([math]::Round($before/1MB,1)) MB -> $([math]::Round($after/1MB,1)) MB"
