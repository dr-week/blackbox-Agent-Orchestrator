$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$RootDirectory = Split-Path -Parent $PSScriptRoot
$SkillsDirectory = Join-Path $RootDirectory ".blackbox\skills"

$Skills = @(
    @{
        Name = "frontend-design"
        SkillUrl = "https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/SKILL.md"
        LicenseUrl = "https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/LICENSE.txt"
        SourceRepository = "https://github.com/anthropics/skills"
        SourcePath = "skills/frontend-design"
    },
    @{
        Name = "web-design-guidelines"
        SkillUrl = "https://raw.githubusercontent.com/vercel-labs/agent-skills/main/skills/web-design-guidelines/SKILL.md"
        LicenseUrl = "https://raw.githubusercontent.com/vercel-labs/agent-skills/main/LICENSE"
        SourceRepository = "https://github.com/vercel-labs/agent-skills"
        SourcePath = "skills/web-design-guidelines"
    },
    @{
        Name = "frontend-design-review"
        SkillUrl = "https://raw.githubusercontent.com/microsoft/skills/main/.github/skills/frontend-design-review/SKILL.md"
        LicenseUrl = "https://raw.githubusercontent.com/microsoft/skills/main/LICENSE"
        SourceRepository = "https://github.com/microsoft/skills"
        SourcePath = ".github/skills/frontend-design-review"
    }
)

function Invoke-SafeDownload {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Url,

        [Parameter(Mandatory = $true)]
        [string]$Destination
    )

    $TemporaryFile = "$Destination.tmp"

    if (Test-Path $TemporaryFile) {
        Remove-Item $TemporaryFile -Force
    }

    Invoke-WebRequest `
        -Uri $Url `
        -OutFile $TemporaryFile `
        -Headers @{
            "Cache-Control" = "no-cache"
            "User-Agent" = "ForgeCore-Skill-Installer"
        }

    if (-not (Test-Path $TemporaryFile)) {
        throw "Download did not create a file: $Url"
    }

    if ((Get-Item $TemporaryFile).Length -eq 0) {
        Remove-Item $TemporaryFile -Force
        throw "Downloaded file is empty: $Url"
    }

    Move-Item `
        -Path $TemporaryFile `
        -Destination $Destination `
        -Force
}

function Test-SkillFile {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Path,

        [Parameter(Mandatory = $true)]
        [string]$ExpectedName
    )

    $Content = Get-Content $Path -Raw

    if ($Content -notmatch "(?m)^---\s*$") {
        throw "Missing YAML frontmatter: $Path"
    }

    $EscapedName = [regex]::Escape($ExpectedName)

    if ($Content -notmatch "(?m)^name:\s*$EscapedName\s*$") {
        throw "Skill name does not match directory '$ExpectedName': $Path"
    }

    if ($Content -notmatch "(?m)^description:\s*.+$") {
        throw "Skill description is missing: $Path"
    }
}

New-Item `
    -ItemType Directory `
    -Force `
    -Path $SkillsDirectory | Out-Null

foreach ($Skill in $Skills) {
    $SkillName = $Skill.Name
    $DestinationDirectory = Join-Path $SkillsDirectory $SkillName
    $SkillFile = Join-Path $DestinationDirectory "SKILL.md"
    $LicenseFile = Join-Path $DestinationDirectory "LICENSE.txt"
    $SourceFile = Join-Path $DestinationDirectory "SOURCE.md"

    Write-Host ""
    Write-Host "Installing skill: $SkillName"

    New-Item `
        -ItemType Directory `
        -Force `
        -Path $DestinationDirectory | Out-Null

    if (Test-Path $SkillFile) {
        $BackupFile = Join-Path $DestinationDirectory "SKILL.md.backup"

        Copy-Item `
            -Path $SkillFile `
            -Destination $BackupFile `
            -Force

        Write-Host "Backup created: $BackupFile"
    }

    Invoke-SafeDownload `
        -Url $Skill.SkillUrl `
        -Destination $SkillFile

    Test-SkillFile `
        -Path $SkillFile `
        -ExpectedName $SkillName

    try {
        Invoke-SafeDownload `
            -Url $Skill.LicenseUrl `
            -Destination $LicenseFile
    }
    catch {
        Write-Warning "License download failed for $SkillName."
        Write-Warning $_.Exception.Message
    }

    $SourceContent = @"
# Upstream Source

- Skill: $SkillName
- Repository: $($Skill.SourceRepository)
- Source path: $($Skill.SourcePath)
- Skill URL: $($Skill.SkillUrl)
- Downloaded: $(Get-Date -Format "yyyy-MM-dd HH:mm:ss zzz")

This directory contains an upstream open-source agent skill.

Review the upstream repository and included license before redistributing or
modifying the skill.
"@

    Set-Content `
        -Path $SourceFile `
        -Value $SourceContent `
        -Encoding UTF8

    Write-Host "Installed: $SkillFile"
}

Write-Host ""
Write-Host "Installed UI/UX skills:"

Get-ChildItem `
    -Path $SkillsDirectory `
    -Directory |
    Where-Object {
        $_.Name -in $Skills.Name
    } |
    Select-Object Name, FullName

Write-Host ""
Write-Host "Restart Blackbox and run:"
Write-Host "/skill list"
