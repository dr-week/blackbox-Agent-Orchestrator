# Predictable Agent Protocol v2

## Overview

The Predictable Agent Protocol (PAP) is a repository-level operating system that governs all AI contributor behaviour in the Blackbox Agent Orchestrator repository.

Its purpose is to make AI contributions:

- **Deterministic** — same inputs produce the same workflow
- **Evidence-based** — every claim is backed by verifiable output
- **Task-scoped** — one task at a time, within defined boundaries
- **Role-aware** — Modi and Amit Shah operate within clear contracts
- **Safe when uncertain** — halt instead of guessing

## Architecture

```
┌─────────────────────────────────────────┐
│           00-agent-kernel.md            │  ← Overrides all
│     (Mandatory execution order)         │
├─────────────────────────────────────────┤
│       01-evidence-policy.md             │  ← Evidence rules
│     (VERIFIED / HALT / UNVERIFIED)      │
├─────────────────────────────────────────┤
│         02-stop-protocol.md             │  ← Stop conditions
│     (20+ halt conditions)               │
├─────────────────────────────────────────┤
│            roles/*.md                    │  ← Role contracts
│     (modi.md / amit-shah.md /           │
│      chanakya.md)                       │
├─────────────────────────────────────────┤
│          workflows/*.md                  │  ← Workflow defs
│     (task-lifecycle / code-change /     │
│      review / handoff)                  │
├─────────────────────────────────────────┤
│           quality/*.md                   │  ← Quality policies
│     (testing / git / dependency)        │
├─────────────────────────────────────────┤
│          recovery/*.md                   │  ← Recovery proc.
│     (failure / merge-conflict)          │
└─────────────────────────────────────────┘
```

## Skill hierarchy

Rules from earlier files in the list override rules from later files.

If two rules conflict, the rule from the file higher in the hierarchy takes precedence.

## Mandatory execution order

Every task must follow:

1. Identify the active agent
2. Read all mandatory skill files
3. Inspect Git status and current branch
4. Read the complete task contract
5. Validate allowed and forbidden files
6. Verify task dependencies
7. Produce a short implementation plan
8. Claim the task when Chanakya is available
9. Modify only approved files
10. Run the smallest relevant test
11. Run required quality checks
12. Review the final diff
13. Produce standard completion report
14. Stop

## Core rules

| Rule | Description |
|------|-------------|
| One-task | Work on exactly one task at a time |
| No-task | No task ID → HALT: NO ACTIVE TASK |
| No-scope | No allowed files → HALT: TASK SCOPE NOT DEFINED |
| Smallest-change | Prefer smallest change that satisfies criteria |
| Predictability | Same state + task → same workflow, checks, report |
| Evidence-based | Every claim must have verifiable evidence |
| Forbidden actions | No auto commit, push, merge, rebase, reset, clean |

## Status state machine

```
DRAFT → TRIAGE → READY → CLAIMED → IN_PROGRESS → REVIEW → DONE
                        ↓                              ↓
                     BLOCKED                    CHANGES_REQUESTED → IN_PROGRESS
                        ↓
                     CANCELLED
```

## DevOps integration

- **CODEOWNERS** — Automatically requests Modi review for architecture-sensitive files
- **PR template** — Standardised checklist for all pull requests
- **CI pipeline** — Automated type checking, formatting, linting, testing, build, and merge-conflict detection
- **Protected master** — Requires PR review, status checks, no force pushes

## Directory structure

```
.blackbox/
├── skills/
│   ├── core/
│   │   ├── 00-agent-kernel.md
│   │   ├── 01-evidence-policy.md
│   │   └── 02-stop-protocol.md
│   ├── roles/
│   │   ├── modi.md
│   │   ├── amit-shah.md
│   │   └── chanakya.md
│   ├── workflows/
│   │   ├── task-lifecycle.md
│   │   ├── code-change-workflow.md
│   │   ├── review-workflow.md
│   │   └── handoff-workflow.md
│   ├── quality/
│   │   ├── testing-policy.md
│   │   ├── git-policy.md
│   │   └── dependency-policy.md
│   └── recovery/
│       ├── failure-recovery.md
│       └── merge-conflict-policy.md
├── contracts/           ← Task contract JSON schemas
├── sessions/            ← Session records and handoffs
├── templates/
│   ├── TASK_TEMPLATE.md
│   ├── COMPLETION_REPORT_TEMPLATE.md
│   ├── HANDOFF_TEMPLATE.md
│   ├── DECISION_TEMPLATE.md
│   └── SESSION_BOOTSTRAP.md
├── tasks/               ← Active task records
├── reports/             ← Task completion reports
├── state/               ← Local identity and session state (gitignored)
├── handoffs/            ← Handoff records
└── decisions/           ← Architecture decision records

.github/
├── CODEOWNERS
├── PULL_REQUEST_TEMPLATE.md
└── workflows/
    └── ci.yml

docs/
├── AI_CONTRIBUTION_MODEL.md
├── IDENTITY_AND_SESSION_MANAGEMENT.md
├── PREDICTABLE_AGENT_PROTOCOL.md       ← This file
├── SHARED_DEVELOPMENT_WORKFLOW.md
└── TASK_ROUTING_RULES.md
```

## Superseded files

The following old-format files are superseded by the new skills structure:

| Old file | Superseded by |
|----------|---------------|
| `.blackbox/skills/06-modi-role.md` | `.blackbox/skills/roles/modi.md` |
| `.blackbox/skills/07-amit-shah-role.md` | `.blackbox/skills/roles/amit-shah.md` |
| `.blackbox/skills/08-chanakya-routing.md` | `.blackbox/skills/roles/chanakya.md` |
| `.blackbox/skills/00-identity-prompt-gpt.md` | `.blackbox/skills/roles/modi.md` + `core/*.md` |
| `.blackbox/skills/01-identity-prompt-gemini.md` | `.blackbox/skills/roles/amit-shah.md` + `core/*.md` |

The old files remain for backward compatibility but should not be used for new tasks.
