<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen, UnlistenFn } from '@tauri-apps/api/event';
import ChatInterface from './components/ChatInterface.vue';
import HudSidebar from './components/HudSidebar.vue';

// State
const messages = ref<Array<{ role: string; text: string; timestamp: Date }>>([]);
const isAutopilot = ref(false);
const isConnected = ref(false);
const currentGoal = ref('');
const apiKey = ref('');
const activeStep = ref(0); // 0=idle, 1=Stitch UI gen, 2=Gemini plan, 3=Dispatch to IDE
const pipelineLogs = ref<Array<{ stage: string; message: string }>>([]);

// Phase 1A: File Hashing state
const fileHashStatus = ref<'idle' | 'checking' | 'up_to_date' | 'changes_found'>('idle');
const changedFilesCount = ref(0);

// Phase 1B: Build Verification state
const buildStatus = ref<'idle' | 'verifying' | 'passed' | 'failed' | 'fixing'>('idle');
const buildErrors = ref<string[]>([]);
const retryCount = ref(0);

// Phase 1C: Patch state
const patchStatus = ref<'idle' | 'applying' | 'applied' | 'rejected'>('idle');

// Phase 1D: Multi-Agent mode
const useMultiAgent = ref(false);
const multiAgentModels = ref('["gemini-1.5-flash","gemini-1.5-pro"]');
const chairmanModel = ref('gemini-1.5-pro');

// WebSocket connection to VSCode Bridge
let ws: WebSocket | null = null;
let unlistenPipelineLog: UnlistenFn | null = null;

onMounted(async () => {
  // Listen for pipeline-log events emitted from Rust orchestrator
  unlistenPipelineLog = await listen<{ stage: string; message: string }>('pipeline-log', (event) => {
    pipelineLogs.value.push(event.payload);
    // Auto-update currentGoal based on stage
    currentGoal.value = '[' + event.payload.stage + '] ' + event.payload.message;
  });

  // Add welcome message
  messages.value.push({
    role: 'system',
    text: 'Agent Orchestrator initialized. All Phase 1 optimizations ready: File Hashing (1A), Build Verification (1B), Unified Diff Patching (1C), Multi-Agent Chairman (1D).',
    timestamp: new Date()
  });

  // Try to connect to VSCode Bridge WebSocket
  try {
    ws = new WebSocket('ws://127.0.0.1:5813');
    ws.onopen = () => {
      isConnected.value = true;
      messages.value.push({
        role: 'system',
        text: 'Connected to VS Code Bridge on port 5813.',
        timestamp: new Date()
      });
    };
    ws.onclose = () => {
      isConnected.value = false;
    };
    ws.onerror = () => {
      isConnected.value = false;
    };
  } catch {
    isConnected.value = false;
  }
});

onUnmounted(() => {
  if (unlistenPipelineLog) {
    unlistenPipelineLog();
  }
});

async function handleSendPrompt(prompt: string) {
  messages.value.push({
    role: 'user',
    text: prompt,
    timestamp: new Date()
  });

  if (isAutopilot.value) {
    await runLoop(prompt);
  } else {
    // Manual mode: just generate plan, let user dispatch
    await generatePlan(prompt);
  }
}

async function generatePlan(prompt: string) {
  messages.value.push({
    role: 'system',
    text: 'Gemini is drafting the plan...',
    timestamp: new Date()
  });

  if (!apiKey.value) {
    messages.value.push({
      role: 'system',
      text: 'Please enter your Gemini API key above before sending a prompt.',
      timestamp: new Date()
    });
    return '';
  }

  try {
    const plan = await invoke<string>('generate_plan', {
      prompt,
      apiKey: apiKey.value
    });

    messages.value.push({
      role: 'assistant',
      text: plan,
      timestamp: new Date()
    });

    return plan;
  } catch (err) {
    const errorMsg = err instanceof Error ? err.message : String(err);
    messages.value.push({
      role: 'system',
      text: 'Error generating plan: ' + errorMsg,
      timestamp: new Date()
    });
    return '';
  }
}

