# AI Sandwich Workflow

## Command

Use this workflow when the task says:

```text
Use the ai-sandwich skill.
```

## Stage 1 — Inspect

Run:

```powershell
git status
git branch --show-current
git log --oneline -10
```

Read:

- `.blackbox/skills/ai-sandwich/SKILL.md`
- `.blackbox/rules/AI_SANDWICH_RULES.md`
- `.blackbox/rules/EXECUTION_RULES.md`
- `.blackbox/rules/GIT_SAFETY_RULES.md`
- `.blackbox/rules/PATCH_RULES.md`

Read every file named by the task.

## Stage 2 — Plan

Produce no more than:

- Files to inspect:
- Files to change:
- Files to create:
- Commands:
- Risks:

Do not produce architecture alternatives.

## Stage 3 — Implement

Edit only task-scoped files.

After each logical unit:

```powershell
git diff --check
```

## Stage 4 — Verify

Run repository checks.

Do not continue to Git completion while any required check fails.

## Stage 5 — Review

Generate an execution report using:

- `.blackbox/templates/AI_EXECUTION_REPORT.md`

## Stage 6 — Commit

Only when instructed:

```powershell
git add <explicit-files>
git diff --cached
git commit -m "<approved-message>"
```

## Stage 7 — Push

Only when instructed:

```powershell
git push -u origin <feature-branch>
```

Never merge automatically.

