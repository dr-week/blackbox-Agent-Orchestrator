param(
    [Parameter(Mandatory = $false)]
    [string]$ProjectRoot
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

if ([string]::IsNullOrWhiteSpace($ProjectRoot)) {
    $ProjectRoot = Split-Path -Parent $PSScriptRoot
}

if (-not (Test-Path $ProjectRoot)) {
    throw "Project root does not exist: $ProjectRoot"
}

Push-Location $ProjectRoot

try {
    Write-Host ""
    Write-Host "========================================"
    Write-Host " SECRET SCANNER"
    Write-Host "========================================"
    Write-Host ""

    $PathsToScan = @(
        ".agent-config.json",
        ".blackbox",
        "scripts\conflict-report.ps1",
        "scripts\validate-resolution.ps1",
        ".gitignore",
        "Makefile",
        "TODO.md"
    )

    $Patterns = @(
        "(?i)(API_KEY|SECRET|TOKEN|PASSWORD)\s*=\s*[^\s]+",
        "(?i)bearer\s+[A-Za-z0-9\-._~+/]+=*",
        "(?i)sk-[A-Za-z0-9]{20,}"
    )

    $ExcludedPathPattern = "\\.git\\|\\node_modules\\|\\target\\|\\dist\\"

    $MatchesFound = 0

    $FilesToScan = foreach ($Path in $PathsToScan) {
        if (-not (Test-Path $Path)) {
            Write-Host "[SKIP] Path not found: $Path"
            continue
        }

        $Item = Get-Item $Path

        if ($Item.PSIsContainer) {
            Get-ChildItem `
                -Path $Path `
                -Recurse `
                -File `
                -ErrorAction SilentlyContinue
        }
        else {
            $Item
        }
    }

    foreach ($File in $FilesToScan) {
        if ($File.FullName -match $ExcludedPathPattern) {
            continue
        }

        foreach ($Pattern in $Patterns) {
            $Matches = Select-String `
                -Path $File.FullName `
                -Pattern $Pattern `
                -ErrorAction SilentlyContinue

            foreach ($Match in $Matches) {
                Write-Host "[REVIEW] $($File.FullName):$($Match.LineNumber)"
                Write-Host "         $($Match.Line.Trim())"
                $MatchesFound++
            }
        }
    }

    Write-Host ""

    if ($MatchesFound -gt 0) {
        Write-Host "Found $MatchesFound possible secret reference(s)."
        Write-Host "Review them before committing."
        exit 1
    }

    Write-Host "No obvious secrets found in the selected files."
    exit 0
}
catch {
    Write-Error "Secret scan failed: $($_.Exception.Message)"
    exit 1
}
finally {
    Pop-Location
}

