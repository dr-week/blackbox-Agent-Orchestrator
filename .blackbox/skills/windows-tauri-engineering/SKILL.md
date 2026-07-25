---
name: windows-tauri-engineering
description: Governs deterministic implementation, troubleshooting, testing, and validation for Tauri v2, Rust, Vue 3, TypeScript, Pinia, SQLite, and PowerShell engineering tasks on Windows.
---

# Windows Tauri Engineering and Deterministic Validation

## Compact Instruction

Before executing commands or editing files, classify the task, declare writable file scope, and inspect the exact error location. Use PowerShell-native commands only. Never run nested `powershell -Command` from PowerShell unless necessary. Never describe an issue as pre-existing without a verified baseline. Never claim tests ran when compilation prevented test execution. After every logical Rust patch, run `cargo fmt --check` and `cargo check --message-format=short`. Report observed facts, changes, validations, blockers, unverified assumptions, and exactly one next PowerShell command.

## Purpose

This skill governs implementation, troubleshooting, testing, and validation for the Blackbox Agent Orchestrator repository.

The project is Windows-first and uses:

- Tauri v2
- Rust
- Vue 3
- TypeScript
- Pinia
- SQLite
- PowerShell
- Git worktrees
- Provider integrations
- VS Code patch application

The agent must prefer deterministic inspection and command evidence over assumptions.

## Core Rule

Never claim that a problem is fixed, a test passed, a build succeeded, or an error is pre-existing unless command output proves it.

Confidence is not evidence.

## Required Workflow

For every engineering task, follow this order:

1. Identify the task type.
2. Identify the exact files involved.
3. Inspect the relevant code.
4. Record observed facts.
5. Separate hypotheses from facts.
6. Make the smallest safe change.
7. Run the narrowest applicable validation.
8. Inspect the complete command output.
9. Continue only after the current blocker is understood.
10. Report verified status without exaggeration.

Do not skip directly from an error message to a broad architectural rewrite.

## Task Classification

Before changing code, classify the task as one of:

- Compilation repair
- Unit test implementation
- Runtime troubleshooting
- Frontend type-check repair
- Integration implementation
- Refactoring
- Read-only review
- Configuration repair
- Asset repair

State the classification before editing.

## File Ownership

Before writing, declare the proposed file scope.

**Example:**

```
Task: Rust compilation repair

Writable files:
- orchestrator-app/src-tauri/src/provider/error.rs
- orchestrator-app/src-tauri/src/provider/mock.rs

Read-only files:
- all other repository files
```

Do not modify files outside the declared scope without reporting why the scope must change.

Builder and Tester agents may write only within assigned, non-overlapping scopes.

Planner, Architect, Reviewer, Judge, and Release Reviewer remain read-only.

No agent may commit or push.

## Evidence Labels

Every diagnosis must use these concepts correctly.

### Observed

Directly supported by code or command output.

**Example:**

```
Observed: cargo check reports E0716 in provider/mock.rs at line 119.
```

### Hypothesis

A possible explanation that still requires inspection.

**Example:**

```
Hypothesis: the icon contains malformed image data despite having a valid ICO header.
```

### Verified

Confirmed by an applicable command.

**Example:**

```
Verified: cargo check exited with code 0 after the patch.
```

### Blocked

Validation could not reach the requested test because an earlier stage failed.

**Example:**

```
Blocked: unit tests did not execute because the crate failed to compile.
```

Never describe a compiler failure as a failed unit test run when no tests executed.

## Prohibited Claims

Do not say any of the following without evidence:

- "Pre-existing issue"
- "Dependency issue"
- "Environment issue"
- "All tests passed"
- "Build is fixed"
- "Icon is valid"
- "Function was removed"
- "This file is missing intentionally"
- "The error is unrelated to my patch"

To call an issue pre-existing, one of these must be available:

- A clean baseline build from before the patch
- A Git commit known to reproduce the failure
- A worktree containing the unmodified baseline
- A verified diff proving the edited files could not affect the error

Otherwise say:

```
The error was present in the current working tree. Its history has not been verified.
```

## PowerShell Rules

PowerShell is the default shell.

Never mix Bash commands into PowerShell examples.

**Avoid:**

```bash
grep
sed
cat
rm -rf
2>nul
```

**Use:**

```powershell
Select-String
Get-Content
Remove-Item
2>$null
```

Do not start another PowerShell process from an existing PowerShell session unless process isolation is specifically required.

**Avoid:**

```powershell
powershell -Command "... $_ ..."
```

The outer PowerShell session can expand `$` variables before the inner process receives them.

Run PowerShell commands directly:

```powershell
[System.IO.File]::ReadAllBytes('.\icons\icon.ico') |
    Select-Object -First 8 |
    ForEach-Object { '{0:X2}' -f $_ }
```

When an inner PowerShell process is unavoidable, use a script file or carefully escaped single-quoted command content.

Do not rely on `&&` and `||` for repository instructions. Prefer explicit exit-code checks:

```powershell
cargo check

if ($LASTEXITCODE -ne 0) {
    throw "cargo check failed with exit code $LASTEXITCODE"
}
```

