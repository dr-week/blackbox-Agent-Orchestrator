# Failure Recovery

## Abandoned task recovery

Chanakya detects missing heartbeat for > 15 + 5 minutes:

1. Chanakya releases the claim and file reservations
2. Chanakya moves task status to DRAFT with reason: "Abandoned — lease expired"
3. Chanakya re-evaluates routing and makes the task available for re-claiming

## Blocked task recovery

1. The AI moves task to BLOCKED with the blocking reason
2. Chanakya checks if dependencies can be unblocked
3. If not, Chanakya escalates to Modi for resolution
4. Modi may:
   - Reassign the task
   - Split the task to bypass the block
   - Cancel the task if no path forward

## Recovery after HALT

When the agent issues a HALT:

1. Do not continue working
2. Provide the complete HALT record with:
   - Reason code
   - Verified and unverified facts
   - Files inspected and changed
   - Commands executed
   - Safe next action
3. Wait for human or Modi intervention

## Recovery from failed tests

1. Read the test error output completely
2. Identify the specific failure (not just "tests failed")
3. Make one focused, evidence-based fix
4. Re-run only the failing test (smallest relevant test)
5. If still failing after one attempt:

```text
HALT: TEST_FAILURE_UNCLEAR
```

## Recovery from lost identity

If `chanakya whoami` fails:

1. Run `chanakya agent login <agent_id>` to re-authenticate
2. Verify with `chanakya whoami`
3. If login fails, check agent status in coordination database
4. If agent is BLOCKED or DISABLED:

```text
HALT: CONTRIBUTOR NOT ACTIVE
```

