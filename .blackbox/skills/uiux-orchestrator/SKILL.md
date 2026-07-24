---
name: uiux-orchestrator
description: Coordinates UI planning, implementation and review using the installed frontend-design, web-design-guidelines and frontend-design-review skills.
---

# UI/UX Orchestrator

## Purpose

Build and review production-quality interfaces without allowing the coding
agent to invent a new product architecture.

Use this skill for:

- desktop application screens;
- dashboards;
- settings pages;
- installer interfaces;
- application cards;
- navigation systems;
- responsive layouts;
- accessibility reviews;
- visual consistency;
- interface copy;
- interaction states.

## Required Skills

Load these skills when available:

1. `frontend-design`
2. `web-design-guidelines`
3. `frontend-design-review`
4. `ai-sandwich`
5. `windows-command-engineer`

## Responsibility Split

### `frontend-design`

Use before implementation for:

- visual direction;
- typography;
- hierarchy;
- layout rhythm;
- distinguishing the interface from generic AI designs;
- selecting one memorable visual signature.

It may propose visual decisions.

It must not replace the existing framework or application architecture.

### `web-design-guidelines`

Use after implementation for:

- accessibility;
- keyboard navigation;
- focus states;
- forms;
- labels;
- error states;
- responsive behaviour;
- interaction usability;
- common web-interface problems.

Report findings using file paths and line numbers where possible.

### `frontend-design-review`

Use during final review for:

- design-system consistency;
- interaction quality;
- responsive implementation;
- trustworthy UI behaviour;
- production readiness;
- component craft.

### `ai-sandwich`

Controls:

- repository inspection;
- bounded implementation;
- deterministic validation;
- human approval;
- Git safety.

### `windows-command-engineer`

Controls:

- PowerShell commands;
- Windows paths;
- `.ps1` scripts;
- Windows-native file operations.

## Mandatory UI Workflow

```text
Read existing interface and design tokens
        ↓
Identify the screen's single job
        ↓
Create a compact UI specification
        ↓
Implement inside the existing architecture
        ↓
Run frontend checks
        ↓
Audit accessibility and usability
        ↓
Review visual consistency
        ↓
Human screenshot review
```

## UI Specification Format

Before editing, output only:

```text
Screen:
Primary user:
Primary task:
Existing components:
Existing tokens:
Files to modify:
States required:
Accessibility requirements:
Validation commands:
```

Do not produce multiple unrelated design directions unless explicitly asked.

## Required States

Every interactive screen must account for:

* default;
* loading;
* empty;
* success;
* error;
* disabled;
* keyboard focus;
* narrow viewport;
* long text;
* unavailable backend.

Do not display fake successful states.

## ForgeCore Design Rules

For ForgeCore and the Agent Orchestrator:

* preserve the existing dark desktop identity;
* use compact information density;
* keep one clear primary action per section;
* avoid excessive glass blur;
* avoid decorative gradients on every panel;
* avoid giant marketing-style headings;
* avoid unnecessary cards inside cards;
* avoid fake analytics;
* keep status language factual;
* show progress and errors visibly;
* make installation and Git actions understandable before execution.

## Architecture Boundaries

Do not:

* replace Vue;
* add another UI framework;
* add Tailwind unless explicitly approved;
* replace Pinia;
* move business logic into components;
* store secrets in frontend state;
* invent backend responses;
* use arbitrary mock data in production;
* remove working components only to simplify styling.

## Validation

Inspect existing package scripts first.

Run applicable commands such as:

```powershell
npm run type-check
npm run test
npm run build
```

Also verify:

* no TypeScript errors;
* no console errors;
* keyboard navigation works;
* focus is visible;
* controls have accessible names;
* reduced motion is respected;
* loading and error states are present;
* narrow layouts remain usable.

## Reporting

Return:

```text
IMPLEMENTATION RESULT

Files changed:
Validation:
Accessibility findings:
Visual review:
Known limitations:
Human review required:
```

Never claim that UI quality has been visually confirmed unless a screenshot or
running application was actually inspected.
