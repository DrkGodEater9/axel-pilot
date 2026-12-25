# Starts the packaged program, types a lesson and saves screenshots.
# Used by CI to see the app on a real Windows desktop.
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
New-Item -ItemType Directory -Force screens | Out-Null

function Save-Screen($name) {
    $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
    $graphics = [System.Drawing.Graphics]::FromImage($image)
    $graphics.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $image.Save("$PWD/screens/$name.png")
    $graphics.Dispose(); $image.Dispose()
}

$clock = [System.Diagnostics.Stopwatch]::StartNew()
$app = Start-Process dist/axel-pilot.exe -PassThru
while ($app.MainWindowHandle -eq 0 -and $clock.Elapsed.TotalSeconds -lt 20) {
    Start-Sleep -Milliseconds 50; $app.Refresh()
}
"window shown after $($clock.ElapsedMilliseconds) ms"
Start-Sleep 5
$app.Refresh()
"memory: $([math]::Round($app.WorkingSet64 / 1MB)) MB"
Save-Screen "1-start"

(New-Object -ComObject WScript.Shell).AppActivate($app.Id) | Out-Null
Start-Sleep 1
# 0xF1 is n with tilde, spelled out so the file encoding does not matter.
[System.Windows.Forms.SendKeys]::SendWait("ens" + [char]0xE9 + [char]0xF1 + "ame a guardar un documento{ENTER}")
Start-Sleep 6
Save-Screen "2-lesson"
$app.Refresh()
"still running: $(-not $app.HasExited)"
Stop-Process -Id $app.Id -Force
