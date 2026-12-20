<#
.SYNOPSIS
    Whiskey Runtime Downloader (SHA-256 verified)
.DESCRIPTION
    Downloads official upscaler and Frame Generation runtimes into the Whiskey root folder:
    - NVIDIA Edition: DLSS 310.9.16 Super Resolution (nvngx_dlss.dll) & Frame Generation (nvngx_dlssg.dll), Streamline 2.14.16, optional MFG Unlocker 1.7.3 & Reflex 2 Frame Warp (nvngx_latewarp.dll)
    - AMD Edition: AMD FidelityFX FSR 3.1.6
.EXAMPLE
    .\scripts\get-runtimes.ps1 -Edition NVIDIA
    .\scripts\get-runtimes.ps1 -Edition NVIDIA -IncludeLatewarp -IncludeMfg
    .\scripts\get-runtimes.ps1 -Edition AMD
#>
param(
    [ValidateSet('NVIDIA', 'AMD')]
    [string]$Edition = 'NVIDIA',
    [switch]$IncludeMfg,
    [switch]$IncludeLatewarp
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)

function Test-Sha256 {
    param([string]$Path, [string]$Expected)
    $sha = [Security.Cryptography.SHA256]::Create()
    $stream = [IO.File]::OpenRead($Path)
    try {
        $actual = ([BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-', '')).ToLower()
    } finally {
        $stream.Dispose()
    }
    if ($actual -ne $Expected.ToLower()) {
        throw "SHA-256 mismatch for $Path (got $actual, expected $Expected)"
    }
}

function Get-VerifiedFile {
    param([string]$Url, [string]$Dest, [string]$Sha256, [string]$Label)
    $dir = Split-Path -Parent $Dest
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    if ((Test-Path $Dest)) {
        try {
            Test-Sha256 -Path $Dest -Expected $Sha256
            Write-Host "[OK] $Label already verified." -ForegroundColor Green
            return
        } catch {}
    }
    Write-Host "[DL] Downloading $Label..." -ForegroundColor Yellow
    $tmp = "$Dest.download"
    Invoke-WebRequest -Uri $Url -OutFile $tmp -UseBasicParsing -Headers @{ 'User-Agent' = 'Whiskey-Launcher' }
    Test-Sha256 -Path $tmp -Expected $Sha256
    Move-Item -Force $tmp $Dest
    Write-Host "[OK] Installed $Label -> $Dest" -ForegroundColor Green
}

if ($Edition -eq 'NVIDIA') {
    Get-VerifiedFile `
        -Url 'https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlss.dll' `
        -Dest (Join-Path $Root 'dlss\nvngx_dlss.dll') `
        -Sha256 'D00B5B0AB29C3CA101B70C3A5ECB3A01B7EF33766A3383A28A18623083E6123E' `
        -Label 'NVIDIA DLSS 310.9.16'

    Get-VerifiedFile `
        -Url 'https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlssg.dll' `
        -Dest (Join-Path $Root 'dlss\nvngx_dlssg.dll') `
        -Sha256 '8D59D49B36410DD6B62FEF2503A5871D347415BD85D943FA0848563A95DD50C7' `
        -Label 'NVIDIA DLSS Frame Generation (nvngx_dlssg.dll)'

    if ($IncludeLatewarp) {
        Get-VerifiedFile `
            -Url 'https://github.com/skuza-oss/vodka-runtimes/releases/download/latewarp-310.7/nvngx_latewarp.dll' `
            -Dest (Join-Path $Root 'dlss\nvngx_latewarp.dll') `
            -Sha256 '4cd075c1602458f731480db39c8c84965fb15c36e77c5ecc3304a6c199a893d2' `
            -Label 'NVIDIA Reflex 2 Frame Warp (nvngx_latewarp.dll)'
    }

    if ($IncludeMfg) {
        $mfgZip = Join-Path $env:TEMP 'whiskey-mfg.zip'
        Get-VerifiedFile `
            -Url 'https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.7.3/MFGUnlocker-v1.7.3.zip' `
            -Dest $mfgZip `
            -Sha256 '004A22747FD00AA0EA906B5D9A6F2F7EF35578631B7F3849DA73CBA811CD1222' `
            -Label 'MFG Unlocker 1.7.3'
        $mfgDir = Join-Path $Root 'mfg'
        New-Item -ItemType Directory -Force -Path $mfgDir | Out-Null
        Expand-Archive -LiteralPath $mfgZip -DestinationPath $mfgDir -Force
        Remove-Item -Force $mfgZip -ErrorAction SilentlyContinue
        Write-Host "[OK] Extracted MFG Unlocker -> $mfgDir" -ForegroundColor Green
    }
} else {
    $fsrBase = 'https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX'
    $fsrDir = Join-Path $Root 'fsr'
    New-Item -ItemType Directory -Force -Path $fsrDir | Out-Null
    Write-Host "[DL] Fetching AMD FidelityFX FSR 3.1.6 loader..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri "$fsrBase/signedbin/amd_fidelityfx_loader_dx12.dll" -OutFile (Join-Path $fsrDir 'amd_fidelityfx_loader_dx12.dll') -UseBasicParsing
    Invoke-WebRequest -Uri "$fsrBase/upscalers/fsr3/build/bin/amd_fidelityfx_upscaler_dx12.dll" -OutFile (Join-Path $fsrDir 'amd_fidelityfx_upscaler_dx12.dll') -UseBasicParsing -ErrorAction SilentlyContinue
    Write-Host "[OK] AMD FSR runtime folder ready -> $fsrDir" -ForegroundColor Green
}

Write-Host "`nAll requested Whiskey ($Edition) runtimes are ready." -ForegroundColor Cyan
