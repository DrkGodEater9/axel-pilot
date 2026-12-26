# Builds out/AxelPilot-Instalar.exe from dist/, then installs it to prove it works.
$ErrorActionPreference = "Stop"
$compiler = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $compiler)) {
    choco install innosetup --no-progress -y | Out-Null
}
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
& $compiler /Qp "/DVersion=$version" installer\axel-pilot.iss
if ($LASTEXITCODE) { throw "the installer did not compile" }
"installer: $([math]::Round((Get-Item out/AxelPilot-Instalar.exe).Length / 1MB, 1)) MB"

$run = Start-Process out/AxelPilot-Instalar.exe "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART" -Wait -PassThru
if ($run.ExitCode) { throw "the installer failed with $($run.ExitCode)" }
$installed = "$env:LOCALAPPDATA\Programs\AxelPilot\axel-pilot.exe"
$shortcut = Join-Path ([Environment]::GetFolderPath("Desktop")) "AxelPilot.lnk"
foreach ($file in $installed, $shortcut) {
    if (-not (Test-Path $file)) { throw "missing after install: $file" }
}
$app = Start-Process $shortcut -PassThru
Start-Sleep 3
if (-not (Get-Process axel-pilot -ErrorAction SilentlyContinue)) { throw "the installed program did not start" }
Stop-Process -Name axel-pilot -Force
"installed, shortcut created and program started"
