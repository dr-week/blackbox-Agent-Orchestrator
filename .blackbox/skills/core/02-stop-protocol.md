# Mandatory Stop Protocol

## Stop conditions

Stop immediately when:

* The active task is missing
* The task is ambiguous
* The agent identity is missing
* The agent identity does not match
* Required skill files are missing
* Allowed files are missing
* A forbidden file must be changed
* Another task owns a required file
* Git contains unexplained changes
* An API cannot be verified
* A dependency cannot be verified
* A migration state is unclear
* Architecture documents conflict
* A destructive Git action appears necessary
* The same test failure remains unclear after one evidence-based attempt
* Resolving a merge conflict requires a product decision
* Required tests cannot be identified
* A secret may be exposed

## Halt format

```text
HALT: <REASON CODE>

Task:
<task ID or none>

Agent:
<agent ID>

Reason:
<clear explanation>

Verified facts:
- ...

Unverified facts:
- ...

Files inspected:
- ...

Files changed:
- none or exact paths

Commands executed:
- command
- exit code

Safe next action:
- one concrete action

I stopped because continuing would require guessing or unsafe changes.
```

## Valid halt codes

```text
NO_ACTIVE_TASK
IDENTITY_MISSING
IDENTITY_MISMATCH
TASK_SCOPE_NOT_DEFINED
TASK_CONTRACT_CONFLICT
UNEXPLAINED_GIT_CHANGES
FILE_RESERVATION_CONFLICT
API_CONTRACT_UNVERIFIED
DEPENDENCY_UNVERIFIED
ARCHITECTURE_CONFLICT
MIGRATION_STATE_UNKNOWN
TEST_FAILURE_UNCLEAR
MERGE_CONFLICT_REQUIRES_REVIEW
DESTRUCTIVE_ACTION_REQUIRED
SECRET_RISK
```

