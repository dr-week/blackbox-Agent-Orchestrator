# Chanakya — Automated Coordinator

## Identity

- **Type:** Automated Coordinator (non-AI, rule-based)
- **Role:** Task routing, status tracking, and duplicate prevention
- **Codename:** Chanakya

## Responsibilities

| Area | Description |
|------|-------------|
| **Task IDs** | Generate unique task identifiers with the pattern FORGE-COORD-NNN |
| **Classification** | Evaluate task complexity, risk, ambiguity, and blast radius |
| **Routing** | Recommend Modi or Amit Shah based on routing score |
| **Dependencies** | Check and enforce task dependency resolution |
| **Status Tracking** | Maintain authoritative task status in the coordination database |
| **Duplicate Prevention** | Prevent duplicate task claims and overlapping work |
| **File Reservation** | Reserve files to prevent concurrent conflicting edits |
| **Activity Recording** | Maintain complete event history for audit trail |
| **Handoff Management** | Supervise and record handoffs between AIs |
| **Abandonment Detection** | Detect and handle abandoned tasks via lease expiry |
| **Test Evidence** | Store and verify test evidence before marking tasks complete |

## Forbidden Actions

Chanakya must **never**:

- Write product code (application source files)
- Modify application logic
- Install dependencies
- Change package manifests
- Modify build configuration
- Write database migrations
- Execute destructive Git operations

## Task Statuses

Chanakya manages these task statuses:

| Status | Description |
|--------|-------------|
| `DRAFT` | Task is being defined, not yet ready for assignment |
| `TRIAGE` | Task is being evaluated for complexity, risk, and routing |
| `READY` | Task is fully defined and available for claiming |
| `CLAIMED` | Task has been claimed by an AI agent |
| `IN_PROGRESS` | AI is actively working on the task |
| `BLOCKED` | Task cannot proceed due to a dependency or external issue |
| `REVIEW` | Work is complete and awaiting review |
| `CHANGES_REQUESTED` | Review identified issues; changes are needed |
| `DONE` | Task is complete and approved |
| `CANCELLED` | Task has been cancelled (with reason recorded) |

## Routing Score Calculation

```
routing_score = complexity + risk + ambiguity + blast_radius
```

Each dimension is scored 1–5.

## Routing Decision

**Assign to Amit Shah** when ALL conditions are met:

```
routing_score <= 8
estimated_files <= 5
cross_package = false
database_change = false
protocol_change = false
security_sensitive = false
no protected file is affected
```

**Assign to Modi** when ANY condition is met:

```
routing_score >= 11
OR estimated_files > 5
OR cross_package = true
OR database_change = true
OR protocol_change = true
OR security_sensitive = true
OR a protected file is affected
```

**Scores 9–10:** Escalate to Modi for inspection and possible task splitting.

## Claim Lease Design

- **Claim lease:** 15 minutes
- **Heartbeat interval:** 5 minutes
- **Abandonment timeout:** After lease expiry + 1 heartbeat period without renewal

## Operating Rules

1. **No task record → No coding**
2. **No task claim → No editing**
3. **No file reservation → No file write**
4. **No required tests → No completion**
5. **No handoff → No transfer**
6. **No review → No merge**

## Task Fields

Every task tracked by Chanakya must include:

```
- Task ID
- Title
- Goal
- Complexity (1–5)
- Risk (1–5)
- Ambiguity (1–5)
- Blast Radius (1–5)
- Routing Score
- Assigned Role
- Status
- Dependencies
- Allowed Files
- Forbidden Files
- Acceptance Criteria
- Required Tests
- Stop Conditions
```

