$ErrorActionPreference = "Stop"

$RootDirectory = Split-Path -Parent $PSScriptRoot
Push-Location $RootDirectory

try {
    $Failures = 0

    Write-Host ""
    Write-Host "========================================"
    Write-Host " RESOLUTION VALIDATOR"
    Write-Host "========================================"
    Write-Host ""

    $UnmergedFiles = git diff --name-only --diff-filter=U

    if ($UnmergedFiles) {
        Write-Host "[FAIL] Git still contains unmerged files:"

        $UnmergedFiles | ForEach-Object {
            Write-Host " - $_"
        }

        $Failures++
    }
    else {
        Write-Host "[PASS] No unmerged Git entries."
    }

    $TrackedFiles = git ls-files

    $MarkerMatches = @()

    foreach ($File in $TrackedFiles) {
        if (-not (Test-Path $File)) {
            continue
        }

        $Matches = Select-String `
            -Path $File `
            -Pattern "^(<<<<<<<|=======|>>>>>>>)" `
            -ErrorAction SilentlyContinue

        if ($Matches) {
            $MarkerMatches += $Matches
        }
    }

    if ($MarkerMatches.Count -gt 0) {
        Write-Host "[FAIL] Conflict markers remain:"

        foreach ($Match in $MarkerMatches) {
            Write-Host " - $($Match.Path):$($Match.LineNumber)"
        }

        $Failures++
    }
    else {
        Write-Host "[PASS] No conflict markers remain."
    }

    if (
        (Test-Path "compose.yml") -or
        (Test-Path "docker-compose.yml")
    ) {
        docker compose config --quiet

        if ($LASTEXITCODE -eq 0) {
            Write-Host "[PASS] Docker Compose configuration is valid."
        }
        else {
            Write-Host "[FAIL] Docker Compose configuration is invalid."
            $Failures++
        }
    }

    if (Test-Path "package.json") {
        npm test -- --run

        if ($LASTEXITCODE -eq 0) {
            Write-Host "[PASS] Frontend tests passed."
        }
        else {
            Write-Host "[FAIL] Frontend tests failed."
            $Failures++
        }
    }

    if (Test-Path "Cargo.toml") {
        cargo check

        if ($LASTEXITCODE -eq 0) {
            Write-Host "[PASS] Rust checks passed."
        }
        else {
            Write-Host "[FAIL] Rust checks failed."
            $Failures++
        }
    }

    Write-Host ""

    if ($Failures -gt 0) {
        Write-Host "Validation failed with $Failures problem(s)."
        exit 1
    }

    Write-Host "Resolution validation passed."
    exit 0
}
finally {
    Pop-Location
}

