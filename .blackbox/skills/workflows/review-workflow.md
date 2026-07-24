# Review Workflow

## Review ownership

| Scenario | Reviewer | Approval Required |
|----------|----------|-------------------|
| Amit Shah completed production-code task | Modi | Yes |
| Amit Shah completed documentation task | Modi (optional) | Recommended |
| Modi completed architecture task | Self-review + peer | Recommended |
| Modi completed low-risk task | Self-review | Accepted |
| Merge conflict resolution | Modi or Human | See ownership rules |

## Modi review process

When reviewing Amit Shah's work:

1. Read the task contract and acceptance criteria
2. Inspect all changed files
3. Verify no forbidden files were touched
4. Check implementation correctness
5. Verify tests pass
6. Check for security issues
7. Check for architectural consistency
8. Approve or request changes

## Review outcomes

### APPROVED

```text
REVIEW: APPROVED

Task:
<ID>

Reviewer:
Modi

Changes:
- <summary>

Verdict:
Approved for merge.

Next action:
Mark DONE and merge to master.
```

### CHANGES_REQUESTED

```text
REVIEW: CHANGES REQUESTED

Task:
<ID>

Reviewer:
Modi

Issues:
1. <description>
2. <description>

Required changes:
- <concrete action>

Next action:
Move to CHANGES_REQUESTED, assign back for fixes.
```

## Self-review guidelines for Modi

Before marking DONE:

1. Re-read the task contract
2. Verify all acceptance criteria met
3. Run required tests
4. Inspect the final diff
5. Check for unrelated changes
6. Verify no secrets or debug code
7. Record risks and unverified items

