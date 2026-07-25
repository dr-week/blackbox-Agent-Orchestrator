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
    Write-Host " WINDOWS TASK"
    Write-Host "========================================"
    Write-Host ""

    # Add deterministic commands here.

    Write-Host ""
    Write-Host "Task completed successfully."
}
catch {
    Write-Error "Task failed: $($_.Exception.Message)"
    exit 1
}
finally {
    Pop-Location
}

