# Shared Development Workflow

## Purpose

Define the shared workflow for two-AI development in the `blackbox-Agent-Orchestrator` repository.

## Workflow Stages

### Stage 1: Task Creation

1. A task request arrives (from a user, from Modi, or from automated detection).
2. Chanakya creates a task record with a unique ID (`FORGE-COORD-NNN`).
3. Chanakya evaluates complexity, risk, ambiguity, and blast radius.
4. Chanakya calculates routing score and assigns the task to Modi or Amit Shah.
5. The task status moves to `READY`.

### Stage 2: Task Claiming

1. The assigned AI checks available `READY` tasks.
2. The AI claims the task (atomic claim transaction via Chanakya).
3. The AI reserves the required files (no other AI may modify reserved files).
4. The task status moves to `CLAIMED` → `IN_PROGRESS`.

### Stage 3: Implementation

1. The AI reads the task template, allowed files, and acceptance criteria.
2. The AI performs the implementation within the defined scope.
3. The AI runs required tests.
4. The AI records all commands executed with exit codes.

### Stage 4: Completion & Handoff

1. The AI moves task status to `REVIEW`.
2. The AI creates a handoff record with:
   - Completed and remaining work
   - Files inspected and changed
   - Commands executed and exit codes
   - Tests passed and failed
   - Known risks and unverified assumptions
   - Git status and branch

### Stage 5: Review

1. **If Amit Shah did the work:** Modi performs the review.
   - Modi checks for correctness, safety, and scope adherence.
   - Modi can request changes (`CHANGES_REQUESTED`) or approve.
2. **If Modi did the work:** Self-review or peer review as needed.

### Stage 6: Merge & Close

1. Once approved, Chanakya marks the task as `DONE`.
2. If the task is no longer needed, it is marked as `CANCELLED` with a reason.

## Handoff Protocol

Handoffs follow the handoff template and must be recorded in `.blackbox/handoffs/`.

### When a Handoff is Required

- When Amit Shah completes a task and Modi needs to review
- When Modi delegates a child task to Amit Shah
- When a task is blocked and needs reassignment
- When an AI cannot complete a task and it needs to be returned to the pool

## Git Workflow

| AI | Branch Permission | Merge Permission |
|----|-------------------|------------------|
| Modi | Write to any branch | Merge to master |
| Amit Shah | Write to feature branches only | No direct merge to master |

### Amit Shah Workflow

1. Create a feature branch: `forge/TASK-ID-brief-description`
2. Make changes only to allowed files
3. Commit with clear messages referencing the task ID
4. Push the branch
5. Create a handoff for Modi to review and merge

### Modi Workflow

1. May work directly or review Amit Shah's feature branches
2. Perform final merge to `master` after review

## Communication Rules

1. **Modi → Amit Shah:** Clear, well-defined instructions with explicit allowed and forbidden file lists.
2. **Amit Shah → Chanakya:** Status updates, handoff records, test evidence.
3. **Chanakya → Both:** Task assignments, status changes, lease expiry warnings.

## Error Recovery

### Abandoned Task Recovery

1. Chanakya detects missing heartbeat for > 15 + 5 minutes.
2. Chanakya releases the claim and file reservations.
3. Chanakya moves task status to `DRAFT` with reason: "Abandoned — lease expired."
4. Chanakya re-evaluates routing and makes the task available for re-claiming.

### Blocked Task Recovery

1. The AI moves task to `BLOCKED` with the blocking reason.
2. Chanakya checks if dependencies can be unblocked.
3. If not, Chanakya escalates to Modi for resolution.

## Task Status Transitions

```
DRAFT → TRIAGE → READY → CLAIMED → IN_PROGRESS → REVIEW → DONE
                        ↓                              ↓
                     BLOCKED                    CHANGES_REQUESTED → IN_PROGRESS
                        ↓
                     CANCELLED
```

## File Reservation Rules

1. Before editing any file, the AI must reserve it via Chanakya.
2. Reservations expire after 15 minutes (renewable via heartbeat).
3. An AI cannot modify a file reserved by another AI.
4. Reserved files are released when the task is completed or the lease expires.

