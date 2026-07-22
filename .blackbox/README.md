# Blackbox Skills - Agent Orchestrator

This directory contains Blackbox Skill definitions for the Agent Orchestrator monorepo.

## Available Skills

| Skill | Description |
|-------|-------------|
| `vue-architecture` | Vue 3 component architecture with Composition API |
| `rust-backend` | Rust/Tauri backend logic and command patterns |
| `ws-bridge` | VS Code WebSocket bridge protocol and extension patterns |

## How Skills Work

Skills are auto-discovered by Blackbox AI. When you prompt Blackbox with a task that matches a skill's description, the skill's rules are automatically loaded into context to guide code generation.

To manually trigger a skill, use:
```
/skill <skill-name>
```

Example:
```
/skill vue-architecture
```

