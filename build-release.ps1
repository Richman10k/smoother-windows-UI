<#
.SYNOPSIS
    Build a versioned, checksummed release of Smoother UI (smoother-ui.exe) locally.
.EXAMPLE
    .\build-release.ps1 -Version "1.0.0-custom.2"
.EXAMPLE
    .\build-release.ps1 -Version "1.0.0-custom.2" -Arch all
#>
[CmdletBinding()]
param(
    [string]$Version,
    [ValidateSet("native", "x64", "arm64", "all")]
    [string]$Arch = "native",
    [switch]$SkipTests
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$repoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $repoRoot
try {
    $cargoTomlPath = Join-Path $repoRoot "Cargo.toml"
    $cargoText = [System.IO.File]::ReadAllText($cargoTomlPath)

    if ($Version) {
        $cleanVersion = $Version.Trim().TrimStart('v')
        if ($cleanVersion -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$') {
            throw "Invalid SemVer version '$Version'. Expected e.g. '1.0.0-custom.2'."
        }
        $updated = [regex]::Replace(
            $cargoText,
            '(?m)^version\s*=\s*"[^"]+"',
            "version = `"$cleanVersion`"",
            1
        )
        if ($updated -ne $cargoText) {
            [System.IO.File]::WriteAllText($cargoTomlPath, $updated, [System.Text.UTF8Encoding]::new($false))
            Write-Host "Updated Cargo.toml workspace version to $cleanVersion" -ForegroundColor Cyan
        }
        $buildVersion = $cleanVersion
    } else {
        if ($cargoText -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
            throw "Could not read workspace version from Cargo.toml"
        }
        $buildVersion = $Matches[1]
    }

    $nativeIsArm64 = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq [System.Runtime.InteropServices.Architecture]::Arm64
    $nativeArch = if ($nativeIsArm64) { "arm64" } else { "x64" }
    $targets = switch ($Arch) {
        "native" { @(@{ Arch = $nativeArch; Triple = if ($nativeIsArm64) { "aarch64-pc-windows-msvc" } else { "x86_64-pc-windows-msvc" } }) }
        "x64"    { @(@{ Arch = "x64";   Triple = "x86_64-pc-windows-msvc" }) }
        "arm64"  { @(@{ Arch = "arm64"; Triple = "aarch64-pc-windows-msvc" }) }
        "all"    { @(
            @{ Arch = "x64";   Triple = "x86_64-pc-windows-msvc" },
            @{ Arch = "arm64"; Triple = "aarch64-pc-windows-msvc" }
        ) }
    }

    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "cargo not found in PATH. Install Rust from https://rustup.rs"
    }

    if (-not $SkipTests) {
        Write-Host "`nRunning workspace tests..." -ForegroundColor Cyan
        cargo test --workspace
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }
    }

    $distDir = Join-Path $repoRoot "dist"
    New-Item -ItemType Directory -Force -Path $distDir | Out-Null

    $checksumLines = @()
    foreach ($t in $targets) {
        $triple = $t.Triple
        $label  = $t.Arch
        Write-Host "`nBuilding release for $label ($triple)..." -ForegroundColor Cyan
        rustup target add $triple | Out-Null
        cargo build --release --target $triple -p smooth-shell
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed for $triple. Ensure Visual Studio C++ Build Tools (and ARM64 tools for arm64) are installed."
        }

        $builtExe = Join-Path $repoRoot "target\$triple\release\smoother-ui.exe"
        if (-not (Test-Path $builtExe)) {
            throw "Expected output binary not found at $builtExe"
        }

        if ($label -eq $nativeArch) {
            $psi = [System.Diagnostics.ProcessStartInfo]::new($builtExe, "--version")
            $psi.UseShellExecute = $false
            $psi.RedirectStandardOutput = $true
            $proc = [System.Diagnostics.Process]::Start($psi)
            $reported = $proc.StandardOutput.ReadToEnd().Trim()
            $proc.WaitForExit()
            if ($proc.ExitCode -ne 0) {
                throw "smoother-ui.exe --version exited with code $($proc.ExitCode)"
            }
            $expected = "Smoother UI $buildVersion"
            if ($reported -ne $expected) {
                throw "Version mismatch: binary reported '$reported', expected '$expected'"
            }
            Write-Host "Verified binary version: $reported" -ForegroundColor Green
            Copy-Item -Force $builtExe (Join-Path $distDir "smoother-ui.exe")
        }

        $artifactName = "SmootherUI-v$buildVersion-$label.exe"
        $artifactPath = Join-Path $distDir $artifactName
        Copy-Item -Force $builtExe $artifactPath

        $hash = (Get-FileHash -Path $artifactPath -Algorithm SHA256).Hash.ToLowerInvariant()
        $checksumLines += "$hash  $artifactName"
    }

    $sumsPath = Join-Path $distDir "SHA256SUMS.txt"
    [System.IO.File]::WriteAllText($sumsPath, (($checksumLines -join "`n") + "`n"), [System.Text.UTF8Encoding]::new($false))

    Write-Host "`nRelease artifacts ready in $distDir :" -ForegroundColor Green
    $checksumLines | ForEach-Object { Write-Host "  $_" }
    Write-Host "`nSafe side-by-side test command:" -ForegroundColor Yellow
    Write-Host "  .\dist\smoother-ui.exe --try"
} finally {
    Pop-Location
}
