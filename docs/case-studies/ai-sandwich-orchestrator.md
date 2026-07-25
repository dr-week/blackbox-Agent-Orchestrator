# Case Study: Teaching AI Agents Not to Touch Everything

## The problem

The project started with a familiar idea:

> Give an AI agent the repository and ask it to help.

That worked until several agents began helping at the same time.

One changed the frontend. Another changed Git rules. A third generated Linux
commands for a Windows terminal. A fourth attempted to resolve a merge by
choosing one entire side.

The agents were productive. They were also occasionally productive in
opposite directions.

## What failed

The early workflow had five recurring problems:

1. Agents operated directly inside the same working tree.
2. File ownership was unclear.
3. AI output was treated like repository truth.
4. Commands mixed PowerShell and Bash syntax.
5. Long inline commands failed in increasingly creative ways.

One malformed pipeline replaced PowerShell's `$_` variable and repeated the
same error for almost every file in the repository. This was technically
consistent, which was not comforting.

## The solution

The project adopted the AI Sandwich:

```text
Deterministic inspection
        ↓
Bounded AI implementation
        ↓
Deterministic validation
        ↓
Human approval
```

The workflow now separates:

* planning;
* file ownership;
* implementation;
* review;
* tests;
* Git completion.

Writing agents receive non-overlapping file scopes.

Review agents remain read-only.

PowerShell commands are generated through a Windows-specific skill.

Secrets and runtime state live outside Git.

## The result

The repository now has:

* explicit agent roles;
* file leases;
* feature-branch rules;
* Windows-native command rules;
* conflict-management guidance;
* UI/UX skills;
* provider-routing foundations;
* deterministic validation;
* local state and secret boundaries.

The goal is not to make agents perfectly intelligent.

The goal is to make imperfect intelligence safe, observable and useful.

## What we learned

### AI should propose; tools should prove

A model may suggest that code works.

The compiler is allowed to disagree.

### Parallel reading is cheap; parallel writing is expensive

Several agents can review one patch safely.

Several agents editing one shared file become a group project with no meeting.

### Local state is not source code

API credentials, installation IDs and first-run state do not belong in Git.

### Automation requires stop conditions

A retry without a limit is not resilience.

It is a loop wearing a tie.

## Next milestone

The next milestone adds:

* provider abstraction;
* agent profile management;
* workflow execution graphs;
* approval queues;
* provider health;
* usage limits;
* reusable app lifecycle management.

