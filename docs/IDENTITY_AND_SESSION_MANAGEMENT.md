# Identity & Session Management

## Overview

This document describes the identity and session management system for the two-AI contribution model. Every contributor (Modi, Amit Shah, or future agents) must have a verified identity before they can claim or work on tasks.

## Core Rule

```
No identity
→ No session

No verified session
→ No tasks

No claimed task
→ No editing

Wrong worktree
→ HALT

Identity mismatch
→ HALT
```

## Identity Flow

```text
Contributor starts VS Code
        ↓
Selects an agent identity
        ↓
Local agent-profile.json is created
        ↓
Chanakya validates the profile against DB
        ↓
A session token is issued (DB + local file)
        ↓
Eligible tasks are displayed (READY status, assigned to agent)
        ↓
Contributor claims one task (atomic: READY → CLAIMED)
```

## File Structure

### Local Identity File

**Path:** `.blackbox/state/agent-profile.json`

```json
{
  "agent_id": "modi",
  "display_name": "Modi",
  "role": "LEAD_ARCHITECT",
  "model": "GPT",
  "workspace": "C:\\path\\to\\blackbox-Agent-Orchestrator"
}
```

This file is local and must not be committed (excluded in `.gitignore`).

### Local Session State

**Path:** `.blackbox/state/session.json`

```json
{
  "session_id": "ses-abc123...",
  "agent_id": "modi",
  "workspace": "C:\\path\\...",
  "started_at": "1712345678",
  "expires_at": "1712349278",
  "status": "ACTIVE"
}
```

## Chanakya Commands

### `chanakya whoami`

Verify current identity and session status.

**Expected output (valid):**

```
Agent ID: modi
Display name: Modi
Role: LEAD_ARCHITECT
Model: GPT
Workspace: C:\...\forge-worktrees\modi
Status: VERIFIED
```

**Expected output (no profile):**

```
HALT: AGENT IDENTITY NOT CONFIGURED
```

**Expected output (unknown agent):**

```
HALT: UNKNOWN CONTRIBUTOR
```

**Expected output (blocked agent):**

```
HALT: CONTRIBUTOR NOT ACTIVE
```

### `chanakya agent login <agent_id>`

Authenticate as an agent. Creates:
1. `.blackbox/state/agent-profile.json` — Local identity
2. Database session record in `agent_sessions` table
3. `.blackbox/state/session.json` — Local session state

Example:
```cmd
chanakya agent login modi
```

### `chanakya agent register <agent_id> --display-name <name> --role <role> --model <model>`

Register a new contributor in the coordination database.

Example:
```cmd
chanakya agent register birbal --display-name Birbal --role reviewer --model claude
```

### `chanakya agent list`

List all registered agents and their status.

### `chanakya agent logout`

Clear local session and close all active sessions in the database.

### `chanakya tasks mine`

Show READY tasks assigned to the current authenticated agent.

Example output:
```
READY TASKS FOR Modi (modi)
================================

ID: FORGE-COORD-003
Title: Implement feature X
Priority: High
Routing Score: 6
Goal: Description...

Total: 1 ready task(s)
Run `chanakya task claim <TASK-ID>` to claim one.
```

### `chanakya task claim <TASK-ID>`

Atomically claim a task. The task must:
- Be in `READY` status
- Be assigned to the current agent
- Not already be claimed by another agent

### `chanakya task heartbeat <TASK-ID>`

Send a heartbeat to keep the task claim alive during long-running work.

## Git Worktrees

Each AI agent should have its own isolated worktree to prevent identity conflicts.

### Setup Commands

```cmd
REM Create worktrees
git worktree add ..\forge-worktrees\modi -b agent/modi main
git worktree add ..\forge-worktrees\amit-shah -b agent/amit-shah main

REM Inside Modi's worktree — register identity
cd /d ..\forge-worktrees\modi
chanakya agent login modi

REM Inside Amit Shah's worktree — register identity
cd /d ..\forge-worktrees\amit-shah
chanakya agent login amit_shah
```

This prevents one AI from accidentally using another AI's identity.

## Database Schema

### `agents` table

| Column | Type | Description |
|--------|------|-------------|
| id | TEXT (PK) | Unique agent ID (e.g., "modi") |
| display_name | TEXT | Human-readable name (e.g., "Modi") |
| role | TEXT | Role description |
| model | TEXT | AI model (GPT, Gemini, Claude, etc.) |
| status | TEXT | ACTIVE, BLOCKED, or DISABLED |
| created_at | TEXT | Unix timestamp |

### `agent_sessions` table

| Column | Type | Description |
|--------|------|-------------|
| id | TEXT (PK) | Unique session ID |
| agent_id | TEXT (FK) | Reference to agents.id |
| workspace_path | TEXT | Absolute path of the workspace |
| branch_name | TEXT | Current git branch (default: master) |
| started_at | TEXT | Session start timestamp |
| heartbeat_at | TEXT | Last heartbeat timestamp |
| expires_at | TEXT | Session expiry timestamp |
| status | TEXT | ACTIVE, EXPIRED, or CLOSED |

### `tasks` table

| Column | Type | Description |
|--------|------|-------------|
| id | TEXT (PK) | Unique task ID (e.g., FORGE-COORD-003) |
| title | TEXT | Brief task title |
| goal | TEXT | Full task description |
| assigned_agent_id | TEXT (FK) | Reference to agents.id |
| status | TEXT | DRAFT→TRIAGE→READY→CLAIMED→IN_PROGRESS→REVIEW→DONE |
| complexity | INTEGER (1–5) | Complexity score |
| risk | INTEGER (1–5) | Risk score |
| ambiguity | INTEGER (1–5) | Ambiguity score |
| blast_radius | INTEGER (1–5) | Blast radius score |
| routing_score | INTEGER (4–20) | Sum of complexity+risk+ambiguity+blast_radius |
| priority | TEXT | High, Medium, or Low |

## Session Lifecycle

1. **Created** — When `agent login` is called
2. **Active** — Default state, checked by `whoami`
3. **Heartbeat** — Refreshed via `task heartbeat` or periodic calls
4. **Expired** — After 1 hour without renewal
5. **Closed** — On explicit `agent logout`

## Security Rules

1. The `agent-profile.json` is local-only and must never be committed
2. Only the `chanakya agent login` command can write the profile
3. AI agents must **not** modify their own identity files
4. Session tokens are validated against the database on every `whoami`
5. Task claiming is atomic (uses SQL UPDATE with WHERE status='READY')

## New Contributors

New agents must be registered via:
```cmd
chanakya agent register <unique-name> --display-name <name> --role <role> --model <model>
```

They must not reuse existing agent IDs (`modi`, `amit_shah`).

Examples of valid new names:
- `birbal`
- `tenali`
- `jarvis`
- `human-dishant`
- `reviewer-01`