async function runLoop(prompt: string) {
    activeStep.value = 1;

    try {
        if (!apiKey.value) {
            messages.value.push({
                role: 'system',
                text: 'Please enter your Gemini API key above before sending a prompt.',
                timestamp: new Date()
            });
            activeStep.value = 0;
            return;
        }

        // Phase 1A: Pre-flight file hash check
        fileHashStatus.value = 'checking';
        try {
            const hashResult = await invoke<string>('check_file_hashes');
            const parsed = JSON.parse(hashResult);
            if (parsed.changed) {
                changedFilesCount.value = parsed.files.length;
                fileHashStatus.value = 'changes_found';
                messages.value.push({
                    role: 'system',
                    text: `[HASH CHECK] ${parsed.message}. Context will be updated for Blackbox.`,
                    timestamp: new Date()
                });
            } else {
                fileHashStatus.value = 'up_to_date';
            }
        } catch (hashErr) {
            fileHashStatus.value = 'up_to_date';
            // Non-critical; continue
        }

        if (useMultiAgent.value) {
            messages.value.push({
                role: 'system',
                text: `Running multi-agent pipeline with models: ${multiAgentModels.value}. Chairman: ${chairmanModel.value}`,
                timestamp: new Date()
            });
            const result = await invoke<string>('orchestrate_multi_agent', {
                prompt,
                apiKey: apiKey.value,
                modelsJson: multiAgentModels.value,
                chairmanModel: chairmanModel.value
            });
            messages.value.push({
                role: 'assistant',
                text: result,
                timestamp: new Date()
            });
        } else {
            // Single orchestrate_pipeline call - Rust handles Stitch -> Gemini -> Dispatch -> Build Verify
            const result = await invoke<string>('orchestrate_pipeline', {
                prompt,
                apiKey: apiKey.value
            });
            messages.value.push({
                role: 'system',
                text: 'Pipeline complete. VS Code responded: ' + result,
                timestamp: new Date()
            });
        }

        setTimeout(() => {
            activeStep.value = 0;
        }, 2000);

    } catch (error) {
        const errorMsg = error instanceof Error ? error.message : String(error);
        messages.value.push({
            role: 'system',
            text: 'Error in pipeline: ' + errorMsg,
            timestamp: new Date()
        });
        activeStep.value = 0;
        currentGoal.value = '';
    }
}

async function dispatchPlan(plan: string) {
  currentGoal.value = 'Dispatching to VS Code...';
  messages.value.push({
    role: 'system',
    text: 'Sending plan to VS Code...',
    timestamp: new Date()
  });

  try {
    // Try via WebSocket first
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({
        command: 'execute_plan',
        plan
      }));

      const result = await new Promise<string>((resolve, reject) => {
        const timeout = setTimeout(() => reject('Timeout waiting for VS Code response'), 30000);
        if (!ws) return reject('WebSocket not connected');
        ws.onmessage = (event) => {
          clearTimeout(timeout);
          resolve(event.data);
        };
      });

      // Parse the JSON response for better display
      try {
        const parsed = JSON.parse(result);
        const msg = parsed.msg || result;
        const availableCommands = parsed.availableCommands;
        const executedCommand = parsed.executedCommand;

        let displayText = 'VS Code responded: ' + msg;
        if (executedCommand) {
          displayText = displayText + '\n\nAI extension triggered: ' + executedCommand;
        }
        if (availableCommands && availableCommands.length > 0) {
          displayText = displayText + '\n\nAvailable AI commands found: ' + availableCommands.join(', ');
        }

        messages.value.push({
          role: 'system',
          text: displayText,
          timestamp: new Date()
        });
      } catch {
        // Plain text response
        messages.value.push({
          role: 'system',
          text: 'VS Code responded: ' + result,
          timestamp: new Date()
        });
      }
    } else {
      // Fallback: use Tauri invoke
      const result = await invoke<string>('dispatch_to_vscode', { plan });
      messages.value.push({
        role: 'system',
        text: 'VS Code responded: ' + result,
        timestamp: new Date()
      });
    }
  } catch (err) {
    const errorMsg = err instanceof Error ? err.message : String(err);
    messages.value.push({
      role: 'system',
      text: 'Error dispatching plan: ' + errorMsg,
      timestamp: new Date()
    });
  }

  currentGoal.value = '';
}

