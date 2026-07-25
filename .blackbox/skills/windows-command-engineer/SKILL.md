---
name: windows-command-engineer
description: Generates and executes Windows-native PowerShell commands, scripts, paths, environment variables, process operations, and repository workflows without accidentally using Linux shell syntax.
---

# Windows Command Engineer

## Purpose

This repository is developed primarily on Windows.

All commands must be written for Windows PowerShell unless the task explicitly
states that Git Bash, WSL, Linux, Docker shell, or a remote Linux server is
being used.

The default shell is:

```text
Windows PowerShell or PowerShell 7
```

The default operating system is:

```text
Windows 10 or Windows 11
```

The default project path style is:

```text
C:\Users\disha\Documents\CODES\dockerBOY\project-name
```

Do not assume Bash.

---

# Mandatory Shell Detection

Before generating or executing operating-system-specific commands, determine
the command context.

Use this priority:

1. Explicit shell stated by the task
2. Existing terminal or script extension
3. Repository configuration
4. Windows PowerShell as the default

Recognized contexts:

* `.ps1` means PowerShell
* `.bat` or `.cmd` means Command Prompt
* Makefile on this repository means PowerShell-backed Make
* Dockerfile `RUN` syntax depends on the container operating system
* GitHub Actions commands depend on `runs-on`
* WSL paths begin with `/mnt/`
* Windows paths normally begin with a drive letter such as `C:\`

Do not mix commands from different shells in one code block.

---

# Default Command Language

Use PowerShell by default.

Correct:

```powershell
New-Item -ItemType Directory -Force scripts
Copy-Item .env.example .env
Remove-Item build -Recurse -Force
Get-ChildItem -Recurse
Get-Content README.md
Set-Content -Path output.txt -Value $Content
Select-String -Path *.rs -Pattern "unwrap"
```

Incorrect for the default Windows shell:

```bash
mkdir -p scripts
cp .env.example .env
rm -rf build
find . -type f
cat README.md
grep -R "unwrap" .
```

---

# Windows Path Rules

Use Windows-native paths in PowerShell:

```powershell
C:\Users\disha\Documents\CODES\dockerBOY
.\scripts\doctor.ps1
.blackbox\skills\windows-command-engineer\SKILL.md
```

Do not produce paths like:

```text
/home/user/project
~/project
./scripts/tool.sh
/tmp/download
```

unless the task explicitly uses Linux, WSL, Docker Linux containers, or Git
Bash.

When composing paths inside PowerShell, prefer:

```powershell
$Root = Split-Path -Parent $PSScriptRoot
$ConfigPath = Join-Path $Root ".env"
```

Do not manually concatenate paths when `Join-Path` is clearer.

---

# PowerShell Line Continuation

Use the PowerShell backtick only when line continuation is necessary:

```powershell
Invoke-WebRequest `
    -Uri $Url `
    -OutFile $Destination
```

Do not use Bash continuation:

```bash
curl \
  --location \
  "$URL"
```

Prefer one-line commands when they remain readable.

Avoid trailing spaces after a PowerShell backtick because they break line
continuation.

---

# PowerShell Variables

Correct:

```powershell
$ProjectName = "ForgeCore"
$CurrentBranch = git branch --show-current
Write-Host "Branch: $CurrentBranch"
```

Incorrect:

```bash
PROJECT_NAME="ForgeCore"
CURRENT_BRANCH=$(git branch --show-current)
echo "$CURRENT_BRANCH"
```

Use environment variables like this:

```powershell
$env:FORGECORE_MOCK_INSTALLER = "true"
$env:RUST_LOG = "debug"
```

Read environment variables like this:

```powershell
$env:FORGECORE_MOCK_INSTALLER
```

Do not use:

```bash
export FORGECORE_MOCK_INSTALLER=true
echo $FORGECORE_MOCK_INSTALLER
```

---

# Conditional Commands

Correct PowerShell:

```powershell
if (Test-Path ".env") {
    Write-Host ".env exists."
}
else {
    Copy-Item ".env.example" ".env"
}
```

Incorrect Bash:

```bash
if [ -f ".env" ]; then
    echo ".env exists"
fi
```

Check command success using:

```powershell
git fetch origin

