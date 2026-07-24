# Git Policy

## Branch strategy

```text
master                              ← Protected, requires PR + review
task/FORGE-<ID>-<brief-description>  ← One branch per task
```

Do not keep permanent development branches such as `agent/modi` or `agent/amit-shah`.

A permanent branch becomes stale and creates large conflicts.

## Branch creation

```cmd
git worktree add ..\forge-worktrees\FORGE-<ID>-<agent-name> ^
  -b task/FORGE-<ID>-<brief-description> origin/master
```

## Commit messages

Format:

```text
feat/FORGE-<ID>: <brief description>
```

Examples:

```text
feat/FORGE-COORD-003: add file reservation table and commands
fix/FORGE-104: correct WebSocket reconnection logic
docs/FORGE-105: update handoff template
```

## Before starting a task

```cmd
cd /d <worktree-path>
git status --short
git branch --show-current
git fetch origin --prune
git log --oneline --decorate --graph --all -15
```

The worktree must be clean.

## Updating a branch

### Private, unpushed task branch

```cmd
git rebase origin/master
```

### Published or shared task branch

```cmd
git fetch origin --prune
git merge origin/master
```

## Protected master

The `master` branch is protected:

- Require pull request before merging
- Require at least one approval
- Dismiss stale approvals
- Require conversation resolution
- Require status checks before merging
- Require branches to be up to date
- Block force pushes
- Block branch deletion

## No direct pushes to master

All changes must go through a pull request with review.

## Commit permissions

| Agent | Commit to feature branch | Push to master |
|-------|------------------------|----------------|
| Modi | Yes | No (use PR) |
| Amit Shah | Yes | No |

## Forbidden actions without explicit permission

- `git commit`
- `git push`
- `git merge`
- `git rebase` on shared branches
- `git reset`
- `git clean`
- `git rm` (file deletion)