// Debug: Discover AI commands available in VS Code
async function discoverBridgeCommands() {
  messages.value.push({
    role: 'system',
    text: 'Discovering available AI commands in VS Code...',
    timestamp: new Date()
  });

  if (!ws || ws.readyState !== WebSocket.OPEN) {
    messages.value.push({
      role: 'system',
      text: 'Cannot discover commands: Not connected to VS Code Bridge. Start the extension first (F5 in vscode-bridge/).',
      timestamp: new Date()
    });
    return;
  }

  ws.send(JSON.stringify({ command: 'discover_commands' }));

  try {
    const result = await new Promise<string>((resolve, reject) => {
      const timeout = setTimeout(() => reject('Timeout waiting for command discovery'), 15000);
      ws!.onmessage = (event) => {
        clearTimeout(timeout);
        resolve(event.data);
      };
    });

    const parsed = JSON.parse(result);
    if (parsed.allAICcommands && parsed.allAICcommands.length > 0) {
      const cmdList = parsed.allAICcommands.join('\n  - ');
      messages.value.push({
        role: 'system',
        text: 'Found ' + parsed.allAICcommands.length + ' AI-related commands in VS Code:\n  - ' + cmdList + '\n\nTotal VS Code commands: ' + parsed.totalCommands,
        timestamp: new Date()
      });
    } else {
      messages.value.push({
        role: 'system',
        text: 'No AI-related commands found. Total VS Code commands: ' + parsed.totalCommands + '. You may need to install the Blackbox extension in the Extension Development Host window.',
        timestamp: new Date()
      });
    }
  } catch (err) {
    const errorMsg = err instanceof Error ? err.message : String(err);
    messages.value.push({
      role: 'system',
      text: 'Command discovery failed: ' + errorMsg,
      timestamp: new Date()
    });
  }
}

function toggleAutopilot() {
  isAutopilot.value = !isAutopilot.value;
  messages.value.push({
    role: 'system',
    text: 'Autopilot ' + (isAutopilot.value ? 'enabled' : 'disabled'),
    timestamp: new Date()
  });
}

// Phase 1A: Check file hashes manually
async function checkFileHashes() {
  fileHashStatus.value = 'checking';
  messages.value.push({
    role: 'system',
    text: 'Checking file hashes against stored snapshots...',
    timestamp: new Date()
  });

  try {
    const result = await invoke<string>('check_file_hashes');
    const parsed = JSON.parse(result);
    
    if (parsed.changed) {
      changedFilesCount.value = parsed.files.length;
      fileHashStatus.value = 'changes_found';
      messages.value.push({
        role: 'system',
        text: `[HASH CHECK] ${parsed.message}\n\nChanged files:\n${parsed.files.map((f: any) => `- ${f.file} (hash: ${f.current_hash.substring(0, 8)}...)`).join('\n')}`,
        timestamp: new Date()
      });
    } else {
      fileHashStatus.value = 'up_to_date';
      messages.value.push({
        role: 'system',
        text: '[HASH CHECK] All tracked files are up to date. No context updates needed.',
        timestamp: new Date()
      });
    }
  } catch (err) {
    fileHashStatus.value = 'idle';
    const errorMsg = err instanceof Error ? err.message : String(err);
    messages.value.push({
      role: 'system',
      text: 'Hash check error: ' + errorMsg,
      timestamp: new Date()
    });
  }
}

// Phase 1B: Manually verify a build
async function verifyBuild(filePath: string) {
  buildStatus.value = 'verifying';
  messages.value.push({
    role: 'system',
    text: `Running build verification on: ${filePath}...`,
    timestamp: new Date()
  });

  try {
    const result = await invoke<string>('verify_build', { filePath });
    const parsed = JSON.parse(result);

    if (parsed.success) {
      buildStatus.value = 'passed';
      messages.value.push({
        role: 'system',
        text: `[BUILD VERIFY] ✅ Build passed for ${filePath}`,
        timestamp: new Date()
      });
    } else {
      buildStatus.value = 'failed';
      buildErrors.value = parsed.errors || [];
      messages.value.push({
        role: 'system',
        text: `[BUILD VERIFY] ❌ Build failed for ${filePath}\n\nErrors:\n${(parsed.errors || []).join('\n')}`,
        timestamp: new Date()
      });

      // Auto-fix if API key available
      if (apiKey.value) {
        await fixBuildErrors(filePath);
      }
    }
  } catch (err) {
    buildStatus.value = 'idle';
    const errorMsg = err instanceof Error ? err.message : String(err);
    messages.value.push({
      role: 'system',
      text: 'Build verification error: ' + errorMsg,
      timestamp: new Date()
    });
  }
}

// Phase 1B: Fix build errors with retry loop
async function fixBuildErrors(filePath: string) {
  buildStatus.value = 'fixing';
  retryCount.value = 0;
  messages.value.push({
    role: 'system',
    text: `[BUILD VERIFY] Starting auto-fix loop (max 3 retries) for ${filePath}...`,
    timestamp: new Date()
  });

  try {
    const result = await invoke<string>('fix_with_blackbox', {
      filePath,
      apiKey: apiKey.value
    });
    const parsed = JSON.parse(result);

    if (parsed.status === 'fixed') {
      buildStatus.value = 'passed';
      messages.value.push({
        role: 'system',
        text: `[BUILD VERIFY] ✅ ${parsed.message}`,
        timestamp: new Date()
      });
    } else {
      buildStatus.value = 'failed';
      messages.value.push({
        role: 'system',
        text: `[BUILD VERIFY] ⚠️ ${parsed.message} — Human intervention required.`,
        timestamp: new Date()
      });
    }
  } catch (err) {
    buildStatus.value = 'failed';
    const errorMsg = err instanceof Error ? err.message : String(err);
    messages.value.push({
      role: 'system',
      text: 'Auto-fix error: ' + errorMsg,
      timestamp: new Date()
    });
  }
}

