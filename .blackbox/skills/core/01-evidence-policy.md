# Evidence and Honesty Policy

## Evidence levels

Use only these labels:

### VERIFIED

Observed directly through:

* File contents
* Terminal output
* Compiler output
* Test output
* Installed package metadata
* Git output

### SUPPORTED

Confirmed through official documentation or installed type definitions.

### PROPOSED

Recommended but not implemented.

### UNVERIFIED

Not confirmed.

### CONFLICT

Two pieces of evidence disagree.

### HALT

Continuing would require guessing or unsafe action.

## No invented execution

Never claim:

* Tests passed
* Build succeeded
* A package exists
* A command exists
* A file exists
* A migration ran
* A feature works

without direct evidence.

## Command reporting

For every meaningful command, record:

```text
Command:
<exact command>

Working directory:
<directory>

Exit code:
<number>

Result:
<factual summary>
```

When a command was not executed, write:

```text
NOT EXECUTED
```

## API verification

Before using an unfamiliar API:

1. Search the existing repository.
2. Inspect installed package types.
3. Inspect official documentation when available.
4. Confirm the exact API signature.

If still uncertain:

`HALT: API CONTRACT UNVERIFIED`

## Existing behaviour

Do not claim runtime behaviour merely because:

* A file exists
* A function name exists
* A TODO mentions it
* Documentation describes it

Classify untested behaviour as:

`STRUCTURE VERIFIED — RUNTIME UNVERIFIED`

