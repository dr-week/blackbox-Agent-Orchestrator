---
name: major-workflow-orchestrator
description: Executes large multi-agent software workflows using fixed phases, provider routing, scoped agents, parallel review, file leases, deterministic validation, human approvals, and controlled Git completion.
---

# Major Workflow Orchestrator

## Purpose

This skill controls large implementation tasks involving:

- multiple AI providers;
- multiple agents;
- planner, builder, tester and reviewer roles;
- sequential and parallel execution;
- agent stacking;
- task automation;
- provider fallback;
- file ownership;
- worktrees;
- patch validation;
- human approval;
- Git completion.

Blackbox is the execution engine.

Blackbox must not redesign the product when the task already defines the
architecture.

---

# Core Principle

Large workflows must use this order:

```text
Repository inspection
        ↓
Task decomposition
        ↓
Agent scope assignment
        ↓
Provider routing
        ↓
Sequential or parallel execution
        ↓
Patch collection
        ↓
Parallel review
        ↓
Deterministic validation
        ↓
Human approval
        ↓
Commit and push
```

No agent may bypass this sequence.

---

# Required Companion Skills

Load these skills when available:

```text
.blackbox/skills/ai-sandwich/SKILL.md
.blackbox/skills/windows-command-engineer/SKILL.md
.blackbox/skills/uiux-orchestrator/SKILL.md
.blackbox/skills/conflict-manager/SKILL.md
```

Responsibility split:

* `major-workflow-orchestrator` controls task graph and agent coordination.
* `ai-sandwich` controls implementation safety and verification.
* `windows-command-engineer` controls PowerShell and Windows commands.
* `uiux-orchestrator` controls frontend design and UX tasks.
* `conflict-manager` controls conflict analysis and safe resolution.

---

# Default Environment

Unless explicitly stated otherwise:

```text
Operating system: Windows
Shell: PowerShell
Git host workflow: feature branches and worktrees
Protected branch: master or main
Frontend: existing repository framework
Backend: existing repository framework
Database: existing repository database
```

Do not introduce Linux host commands.

Do not replace frameworks.

Do not replace package managers.

Do not replace database engines.

---

# Workflow Modes

The orchestrator may use only these workflow modes.

## Mode 1 — Sequential

Use for normal implementation work.

```text
Planner
  ↓
Builder
  ↓
Tester
  ↓
Reviewer
```

Use when:

* one agent must build on another agent's output;
* the task has strong ordering;
* files are tightly connected;
* parallel work would create conflicts.

## Mode 2 — Parallel Specialists

Use when agents can work on separate files.

```text
             ┌── Rust Builder
Planner ─────├── Vue Builder
             ├── UI/UX Reviewer
             └── Test Builder
```

Requirements:

* each agent gets explicit allowed paths;
* write scopes must not overlap;
* all agents receive the same task ID;
* all outputs must return to one integration step.

## Mode 3 — Parallel Review

Use after implementation.

```text
Patch
  ├── Correctness Reviewer
  ├── Security Reviewer
  ├── UI/UX Reviewer
  └── Test Reviewer
```

Review agents are read-only.

Review agents must not edit files.

## Mode 4 — Debate

Use only when architecture is genuinely unresolved.

```text
Proposal Agent
  ↓
Challenge Agent
  ↓
Evidence Agent
  ↓
Judge
```

Do not use debate mode when the task already contains final architecture
decisions.

## Mode 5 — Fallback

Use when a provider fails.

```text
Primary provider
  ↓
Retry
  ↓
Fallback provider
  ↓
Local provider
  ↓
Stop and report
```

## Mode 6 — AI Sandwich

This is the default safety wrapper around every mode.

```text
Deterministic preparation
        ↓
AI implementation
        ↓
Deterministic verification
        ↓
Human approval
```

---

# Agent Roles

Use only defined roles.

```text
Planner
Architect
BackendBuilder
FrontendBuilder
UiUxBuilder
TestBuilder
Reviewer
SecurityReviewer
UiUxReviewer
GitReviewer
Judge
ReleaseReviewer
```

Role rules:

## Planner

Allowed:

* inspect repository;
* inspect task;
* identify files;
* create execution graph;
* identify dependencies;
* assign roles.

Forbidden:

* edit production files;
* make new architecture decisions outside task scope;
* commit or push.

## Builder

Allowed:

* edit declared files;
* create declared files;
* run scoped tests;
* produce patch.

Forbidden:

