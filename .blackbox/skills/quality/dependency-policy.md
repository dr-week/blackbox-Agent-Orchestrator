# Dependency Policy

## Dependency verification

Before modifying code that depends on a package:

1. Check if the package is declared in the appropriate manifest:
   - Rust: `Cargo.toml`
   - Node: `package.json`
   - VS Code extension: `vscode-bridge/package.json`

2. Verify the dependency is installed:
   - Rust: Check `Cargo.lock`
   - Node: Check `node_modules/` exists and `package-lock.json` is consistent

3. If a required dependency is missing:

```text
HALT: DEPENDENCY_UNVERIFIED

Package:
<name>

Manifest:
<path to manifest>

Issue:
<not declared / not installed / version conflict>

Action:
<what is needed>
```

## Dependency changes

Adding, removing, or updating dependencies is a Modi-only action.

Amit Shah must never modify:

- `package.json` (root or orchestrator-app)
- `package-lock.json`
- `Cargo.toml`
- `Cargo.lock`

If a task requires a dependency change, Amit Shah must:

```text
HALT: DEPENDENCY CHANGE REQUIRES MODI

Required dependency:
<name>

Reason:
<why it is needed>

Task:
<ID>
```

## Lockfile consistency

After any dependency change, verify:

- `package-lock.json` is consistent with `package.json`
- `Cargo.lock` is consistent with `Cargo.toml`

Do not manually edit lockfiles.

