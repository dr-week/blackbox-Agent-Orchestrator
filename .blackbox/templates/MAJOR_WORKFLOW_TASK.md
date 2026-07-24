---
id: TASK-000
title:
branch:
base_branch: master
workflow_mode: sequential-parallel
status: ready
human_approval_required: true
---

# Goal

Describe one major concrete outcome.

# Existing Behaviour

Describe what currently works.

# Required Behaviour

Describe the exact implementation required.

# Architecture Decisions

- Existing frontend:
- Existing backend:
- Existing database:
- Existing desktop framework:
- Existing API contracts:
- Decisions that must not change:

# Agents

## Planner

```yaml
id: planner
role: Planner
write_access: false
```

## Backend Builder

```yaml
id: backend-builder
role: BackendBuilder
allowed_paths:
  - orchestrator-app/src-tauri/**
write_access: true
```

## Frontend Builder

```yaml
id: frontend-builder
role: FrontendBuilder
allowed_paths:
  - orchestrator-app/src/**
write_access: true
```

## Test Builder

```yaml
id: test-builder
role: TestBuilder
allowed_paths:
  - orchestrator-app/src/**/__tests__/**
  - orchestrator-app/tests/**
write_access: true
```

## Reviewers

```yaml
- id: correctness-reviewer
  role: Reviewer
  write_access: false

- id: git-reviewer
  role: GitReviewer
  write_access: false

- id: uiux-reviewer
  role: UiUxReviewer
  write_access: false
```

# File Leases

```yaml
- agent: backend-builder
  paths:
    - orchestrator-app/src-tauri/**

- agent: frontend-builder
  paths:
    - orchestrator-app/src/**

- agent: test-builder
  paths:
    - orchestrator-app/tests/**
```

# Restricted Paths

```text
.git/**
.env
.env.*
credentials/**
release/**
```

# Provider Routing

```yaml
planner:
  primary: gemini
  fallback: openai-compatible
  local: ollama

backend-builder:
  primary: gemini
  fallback: openai-compatible
  local: ollama

frontend-builder:
  primary: gemini
  fallback: openai-compatible
  local: ollama

reviewers:
  primary: configured-review-provider
  fallback: configured-fallback-provider
  local: ollama
```

# Budget

```yaml
max_requests: 30
max_parallel_agents: 4
max_iterations_per_agent: 6
max_runtime_minutes: 45
```

# Validation Commands

```powershell
git diff --check
```

```powershell
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

```powershell
npm run type-check
npm run test
npm run build
```

# Acceptance Criteria

- [ ] Required behaviour is implemented.
- [ ] Agent write scopes did not overlap.
- [ ] Tests were added.
- [ ] Tests pass.
- [ ] Build passes.
- [ ] Review stack completed.
- [ ] No secrets were added.
- [ ] Final diff was reviewed.
- [ ] Human approval was requested before commit.

