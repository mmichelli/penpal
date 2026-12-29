# Opens Penpal, writes in it, lets it fix the text, closes it, and looks at what it kept.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
New-Item -ItemType Directory -Force pictures | Out-Null
$program = Resolve-Path app/out/penpal-windows/Penpal.exe
$env:PENPAL_TEXTS = Join-Path $env:RUNNER_TEMP 'texts'

function Shot($name) {
    $all = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $image = New-Object System.Drawing.Bitmap $all.Width, $all.Height
    $on = [System.Drawing.Graphics]::FromImage($image)
    $on.CopyFromScreen($all.Location, [System.Drawing.Point]::Empty, $all.Size)
    $image.Save((Join-Path (Resolve-Path pictures) "$name.png"))
}
function Text { Get-Content -Raw -Encoding utf8 (Join-Path $env:PENPAL_TEXTS 'write.text.1') -ErrorAction SilentlyContinue }

$it = Start-Process $program -PassThru
Start-Sleep 12
Shot 'open'
if ($it.HasExited) { throw "Penpal closed by itself, with $($it.ExitCode)" }
(New-Object -ComObject WScript.Shell).AppActivate($it.Id) | Out-Null
[System.Windows.Forms.SendKeys]::SendWait('I could of won, but my freind was to fast.')
Start-Sleep 6
Shot 'written'
Write-Host "Kept: $(Text)"
if ((Text) -notmatch 'my freind was') { throw 'What was written is not kept' }
Write-Host "Checker runs: $([bool](Get-Process penpal-checker -ErrorAction SilentlyContinue))"
$it.CloseMainWindow() | Out-Null
if (-not $it.WaitForExit(8000)) { $it.Kill(); throw 'Penpal does not close' }
Start-Sleep 1
if (Get-Process penpal-checker -ErrorAction SilentlyContinue) { throw 'The checker is left behind' }
