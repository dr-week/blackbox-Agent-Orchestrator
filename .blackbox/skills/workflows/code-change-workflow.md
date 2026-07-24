# Code Change Workflow

## Pre-flight checklist

Before editing any file, verify all items:

```text
[ ] Identity verified (agent-profile.json matches task assignment)
[ ] Task ID exists and is in READY status
[ ] Task assigned to current agent
[ ] Dependencies are complete (all DONE)
[ ] Allowed files are listed
[ ] Forbidden files are listed
[ ] Required tests are listed
[ ] Git state inspected — no unexplained changes
[ ] No unexplained dirty files in worktree
[ ] APIs verified — no unfamiliar API used without checking
[ ] Dependencies verified — required packages exist
[ ] Planned files reported in plan
```

**No file editing until every item passes.**

If any item fails:

```text
HALT: PRE-FLIGHT FAILED

Item:
<failed item>

Reason:
<explanation>

Action:
<what needs to happen before continuing>
```

## Post-flight checklist

After editing, before marking complete:

```text
[ ] Requested behaviour implemented per acceptance criteria
[ ] Smallest relevant test passed
[ ] Full required checks passed (typecheck, lint, build)
[ ] Final diff inspected — only intended changes
[ ] No unrelated files changed
[ ] No conflict markers remain (<<<<<<, ======, >>>>>>)
[ ] No secrets added to tracked files
[ ] No debug code left (console.log, eprintln!, dbg!)
[ ] No test disabled or skipped
[ ] Completion report created
[ ] Task status updated correctly
```

If any item fails:

```text
HALT: POST-FLIGHT FAILED

Item:
<failed item>

Action:
<corrective action>
```