if ($LASTEXITCODE -ne 0) {
    throw "Git fetch failed."
}
```

For PowerShell-native commands, use exceptions and:

```powershell
$ErrorActionPreference = "Stop"
```

---

# File and Directory Operations

## Create directory

```powershell
New-Item -ItemType Directory -Force scripts
```

## Create empty file

```powershell
New-Item -ItemType File -Force README.md
```

## Copy file

```powershell
Copy-Item .env.example .env
```

## Copy directory

```powershell
Copy-Item templates destination -Recurse -Force
```

## Move file

```powershell
Move-Item source.txt destination.txt -Force
```

## Delete file

```powershell
Remove-Item temporary.txt -Force
```

## Delete directory

Destructive operation requiring scope verification:

```powershell
Remove-Item build -Recurse -Force
```

Never delete broad paths without printing and validating the target first.

## Read file

```powershell
Get-Content README.md
```

Read as one string:

```powershell
$Content = Get-Content README.md -Raw
```

## Write file

```powershell
Set-Content -Path output.txt -Value $Content -Encoding UTF8
```

## Append content

```powershell
Add-Content -Path README.md -Value $Section
```

## List files

```powershell
Get-ChildItem
Get-ChildItem -Recurse
Get-ChildItem -Force
```

---

# Search Commands

Do not assume `grep`, `sed`, `awk`, or `find` exists.

Use PowerShell:

```powershell
Get-ChildItem -Recurse -File |
    Select-String -Pattern "TODO"
```

Search selected extensions:

```powershell
Get-ChildItem -Recurse -File -Include *.rs,*.ts,*.vue |
    Select-String -Pattern "unwrap\("
```

Find a file:

```powershell
Get-ChildItem -Recurse -File -Filter "Cargo.toml"
```

Replace text safely:

```powershell
$Path = "README.md"
$Content = Get-Content $Path -Raw
$Content = $Content.Replace("Old text", "New text")
Set-Content -Path $Path -Value $Content -Encoding UTF8
```

Do not use `sed -i` unless explicitly running Bash.

---

# Null Output and Redirection

PowerShell null output:

```powershell
git status *> $null
```

Standard output only:

```powershell
git status > $null
```

Error output only:

```powershell
git status 2> $null
```

Do not use:

```bash
>/dev/null 2>&1
```

unless the command is explicitly executing inside Linux.

---

# Command Availability

Before depending on a command, check it:

```powershell
$Command = Get-Command docker -ErrorAction SilentlyContinue

if ($null -eq $Command) {
    throw "Docker was not found in PATH."
}
```

For external tools:

```powershell
git --version
docker --version
docker compose version
node --version
npm --version
cargo --version
```

Do not assume optional Unix utilities are installed.

---

# Windows Executable Resolution

Windows executables may use:

```text
.exe
.cmd
.bat
.ps1
```

Examples:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass `
    -File scripts\doctor.ps1

npm.cmd run build
cargo.exe test
```

Normally, commands such as `npm`, `cargo`, and `git` can be called without the
extension when they are available through PATH.

Use `.cmd` explicitly only when process invocation requires it.

---

# Script Execution Policy

For repository-owned PowerShell scripts, use:

```powershell
powershell.exe `
    -NoProfile `
    -ExecutionPolicy Bypass `
    -File scripts\doctor.ps1
```

Do not instruct the user to permanently weaken the system-wide execution
policy.

Do not use:

```powershell
Set-ExecutionPolicy Unrestricted -Scope LocalMachine
```

Temporary repository-script execution is preferred.

---

# PowerShell Error Handling

Every non-trivial `.ps1` script must begin with:

```powershell
$ErrorActionPreference = "Stop"
```

Use:

```powershell
try {
    # operation
}
catch {
    Write-Error "Operation failed: $($_.Exception.Message)"
    exit 1
}
```

Use `finally` for cleanup:

```powershell
Push-Location $Root

try {
    cargo test
}
finally {
    Pop-Location
}
```

Do not silently continue after failures.

---

# Git Commands on Windows

Git commands themselves are cross-platform, but surrounding shell syntax must
be PowerShell.

Correct:

```powershell
$CurrentBranch = git branch --show-current

if ([string]::IsNullOrWhiteSpace($CurrentBranch)) {
    throw "Detached HEAD detected."
}
```

Incorrect:

```bash
CURRENT_BRANCH=$(git branch --show-current)
```

Use:

```powershell
git status
git fetch --prune origin
git switch -c feat/task-name
git add path\to\file
git commit -m "feat: add feature"
git push -u origin feat/task-name
```

