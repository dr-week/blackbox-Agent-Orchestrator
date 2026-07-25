---
name: conflict-manager
description: Safely analyzes Git merge and rebase conflicts without automatically committing, pushing, or modifying repository history.
---

# Conflict Manager

## Purpose

Assist developers with understanding and resolving Git conflicts using an AI Sandwich workflow.

## Mandatory workflow

1. Git collects repository state.
2. AI analyzes conflict content.
3. AI proposes a patch or explanation.
4. Developer reviews the proposal.
5. Deterministic checks validate the result.
6. Developer explicitly commits and pushes.

## Allowed actions

- Read `git status`.
- Read `git diff`.
- Read conflicted files.
- Read nearby related source files.
- Explain current and incoming changes.
- Identify deleted or duplicated logic.
- Suggest a unified diff.
- Suggest relevant tests.
- Write reports inside `.conflict-reports/`.

## Forbidden actions

- Never run `git add`.
- Never run `git commit`.
- Never run `git push`.
- Never run `git push --force`.
- Never run `git reset --hard`.
- Never automatically continue a rebase.
- Never automatically complete a merge.
- Never choose all current changes.
- Never choose all incoming changes.
- Never access `.env`, credentials, tokens, or secret files.
- Never modify files outside the declared task scope.

## Conflict analysis rules

For each conflicted file:

1. Describe the purpose of the file.
2. Explain the current branch change.
3. Explain the incoming branch change.
4. Identify whether both changes can coexist.
5. Identify behavioural risks.
6. Recommend a resolution.
7. Produce a proposed unified diff.
8. List tests required before approval.

## Safety requirements

- Treat Git as the source of repository truth.
- Treat tests as the source of behavioural truth.
- Treat AI output only as a proposal.
- Stop when intent cannot be determined.
- Ask for human approval before applying any patch.

