$SkillFile = ".blackbox\skills\major-workflow-orchestrator\SKILL.md"

if (-not (Test-Path $SkillFile)) {
    throw "Missing skill file: $SkillFile"
}

$Content = Get-Content $SkillFile -Raw

if ($Content -notmatch "(?m)^name:\s*major-workflow-orchestrator\s*$") {
    throw "Invalid skill name."
}

if ($Content -notmatch "(?m)^description:\s*.+$") {
    throw "Missing skill description."
}

Write-Host "[PASS] major-workflow-orchestrator"

