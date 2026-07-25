# Windows Command Rules

## Default Environment

- Operating system: Windows
- Shell: PowerShell
- Path separator: backslash for host paths
- Script type: `.ps1`
- Development workspace:
  `C:\Users\disha\Documents\CODES\dockerBOY`

## Forbidden by Default

Do not use these for Windows host instructions:

- `mkdir -p`
- `rm -rf`
- `cp`
- `mv`
- `cat`
- `grep`
- `sed`
- `awk`
- `find`
- `touch`
- `chmod`
- `which`
- `export`
- `source`
- `/dev/null`
- `$(command)`
- Bash `if [ ... ]`
- Bash `&&` command workflows
- Bash multiline continuation with `\`
- Linux home paths such as `~/`
- Linux temporary paths such as `/tmp`

## Required Alternatives

Use:

- `New-Item`
- `Remove-Item`
- `Copy-Item`
- `Move-Item`
- `Get-Content`
- `Select-String`
- `Get-ChildItem`
- `Get-Command`
- `$env:NAME`
- `$null`
- PowerShell `if (...)`
- `.ps1` scripts
- `Join-Path`
- `Test-Path`

## Context Separation

Windows host command:

```powershell
docker compose up -d
```

Linux command inside a container:

```powershell
docker compose exec service sh -lc "ls -la /app"
```

The inner Linux command is permitted because its execution context is explicit.

## Makefile Policy

Makefile targets must call PowerShell scripts for non-trivial logic:

```makefile
target:
	powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/task.ps1
```

Do not embed Unix shell workflows in Makefile targets.

## Infinite Error Prevention

When a recursive pipeline produces the same error more than three times:

1. Terminate the command immediately.
2. Do not retry it unchanged.
3. Inspect whether `$_` was removed or escaped (e.g., `\.FullName` instead of `$_.FullName`).
4. Replace the inline pipeline with a `.ps1` script.
5. Restrict the scan to required directories only — never scan the entire repository recursively without exclusions.
6. Validate the script with the PowerShell parser before running it.
7. If the command repeats the same error more than three times, stop it immediately and report the malformed command.

## Output Policy

Every command block must be copy-paste ready for the stated shell.

Never mix PowerShell and Bash in one code block.