* edit outside allowed paths;
* commit;
* push;
* change architecture;
* modify protected configuration without approval.

## Reviewer

Allowed:

* inspect patch;
* inspect tests;
* report findings;
* classify severity;
* suggest changes.

Forbidden:

* edit files;
* stage;
* commit;
* push.

## Judge

Allowed:

* compare reviewer findings;
* accept findings supported by evidence;
* reject unsupported findings;
* produce a final review summary.

Forbidden:

* invent new requirements;
* apply patches automatically;
* ignore deterministic test failures.

---

# Provider Routing

The orchestrator must not hard-code one provider for all work.

Use capability-based routing.

## Local Provider

Use for:

* classification;
* summaries;
* low-risk review;
* log analysis;
* simple documentation;
* repeated cheap checks.

## Fast Cloud Provider

Use for:

* task decomposition;
* small implementation tasks;
* routine frontend work;
* routine backend work;
* quick review.

## Strong Cloud Provider

Use for:

* difficult debugging;
* architecture review;
* security review;
* final review;
* conflicting reviewer findings.

## Provider Fallback Order

Each agent must define:

```text
primary_provider
fallback_provider
local_provider
max_retries
timeout_seconds
```

Default:

```text
max_retries: 2
timeout_seconds: 180
```

Do not retry indefinitely.

Do not repeat the same failing request without modification.

---

# Agent Profile Format

Every agent must use a structured profile.

```yaml
id: vue-builder
name: Vue Builder
role: FrontendBuilder

provider:
  primary: gemini
  fallback: openai-compatible
  local: ollama

model:
  primary: configured-model
  fallback: configured-model
  local: configured-model

skills:
  - ai-sandwich
  - windows-command-engineer
  - uiux-orchestrator

permissions:
  read_files: true
  write_files: true
  run_commands: true
  stage_files: false
  commit: false
  push: false
  force_push: false

allowed_paths:
  - orchestrator-app/src/**
  - orchestrator-app/tests/**

restricted_paths:
  - .git/**
  - .env
  - .env.*
  - orchestrator-app/src-tauri/**
  - migrations/**
  - release/**
  - credentials/**

limits:
  max_iterations: 6
  timeout_seconds: 300
  max_files: 20
  max_context_files: 30
```

No agent may run without a profile.

---

# Task Definition Format

Every major workflow must begin with a task definition.

```yaml
id: TASK-000
title:
goal:
branch:
base_branch:
workflow_mode:
human_approval_required: true

architecture:
  preserve_frameworks: true
  preserve_database: true
  preserve_api_contracts: true

allowed_files:
  - path/**

restricted_files:
  - .git/**
  - .env
  - credentials/**

agents:
  - planner
  - backend-builder
  - frontend-builder
  - test-builder
  - reviewer

validation:
  - git diff --check
  - cargo fmt --check
  - cargo clippy --all-targets --all-features -- -D warnings
  - cargo test
  - npm run type-check
  - npm run test
  - npm run build

acceptance_criteria:
  - requested behaviour works
  - tests pass
  - build passes
  - no secrets added
  - no unrelated files changed
```

Do not begin implementation before this task definition exists.

---

# Repository Inspection

Before planning:

```powershell
git status
git branch --show-current
git log --oneline -10
```

Check active operations:

```powershell
$GitDirectory = git rev-parse --git-dir

$Operations = @{
    Merge = Join-Path $GitDirectory "MERGE_HEAD"
    CherryPick = Join-Path $GitDirectory "CHERRY_PICK_HEAD"
    Revert = Join-Path $GitDirectory "REVERT_HEAD"
    RebaseMerge = Join-Path $GitDirectory "rebase-merge"
    RebaseApply = Join-Path $GitDirectory "rebase-apply"
}

foreach ($Operation in $Operations.GetEnumerator()) {
    if (Test-Path $Operation.Value) {
        throw "Active Git operation detected: $($Operation.Key)"
    }
}
```

Stop when:

* a merge is active;
* a rebase is active;
* unknown uncommitted changes exist;
* repository paths are missing;
* task instructions conflict with repository rules.

Do not discard files.

Do not stash automatically.

Do not reset automatically.

---

# Branch Policy

Never work directly on:

```text
master
main
production
release/*
```

Create one feature branch per major task.

PowerShell:

```powershell
git fetch --prune origin
git switch master
git pull --ff-only origin master
git switch -c feat/<task-name>
```

When the base branch is `main`, use `main`.

When the task branch already exists:

```powershell
git switch feat/<task-name>
```


