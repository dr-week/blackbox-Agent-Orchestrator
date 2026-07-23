# AI Contribution Model — Two-AI Development System

## Overview

This repository uses a two-AI contribution system to balance speed and safety. Tasks are automatically routed to one of two AI agents based on complexity, risk, and scope.

## The Three Nodes

| Node | Real Identity | Role |
|------|--------------|------|
| **Modi** | GPT (Lead) | Architect, planner, reviewer, difficult-code developer |
| **Amit Shah** | Gemini (Executor) | Fast executor for small, low-risk, well-defined tasks |
| **Chanakya** | Rule-based Coordinator | Automates task routing, status tracking, duplicate prevention |

## How It Works

```
                   ┌─────────────┐
                   │  Chanakya   │  (Task creation + routing)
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
3. **The assigned AI** claims the task, reserves required files, and begins work.
4. **Upon completion**, the AI performs a handoff back through Chanakya.
5. **Modi reviews** all of Amit Shah's production-code changes before merge.

## Guardrails

- **Amit Shah** has a strict forbidden-areas list and must not touch database, security, or architecture code.
- **Modi** may delegate child tasks to Amit Shah but must review all output.
- **Chanakya** enforces the rule: no task record → no coding; no review → no merge.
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

