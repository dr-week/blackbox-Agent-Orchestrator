# Task FORGE-COORD-001

## Title
Create the Planning Foundation for Two-AI Development System

## Goal
Establish the coordination infrastructure (roles, documents, templates) needed for a safe two-AI contribution model in the blackbox-Agent-Orchestrator repository.

## Background
The repository currently has no AI coordination system. Multiple AIs modifying code without coordination could cause conflicts, overwrites, and safety issues. This task creates the planning foundation — role definitions, routing rules, workflow documents, and templates — without modifying any application code.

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
| Complexity (1–5) | 3 |
| Risk (1–5) | 1 |
| Ambiguity (1–5) | 1 |
| Blast Radius (1–5) | 1 |
| Routing Score | 6 |
| Estimated Files | 10 |
| Cross-Package | false |
| Database Change | false |
| Protocol Change | false |
| Security Sensitive | false |
| Protected File Affected | false (only .blackbox/ and docs/ are touched) |

## Dependencies
None

## Allowed Files
- `.gitignore`
- `.blackbox/skills/06-modi-role.md`
- `.blackbox/skills/07-amit-shah-role.md`
- `.blackbox/skills/08-chanakya-routing.md`
- `.blackbox/templates/TASK_TEMPLATE.md`
- `.blackbox/templates/HANDOFF_TEMPLATE.md`
- `.blackbox/templates/DECISION_TEMPLATE.md`
- `.blackbox/tasks/FORGE-COORD-001.md`
- `.blackbox/reports/FORGE-COORD-001-REPORT.md`
- `docs/AI_CONTRIBUTION_MODEL.md`
- `docs/TASK_ROUTING_RULES.md`
- `docs/SHARED_DEVELOPMENT_WORKFLOW.md`

## Forbidden Files
All application source code in `orchestrator-app/`, `vscode-bridge/`, root `package.json`, and `src-tauri/`.

## Acceptance Criteria

- [x] `.blackbox/` directory structure created with all required subdirectories
- [x] `.gitignore` updated to exclude Chanakya database files
- [x] Role skill files created for Modi, Amit Shah, and Chanakya
- [x] Document files created: AI_CONTRIBUTION_MODEL.md, TASK_ROUTING_RULES.md, SHARED_DEVELOPMENT_WORKFLOW.md
- [x] Template files created: TASK_TEMPLATE.md, HANDOFF_TEMPLATE.md, DECISION_TEMPLATE.md
- [x] Task record created
- [x] All task statuses defined
- [x] Routing score calculation and assignment logic defined
- [x] Protected areas documented based on actual repository inspection
- [x] No application code modified

## Required Tests
N/A — This is a planning/documentation task with no runtime tests.

## Stop Conditions
- If any existing `.blackbox/` file conflicts with the new role definitions → STOP and HALT
- If application code would need to be modified → STOP
- If the repository is not on branch `master` with clean status → STOP

## Handoff Requirements
N/A — Single AI task, no handoff needed.

## Git Permission
Read-only for application code. Write permission for `.blackbox/`, `docs/`, and `.gitignore`.