// Phase 1C: Apply a unified patch
async function applyPatch(patchContent: string) {
  patchStatus.value = 'applying';
  messages.value.push({
    role: 'system',
    text: 'Applying unified patch via VS Code extension...',
    timestamp: new Date()
  });

  try {
    const result = await invoke<string>('apply_patch', { patchContent });
    const parsed = JSON.parse(result);

    if (parsed.status === 'success' || parsed.status === 'partial') {
      patchStatus.value = 'applied';
      messages.value.push({
        role: 'system',
        text: `[PATCH] ${parsed.msg}`,
        timestamp: new Date()
      });
    } else {
      patchStatus.value = 'rejected';
      messages.value.push({
        role: 'system',
        text: `[PATCH] ❌ ${parsed.msg || parsed.status}`,
        timestamp: new Date()
      });
    }
  } catch (err) {
    patchStatus.value = 'rejected';
    const errorMsg = err instanceof Error ? err.message : String(err);
    messages.value.push({
      role: 'system',
      text: 'Patch error: ' + errorMsg,
      timestamp: new Date()
    });
  }
}

// Phase 1D: Toggle multi-agent mode
function toggleMultiAgent() {
  useMultiAgent.value = !useMultiAgent.value;
  messages.value.push({
    role: 'system',
    text: 'Multi-Agent mode ' + (useMultiAgent.value ? 'enabled' : 'disabled') + '. Models: ' + multiAgentModels.value + '. Chairman: ' + chairmanModel.value,
    timestamp: new Date()
  });
}
</script>

<template>
  <div class="liquid-glass-shell">
    <!-- Analog Noise / Paper Grain Overlay -->
    <div class="noise-overlay" aria-hidden="true"></div>

    <div class="app-container">
      <HudSidebar
        :is-connected="isConnected"
        :is-autopilot="isAutopilot"
        :current-goal="currentGoal"
        :pipeline-logs="pipelineLogs"
        :file-hash-status="fileHashStatus"
        :changed-files-count="changedFilesCount"
        :build-status="buildStatus"
        :build-errors="buildErrors"
        :patch-status="patchStatus"
        :use-multi-agent="useMultiAgent"
        @toggle-autopilot="toggleAutopilot"
        @check-hashes="checkFileHashes"
        @verify-build="verifyBuild"
        @toggle-multi-agent="toggleMultiAgent"
      />
      <ChatInterface
        :messages="messages"
        :is-autopilot="isAutopilot"
        :api-key="apiKey"
        :use-multi-agent="useMultiAgent"
        :multi-agent-models="multiAgentModels"
        :chairman-model="chairmanModel"
        @send-prompt="handleSendPrompt"
        @dispatch-plan="dispatchPlan"
        @discover-commands="discoverBridgeCommands"
        @update:api-key="apiKey = $event"
        @update:multi-agent-models="multiAgentModels = $event"
        @update:chairman-model="chairmanModel = $event"
        @check-hashes="checkFileHashes"
        @apply-patch="applyPatch"
      />
    </div>
  </div>
</template>

<style>
@import './styles.css';
</style>

<style scoped>
.liquid-glass-shell {
  position: relative;
  width: 100vw;
  height: 100vh;
  background-color: rgba(0, 0, 0, 0.3);
  backdrop-filter: blur(40px);
  -webkit-backdrop-filter: blur(40px);
  box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.2);
  overflow: hidden;
}

/* Analog Noise / Paper Grain Filter Overlay */
.noise-overlay {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
  z-index: 9999;
  mix-blend-mode: overlay;
  opacity: 0.15;
  background-image: url("data:image/svg+xml,%3Csvg viewBox='0 0 256 256' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='noise'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='4' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23noise)'/%3E%3C/svg%3E");
  background-repeat: repeat;
  background-size: 256px 256px;
}

.app-container {
  position: relative;
  display: flex;
  height: 100vh;
  width: 100vw;
  z-index: 1;
}
</style>