Use Windows paths and `Join-Path` where appropriate.

## Command Inspection

Before editing a reported line, print the surrounding source.

```powershell
$path = '.\src\lib.rs'
$lines = Get-Content $path

for ($i = 190; $i -le 230; $i++) {
    '{0,4}: {1}' -f ($i + 1), $lines[$i]
}
```

Search with PowerShell:

```powershell
Select-String `
    -Path .\src\*.rs, .\src\**\*.rs `
    -Pattern 'generate_ui_with_stitch|\.lock\(|\.await'
```

Do not patch a line based only on a summarized error table.

## Rust Compilation Workflow

Use this sequence:

```powershell
Set-Location .\orchestrator-app\src-tauri

cargo fmt --check
cargo check --message-format=short
```

While compilation is failing, prefer `cargo check` over repeated `cargo test` runs.

After compilation succeeds:

```powershell
cargo test
```

Do not claim unit tests ran unless Cargo reached test execution.

Capture output when diagnosis is not obvious:

```powershell
cargo check --message-format=short 2>&1 |
    Tee-Object -FilePath .\cargo-check.log
```

Extract diagnostics:

```powershell
Select-String `
    -Path .\cargo-check.log `
    -Pattern 'error\[|error:|warning:'
```

Report both:

- Number of compiler diagnostics
- Number of distinct root causes identified

Do not assume every diagnostic represents a separate root cause.

## Rust Async and SQLite Safety

Never hold any of these across `.await`:

- `std::sync::MutexGuard`
- SQLite connection guards
- SQLite transactions
- Prepared statements
- Row iterators
- Borrowed database values tied to a connection

**Unsafe pattern:**

```rust
let conn = state.conn.lock().map_err(to_error)?;
let task = load_task(&conn)?;
let response = provider.execute(task).await?;
save_response(&conn, &response)?;
```

**Safe pattern:**

```rust
let task = {
    let conn = state.conn.lock().map_err(to_error)?;
    load_task(&conn)?
};

let response = provider.execute(task).await?;

{
    let conn = state.conn.lock().map_err(to_error)?;
    save_response(&conn, &response)?;
}
```

Before applying this fix, inspect the entire function and identify every value borrowing from the connection.

Do not fix `Send` errors with:

- `unsafe`
- forced trait implementations
- leaking the guard
- wrapping the existing guard in `spawn_blocking`
- changing Tauri command behavior without understanding state ownership

## Serde Error Handling

When a type appears inside another type deriving `Serialize` or `Deserialize`, verify every nested field is serializable.

**Example:**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderError {
    pub category: ErrorCategory,
    pub message: String,
}
```

Do not add `Copy` to an enum automatically.

Use `Copy` only when:

- Every field supports `Copy`
- `Copy` semantics are appropriate
- The enum does not own heap data
- The behavior is intentional

Otherwise use `.clone()` at the specific ownership boundary.

## Temporary Borrow Errors

Do not store references to temporary formatted strings.

**Unsafe:**

```rust
let chunks = [
    "starting",
    &format!("agent '{}'", request.agent_id),
];
```

**Safe owned version:**

```rust
let chunks = vec![
    "starting".to_string(),
    format!("agent '{}'", request.agent_id),
];
```

**Alternative borrowed version:**

```rust
let agent_description = format!("agent '{}'", request.agent_id);

let chunks = [
    "starting",
    agent_description.as_str(),
];
```

Prefer owned strings for asynchronous or streaming provider code.

## Missing Functions

When a call references a missing function:

1. Search the entire repository.
2. Inspect all call sites.
3. Inspect module exports.
4. Inspect Git history when available.
5. Determine the required signature.
6. Determine whether the integration is optional.
7. Implement or explicitly disable it.

**Search example:**

```powershell
Get-ChildItem -Recurse -File |
    Select-String -Pattern 'generate_ui_with_stitch'
```

Do not create a fake success implementation.

An unimplemented integration must return an explicit error:

```rust
Err(StitchError::NotConfigured)
```

Do not silently return empty generated content.

## Compile-Time Included Files

Treat `include_str!` and `include_bytes!` as hard compile-time dependencies.

Do not create an empty file merely to make compilation pass unless the empty file is valid repository behavior.

Inspect:

- Why the file is needed
- Whether it belongs in source control
- Whether it contains local state
- Whether the feature is optional
- Whether runtime loading is more appropriate

For optional local files, prefer runtime loading:

```rust
fn load_optional_design(path: &Path) -> Result<Option<String>, std::io::Error> {
    if !path.exists() {
        return Ok(None);
    }

    std::fs::read_to_string(path).map(Some)
}
```

Do not expose or commit secrets from `.local/` or runtime data from `.forgecore-state/`.

## Icon Validation

The first four ICO bytes:

```
00 00 01 00
```

confirm only the ICO container header.

They do not prove:

- Directory entries are valid
- Image offsets are valid
- Image sizes are valid
- Embedded PNG or bitmap data can be decoded
- Tauri can package the icon

Validate the full icon by decoding it:

```powershell
Add-Type -AssemblyName System.Drawing