When passing repository paths to Git, forward slashes are also accepted:

```powershell
git add .blackbox/skills/windows-command-engineer/SKILL.md
```

Do not convert valid Git paths unnecessarily.

---

# Active Git Operation Detection

PowerShell implementation:

```powershell
$GitDirectory = git rev-parse --git-dir

$Operations = @{
    Merge      = Join-Path $GitDirectory "MERGE_HEAD"
    CherryPick = Join-Path $GitDirectory "CHERRY_PICK_HEAD"
    Revert     = Join-Path $GitDirectory "REVERT_HEAD"
    Rebase1    = Join-Path $GitDirectory "rebase-merge"
    Rebase2    = Join-Path $GitDirectory "rebase-apply"
}

foreach ($Operation in $Operations.GetEnumerator()) {
    if (Test-Path $Operation.Value) {
        throw "Active Git operation detected: $($Operation.Key)"
    }
}
```

Do not use Bash file tests.

---

# Makefile Rules on Windows

When a Makefile invokes PowerShell, use:

```makefile
.PHONY: doctor

doctor:
	powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/doctor.ps1
```

Command lines below Make targets must begin with a real Tab.

For multi-step logic, prefer calling a `.ps1` file instead of embedding complex
PowerShell inside the Makefile.

Good:

```makefile
sync:
	powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/git-sync.ps1
```

Avoid large shell expressions inside Make:

```makefile
sync:
	CURRENT=$$(git branch --show-current); ...
```

Do not use Unix-only Make commands such as:

```makefile
mkdir -p
rm -rf
cp -r
test -f
grep
sed
```

unless Make is explicitly running through Git Bash or WSL.

---

# Docker Rules on Windows

Host commands use PowerShell:

```powershell
docker compose up -d
docker compose down
docker compose ps
docker compose logs --tail 100
docker compose config --quiet
```

Commands executed inside a Linux container may use Linux syntax:

```powershell
docker compose exec postgres sh -lc "ls -la /var/lib/postgresql/data"
```

The Linux command is allowed because it runs inside a Linux container.

Clearly separate host commands from container commands.

Do not assume `localhost` from inside a container points to the Windows host.

Use `host.docker.internal` where appropriate for Docker Desktop.

---

# Windows Service and Process Rules

List processes:

```powershell
Get-Process
Get-Process -Name "ForgeCore" -ErrorAction SilentlyContinue
```

Stop a process only after confirming the target:

```powershell
$Process = Get-Process -Name "ForgeCore" -ErrorAction SilentlyContinue

if ($null -ne $Process) {
    $Process | Stop-Process
}
```

Find executable:

```powershell
Get-Command code -ErrorAction SilentlyContinue
```

Do not use:

```bash
ps aux
kill -9
which code
```

---

# Windows Networking Rules

Check a port:

```powershell
Get-NetTCPConnection -LocalPort 5810 -ErrorAction SilentlyContinue
```

Fallback when administrative access is unavailable:

```powershell
netstat -ano | Select-String ":5810"
```

Test a TCP endpoint:

```powershell
Test-NetConnection localhost -Port 5810
```

Test HTTP:

```powershell
Invoke-WebRequest -Uri "http://localhost:3000/health"
```

For JSON APIs:

```powershell
Invoke-RestMethod `
    -Method Get `
    -Uri "http://localhost:3000/api/v1/apps"
```

Do not use `curl` syntax that depends on Bash flags unless you are certain that
the real curl executable is being called.

PowerShell aliases can behave differently.

When true curl is required, call:

```powershell
curl.exe --fail --location "https://example.com/file"
```

---

# Archive Rules

Create a ZIP:

```powershell
Compress-Archive `
    -Path ".\dist\*" `
    -DestinationPath ".\release.zip" `
    -Force
```

Extract a ZIP:

```powershell
Expand-Archive `
    -Path ".\release.zip" `
    -DestinationPath ".\release" `
    -Force
```

Do not use:

```bash
tar -xzf
unzip
zip -r
```

unless the archive type or explicit environment requires those tools.

---

# Windows User Directories

Use system APIs or environment variables.

Examples:

```powershell
$env:USERPROFILE
$env:LOCALAPPDATA
$env:APPDATA
$env:TEMP
```

Build paths safely:

```powershell
$ForgeRoot = Join-Path $env:LOCALAPPDATA "ForgeCore"
```

Do not hard-code another user's home directory.

The known development workspace may use:

```text
C:\Users\disha\Documents\CODES\dockerBOY
```

but reusable scripts must derive user-specific folders dynamically.

---

# Command Presentation Rules

When giving commands to the user:

1. State the required terminal once.
2. Use one shell per code block.
3. Label PowerShell blocks as `powershell`.
4. Do not include Bash prompt symbols such as `$`.
5. Do not include PowerShell prompt text such as `PS C:\>`.
6. Use complete commands.
7. Keep commands copy-paste ready.
8. Explain destructive commands before showing them.
9. Do not combine unrelated actions into one long command.
10. Prefer step-by-step commands over shell tricks.

Correct:

```powershell
cd C:\Users\disha\Documents\CODES\dockerBOY\project
git status
git fetch origin
```

Incorrect:

```text
$ cd ~/project && git status && git fetch origin
```

---

# Translation Table

Use this table when converting Linux instructions into PowerShell.

| Linux or Bash       | Windows PowerShell                                        |
| ------------------- | --------------------------------------------------------- |
| `pwd`               | `Get-Location`                                            |
| `ls`                | `Get-ChildItem`                                           |
| `ls -la`            | `Get-ChildItem -Force`                                    |
| `cat file`          | `Get-Content file`                                        |
| `touch file`        | `New-Item -ItemType File file`                            |
| `mkdir -p dir`      | `New-Item -ItemType Directory -Force dir`                 |
| `cp source dest`    | `Copy-Item source dest`                                   |
| `cp -r source dest` | `Copy-Item source dest -Recurse`                          |
| `mv source dest`    | `Move-Item source dest`                                   |
| `rm file`           | `Remove-Item file`                                        |
| `rm -rf dir`        | `Remove-Item dir -Recurse -Force`                         |
| `grep pattern file` | `Select-String -Pattern "pattern" -Path file`             |
| `grep -R pattern .` | `Get-ChildItem -Recurse -File \| Select-String "pattern"` |
| `find . -name x`    | `Get-ChildItem -Recurse -Filter x`                        |
| `which command`     | `Get-Command command`                                     |
| `export A=value`    | `$env:A = "value"`                                        |
| `echo $A`           | `$env:A`                                                  |
| `VAR=value`         | `$Var = "value"`                                          |
| `$(command)`        | `$Value = command`                                        |
| `/dev/null`         | `$null`                                                   |
| `source .env`       | Parse explicitly; do not execute `.env` blindly           |
| `chmod +x`          | Not normally required for `.ps1`                          |
| `kill PID`          | `Stop-Process -Id PID`                                    |
| `ps aux`            | `Get-Process`                                             |
| `curl URL`          | `Invoke-WebRequest` or `curl.exe`                         |
| `unzip file.zip`    | `Expand-Archive`                                          |
| `zip -r`            | `Compress-Archive`                                        |

---

# Allowed Exceptions

Linux commands are allowed only when the execution environment is explicitly:

* WSL;
* Git Bash;
* a Linux Docker container;
* a Linux GitHub Actions runner;
* a remote Linux server;
* a `.sh` script;
* a Linux CI environment.

When using an exception, state the execution context:

```text
Run this inside the Linux container:
```

or:

```text
Run this in Git Bash:
```

Never present a Linux command as a normal Windows PowerShell command.

---

# Validation Before Returning Commands

Before returning any command, verify:

* Is this PowerShell syntax?
* Are paths Windows-compatible?
* Are environment variables written as `$env:NAME`?
* Are conditions PowerShell-compatible?
* Are file operations PowerShell-native?
* Is null redirection using `$null`?
* Is command substitution removed?
* Is the command safe to paste?
* Is the execution context stated?
* Does the command depend on an optional Unix utility?

If any answer is wrong, correct the command before returning it.

---

# Failure Reporting

When a Windows command fails, report:

```text
COMMAND FAILED

Shell:
PowerShell

Command:
<exact command>

Error:
<exact error>

Likely cause:
<small factual explanation>

Safe correction:
<exact PowerShell command>
```

Do not replace a failed PowerShell command with random Bash alternatives.

---

# Definition of Done

The Windows command task is complete only when:

* every host command is PowerShell-compatible;
* no accidental Bash syntax remains;
* paths are valid on Windows;
* required tools are checked;
* destructive commands are bounded;
* scripts use proper error handling;
* commands are copy-paste ready;
* Linux commands are clearly identified as running inside Linux.

