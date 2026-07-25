# Git Safety Rules

## Protected Branches

Treat these branches as protected:

- `master`
- `main`
- `production`
- `release/*`

Never perform feature development directly on a protected branch.

## Starting Work

Before starting:

```powershell
git status
git branch --show-current
git fetch --prune origin
```

Create a feature branch:

```powershell
git switch -c feat/<task-name>
```

## Active Operation Detection

Before modifying files, check for:

- `.git/MERGE_HEAD`
- `.git/rebase-merge`
- `.git/rebase-apply`
- `.git/CHERRY_PICK_HEAD`
- `.git/REVERT_HEAD`

If one exists, stop and report it.

## Uncommitted Changes

Do not stash, discard, reset, or overwrite unknown changes automatically.

Report:

- modified files;
- staged files;
- untracked files;
- current branch.

## Conflict Resolution

Never accept all current changes.

Never accept all incoming changes.

For each conflict:

1. explain current intent;
2. explain incoming intent;
3. inspect related callers and tests;
4. create a combined resolution;
5. run validation;
6. request human review when intent is ambiguous.

## Push Rules

**Allowed**:

- `git push -u origin <feature-branch>`

**Forbidden**:

- `git push origin master`
- `git push origin main`
- `git push --force`

## Commit Rules

Before commit:

```powershell
git diff --check
git diff --cached
git status
```

Commit messages should use:

- `feat:`
- `fix:`
- `refactor:`
- `test:`
- `docs:`
- `chore:`
- `build:`
- `ci:`