$iconPath = (Resolve-Path '.\icons\icon.ico').Path
$stream = [System.IO.File]::OpenRead($iconPath)

try {
    $icon = [System.Drawing.Icon]::new($stream)
    $bitmap = $icon.ToBitmap()

    [pscustomobject]@{
        Width  = $bitmap.Width
        Height = $bitmap.Height
    }
}
finally {
    if ($null -ne $bitmap) {
        $bitmap.Dispose()
    }

    if ($null -ne $icon) {
        $icon.Dispose()
    }

    $stream.Dispose()
}
```

If decoding fails, regenerate the Tauri icon set from a real square PNG:

```powershell
Set-Location .\orchestrator-app
npm run tauri icon .\assets\source-icon.png
```

Do not rename a PNG file to `.ico`.

## Frontend Validation

Use the package scripts defined by the repository.

```powershell
Set-Location .\orchestrator-app

npm ci
npm run type-check
npm run test
npm run build
```

Do not replace `npm run build` with `npx vite build` and claim the full project build passed.

`npx vite build` may bypass:

- Vue TypeScript checking
- Repository wrapper scripts
- Pre-build validation
- Environment validation

Report them separately:

```
Vite bundling: passed
Vue TypeScript validation: failed
Repository npm build script: failed
```

Do not upgrade TypeScript, `vue-tsc`, Vite, Tauri, or Rust dependencies solely from an error summary.

First inspect:

```powershell
Get-Content .\package.json
npm ls typescript vue-tsc vite
npm run type-check
```

A package version change requires:

- Compatibility evidence
- Lockfile update
- Type-check
- Tests
- Build

## Vue Code Rules

All Vue components must use:

```vue
<script setup lang="ts">
</script>
```

Use Pinia for shared state.

For task state:

```ts
import { storeToRefs } from 'pinia'
import { useTasksStore } from '@/stores/tasks'

const tasksStore = useTasksStore()
const { tasks } = storeToRefs(tasksStore)
```

Use scoped styles only:

```vue
<style scoped>
</style>
```

Do not use:

- Vue 2 Options API
- Global component CSS
- Direct mutation that bypasses Pinia actions
- Monolithic components for unrelated responsibilities

## Testing Rules

Unit tests must test behavior, not implementation trivia.

**For Rust:**

- Test pure helpers separately.
- Test error mapping.
- Test provider request and response serialization.
- Test database operations using isolated temporary databases.
- Avoid real network providers in unit tests.
- Use deterministic mock providers.
- Do not share mutable global test state.

**For Vue:**

- Test Pinia actions and state transitions.
- Mount components with a testing Pinia.
- Mock Tauri commands at the adapter boundary.
- Avoid tests dependent on local credentials or filesystem state.

A new unit test is not complete until it has been run.

## Patch Discipline

Prefer focused patches.

After each logical patch:

```powershell
cargo fmt --check
cargo check --message-format=short
```

Do not combine these unrelated changes in one patch:

- Rust ownership repair
- Stitch integration implementation
- Icon regeneration
- Frontend dependency upgrades
- UI redesign

Each patch should have:

- One purpose
- Declared file scope
- Risks
- Validation command
- Actual output summary

## Git Safety

Before editing:

```powershell
git status --short
git diff --stat
```

Do not discard unrelated local changes.

Do not use:

```powershell
git reset --hard
git clean -fd
```

unless the human explicitly requests destructive cleanup.

Never stage or commit:

- `.local/`
- `.forgecore-state/`
- credentials
- provider tokens
- encryption keys
- generated logs
- machine-specific configuration

## Stuck Detection

An agent is considered stuck when it:

- Repeats the same command without new evidence
- Produces "Thinking..." indefinitely
- Re-runs an expensive build without addressing the error
- Changes topics before validating the current fix
- Reports summaries without raw command evidence
- Asks whether to make a plan instead of diagnosing the blocker

When stuck:

1. Stop the current command.
2. Record the last complete output.
3. Identify the first compiler or runtime error.
4. Inspect the exact source location.
5. Make one bounded change.
6. Run the narrow validation again.

Do not continue generating speculative summaries.

## Required Status Report

Every engineering response must end with this structure:

```
Observed:
- Facts directly supported by code or output.

Changed:
- Exact files modified.
- Brief description of each change.

Validated:
- Commands that completed successfully.
- Exit codes when available.

Blocked:
- First unresolved error.
- Exact file and line when available.

Not verified:
- Claims that still require command evidence.

Next command:
- One exact PowerShell command.
```

## Success Gate

The agent may say "completed" only when all required validations for the task have run successfully.

**For Rust backend changes:**

```powershell
cargo fmt --check
cargo check
cargo test
```

**For Vue frontend changes:**

```powershell
npm run type-check
npm run test
npm run build
```

**For Tauri application changes:**

```powershell
cargo test
npm run type-check
npm run test
npm run build
npm run tauri build
```

Use `npm run tauri dev` only for development runtime verification.

Do not claim production packaging works unless `npm run tauri build` succeeds.

## Final Principle

Inspect first.

Patch narrowly.

Validate deterministically.

Report only what the evidence proves.

