# Build SockBoi DJB Unlocker (release) and drop the exe next to this script.
$ErrorActionPreference = "Stop"
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $here

$cargo = "$env:USERPROFILE\.cargo\bin\cargo.exe"
if (-not (Test-Path $cargo)) { $cargo = "cargo" }

& $cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }

$exe = Join-Path $here "target\release\SockBoiDJBUnlocker.exe"
if (Test-Path $exe) {
    Copy-Item $exe (Join-Path $here "SockBoiDJBUnlocker.exe") -Force
    $mb = [math]::Round((Get-Item $exe).Length / 1MB, 1)
    Write-Host "OK -> SockBoiDJBUnlocker.exe ($mb MB)"
} else {
    throw "exe not found at $exe"
}
