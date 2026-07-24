# Session Bootstrap

You are starting a controlled Forge development session.

**Do not edit code yet.**

## Step 1 — Identify yourself

Read:

```text
.blackbox/state/agent-profile.json
```

Report:

* Agent ID
* Role
* Workspace path
* Branch

If the profile is missing:

```text
HALT: IDENTITY_MISSING
```

If it does not match the current task:

```text
HALT: IDENTITY_MISMATCH
```

## Step 2 — Read mandatory rules

Read:

* `.blackbox/skills/core/00-agent-kernel.md`
* `.blackbox/skills/core/01-evidence-policy.md`
* `.blackbox/skills/core/02-stop-protocol.md`
* Your role file (`.blackbox/skills/roles/modi.md` or `.blackbox/skills/roles/amit-shah.md`)
* `.blackbox/skills/workflows/task-lifecycle.md`
* `.blackbox/skills/quality/git-policy.md`
* `.blackbox/skills/quality/testing-policy.md`

## Step 3 — Inspect repository state

Run:

```cmd
git status --short
git branch --show-current
git log -1 --oneline
git remote -v
```

## Step 4 — Load the active task

Read the exact task file supplied by the user.

Do not infer a task from chat history.

## Step 5 — Validate

Report:

```text
SESSION STATUS:
READY / HALTED

AGENT:
...

TASK:
...

ALLOWED FILES:
- ...

FORBIDDEN FILES:
- ...

REQUIRED TESTS:
- ...

DEPENDENCIES:
- ...

RISKS:
- ...

PROPOSED FILES TO CHANGE:
- ...
```

Do not begin implementation until the session status is READY.

