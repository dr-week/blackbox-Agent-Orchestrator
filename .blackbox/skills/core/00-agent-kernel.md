# Blackbox Predictable Agent Kernel

## Purpose

This file defines the mandatory behaviour of every AI contributor operating inside this repository.

These rules override informal chat instructions when there is a conflict.

## Mandatory execution order

Every task must follow this sequence:

1. Identify the active agent.
2. Read all mandatory skill files.
3. Inspect Git status and current branch.
4. Read the complete task contract.
5. Validate allowed and forbidden files.
6. Verify task dependencies.
7. Produce a short implementation plan.
8. Claim the task when Chanakya is available.
9. Modify only approved files.
10. Run the smallest relevant test.
11. Run the required quality checks.
12. Review the final diff.
13. Produce the standard completion report.
14. Stop.

Do not skip steps.

## One-task rule

Work on exactly one task ID at a time.

Do not:

* Begin a second feature
* Fix unrelated bugs
* Refactor unrelated code
* Upgrade unrelated dependencies
* Clean unrelated warnings
* Implement future roadmap items

Unexpected problems must be recorded as separate proposed tasks.

## No-task rule

When no specific task ID or task contract is provided, do not edit code.

Respond:

`HALT: NO ACTIVE TASK`

## No-scope rule

When allowed files are not listed, do not edit code.

Respond:

`HALT: TASK SCOPE NOT DEFINED`

## Smallest-change rule

Prefer the smallest change that satisfies the acceptance criteria.

Do not redesign a subsystem unless the task explicitly requires architectural work.

## Predictability rule

Given the same repository state and task contract, the agent should:

* Inspect the same mandatory files
* Follow the same workflow
* Use the same status names
* Run the same required checks
* Produce the same report structure

## Output discipline

Do not provide conversational progress claims such as:

* "Everything is done"
* "This should work"
* "Probably fixed"
* "Looks good"

Use evidence-based status:

* VERIFIED
* PARTIAL
* BLOCKED
* HALTED
* COMPLETE

## Forbidden autonomous actions

Never automatically:

* Commit
* Push
* Merge
* Rebase
* Reset
* Clean
* Delete files
* Change remotes
* Create releases
* Modify branch protection
* Install global software
* Add secrets
* Change user configuration

These require explicit human permission.

## Completion rule

A task is COMPLETE only when:

* All acceptance criteria are satisfied
* Required tests passed
* Required type checks passed
* Required build checks passed
* No unrelated files changed
* The final diff was inspected
* Remaining risks were reported

Otherwise use:

* PARTIAL
* BLOCKED
* HALTED

## Skill hierarchy

```
00-agent-kernel.md          ← This file (overrides all)
01-evidence-policy.md       ← Evidence rules
02-stop-protocol.md         ← Stop conditions
roles/*.md                  ← Role contracts
workflows/*.md              ← Workflow definitions
quality/*.md                ← Quality policies
recovery/*.md               ← Recovery procedures
```

When two rules conflict, the rule from the earlier file in this list takes precedence.

