# Task Routing Rules

## Overview

Tasks in the two-AI contribution system are routed to either Modi (Lead Architect) or Amit Shah (Fast Executor) based on a calculated routing score and a set of boolean flags.

## Routing Fields

Every task must define these fields:

| Field | Range | Description |
|-------|-------|-------------|
| `complexity` | 1–5 | How complex is the implementation? |
| `risk` | 1–5 | How risky is the change (regression, data loss)? |
| `ambiguity` | 1–5 | How uncertain are the requirements? |
| `blast_radius` | 1–5 | How many components/systems are affected? |
| `estimated_files` | integer | Number of files expected to change |
| `cross_package` | true/false | Does the change span multiple packages? |
| `database_change` | true/false | Does the change involve database schema? |
| `protocol_change` | true/false | Does the change affect IPC or WebSocket protocols? |
| `security_sensitive` | true/false | Does the change touch security boundaries? |

## Routing Score

```
routing_score = complexity + risk + ambiguity + blast_radius
```

Minimum score: 4 (all fields at 1)
Maximum score: 20 (all fields at 5)

## Assignment Rules

### Assign to Amit Shah ONLY when ALL conditions are met:

| Condition | Value |
|-----------|-------|
| routing_score | <= 8 |
| estimated_files | <= 5 |
| cross_package | false |
| database_change | false |
| protocol_change | false |
| security_sensitive | false |
| No protected file affected | true |

### Assign to Modi when ANY condition is met:

| Condition | Value |
|-----------|-------|
| routing_score | >= 11 |
| estimated_files | > 5 |
| cross_package | true |
| database_change | true |
| protocol_change | true |
| security_sensitive | true |
| Protected file affected | true |

### Modi Inspection Required (9–10):

Tasks with `routing_score` of 9 or 10 are escalated to Modi for:

1. Inspection of the task definition
2. Possible splitting into smaller child tasks
3. Potential re-evaluation of routing fields
4. Final routing decision

## Protected Areas

Verified protected files and directories in this repository:

| Path | Reason |
|------|--------|
| `orchestrator-app/src-tauri/` | Rust backend, Tauri IPC, WebSocket, build verification |
| `orchestrator-app/src-tauri/src/lib.rs` | Tauri command registration (IPC security boundary) |
| `orchestrator-app/src-tauri/src/orchestrator.rs` | Agent orchestration pipeline |
| `orchestrator-app/src-tauri/src/websocket.rs` | WebSocket protocol implementation |
| `orchestrator-app/src-tauri/src/stitch.rs` | Stitch CLI integration |
| `orchestrator-app/src-tauri/src/payload.rs` | Protocol message definitions |
| `orchestrator-app/src-tauri/src/file_tracker.rs` | File hashing and state tracking |
| `orchestrator-app/src-tauri/src/build_verifier.rs` | Build verification logic |
| `orchestrator-app/src-tauri/src/db.rs` | Database operations |
| `orchestrator-app/src-tauri/Cargo.toml` | Rust dependencies |
| `orchestrator-app/src-tauri/Cargo.lock` | Rust dependency lock |
| `orchestrator-app/src-tauri/tauri.conf.json` | Tauri configuration |
| `orchestrator-app/src-tauri/build.rs` | Build script |
| `vscode-bridge/src/` | VSCode extension source |
| `vscode-bridge/src/extension.ts` | Extension entry point, patch logic |
| `.github/workflows/` | CI/CD configurations |
| `package.json` | Project dependencies (root) |
| `package-lock.json` | Project dependency lock |

## Routing Decision Flowchart

```
                    ┌──────────────┐
                    │  New Task    │
                    └──────┬───────┘
                           │
                    ┌──────▼───────┐
                    │  Calculate   │
                    │ Routing Score│
                    └──────┬───────┘
                           │
              ┌────────────┼────────────┐
              │            │            │
         <= 8 │       9–10 │       >= 11
              │            │            │
       ┌──────▼──┐   ┌────▼────┐  ┌────▼──────┐
       │ Check   │   │ Escalate│  │ Assign to │
       │ all     │   │ to Modi │  │   Modi    │
       │ flags   │   │ for     │  │           │
       └────┬────┘   │ review  │  └───────────┘
            │        └─────────┘
     ┌──────┼──────┐
     │      │      │
   ALL    ANY    MIXED
  PASS    FAIL
     │      │      │
     ▼      ▼      ▼
  Amit    Modi   Modi
  Shah           (re-evaluate)
```

## Operating Rules

1. **No task record → No coding** — Every change must have a corresponding task record.
2. **No task claim → No editing** — An AI must claim the task before making changes.
3. **No file reservation → No file write** — Files must be reserved to prevent conflicts.
4. **No required tests → No completion** — All required tests must pass before marking done.
5. **No handoff → No transfer** — All transfers between AIs require a structured handoff.
6. **No review → No merge** — Amit Shah's work requires Modi review before merging.

