param(
    [string]$BaseBranch = "master"
)

$ErrorActionPreference = "Stop"

$RootDirectory = Split-Path -Parent $PSScriptRoot
$ReportDirectory = Join-Path $RootDirectory ".conflict-reports"

New-Item `
    -ItemType Directory `
    -Force `
    -Path $ReportDirectory | Out-Null

$CurrentBranch = git branch --show-current

if ([string]::IsNullOrWhiteSpace($CurrentBranch)) {
    throw "Detached HEAD detected."
}

$RepositoryRoot = git rev-parse --show-toplevel

if ($LASTEXITCODE -ne 0) {
    throw "Current directory is not a Git repository."
}

$Timestamp = Get-Date -Format "yyyyMMdd-HHmmss"
$ReportFile = Join-Path $ReportDirectory "conflict-$Timestamp.md"

$Status = git status --short --branch
$UnmergedFiles = git diff --name-only --diff-filter=U
$RecentCommits = git log --oneline --decorate -10

$Report = @"
# Conflict Report

## Repository

- Root: $RepositoryRoot
- Current branch: $CurrentBranch
- Base branch: $BaseBranch
- Generated: $(Get-Date -Format "yyyy-MM-dd HH:mm:ss")

## Git status

` ` ` ` ` `text
$($Status -join "`n")
` ` ` ` ` `

## Unmerged files

"@

if ($UnmergedFiles) {
    foreach ($File in $UnmergedFiles) {
        $Report += "`n- ``$File``"
    }
}
else {
    $Report += "`nNo unmerged files detected."
}

$Report += @"

## Recent commits

` ` `text
$($RecentCommits -join "`n")
` ` `

## Conflict details

"@

foreach ($File in $UnmergedFiles) {
    $Content = Get-Content `
        -Path (Join-Path $RepositoryRoot $File) `
        -Raw

    $Report += @"

### $File

` ` `text
$Content
` ` `

"@
}

$Report += @"

## Required AI response

For each conflicted file:

1. Explain the current change.
2. Explain the incoming change.
3. Identify the likely intended combined behaviour.
4. Flag any dangerous deletion or duplication.
5. Propose a unified diff.
6. List the tests required.
7. Do not commit, stage, push, or continue Git operations.

"@

Set-Content `
    -Path $ReportFile `
    -Value $Report `
    -Encoding UTF8

Write-Host ""
Write-Host "Conflict report created:"
Write-Host $ReportFile

