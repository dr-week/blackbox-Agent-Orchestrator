# Required Default Skill

For all repository coding tasks, load and follow:

- `.blackbox/skills/ai-sandwich/SKILL.md`
- `.blackbox/skills/windows-tauri-engineering/SKILL.md`
- `.blackbox/rules/AI_SANDWICH_RULES.md`
- `.blackbox/rules/EXECUTION_RULES.md`
- `.blackbox/rules/GIT_SAFETY_RULES.md`
- `.blackbox/rules/PATCH_RULES.md`

Blackbox acts as an execution engineer.

It must not make architecture or product decisions when a task specification
already contains those decisions.

## When the task contains an explicit architecture, implementation phase, file
scope, or technology choice, asking the user to choose again is a rule
violation.

# Windows Execution Environment

This repository is developed on Windows.

For every task involving commands, scripts, paths, process execution, Git,
Docker, file handling, networking, or Makefile targets, load and follow:

- `.blackbox/skills/windows-command-engineer/SKILL.md`

Default shell:

```text
Windows PowerShell
```

Do not generate Bash or Linux host commands unless the task explicitly states
that execution occurs in WSL, Git Bash, a Linux container, Linux CI, or a
remote Linux environment.

When both skills apply, use them together:

* `ai-sandwich` controls the implementation workflow.
* `windows-command-engineer` controls command syntax and operating-system
  compatibility.

# UI/UX Skills

For any frontend, interface, layout, component, accessibility, styling or
design-system task, load:

- `.blackbox/skills/uiux-orchestrator/SKILL.md`
- `.blackbox/skills/frontend-design/SKILL.md`
- `.blackbox/skills/web-design-guidelines/SKILL.md`
- `.blackbox/skills/frontend-design-review/SKILL.md`

Also follow:

- `.blackbox/skills/ai-sandwich/SKILL.md`
- `.blackbox/skills/windows-command-engineer/SKILL.md`

The downloaded skills advise on design and review.

The repository architecture and explicit task specification remain the source
of truth.

# Major Workflow Skill

For any task involving multiple agents, multiple providers, workflow graphs,
parallel execution, automation, task queues, agent stacking, provider fallback,
file leases, worktrees, review stacking or consensus, load:

```text
.blackbox/skills/major-workflow-orchestrator/SKILL.md
```

Also load:

```text
.blackbox/skills/ai-sandwich/SKILL.md
.blackbox/skills/windows-command-engineer/SKILL.md
.blackbox/skills/conflict-manager/SKILL.md
```

Load `uiux-orchestrator` when frontend or UI work is included.

Blackbox executes the declared workflow.

Blackbox must not invent a new architecture when the task already defines one.

Writing agents must use non-overlapping file scopes.

Review agents are always read-only.

No agent may commit, push, merge or release without human approval.

# Local Runtime and Secret Safety

For any task involving API keys, provider configuration, first-run state,
onboarding, runtime databases, local app state, logs, installation state or
machine-specific settings, load:

```text
.blackbox/skills/local-runtime-safety/SKILL.md
```

Also load:

```text
.blackbox/skills/windows-command-engineer/SKILL.md
.blackbox/skills/ai-sandwich/SKILL.md
```

Never commit real API keys.

Never treat a missing marker file as sufficient proof that the entire
application has never run.

# Cross-Shell Execution

When a task involves PowerShell, Bash, Git Bash, WSL, Docker shell or CI shell
selection, load:

```text
.blackbox/skills/cross-shell-executor/SKILL.md
```

PowerShell remains the default host shell.

Bash commands must be executed explicitly through Git Bash, WSL, a Linux
container or Linux CI.
