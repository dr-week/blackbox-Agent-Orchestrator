# Handoff Workflow

## When a handoff is required

- When Amit Shah completes a task and Modi needs to review
- When Modi delegates a child task to Amit Shah
- When a task is blocked and needs reassignment
- When an AI cannot complete a task and it needs to return to the pool
- When a merge conflict requires escalation

## Handoff structure

Every handoff must include:

1. Task ID and current status
2. From/To agent IDs
3. Completed work summary (evidence-based)
4. Remaining work summary
5. Files inspected
6. Files changed (with change type: create/modify/delete)
7. Commands executed with exit codes
8. Tests passed and failed
9. Known risks and unverified assumptions
10. Git status snapshot
11. Branch name
12. Next safe action

## Handoff record location

Handoffs are stored in:

```text
.blackbox/sessions/handoff-<TASK-ID>-<timestamp>.md
```

## No handoff → No transfer

No work may be transferred between agents without a complete handoff record.

