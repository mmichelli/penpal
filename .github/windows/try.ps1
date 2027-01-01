# Opens Penpal, writes in it, takes what it suggests, opens and saves a file, and looks at what was kept.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
New-Item -ItemType Directory -Force pictures | Out-Null
$program = Resolve-Path app/penpal-editor/out/penpal-windows/Penpal.exe
$env:PENPAL_TEXTS = Join-Path $env:RUNNER_TEMP 'texts'

function Shot($name) {
    $all = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $image = New-Object System.Drawing.Bitmap $all.Width, $all.Height
    $on = [System.Drawing.Graphics]::FromImage($image)
    $on.CopyFromScreen($all.Location, [System.Drawing.Point]::Empty, $all.Size)
    $image.Save((Join-Path (Resolve-Path pictures) "$name.png"))
}
function Text { Get-Content -Raw -Encoding utf8 (Join-Path $env:PENPAL_TEXTS 'write.text.1') -ErrorAction SilentlyContinue }

function Press($keys, $wait = 1) {
    [System.Windows.Forms.SendKeys]::SendWait($keys)
    Start-Sleep $wait
}
function Open-Penpal {
    $it = Start-Process $program -PassThru
    Start-Sleep 5
    if ($it.HasExited) { throw "Penpal closed by itself, with $($it.ExitCode)" }
    (New-Object -ComObject WScript.Shell).AppActivate($it.Id) | Out-Null
    $it
}
function Close-Penpal($it) {
    $it.CloseMainWindow() | Out-Null
    if (-not $it.WaitForExit(8000)) { $it.Kill(); throw 'Penpal does not close' }
    Start-Sleep 1
    if (Get-Process penpal-checker -ErrorAction SilentlyContinue) { throw 'The checker is left behind' }
}

$it = Open-Penpal
Press 'I could of won, but my freind was to fast.' 6
Shot 'written'
Write-Host "Kept: $(Text)"
if ((Text) -notmatch 'my freind was') { throw 'What was written is not kept' }
if (-not (Get-Process penpal-checker -ErrorAction SilentlyContinue)) { throw 'The checker does not run' }

foreach ($one in $it, (Get-Process penpal-checker)) {
    $from = ($one.Modules | Where-Object ModuleName -eq 'vcruntime140.dll').FileName
    Write-Host "$($one.ProcessName) uses $from"
    if ($from -notlike '*penpal-windows*') { throw 'It needs a file that other computers can be without' }
}

Press '{F8}'
Shot 'help'
Press '^.' 3
Shot 'fixed'
Write-Host "After one fix: $(Text)"
if ((Text) -notmatch 'could have') { throw 'The first mistake is not fixed' }
Press '{ESC}'
Press '^b' 2
Shot 'list'
Press '^b'
Press '^o' 2
Shot 'files'
Press '{ESC}'

# Somebody opens a file while Penpal is there already.
$file = Join-Path $env:RUNNER_TEMP 'A letter æøå.txt'
[System.IO.File]::WriteAllText($file, "Hello.`r`nI am writting to you.")
$second = Start-Process $program -ArgumentList "`"$file`"" -PassThru
if (-not $second.WaitForExit(8000)) { $second.Kill(); throw 'There are two of them' }
Start-Sleep 4
Shot 'letter'
Press '^{END}'
Press ' More.' 2
Press '^s' 2
$now = [System.IO.File]::ReadAllText($file)
Write-Host "The file: $($now.Replace("`r", '<CR>').Replace("`n", '<LF>'))"
if ($now -ne "Hello.`r`nI am writting to you. More.") { throw 'The file is not saved as it should be' }
Close-Penpal $it

Set-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize AppsUseLightTheme 0
$it = Open-Penpal
Start-Sleep 5
Shot 'dark'
Close-Penpal $it
