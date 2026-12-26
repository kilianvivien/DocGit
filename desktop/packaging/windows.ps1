# Build the Windows app, a zip to run from any folder, and an installer if Inno Setup 6 is there.
$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot\..\.."
function Run { & $args[0] $args[1..($args.Length - 1)]; if ($LASTEXITCODE) { throw "$args failed" } }

if (-not (Test-Path dist\app.js)) { throw "Build the page first: npm run build" }
Run cargo build --locked --release -p docgit-desktop --features shell --bin docgit
$out = "target\windows"
Remove-Item -Recurse -Force $out -ErrorAction Ignore
New-Item -ItemType Directory "$out\DocGit" | Out-Null
Copy-Item target\release\docgit.exe, desktop\packaging\docgit.ico, LICENSE, dist\LICENSES.txt "$out\DocGit"
Compress-Archive "$out\DocGit" "$out\DocGit-windows-x64.zip"
$inno = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (Test-Path $inno) { Run $inno /Qp desktop\packaging\windows.iss }
else { Write-Host "Inno Setup 6 not found: no installer" }
Get-ChildItem $out -File | ForEach-Object {
  "$((Get-FileHash $_.FullName).Hash.ToLower())  $($_.Name)" | Add-Content "$out\SHA256.txt"
}
Get-ChildItem $out
