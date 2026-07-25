---
name: cross-shell-executor
description: Selects and safely executes PowerShell, Git Bash, WSL, Docker-shell and CI commands on Windows without mixing shell syntax or corrupting variables.
---

# Cross-Shell Executor

## Purpose

Use the correct shell for each command.

Supported contexts:

- Windows PowerShell;
- PowerShell 7;
- Git Bash;
- WSL;
- Linux Docker containers;
- Windows GitHub Actions;
- Linux GitHub Actions.

## Default

The default host shell is PowerShell.

Do not use Bash unless the task or file explicitly requires Bash.

## Shell selection

Use PowerShell for:

- Windows paths;
- Windows processes;
- registry;
- services;
- local files;
- Tauri development;
- Git host workflows;
- Docker Desktop commands.

Use Git Bash for:

- lightweight existing `.sh` scripts;
- Unix-like Git utilities;
- scripts known to support Git Bash.

Use WSL for:

- full Linux toolchains;
- Linux package managers;
- Linux filesystem permissions;
- Linux-specific build scripts.

Use Docker shell for:

- commands inside Linux containers.

## Invocation

### PowerShell

Run directly:

```powershell
Get-ChildItem
```

### Git Bash

```powershell
& "$env:ProgramFiles\Git\bin\bash.exe" `
    -lc `
    "git status"
```

### WSL

```powershell
wsl bash -lc `
    "cd /mnt/c/Users/disha/Documents/CODES/dockerBOY/project && npm test"
```

### Docker Linux container

```powershell
docker compose exec service `
    sh -lc `
    "ls -la /app"
```

## Quoting rules

Do not place PowerShell variables inside a double-quoted nested PowerShell
command unless expansion is intended.

Do not escape PowerShell variables with Bash backslashes.

Do not paste tool protocol markup into a shell.

For complex logic, create a script file in the target language.

## File-type rule

* `.ps1` runs with PowerShell.
* `.sh` runs with Git Bash, WSL or Linux.
* `.bat` and `.cmd` run through Windows command processing.
* Makefile execution depends on the configured shell.
* Dockerfile commands run inside the build image.

## Failure-loop rule

When the same command error appears three times:

1. terminate the command;
2. do not repeat it unchanged;
3. identify the active shell;
4. inspect variable expansion;
5. move complex logic into a script;
6. parse or lint the script before rerunning.

## Safety

Do not install WSL distributions or system packages without explicit approval.

Do not modify permanent system-wide environment variables unnecessarily.

Do not change PowerShell execution policy globally.

Do not invoke a shell using untrusted user input.

Do not pass secrets in command-line arguments when a safer secret mechanism
exists.

