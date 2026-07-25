---
name: local-runtime-safety
description: Safely manages local application state, machine-specific configuration, API credential references, first-start detection, app-data directories, ignored runtime files, and secret boundaries on Windows.
---

# Local Runtime Safety

## Purpose

Use this skill whenever a task involves:

- API keys;
- provider credentials;
- local configuration;
- first-run or onboarding state;
- installation identity;
- machine-specific settings;
- application data;
- runtime databases;
- logs;
- downloads;
- rollback files;
- recovery after a crash.

## Core separation

Use three distinct categories.

### Tracked configuration

Allowed in Git:

- schemas;
- examples;
- provider names;
- model placeholders;
- default non-secret settings;
- documentation;
- migrations.

Examples:

```text
.local.example.json
.env.example
docs/configuration.md
```

### Ignored local configuration

Never commit:

```text
.local/
.env
.env.local
provider-credentials.json
api-keys.json
```

### Operating-system secret storage

Production credentials belong in:

```text
Windows Credential Manager
```

Do not store production API keys in:

* SQLite;
* Pinia;
* localStorage;
* tracked JSON;
* logs;
* Git history;
* frontend bundles.

## First-start state

Do not detect first start only by checking whether one file exists.

Use:

```text
state schema version
installation ID
first-start timestamp
onboarding completion
database migration status
application version
clean-shutdown marker
```

A missing state file means state must be initialized.

A corrupt state file means recovery must be attempted or the user must be
shown a clear repair option.

A future unsupported schema must not be silently overwritten.

## Windows storage

Development repository state may temporarily use:

```text
.forgecore-state/
```

Production must use the Tauri application data directory.

Typical Windows location:

```text
%LOCALAPPDATA%\ForgeCore\
```

Never hard-code a specific Windows user name.

Use application data APIs or environment variables.

## Atomic state updates

Never overwrite the active state file directly during multi-step writes.

Use:

```text
write temporary file
validate serialization
rename temporary file atomically
```

Keep one backup when state corruption would block startup.

## Logging safety

Before logging configuration:

* remove API keys;
* remove tokens;
* remove authorization headers;
* remove credential references when sensitive;
* truncate large prompt content.

Never log full provider configuration blindly.

## Git safety

Ensure `.gitignore` excludes local state and credentials.

Before commit, run a secret scan.

If an ignored secret was previously committed, `.gitignore` does not remove it
from Git history. Stop and report that remediation is required.

## Definition of done

The task is complete when:

* secrets are outside Git;
* tracked examples contain placeholders only;
* first-start detection is versioned;
* state writes are atomic;
* unsupported schemas are rejected;
* onboarding completion is persisted;
* clean shutdown is recorded;
* local state survives application restart;
* unit tests cover initialization, recovery and schema handling.

