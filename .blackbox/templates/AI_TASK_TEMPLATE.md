---
id: TASK-000
title:
owner:
branch:
status: ready
skill: ai-sandwich
---

# Goal

Describe one concrete outcome.

# Existing Behaviour

Describe what currently works.

# Required Behaviour

Describe the exact behaviour to implement.

# Allowed Files

- path/to/file

# Files That May Be Created

- path/to/new-file

# Restricted Files

- `.env`
- production credentials
- protected branch configuration

# Architecture Decisions

- Existing framework:
- Existing database:
- Existing frontend:
- Existing backend:
- Decisions that must not change:

# Required Commands

```powershell
git status
```

# Validation Commands

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test`
- `npm run type-check`
- `npm run test`
- `npm run build`

# Acceptance Criteria

- [ ] Requested behaviour works.
- [ ] Tests pass.
- [ ] Build passes.
- [ ] No secrets added.
- [ ] No unrelated files changed.
- [ ] Final diff reviewed.

# Stop Conditions

- active merge or rebase;
- unknown uncommitted changes;
- architecture contradiction;
- destructive operation;
- missing required repository.

