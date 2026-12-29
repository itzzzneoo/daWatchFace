# Build, check and stage a release of daWatchFace.
# Usage: powershell -ExecutionPolicy Bypass -File scripts\build.ps1 [-SkipTests]
param(
    [switch]$SkipTests
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Put the Rust GNU toolchain's own linker tools ahead of any system MinGW/MSYS2.
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
$gnuSelfContained = Join-Path $env:USERPROFILE '.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained'
if (Test-Path $gnuSelfContained) {
    $env:Path = "$cargoBin;$gnuSelfContained;$env:Path"
} else {
    $env:Path = "$cargoBin;$env:Path"
}

function Invoke-Step {
    param([string]$Label, [string[]]$CargoArgs)
    Write-Host "==> $Label"
    & cargo @CargoArgs
    if ($LASTEXITCODE -ne 0) {
        throw "Step failed ($LASTEXITCODE): cargo $($CargoArgs -join ' ')"
    }
}

Invoke-Step 'Format check' @('fmt', '--all', '--', '--check')
Invoke-Step 'Clippy' @('clippy', '--workspace', '--all-targets', '--', '-D', 'warnings')
if (-not $SkipTests) {
    Invoke-Step 'Tests' @('test', '--workspace')
}
Invoke-Step 'Release build (app)' @('build', '--release', '-p', 'dawatchface-app')
Invoke-Step 'Release build (cli)' @('build', '--release', '-p', 'dawatchface-cli')

$version = '1.1.0'
$dist = Join-Path $root "dist\daWatchFace-$version"
if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
New-Item -ItemType Directory -Force -Path $dist | Out-Null

Copy-Item (Join-Path $root 'target\release\daWatchFace.exe') $dist
Copy-Item (Join-Path $root 'target\release\dawatchface-cli.exe') $dist
Copy-Item (Join-Path $root 'README.md') $dist
Copy-Item (Join-Path $root 'THIRD-PARTY-NOTICES.md') $dist
$license = Join-Path $root 'LICENSE'
if (Test-Path $license) {
    Copy-Item $license $dist
}
New-Item -ItemType Directory -Force -Path (Join-Path $dist 'licences') | Out-Null
Copy-Item (Join-Path $root 'assets\fonts\OFL.txt') (Join-Path $dist 'licences\OFL-GoogleSans.txt')

$zip = Join-Path $root "dist\daWatchFace-$version-win64.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path (Join-Path $dist '*') -DestinationPath $zip

$exe = Get-Item (Join-Path $dist 'daWatchFace.exe')
$hash = (Get-FileHash $exe.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
$bytes = (Get-Item $zip).Length
Write-Host ""
Write-Host "Release staged:"
Write-Host "  folder : $dist"
Write-Host "  zip    : $zip ($bytes bytes)"
Write-Host "  exe    : $($exe.Length) bytes, SHA-256 $hash"
