# Starts the packaged program, types a lesson and saves screenshots.
# Used by CI to see the app on a real Windows desktop.
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Smoke -Name Win -MemberDefinition @"
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string cls, string title);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string title);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr w, string l);
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, int[] rect);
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
# An existing settings file: this is not the first start.
New-Item -ItemType Directory -Force "$env:APPDATA\AxelPilot" | Out-Null
Set-Content "$env:APPDATA\AxelPilot\settings.toml" ""
$app = Start-Process dist/axel-pilot.exe -PassThru
while ($app.MainWindowHandle -eq 0 -and $clock.Elapsed.TotalSeconds -lt 20) {
    Start-Sleep -Milliseconds 50; $app.Refresh()
}
"window shown after $($clock.ElapsedMilliseconds) ms"
Start-Sleep 5
$app.Refresh()
"memory: $([math]::Round($app.WorkingSet64 / 1MB)) MB"
# Opening it twice must not leave two of them listening.
$second = Start-Process dist/axel-pilot.exe -PassThru
Start-Sleep 3
"second copy closed by itself: $($second.HasExited)"
Save-Screen "1-start"

# 0xF1 is n with tilde, spelled out so the file encoding does not matter.
$text = "ens" + [char]0xE9 + [char]0xF1 + "ame a guardar un documento"
foreach ($letter in ($text + [char]13).ToCharArray()) {
    [Smoke.Win]::PostMessage($app.MainWindowHandle, 0x0102, [IntPtr][int]$letter, [IntPtr]::Zero) | Out-Null
}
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
if ($frame) {
    # The corner of the frame window is empty: it must look like what is behind it.
    $rect = New-Object int[] 4
    [Smoke.Win]::GetWindowRect([Smoke.Win]::FindWindow("AxelNeon", [NullString]::Value), $rect) | Out-Null
    function Get-Corner {
        $dot = New-Object System.Drawing.Bitmap 1, 1
        $g = [System.Drawing.Graphics]::FromImage($dot)
        $g.CopyFromScreen($rect[0] + 1, $rect[1] + 1, 0, 0, $dot.Size)
        $c = $dot.GetPixel(0, 0); $g.Dispose(); $dot.Dispose()
        "$($c.R),$($c.G),$($c.B)"
    }
    $with = Get-Corner
    Start-Sleep 1
    $later = Get-Corner
    Stop-Process -Id $app.Id -Force
    Start-Sleep 1
    "frame corner: $with then $later, without frame: $(Get-Corner)"
}
Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue

# Settings, AI, installed programs and history, against a stand-in AI service.
$server = Start-Job {
    $listener = New-Object System.Net.HttpListener
    $listener.Prefixes.Add("http://localhost:11434/")
    $listener.Start()
    while ($true) {
        $request = $listener.GetContext()
        $body = if ($request.Request.HttpMethod -eq "GET") {
            '{"data":[{"id":"tiny-mini"},{"id":"whisper-large-v3-turbo"}]}'
        } else {
            '{"choices":[{"message":{"content":"{\"action\":\"open\",\"app\":\"Character Map\"}"}}]}'
        }
        $bytes = [Text.Encoding]::UTF8.GetBytes($body)
        $request.Response.ContentType = "application/json"
        $request.Response.OutputStream.Write($bytes, 0, $bytes.Length)
        $request.Response.Close()
    }
}
Remove-Item "$env:APPDATA\AxelPilot" -Recurse -Force -ErrorAction SilentlyContinue
$app = Start-Process (Resolve-Path "dist\axel-pilot.exe") -PassThru
Start-Sleep 6
$app.Refresh()
$window = $app.MainWindowHandle
function Send-Click($x, $y) {
    [Smoke.Win]::PostMessage($window, 0x0202, [IntPtr]::Zero, [IntPtr]($y * 65536 + $x)) | Out-Null
    Start-Sleep -Milliseconds 400
}
function Send-Text($words) {
    foreach ($letter in $words.ToCharArray()) {
        [Smoke.Win]::PostMessage($window, 0x0102, [IntPtr][int]$letter, [IntPtr]::Zero) | Out-Null
    }
}
# The first start opens the AI screen by itself, on Groq.
foreach ($i in 1..2) { Send-Click 372 138 }        # the service on this PC
Send-Click 220 206                                 # the key box
Send-Text "clave-de-prueba"
Send-Click 220 452                                 # try and save
Start-Sleep 4
Save-Screen "3-settings"
$saved = Get-Content "$env:APPDATA\AxelPilot\settings.toml" -Raw
"settings saved: $([bool]($saved -match 'tiny-mini'))"
"speech service chosen: $([bool]($saved -match 'voice_model = "whisper'))"
"key encrypted: $($saved -match 'sealed_key = ""[0-9a-f]{40,}' -and $saved -notmatch 'clave-de-prueba')"
Send-Click 86 62                                   # back
Send-Text ("necesito un favor especial" + [char]13)
Start-Sleep 8
"AI opened an installed program: $([bool](Get-Process charmap -ErrorAction SilentlyContinue))"
Get-Content "$env:APPDATA\AxelPilot\history.jsonl" -ErrorAction SilentlyContinue
Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue
Stop-Job $server
