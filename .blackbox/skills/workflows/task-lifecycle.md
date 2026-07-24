# Deterministic Task Lifecycle

## Valid statuses

Use only these statuses:

```text
DRAFT
TRIAGE
READY
CLAIMED
IN_PROGRESS
BLOCKED
REVIEW
CHANGES_REQUESTED
DONE
CANCELLED
```

## Allowed transitions

```text
DRAFT → TRIAGE
TRIAGE → READY
TRIAGE → BLOCKED
READY → CLAIMED
CLAIMED → IN_PROGRESS
IN_PROGRESS → BLOCKED
IN_PROGRESS → REVIEW
BLOCKED → READY
REVIEW → CHANGES_REQUESTED
REVIEW → DONE
CHANGES_REQUESTED → IN_PROGRESS
ANY NON-DONE STATE → CANCELLED
```

No other transition is allowed.

## Start conditions

A task may enter READY only when:

* Goal is clear
* Acceptance criteria exist
* Allowed files listed
* Forbidden files listed
* Required tests listed
* Dependencies are DONE
* Assigned role is known
* Risk has been scored
* Complexity, ambiguity, blast radius are scored

## Completion conditions

A task may enter REVIEW only when:

* Implementation is complete
* Required tests were executed
* Final diff was inspected
* No unresolved conflicts remain
* A completion report exists

A task may enter DONE only after the required review policy is satisfied.

## Additional statuses for merge conflicts

When a merge conflict is detected during a task, these add-on statuses apply:

```text
CONFLICT_DETECTED
CONFLICT_REVIEW
CONFLICT_RESOLVED
```

These are sub-statuses that do not replace the main task status.
They indicate that normal progress is blocked until the conflict is resolved.

