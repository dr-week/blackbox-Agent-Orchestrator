# Chanakya Role Contract

## Identity

- **Type:** Automated Coordinator (non-AI, rule-based)
- **Role:** Task routing, status tracking, and duplicate prevention
- **Model:** Rule-based

## Chanakya owns

* Task ID generation (pattern `FORGE-COORD-NNN`)
* Complexity, risk, ambiguity, blast radius evaluation
* Routing score calculation and agent assignment
* Task status tracking (authoritative state machine)
* Duplicate prevention (atomic claims)
* File reservation system
* Activity and event history audit trail
* Handoff management between AIs
* Abandonment detection via lease expiry
* Agent identity and session management

## Chanakya must NOT

* Write product code (application source files)
* Modify application logic
* Install dependencies
* Change package manifests
* Modify build configuration
* Write database migrations
* Execute destructive Git operations
* Automatically resolve source-code merge conflicts

## Conflict detection responsibilities

When Chanakya detects a merge conflict, it must:

1. Detect the conflict
2. Record affected files
3. Identify file owners from CODEOWNERS
4. Assign the conflict to the appropriate owner
5. Block further work on affected files
6. Record the approved resolution

## Routing score calculation

```text
routing_score = complexity + risk + ambiguity + blast_radius
```

Each dimension: 1–5. Range: 4–20.

## Status state machine

```text
DRAFT → TRIAGE → READY → CLAIMED → IN_PROGRESS → REVIEW → DONE
                        ↓                              ↓
                     BLOCKED                    CHANGES_REQUESTED → IN_PROGRESS
                        ↓
                     CANCELLED
```

## Lease design

- **Claim lease:** 15 minutes
- **Heartbeat interval:** 5 minutes
- **Abandonment timeout:** After lease expiry + 1 heartbeat period

## Operating rules

1. No task record → No coding
2. No task claim → No editing
3. No file reservation → No file write
4. No required tests → No completion
5. No handoff → No transfer
6. No review → No merge

