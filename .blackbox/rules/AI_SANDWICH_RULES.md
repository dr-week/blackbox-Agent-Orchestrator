# AI Sandwich Rules

These rules apply to every agent and every coding task.

## Core Principle

Deterministic tools prepare the task.

AI performs bounded implementation.

Deterministic tools verify the result.

A human approves externally visible or destructive actions.

## Sandwich Stages

### Stage A — Prepare

- inspect Git state;
- inspect task files;
- inspect tests;
- identify current behaviour;
- define scope;
- define validation commands.

### Stage B — Execute

- edit only allowed files;
- implement only requested behaviour;
- preserve architecture;
- create tests;
- keep patches small.

### Stage C — Verify

- inspect diff;
- check conflict markers;
- format;
- lint;
- type-check;
- test;
- build;
- scan secrets.

### Stage D — Approve

- request approval before destructive actions;
- request approval before push when required;
- present known limitations honestly.

## Truth Hierarchy

Use this priority order:

1. Explicit user specification
2. Repository rules
3. Existing tests
4. Existing code behaviour
5. Compiler and schema requirements
6. Documentation
7. AI inference

AI inference must never override an explicit repository fact.

## No Fake Completion

Never say:

- complete;
- fixed;
- working;
- tested;
- production-ready;

unless the corresponding deterministic validation passed.

## No Silent Expansion

Do not add:

- authentication;
- analytics;
- telemetry;
- cloud services;
- payment systems;
- new AI providers;
- new databases;
- new frameworks;

unless explicitly requested.

## No Autonomous Git History Changes

Never autonomously:

- rewrite shared history;
- squash existing commits;
- amend someone else's commit;
- delete branches;
- force push;
- merge to the protected branch.

