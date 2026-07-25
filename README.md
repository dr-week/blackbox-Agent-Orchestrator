# Blackbox Agent Orchestrator

One task goes in. Several highly confident robots discuss it.
A reviewed patch may come out.

Blackbox Agent Orchestrator is a Windows-first Tauri application for
coordinating coding agents, Git worktrees, provider APIs, task workflows,
patch reviews and deterministic validation.

The application does not assume that an AI answer is correct simply because
it arrived quickly and used confident punctuation.

## Why this exists

AI coding tools are good at execution.

They become less charming when several of them:

- edit the same file;
- disagree about architecture;
- mix Bash with PowerShell;
- retry the same broken command forever;
- commit credentials;
- announce success before tests run.

This project places those agents inside a controlled workflow.

## What Works Today

- **Desktop Runtime:** Tauri v2 (Rust) native app shell with Vue 3 frontend.
- **3-Phase Pipeline:** Google Stitch CLI (UI Gen) → Gemini API (Planning) → WebSocket Bridge → VS Code Extension.
- **AI Compliance:** Strict YAML frontmatter skills enforce safe patch application via unified diff parsing and `WorkspaceEdit` API.
- **Database Logging:** Embedded SQLite for execution history, plans, and audit trail.
- **Identity & Session Management:** Chanakya agent registration, login/logout, session heartbeats.
- **Build Verification:** Automated vue-tsc type checking and auto-fix retry loop.
- **Multi-Agent Dispatch:** Concurrent model execution with chairman evaluation for best-result selection.
- **File Tracking:** MD5 hash-based change detection and AST summary context updates.
- **Provider Abstraction:** Modular `AiProvider` trait with Gemini, OpenAI-compatible, Ollama, and Mock adapters.
- **API Key Encryption:** AES-256-GCM encrypted secret storage for provider credentials.
- **Local State & Secret Safety:** `.local/` for machine config, `.forgecore-state/` for runtime state, both Git-ignored.
- **Windows-Native Commands:** PowerShell-first execution with cross-shell support for Git Bash and WSL.

## Current Architecture

```text
User Task
   ↓
Task Classifier
   ↓
Workflow Selector
   ↓
Planner Agent
   ↓
Parallel Specialist Agents
   ├── Rust Agent
   ├── Vue Agent
   ├── UI/UX Agent
   ├── Security Agent
   └── Test Agent
   ↓
Reviewer Stack
   ├── Gemini review
   ├── Grok review
   └── Local model review
   ↓
Consensus Engine
   ↓
Patch Builder
   ↓
Deterministic validation
   ↓
Human approval
   ↓
Git commit / PR
```

## AI Sandwich

The project uses the AI Sandwich pattern:

```text
Deterministic inspection
        ↓
Bounded AI implementation
        ↓
Deterministic validation
        ↓
Human approval
```

Every agent belongs to a role. Every role has a scope. Reviewers are
read-only. Writing agents receive non-overlapping file ownership.

## Agent Roles

| Role | Writes Files | Can Commit | Can Push |
|---|---|---|---|
| Planner | No | No | No |
| Architect | No | No | No |
| Builder | Yes (scoped) | No | No |
| Tester | Yes (scoped) | No | No |
| Reviewer | No | No | No |
| Judge | No | No | No |
| Release Reviewer | No | No | No |

## Windows Development

This repository is developed on Windows.

- Default shell: **PowerShell**
- Git Bash and WSL are available for explicit Bash scripts.
- Cross-shell executor skill manages shell selection.

## Skills and Rules

Blackbox loads contextual skills based on task type:

- `ai-sandwich` — core implementation safety workflow
- `major-workflow-orchestrator` — multi-agent coordination
- `windows-command-engineer` — PowerShell and Windows commands
- `cross-shell-executor` — shell selection and execution safety
- `local-runtime-safety` — secrets, state, and credential boundaries
- `uiux-orchestrator` — frontend design and UX tasks
- `conflict-manager` — merge conflict analysis and resolution

## Local Secrets and State

Tracked source code and local machine state are intentionally separated.

```text
.local/             Local credentials and machine configuration
.forgecore-state/   First-run, onboarding and runtime state
```

Both directories are ignored by Git except for their documentation files.

Example configuration is stored in:

```text
.local.example.json
```

Real provider credentials must never be committed.

The long-term production design uses Windows Credential Manager for secrets
and the Tauri application-data directory for runtime state.

## Running the Application

```powershell
# Install dependencies
cd orchestrator-app
npm install

# Development mode
npm run tauri dev

# Production build
npm run tauri build
```

## Running Tests

```powershell
# Rust tests
cd orchestrator-app/src-tauri
cargo test

# Frontend type check
cd orchestrator-app
npm run type-check

# Frontend tests
npm run test

# Full build verification
npm run build
```

## Repository Structure

```text
.blackbox/                   Skill definitions, rules, templates, workflows
.local/                      Local secrets and machine config (ignored)
.forgecore-state/            Runtime state, onboarding, installation (ignored)
orchestrator-app/
  src/                       Vue 3 frontend (Pinia stores, components)
  src-tauri/
    src/
      db.rs                  SQLite database layer
      encryption.rs          AES-256-GCM key encryption
      orchestrator.rs        Pipeline orchestration logic
      provider/              AiProvider trait + adapters
      services/              Local state service
      chanakya.rs            Identity and session management
docs/                        Documentation and case studies
scripts/                     PowerShell helper scripts
vscode-bridge/               VS Code extension for patch application
```

## Case Study

See [docs/case-studies/ai-sandwich-orchestrator.md](docs/case-studies/ai-sandwich-orchestrator.md)
for a detailed account of the project's evolution and design decisions.

## Current Limitations

- Provider settings UI not yet connected to the frontend.
- Workflow engine (sequential/parallel execution) not yet implemented.
- Agent profiles are managed via Chanakya CLI only — no graphical editor.
- API key encryption key must be configured manually in development.

## Roadmap

- **Phase A:** Provider abstraction, health checks, provider settings UI (in progress)
- **Phase B:** Agent profiles CRUD + graphical editor
- **Phase C:** Workflow execution engine (sequential/parallel/dependency graph)
- **Phase D:** Review stacking, consensus engine, judge agent
- **Phase E:** Automation (scheduled, git events, build triggers)
- **Phase F:** File leases, worktrees, patch staging, diff preview

## Contributing

Load the relevant skills for your task. Follow the AI Sandwich pattern.
Never commit credentials. Review before push.

## License

MIT

