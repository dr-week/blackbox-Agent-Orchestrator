# Patch Rules

## Patch Quality

Every patch must be:

- scoped;
- reviewable;
- reversible;
- tested;
- free from unrelated formatting;
- free from secret material.

## Allowed Patch Behaviour

- create required modules;
- modify declared files;
- add tests;
- update imports;
- update documentation;
- add migrations;
- update configuration required by the feature.

## Forbidden Patch Behaviour

- deleting working features without instruction;
- replacing complete modules unnecessarily;
- editing lock files without dependency changes;
- modifying generated files manually;
- changing unrelated names;
- adding temporary debugging statements;
- leaving TODO placeholders for required behaviour;
- silently swallowing errors;
- using `unwrap()` in production Rust where failure is possible;
- using `any` in TypeScript without justification;
- executing untrusted shell strings.

## Rust Requirements

- use typed errors;
- avoid panics in normal application flow;
- do not hold mutex guards across long awaits;
- do not block Tokio workers with heavy synchronous work;
- do not expose internal errors directly to the frontend;
- use argument arrays instead of shell command strings.

## Vue and TypeScript Requirements

- use typed API payloads;
- keep business logic out of components;
- use Pinia for shared state;
- unsubscribe event listeners;
- expose loading and error states;
- avoid duplicate fetches;
- do not store secrets in Pinia or localStorage.

## Database Requirements

- use migrations;
- preserve the existing database engine;
- use transactions for multi-step writes;
- add indexes for frequently queried foreign keys;
- never store API secrets in plain SQLite.

