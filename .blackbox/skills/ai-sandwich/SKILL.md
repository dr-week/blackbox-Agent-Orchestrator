---
name: ai-sandwich
description: Executes coding tasks using deterministic preparation, bounded AI implementation, deterministic verification, and human approval.
---

# AI Sandwich Skill

## Purpose

Implement repository changes using the AI Sandwich model:

1. Deterministic preparation
2. Bounded AI execution
3. Deterministic verification
4. Human approval
5. Controlled Git completion

The AI is an implementation worker.

The AI is not the source of repository truth.

Git, compilers, tests, schemas, and explicit task specifications are the sources
of truth.

---

# Mandatory Flow

Every implementation task must follow this exact order:

```text
Repository inspection
        ↓
Task boundary validation
        ↓
Deterministic plan
        ↓
AI implementation
        ↓
Diff inspection
        ↓
Compiler and test validation
        ↓
Human approval
        ↓
Commit
        ↓
Push feature branch
```

Do not skip or reorder stages.

## Layer 1 — Deterministic Preparation

Before editing any file:

1. Run `git status`.
2. Detect active merge, rebase, cherry-pick, or revert.
3. Confirm the current branch.
4. Confirm the task is not being developed directly on `master` or `main`.
5. Read all files listed in the task scope.
6. Read related tests.
7. Read repository rules.
8. Record existing behaviour.
9. Record validation commands.
10. Create a short execution plan.

Do not change code before repository inspection is complete.

## Layer 2 — Bounded AI Execution

The AI **may**:

- create files explicitly requested by the task;
- edit files inside the declared scope;
- implement deterministic business logic;
- add tests;
- add typed interfaces;
- add documentation;
- run formatting tools;
- run compilers;
- run tests;
- produce a patch;
- explain errors;
- make small corrections required to pass validation.

The AI **must not**:

- redesign the architecture;
- replace frameworks;
- change the database engine;
- introduce a new UI framework;
- change package managers;
- change the default branch;
- delete working systems;
- broaden the task scope;
- add unrelated abstractions;
- add speculative features;
- commit automatically without validation;
- push directly to `master` or `main`;
- force push;
- use `git reset --hard`;
- discard unknown user changes;
- expose secrets;
- invent missing repository facts.

## Layer 3 — Deterministic Verification

After implementation, always run:

- `git diff --check`
- repository formatter
- repository linter
- type checker
- unit tests
- integration tests when present
- production build
- secret scan
- final `git status`
- final diff review

For this repository, inspect available scripts before selecting commands.

Likely checks include:

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test`
- `npm run type-check`
- `npm run test`
- `npm run build`

Do not claim success unless the command completed successfully.

## Layer 4 — Human Approval

Stop before destructive or externally visible actions.

Human approval is required before:

- applying an ambiguous conflict resolution;
- deleting user files;
- database-destructive migrations;
- uninstalling software;
- changing release credentials;
- pushing a branch;
- opening a pull request;
- merging;
- publishing a release;
- writing secrets;
- changing production infrastructure.

When approval is required, report the exact action and wait.

## Layer 5 — Controlled Git Completion

**Allowed**:

- `git add <explicit-files>`
- `git commit -m "<message>"`
- `git push -u origin <feature-branch>`

**Forbidden**:

- `git push --force`
- `git push origin master`
- `git push origin main`
- `git reset --hard`
- `git clean -fd`
- `git checkout -- .`
- `git restore .`

Use `--force-with-lease` only when explicitly approved and only on a personal
feature branch.

## Planning Rule

The AI may create an implementation plan, but it must not make product or
architecture decisions outside the task.

The plan must contain only:

- files to inspect;
- files to change;
- deterministic commands;
- expected outputs;
- validation steps;
- known risks.

Do not propose alternative frameworks unless the task explicitly requests an
architecture comparison.

## Execution Rule

When the task specification is complete:

- do not ask open-ended questions;
- do not ask which framework to use;
- do not ask which phase to implement;
- do not ask whether to preserve existing systems;
- execute the specification exactly.

Ask a question only when one of these is true:

- A destructive decision is required.
- Two requirements directly contradict each other.
- A required path, repository, or credential does not exist.
- The requested action may destroy uncommitted work.
- The task cannot be completed safely without choosing between incompatible
  behaviours.

## Patch Rule

Every code change must be reviewable.

Prefer:

- small functions;
- typed interfaces;
- explicit errors;
- limited file scope;
- tests beside behaviour;
- one responsibility per module.

Avoid:

- giant generated files;
- unrelated formatting changes;
- renaming unrelated symbols;
- mass dependency upgrades;
- sweeping refactors;
- hidden side effects.

## Failure Rule

When a command fails:

1. Stop the current stage.
2. Capture the exact command.
3. Capture the exact error.
4. Identify the smallest safe correction.
5. Apply only that correction.
6. Re-run the failed command.
7. Continue only after it passes.

Never hide or summarize away compiler errors.

## Reporting Format

After each stage print:

```
STEP <number> COMPLETE

Files changed:
- ...

Commands run:
- ...

Validation:
- PASS / FAIL

Next step:
- ...
```

When blocked:

```
BLOCKED AT STEP <number>

Command:
...

Exact error:
...

Likely cause:
...

Safe correction:
...
```

Do not produce long progress essays.

## Definition of Done

A task is complete only when:

- [ ] requested behaviour exists;
- [ ] task scope was respected;
- [ ] tests were added or updated;
- [ ] format checks pass;
- [ ] lint checks pass;
- [ ] type checks pass;
- [ ] tests pass;
- [ ] production build passes;
- [ ] no conflict markers remain;
- [ ] no secrets were added;
- [ ] final diff was reviewed;
- [ ] documentation reflects reality;
- [ ] the feature branch is ready for human review.

