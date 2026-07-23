# Task FORGE-COORD-002

## Title
Implement Agent Identity, Session Management, and Task Claiming System

## Goal
Build the identity and session management infrastructure for the two-AI contribution model. This includes the agent registration flow, session tokens with heartbeat/expiry, `chanakya whoami` command, per-agent task visibility, and atomic task claiming — enforcing the rule: "No identity → No session → No tasks → No editing."

## Background
Task FORGE-COORD-001 established the planning foundation (role docs, routing rules, templates). Now the coordination infrastructure needs to be implemented in the Rust backend. The `db.rs` already has the `agents`, `agent_sessions`, and `tasks` tables with full CRUD. The `chanakya.rs` module implements the commands. This task completes the integration and creates identity prompts, documentation, and the task record.

## Verified Starting State

```
git status --short
# (clean — no uncommitted changes)

git branch --show-current
# master

git log -1 --oneline
# 6dac565 feat: wired stitch-gemini-websocket pipeline, enforced blackbox patch rules, and updated README
```

## Assigned Role
Modi

## Task Status
DONE

## Priority
High

## Routing Fields

| Field | Value |
|-------|-------|
| Complexity (1–5) | 4 |
| Risk (1–5) | 2 |
| Ambiguity (1–5) | 1 |
| Blast Radius (1–5) | 2 |
| Routing Score | 9 |
| Estimated Files | 11 |
| Cross-Package | false |
| Database Change | true |
| Protocol Change | false |
| Security Sensitive | true |
| Protected File Affected | true (orchestrator-app/src-tauri/src/ is Modi territory) |

## Dependencies
FORGE-COORD-001 (DONE)

## Allowed Files
- `.gitignore`
- `.blackbox/state/agent-profile.json`
- `.blackbox/state/session.json`
- `.blackbox/skills/00-identity-prompt-gpt.md`
- `.blackbox/skills/01-identity-prompt-gemini.md`
- `.blackbox/tasks/FORGE-COORD-002.md`
- `.blackbox/reports/FORGE-COORD-002-REPORT.md`
- `orchestrator-app/src-tauri/src/lib.rs`
- `orchestrator-app/src-tauri/src/chanakya.rs`
- `orchestrator-app/src-tauri/src/db.rs`
- `docs/IDENTITY_AND_SESSION_MANAGEMENT.md`
- `docs/AI_CONTRIBUTION_MODEL.md`
- `TODO.md`

## Forbidden Files
All Vue frontend files in `orchestrator-app/src/`, VSCode bridge files in `vscode-bridge/src/`, root `package.json`.

## Acceptance Criteria

- [x] `.gitignore` updated with agent-profile.json and session.json exclusions
- [x] `.blackbox/state/` directory created with identity storage infrastructure
- [x] `db.rs` extended with `agents`, `agent_sessions`, `tasks` tables and full CRUD
- [x] `chanakya.rs` module created with `whoami`, `agent login`, `agent register`, `agent list`, `agent logout`, `tasks mine`, `task claim`, `task heartbeat` commands
- [x] `lib.rs` updated to register all Chanakya Tauri commands
- [x] Identity prompt templates created for GPT (Modi) and Gemini (Amit Shah)
- [x] Git worktree creation documented in identity management doc
- [x] `chanakya whoami` verifies: profile exists, agent in DB is ACTIVE, session is valid
- [x] `chanakya agent login` creates profile + DB session + local session state
- [x] `chanakya task claim` atomically transitions READY → CLAIMED (only for assigned agent)
- [x] No frontend files modified

## Required Tests
N/A — Backend-only implementation. Build verification via `cargo build`.

## Stop Conditions
- If the Rust backend fails to compile with unresolvable errors → STOP and escalate
- If any existing `agents` table conflicts with the new schema → STOP
- If frontend files would need modification → STOP

## Handoff Requirements
N/A — Single AI task.

## Git Permission
Full write permission for allowed files only. Protected files in `src-tauri/src/` are Modi-allowed for this task.

