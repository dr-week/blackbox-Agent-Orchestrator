# MODI-BEHAVIOUR-001: Upgrade to Predictable Agent Protocol v2

## Status

DONE

## Assigned agent

`modi`

## Goal

Upgrade the repository-level Blackbox skill system to Predictable Agent Protocol v2 — making AI contributor behaviour deterministic, evidence-based, task-scoped, role-aware, and safe when uncertain.

## Background

The existing skill structure was flat (06-modi-role.md, 07-amit-shah-role.md, 08-chanakya-routing.md) and lacked:
- A mandatory execution order (agents could skip steps)
- An evidence policy (agents could make unverified claims)
- A stop protocol (agents could continue when uncertain)
- Standardised role contracts with clear ownership
- Workflow definitions (task-lifecycle, code-change, review, handoff)
- Quality policies (testing, git, dependency)
- Recovery procedures (failure, merge-conflict)
- DevOps foundation (CODEOWNERS, PR templates, CI)

## Scope score

```yaml
complexity: 3
risk: 1
ambiguity: 1
blast_radius: 2
estimated_files: 25
cross_package: false
database_change: false
protocol_change: false
security_sensitive: false
```

## Dependencies

- FORGE-COORD-001 (DONE) — Planning foundation
- FORGE-COORD-002 (DONE) — Identity and session management

## Allowed files

- `.blackbox/skills/core/00-agent-kernel.md`
- `.blackbox/skills/core/01-evidence-policy.md`
- `.blackbox/skills/core/02-stop-protocol.md`
- `.blackbox/skills/roles/modi.md`
- `.blackbox/skills/roles/amit-shah.md`
- `.blackbox/skills/roles/chanakya.md`
- `.blackbox/skills/workflows/task-lifecycle.md`
- `.blackbox/skills/workflows/code-change-workflow.md`
- `.blackbox/skills/workflows/review-workflow.md`
- `.blackbox/skills/workflows/handoff-workflow.md`
- `.blackbox/skills/quality/testing-policy.md`
- `.blackbox/skills/quality/git-policy.md`
- `.blackbox/skills/quality/dependency-policy.md`
- `.blackbox/skills/recovery/failure-recovery.md`
- `.blackbox/skills/recovery/merge-conflict-policy.md`
- `.blackbox/templates/TASK_TEMPLATE.md`
- `.blackbox/templates/COMPLETION_REPORT_TEMPLATE.md`
- `.blackbox/templates/HANDOFF_TEMPLATE.md`
- `.blackbox/templates/SESSION_BOOTSTRAP.md`
- `.github/CODEOWNERS`
- `.github/PULL_REQUEST_TEMPLATE.md`
- `.github/workflows/ci.yml`
- `docs/PREDICTABLE_AGENT_PROTOCOL.md`
- `.gitignore`
- `.blackbox/tasks/MODI-BEHAVIOUR-001.md`
- `.blackbox/reports/MODI-BEHAVIOUR-001-REPORT.md`
- `TODO.md`

## Forbidden files

All application runtime code in:
- `orchestrator-app/` (Vue frontend)
- `orchestrator-app/src-tauri/src/` (Rust backend)
- `vscode-bridge/` (VS Code extension)
- Root `package.json` and lockfiles

## Requirements

1. Create skills/core/ with agent-kernel, evidence-policy, stop-protocol
2. Create skills/roles/ with modi, amit-shah, chanakya role contracts
3. Create skills/workflows/ with task-lifecycle, code-change, review, handoff
4. Create skills/quality/ with testing, git, dependency policies
5. Create skills/recovery/ with failure-recovery, merge-conflict policies
6. Create updated TASK_TEMPLATE.md, COMPLETION_REPORT_TEMPLATE.md, SESSION_BOOTSTRAP.md
7. Create .github/CODEOWNERS, .github/PULL_REQUEST_TEMPLATE.md, .github/workflows/ci.yml
8. Create docs/PREDICTABLE_AGENT_PROTOCOL.md documenting the architecture
9. Update .gitignore with .stitch/ exclusion

## Acceptance criteria

- [x] 22 new files created in `.blackbox/skills/`, `.blackbox/templates/`, `.github/`
- [x] All core, role, workflow, quality, and recovery skill files present
- [x] CODEOWNERS defines file ownership
- [x] PR template with standardised checklist
- [x] CI workflow with Rust, Vue, VSCode checks and conflict detection
- [x] Protocol documentation in docs/
- [x] No application runtime code modified
- [x] `.gitignore` updated with `.stitch/`

## Required tests

```cmd
git status --short
git diff --check
git diff --stat
```

## Stop conditions

- If any allowed file overlaps with application runtime code → STOP
- If modifying `orchestrator-app/` or `vscode-bridge/` becomes necessary → STOP
- If the repository is in an unrecoverable merge conflict state → STOP
