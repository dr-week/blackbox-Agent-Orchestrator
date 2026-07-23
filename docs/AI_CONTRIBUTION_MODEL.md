# AI Contribution Model — Two-AI Development System

## Overview

This repository uses a two-AI contribution system to balance speed and safety. Tasks are automatically routed to one of two AI agents based on complexity, risk, and scope.

## The Three Nodes

| Node | Real Identity | Role |
|------|--------------|------|
| **Modi** | GPT (Lead) | Architect, planner, reviewer, difficult-code developer |
| **Amit Shah** | Gemini (Executor) | Fast executor for small, low-risk, well-defined tasks |
| **Chanakya** | Rule-based Coordinator | Automates task routing, identity mgmt, status tracking, duplicate prevention |

## Identity Flow

```
Contributor starts VS Code
        ↓
Selects an agent identity
        ↓
Local agent-profile.json is created by `chanakya agent login`
        ↓
Chanakya validates the profile against the agents table
        ↓
A session token is issued and stored locally
        ↓
Eligible tasks (READY + assigned to agent) are displayed
        ↓
Contributor claims one task via `chanakya task claim`
```

## Core Rule

```
No identity   → No session
No session    → No tasks
No claimed    → No editing
Wrong worktree → HALT
Identity mismatch → HALT
```

## How It Works

```
                   ┌─────────────┐
                   │  Chanakya   │  (Task creation + routing + identity)
                   └──────┬──────┘
                          │
              ┌───────────┴───────────┐
              │                       │
        ┌─────▼─────┐          ┌─────▼─────┐
        │   Modi    │          │ Amit Shah │
        │  (GPT)    │          │ (Gemini)  │
        └─────┬─────┘          └─────┬─────┘
              │                       │
              └───────────┬───────────┘
                          │
                   ┌──────▼──────┐
                   │  Chanakya   │  (Handoff + status tracking)
                   └─────────────┘
```

1. **Chanakya** receives a task request and evaluates it based on complexity, risk, ambiguity, and blast radius.
2. **Chanakya** calculates a routing score and assigns the task to either Modi or Amit Shah.
3. **The assigned AI** authenticates via `chanakya agent login` and verifies with `chanakya whoami`.
4. **The AI** runs `chanakya tasks mine` to see eligible tasks, then `chanakya task claim <ID>` to claim.
5. **The AI** implements the solution, reserves required files, and begins work.
6. **Upon completion**, the AI performs a handoff back through Chanakya.
7. **Modi reviews** all of Amit Shah's production-code changes before merge.

## Guardrails

- **Amit Shah** has a strict forbidden-areas list and must not touch database, security, or architecture code.
- **Modi** may delegate child tasks to Amit Shah but must review all output.
- **Chanakya** enforces the rule: no identity → no session → no tasks → no editing.
- All decisions are recorded in the decisions log for auditability.

## Status Definitions

| Status | Who Sets | Meaning |
|--------|----------|---------|
| DRAFT | Chanakya | Task is being written, not ready for execution |
| TRIAGE | Chanakya | Task is being evaluated for complexity/risk/routing |
| READY | Chanakya | Task is fully defined and available to claim |
| CLAIMED | AI Agent | Agent has claimed the task and is beginning work |
| IN_PROGRESS | AI Agent | Work is actively being done |
| BLOCKED | Chanakya | Task cannot proceed; dependency or external issue |
| REVIEW | AI Agent | Work is complete; ready for Modi review |
| CHANGES_REQUESTED | Modi | Review identified issues; changes needed |
| DONE | Chanakya | Task is complete and final review passed |
| CANCELLED | Chanakya | Task cancelled with reason recorded |

## File Protection Model

Certain areas of the codebase are protected and may only be modified by Modi:

- Rust backend (`orchestrator-app/src-tauri/`)
- VSCode bridge extension (`vscode-bridge/src/`)
- CI/CD workflows (`.github/workflows/`)
- Package manifests (`package.json`, `package-lock.json`, `Cargo.toml`, `Cargo.lock`)
- Database migrations and schema
- WebSocket and IPC protocol definitions
- Git execution, patch application, and file-writing logic

## Handoff Protocol

All handoffs between agents follow a structured template that includes:

- Task ID and current status
- Completed and remaining work
- Files inspected and changed
- Commands executed with exit codes
- Tests passed and failed
- Known risks and unverified assumptions
- Git status and next safe action

## Chanakya CLI Commands

| Command | Description |
|---------|-------------|
| `chanakya whoami` | Verify identity and session status |
| `chanakya agent login <id>` | Authenticate and create session |
| `chanakya agent logout` | Close session and clear identity |
| `chanakya agent register <id> --name <n> --role <r> --model <m>` | Register new contributor |
| `chanakya agent list` | List all registered agents |
| `chanakya tasks mine` | Show READY tasks for current agent |
| `chanakya task claim <ID>` | Atomically claim a task |
| `chanakya task heartbeat <ID>` | Send heartbeat to keep claim alive |

For detailed identity management instructions, see `docs/IDENTITY_AND_SESSION_MANAGEMENT.md`.

