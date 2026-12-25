# Starts the packaged program, types a lesson and saves screenshots.
# Used by CI to see the app on a real Windows desktop.
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Smoke -Name Win -MemberDefinition @"
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string cls, string title);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string title);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr w, string l);
[DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
"@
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

$edit = [Smoke.Win]::FindWindowEx($app.MainWindowHandle, [IntPtr]::Zero, "Edit", [NullString]::Value)
# 0xF1 is n with tilde, spelled out so the file encoding does not matter.
$text = "ens" + [char]0xE9 + [char]0xF1 + "ame a guardar un documento"
[Smoke.Win]::SendMessage($edit, 0x000C, [IntPtr]::Zero, $text) | Out-Null
[Smoke.Win]::PostMessage($edit, 0x0100, [IntPtr]13, [IntPtr]::Zero) | Out-Null
$frame = $false
for ($i = 0; $i -lt 150 -and -not $frame; $i++) {
    Start-Sleep -Milliseconds 100
    $frame = [Smoke.Win]::FindWindow("AxelNeon", [NullString]::Value) -ne [IntPtr]::Zero
}
"notepad open: $([bool](Get-Process notepad -ErrorAction SilentlyContinue))"
"neon frame shown: $frame"
Start-Sleep 1
Save-Screen "2-lesson"
$app.Refresh()
"still running: $(-not $app.HasExited)"
Stop-Process -Id $app.Id -Force
