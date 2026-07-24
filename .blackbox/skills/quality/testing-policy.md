# Testing Policy

## Required tests per task

Every task must define required tests before implementation begins.

If no tests are specified:

```text
HALT: REQUIRED TESTS NOT DEFINED
```

## Smallest relevant test

Before running the full test suite, run the smallest relevant test:

| Change Type | Smallest Test |
|-------------|---------------|
| Rust backend function | `cargo test <function_name>` |
| Rust backend module | `cargo test --lib <module>` |
| Vue component | `npm run typecheck` on changed file |
| TypeScript change | `npx tsc --noEmit` on changed file |
| Documentation | Manual review (no automated test) |

## Required quality checks

| Check | Command | Required |
|-------|---------|----------|
| Rust type check | `cargo check` | For Rust changes |
| Rust formatting | `cargo fmt -- --check` | For Rust changes |
| Rust linter | `cargo clippy -- -D warnings` | For Rust changes |
| Rust tests | `cargo test` | For Rust changes |
| Vue type check | `npm run typecheck` | For Vue changes |
| Vue build | `npm run build` | For Vue changes |
| VS Code extension compile | `npm run compile` | For extension changes |

## Test evidence

All test results must be recorded with:

- Exact command run
- Exit code
- Summary of output (pass/fail counts)
- Any error messages if failed

## Failure handling

If tests fail:

1. Read the error output carefully
2. Make a focused fix (not a blind retry)
3. Re-run the smallest relevant test
4. If still failing after one evidence-based attempt:

```text
HALT: TEST_FAILURE_UNCLEAR

Command:
<exact command>

Exit code:
<number>

Error:
<relevant error output>

Attempted fix:
<what was tried>

Next action:
<what needs investigation>
```

Do not retry blindly. Do not skip or disable failing tests.

