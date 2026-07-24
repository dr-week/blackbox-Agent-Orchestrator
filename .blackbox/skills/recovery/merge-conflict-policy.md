# Merge Conflict Policy

## Conflict detection

When `git rebase origin/master` or `git merge origin/master` produces conflicts:

```cmd
git status
git diff --name-only --diff-filter=U
```

## Conflict ownership

### Amit Shah may resolve only when

- The conflict is inside its allowed files
- The task contract clearly defines the intended result
- No protected subsystem is involved
- The resolution does not require architecture decisions
- Relevant tests can prove the result

### Amit Shah must stop when the conflict affects

- Rust orchestration
- Tauri IPC
- WebSocket protocols
- Database migrations
- Git execution
- Patch application
- Security
- Shared manifests
- Lockfiles
- CI workflows
- Architecture documents owned by Modi

Required response:

```text
HALT: MERGE CONFLICT REQUIRES MODI REVIEW
```

### Modi resolves

- Architectural conflicts
- Database conflicts
- Protocol conflicts
- Shared type conflicts
- Manifest conflicts
- Lockfile conflicts
- Conflicts involving changes from two valid implementations

### Human approval required when

- Both sides changed product behaviour
- A migration order changes
- Security permissions change
- A conflict resolution deletes working code
- A force push would be necessary
- Tests cannot prove which result is correct

## Resolution steps

### Step 1 — Inspect the conflict

```cmd
git status
git diff --name-only --diff-filter=U
```

### Step 2 — Open in editor

```cmd
code .
```

### Step 3 — Understand both sides

```cmd
git show origin/master:path/to/file     # master version
git show HEAD:path/to/file              # task version
git log --oneline -- path/to/file       # recent history
```

### Step 4 — Apply the correct final code

Remove all conflict markers:

```text
<<<<<<<
=======
>>>>>>>
```

Verify none remain:

```cmd
git grep -n "<<<<<<<"
git grep -n "======="
git grep -n ">>>>>>>"
```

Note: `=======` may appear in legitimate documentation. Inspect each result.

### Step 5 — Stage resolved files

```cmd
git add path\to\resolved-file
git status
git diff --cached
```

### Step 6 — Continue or abort

For rebase:

```cmd
git rebase --continue
```

If uncertain:

```cmd
git rebase --abort
```

Do not use `git rebase --skip` unless Modi explicitly confirms the entire commit should be discarded.

### Step 7 — Run tests

```cmd
npm run typecheck
npm run test
npm run build
```

For Rust:

```cmd
cargo fmt -- --check
cargo clippy -- -D warnings
cargo test
```

### Step 8 — Inspect final result

```cmd
git status --short
git diff --check
git diff origin/master...HEAD
```

Do not push while conflicts remain.

## Conflict statuses

Use these sub-statuses for tasks blocked by conflicts:

```text
CONFLICT_DETECTED   — Conflict found, not yet assigned
CONFLICT_REVIEW     — Under review by assigned resolver
CONFLICT_RESOLVED   — Conflict resolved, task can continue
```

