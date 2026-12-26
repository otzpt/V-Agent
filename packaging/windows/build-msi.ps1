<#
  Builds the Codebreu Windows MSI from an existing release binary.

  Requires: the WiX dotnet tool (`dotnet tool install --global wix`, currently
  resolves to v7) and a release build at $TargetDir\release\codebreu.exe.

  WiX v7 refuses to build anything until its Open Source Maintenance Fee EULA
  is accepted (WIX7015); free below $10k/year in project revenue, but
  acceptance is still required either way. `-acceptEula wix7` below accepts it
  for this invocation only -- no state is written, which fits a CI runner
  that starts from a clean image every time. See https://wixtoolset.org/osmf/.

  Runtime siblings (conpty.dll, OpenConsole.exe) come from the same release
  directory. amd_ags_x64.dll is AMD's redistributable GPU-services library; if
  it is not beside the binary the script looks for it in an installed Zed, and
  warns if it cannot be found (AMD GPUs need it; NVIDIA/Intel do not).

  Usage:
    pwsh packaging/windows/build-msi.ps1 `
        -TargetDir C:\codebreu-zed-target `
        -OutFile   $env:USERPROFILE\Downloads\Codebreu-1.3.1-x64.msi
#>
param(
    [string]$TargetDir = "C:\codebreu-zed-target",
    [string]$OutFile   = "$env:USERPROFILE\Downloads\Codebreu-1.3.1-x64.msi"
)

$ErrorActionPreference = "Stop"
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$release   = Join-Path $TargetDir "release"
$stage     = Join-Path $TargetDir "msi-stage"
$icon      = Join-Path $scriptDir "..\..\crates\zed\resources\windows\app-icon.ico"

if (-not (Test-Path (Join-Path $release "codebreu.exe"))) {
    throw "codebreu.exe not found in $release. Build it first: cargo build --release --bin codebreu"
}
if (-not (Test-Path (Join-Path $release "cli.exe"))) {
    throw "cli.exe not found in $release. Build it first: cargo build --release --package cli --bin cli"
}

# Stage payload on this (ASCII) path so WiX never sees the repo's non-ASCII path.
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path $stage | Out-Null

Copy-Item (Join-Path $release "codebreu.exe")   $stage
New-Item -ItemType Directory -Force -Path (Join-Path $stage "bin") | Out-Null
Copy-Item (Join-Path $release "cli.exe")        (Join-Path $stage "bin\codebreu.exe")
Copy-Item (Join-Path $release "conpty.dll")    $stage
foreach ($arch in @("x64", "arm64")) {
    New-Item -ItemType Directory -Force (Join-Path $stage $arch) | Out-Null
    Copy-Item (Join-Path $release "$arch\OpenConsole.exe") (Join-Path $stage $arch)
}
Copy-Item $icon (Join-Path $stage "codebreu.ico")

$amd = Join-Path $release "amd_ags_x64.dll"
if (-not (Test-Path $amd)) {
    $amd = Join-Path $env:LOCALAPPDATA "Programs\Zed\amd_ags_x64.dll"
}
$haveAmdAgs = "no"
if (Test-Path $amd) {
    Copy-Item $amd (Join-Path $stage "amd_ags_x64.dll")
    $haveAmdAgs = "yes"
} else {
    Write-Warning "amd_ags_x64.dll not found; the About screen will report 'Unknown Driver' on AMD GPUs. Continuing without it."
}

$wxs = Join-Path $scriptDir "codebreu.wxs"
Write-Host "Building MSI -> $OutFile"
& wix build $wxs -arch x64 -d "StageDir=$stage" -d "HaveAmdAgs=$haveAmdAgs" -o $OutFile -acceptEula wix7

if ($LASTEXITCODE -ne 0) { throw "wix build failed ($LASTEXITCODE)" }
Write-Host ("Done: {0} ({1:N1} MB)" -f $OutFile, ((Get-Item $OutFile).Length / 1MB))
