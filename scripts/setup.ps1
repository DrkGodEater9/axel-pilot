# Downloads the speech library and Spanish model used to build and run AxelPilot.
# Run from the repository root:  powershell -ExecutionPolicy Bypass -File scripts/setup.ps1
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$libUrl = "https://github.com/alphacep/vosk-api/releases/download/v0.3.45/vosk-win64-0.3.45.zip"
$libHash = "f1dcc9cca460630f81ea8f71794f69c80bed6556d2a4e6237b5785e1d2dff34b"
$modelName = "vosk-model-small-es-0.42"
$modelUrl = "https://alphacephei.com/vosk/models/$modelName.zip"

New-Item -ItemType Directory -Force vendor | Out-Null

if (-not (Test-Path vendor/vosk/libvosk.lib)) {
    Invoke-WebRequest $libUrl -OutFile vendor/vosk.zip
    if ((Get-FileHash vendor/vosk.zip -Algorithm SHA256).Hash -ne $libHash) {
        throw "The speech library download does not match the expected hash."
    }
    Expand-Archive vendor/vosk.zip vendor -Force
    Move-Item vendor/vosk-win64-0.3.45 vendor/vosk
    Remove-Item vendor/vosk.zip
}

if (-not (Test-Path vendor/model)) {
    Invoke-WebRequest $modelUrl -OutFile vendor/model.zip
    Expand-Archive vendor/model.zip vendor -Force
    Move-Item "vendor/$modelName" vendor/model
    Remove-Item vendor/model.zip
}

# cargo run looks for the libraries and the model next to the executable.
foreach ($profile in "debug", "release") {
    New-Item -ItemType Directory -Force "target/$profile" | Out-Null
    Copy-Item vendor/vosk/*.dll "target/$profile" -Force
    Copy-Item vendor/model "target/$profile" -Recurse -Force
}
