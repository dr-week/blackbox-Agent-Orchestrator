---
name: ws-bridge
description: Guidelines for the VS Code extension WebSocket bridge that connects the orchestrator app to VS Code editor commands.
---
# VS Code Bridge Engineering Rules

## Instructions
1. The bridge MUST run a WebSocket server on port 5813.
2. ALL messages between apps MUST be JSON with a `command` field and optional `data` payload.
3. The bridge MUST handle these commands: `execute_plan`, `ping`, `execute_command`.
4. Always clean up WebSocket server on extension deactivation.
5. Use VS Code's `workspace.fs` API for file operations, never Node.js `fs` directly.

## Protocol Specification

### Message Format
```typescript
interface BridgeMessage {
  command: 'execute_plan' | 'ping' | 'execute_command';
  plan?: string;       // For execute_plan
  commandId?: string;  // For execute_command
  args?: unknown[];    // For execute_command
}

interface BridgeResponse {
  status: 'success' | 'error' | 'pong';
  msg?: string;
  result?: unknown;
  planPath?: string;
}
```

## Best Practices
- Always wrap message handlers in try/catch.
- Return descriptive error messages.
- Show VS Code notifications for connection events.
- Support multiple AI extension command IDs for compatibility.

