# AI Sandwich Review

## Task

- Task ID:
- Branch:
- Commit:
- Reviewer:

## Scope Check

- [ ] Only allowed files changed
- [ ] No unrelated refactor
- [ ] No framework replacement
- [ ] No secrets added

## Behaviour Check

- [ ] Required behaviour implemented
- [ ] Existing behaviour preserved
- [ ] Error cases handled
- [ ] User-visible messages are accurate

## Rust Check

- [ ] No avoidable panic paths
- [ ] Typed errors used
- [ ] Async locks handled safely
- [ ] Commands use argument arrays
- [ ] Internal errors are not leaked

## Frontend Check

- [ ] Payloads typed
- [ ] Shared state belongs in Pinia
- [ ] Event listeners are cleaned up
- [ ] Loading states exist
- [ ] Error states exist

## Git Check

- [ ] Feature branch used
- [ ] No conflict markers
- [ ] No generated junk
- [ ] Commit message is clear

## Validation

```text
cargo fmt:
cargo clippy:
cargo test:
type-check:
frontend tests:
frontend build:
```

## Decision

- [ ] Approve
- [ ] Request changes
- [ ] Block

## Notes

