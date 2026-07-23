<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen, UnlistenFn } from '@tauri-apps/api/event'
import { Activity, Key, Play, Square, Radio, Terminal, GitBranch, BugOff, CheckCircle, AlertCircle, Cpu } from '@lucide/vue'
import { useOrchestratorStore } from '@/stores/orchestrator'
import DeepGlass from '@/components/layout/DeepGlass.vue'

const store = useOrchestratorStore()

// ── State ────────────────────────────────────────────────────────
const bridgeConnected = ref(false)
const autopilotActive = ref(false)
const apiKeyConfigured = ref(false)
const apiKeyInput = ref('')
const isSavingKey = ref(false)
const activeView = ref<'chat' | 'dag' | 'logs'>('chat')
const pipelineLogs = ref<Array<{ stage: string; message: string }>>([])

let ws: WebSocket | null = null
let unlistenPipelineLog: UnlistenFn | null = null

// ── Lifecycle ─────────────────────────────────────────────────────
onMounted(async () => {
  unlistenPipelineLog = await listen<{ stage: string; message: string }>('pipeline-log', (event) => {
    pipelineLogs.value.push(event.payload)
  })

  try {
    ws = new WebSocket('ws://127.0.0.1:5813')
    ws.onopen = () => { bridgeConnected.value = true }
    ws.onclose = () => { bridgeConnected.value = false }
    ws.onerror = () => { bridgeConnected.value = false }
  } catch {
    bridgeConnected.value = false
  }

  try {
    const status = await invoke<string>('check_bridge_status').catch(() => 'offline')
    bridgeConnected.value = status !== 'offline'
  } catch { /* non-critical */ }
})

onUnmounted(() => {
  if (unlistenPipelineLog) unlistenPipelineLog()
})

// ── Actions ───────────────────────────────────────────────────────
async function saveApiKey() {
  if (!apiKeyInput.value.trim()) return
  isSavingKey.value = true
  try {
    await store.initStitchKey(apiKeyInput.value.trim())
    apiKeyConfigured.value = true
  } catch (err) {
    console.error('[AppShell] Failed to save key:', err)
  } finally {
    isSavingKey.value = false
  }
}

function toggleAutopilot() {
  autopilotActive.value = !autopilotActive.value
}

function getStageColor(stage: string): string {
  switch (stage) {
    case 'PRE_FLIGHT': return 'text-cyan-400'
    case 'STITCH_CLI': return 'text-emerald-400'
    case 'GEMINI': return 'text-blue-400'
    case 'DISPATCH': return 'text-amber-400'
    case 'BUILD_VERIFY': return 'text-violet-400'
    default: return 'text-white/60'
  }
}
</script>

<template>
  <!-- Master Container: 100vh flex layout -->
  <div class="flex h-screen w-full overflow-hidden selection:bg-cyan-500/30">
    
    <!-- ============================================================ -->
    <!-- 1. GLOBAL SIDEBAR (Fixed width, control panel)               -->
    <!-- ============================================================ -->
    <aside class="flex w-64 flex-col justify-between border-r border-white/10 bg-[#0a0a0c]/80 backdrop-blur-xl">
      <!-- App Branding -->
      <div>
        <div class="p-6">
          <h1 class="text-xl font-extrabold tracking-tight text-white drop-shadow-[0_0_10px_rgba(255,255,255,0.2)]">
            AI Sandwich
          </h1>
          <p class="mt-1 font-mono text-[10px] uppercase tracking-widest text-white/40">
            Orchestrator v2.4
          </p>
        </div>

        <!-- Navigation & Status -->
        <nav class="space-y-1 px-4">
          <!-- View Toggle -->
          <div class="mb-4 space-y-1">
            <button
              @click="activeView = 'chat'"
              :class="['flex w-full items-center gap-2 rounded-lg px-3 py-2 font-mono text-xs transition', activeView === 'chat' ? 'bg-white/10 text-white' : 'text-white/50 hover:bg-white/5 hover:text-white/80']"
            >
              <Terminal class="h-4 w-4" />
              Chat
            </button>
            <button
              @click="activeView = 'dag'"
              :class="['flex w-full items-center gap-2 rounded-lg px-3 py-2 font-mono text-xs transition', activeView === 'dag' ? 'bg-white/10 text-white' : 'text-white/50 hover:bg-white/5 hover:text-white/80']"
            >
              <GitBranch class="h-4 w-4" />
              Pipeline DAG
            </button>
            <button
              @click="activeView = 'logs'"
              :class="['flex w-full items-center gap-2 rounded-lg px-3 py-2 font-mono text-xs transition', activeView === 'logs' ? 'bg-white/10 text-white' : 'text-white/50 hover:bg-white/5 hover:text-white/80']"
            >
              <BugOff class="h-4 w-4" />
              Logs
            </button>
          </div>

          <!-- Bridge Status -->
          <DeepGlass hoverGlow="none" class="!p-0">
            <div class="flex items-center justify-between px-3 py-3">
              <span class="font-mono text-xs text-white/60">Bridge</span>
              <span 
                class="flex items-center gap-1.5 rounded-full px-2 py-0.5 font-mono text-[10px] uppercase tracking-wider"
                :class="bridgeConnected ? 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20' : 'bg-red-500/10 text-red-400 border border-red-500/20'"
              >
                <div class="h-1.5 w-1.5 rounded-full" :class="bridgeConnected ? 'bg-emerald-400' : 'bg-red-400 animate-pulse'" />
                {{ bridgeConnected ? 'Connected' : 'Offline' }}
              </span>
            </div>
          </DeepGlass>

          <!-- API Key Status -->
          <DeepGlass hoverGlow="none" class="!p-0">
            <div class="flex items-center justify-between px-3 py-3">
              <span class="font-mono text-xs text-white/60">API Key</span>
              <span 
                class="flex items-center gap-1.5 rounded-full px-2 py-0.5 font-mono text-[10px] uppercase tracking-wider"
                :class="apiKeyConfigured ? 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20' : 'bg-amber-500/10 text-amber-400 border border-amber-500/20'"
              >
                <div class="h-1.5 w-1.5 rounded-full" :class="apiKeyConfigured ? 'bg-emerald-400' : 'bg-amber-400 animate-pulse'" />
                {{ apiKeyConfigured ? 'Ready' : 'Missing' }}
              </span>
            </div>
          </DeepGlass>
        </nav>
      </div>

      <!-- Global Actions -->
      <div class="p-4">
        <button 
          @click="toggleAutopilot"
          :class="['flex w-full items-center justify-center gap-2 rounded-lg px-4 py-2.5 font-mono text-xs font-bold transition-all', autopilotActive ? 'bg-red-600 text-white hover:bg-red-500' : 'bg-cyan-600 text-black hover:bg-cyan-500 hover:shadow-[0_0_20px_rgba(6,182,212,0.4)]']"
        >
          <Play v-if="!autopilotActive" class="h-4 w-4" />
          <Square v-else class="h-4 w-4" />
          {{ autopilotActive ? 'Stop Autopilot' : 'Start Autopilot' }}
        </button>
      </div>
    </aside>

    <!-- ============================================================ -->
    <!-- 2. MAIN CONTENT AREA                                          -->
    <!-- ============================================================ -->
    <main class="relative flex flex-1 flex-col">
      
      <!-- Top Context Header -->
      <header class="flex h-14 items-center justify-between border-b border-white/5 bg-[#0a0a0c]/50 px-6 backdrop-blur-md">
        <div class="flex items-center gap-2 text-sm text-white/60">
          <Activity class="h-4 w-4" />
          <span class="font-mono text-xs">/ Dashboard / {{ activeView === 'chat' ? 'Chat' : activeView === 'dag' ? 'Pipeline DAG' : 'Logs' }}</span>
        </div>

        <div 
          v-if="!apiKeyConfigured"
          class="flex items-center gap-2 rounded-md border border-amber-500/20 bg-amber-500/10 px-3 py-1 text-xs text-amber-400"
        >
          <AlertCircle class="h-3 w-3" />
          Missing Stitch API Key
        </div>
        <div v-else class="flex items-center gap-2 text-xs text-emerald-400">
          <CheckCircle class="h-3 w-3" />
          Key Configured
        </div>
      </header>

      <!-- ============================================================ -->
      <!-- 3. THE EXECUTION CANVAS                                       -->
      <!-- ============================================================ -->
      <div class="relative flex-1 overflow-y-auto p-8">
        
        <!-- ─── Onboarding: API Key Setup ─── -->
        <div v-if="!apiKeyConfigured" class="mx-auto mt-20 max-w-lg">
          <DeepGlass hoverGlow="cyan">
            <div class="mb-6 flex h-12 w-12 items-center justify-center rounded-xl border border-blue-500/20 bg-blue-500/10 text-blue-400">
              <Key class="h-6 w-6" />
            </div>
            <h2 class="text-2xl font-bold text-white">Initialize Orchestrator</h2>
            <p class="mt-2 text-sm text-white/60">
              Enter your Google Stitch API Key to enable UI generation and agent orchestration. Your key is encrypted and stored locally on your device.
            </p>
            
            <div class="mt-6 flex gap-3">
              <input 
                v-model="apiKeyInput"
                type="password"
                placeholder="Paste API Key (AQ.Ab8RN...)"
                class="flex-1 rounded-lg border border-white/10 bg-black/50 px-4 py-2.5 font-mono text-sm text-white placeholder-white/30 outline-none transition focus:border-blue-500 focus:ring-1 focus:ring-blue-500"
                @keydown.enter="saveApiKey"
              />
              <button 
                @click="saveApiKey"
                :disabled="!apiKeyInput.trim() || isSavingKey"
                class="rounded-lg bg-blue-600 px-6 py-2.5 font-mono text-sm font-semibold text-white transition hover:bg-blue-500 disabled:opacity-50"
              >
                {{ isSavingKey ? 'Saving...' : 'Save' }}
              </button>
            </div>
          </DeepGlass>

          <!-- Onboarding info card -->
          <DeepGlass hoverGlow="violet" floating class="mt-6">
            <div class="flex items-start gap-3">
              <div class="mt-0.5 rounded-xl border border-cyan-500/30 bg-cyan-500/10 p-2">
                <Cpu class="h-4 w-4 text-cyan-400" />
              </div>
              <div class="text-xs leading-relaxed text-white/60">
                <p class="font-medium text-white/80">Why do I need an API key?</p>
                <p class="mt-1">AI Sandwich uses Google's Stitch API and Gemini to generate code. Your key is stored in Rust-backed memory and never exposed to the frontend bundle. It persists across app restarts via SQLite storage.</p>
              </div>
            </div>
          </DeepGlass>
        </div>

        <!-- ─── Chat View (when key is configured) ─── -->
        <div v-else-if="activeView === 'chat'" class="mx-auto max-w-4xl">
          <!-- Pipeline Log Feed wrapped in DeepGlass -->
          <div v-if="pipelineLogs.length > 0" class="mb-6 space-y-2">
            <h4 class="mb-3 font-mono text-xs uppercase tracking-wider text-white/40">Pipeline Activity</h4>
            <DeepGlass
              v-for="(log, i) in pipelineLogs"
              :key="i"
              hoverGlow="none"
              class="!p-0"
            >
              <div class="flex items-center gap-2 px-4 py-3 font-mono text-xs">
                <span :class="getStageColor(log.stage)" class="shrink-0 font-semibold">{{ log.stage }}</span>
                <span class="text-white/60">{{ log.message }}</span>
              </div>
            </DeepGlass>
          </div>

          <!-- Empty state / welcome -->
          <div class="flex flex-col items-center justify-center py-20 text-center">
            <div class="mb-4 rounded-full border border-white/10 bg-white/5 p-4">
              <Radio class="h-8 w-8 text-white/40" />
            </div>
            <h3 class="text-lg font-medium text-white">Agent Orchestrator Idle</h3>
            <p class="mt-1 max-w-md text-sm text-white/50">
              Send a prompt to begin. The orchestrator will route it through Gemini and apply patches via VS Code. Use the input area below.
            </p>
          </div>

          <!-- Chat Input -->
          <div class="fixed bottom-0 left-64 right-0 border-t border-white/5 bg-[#0a0a0c]/80 backdrop-blur-md p-4">
            <div class="mx-auto flex max-w-4xl gap-3">
              <input
                type="text"
                placeholder="Enter your development prompt..."
                class="flex-1 rounded-lg border border-white/10 bg-black/50 px-4 py-3 font-mono text-sm text-white placeholder-white/30 outline-none transition focus:border-blue-500 focus:ring-1 focus:ring-blue-500"
              />
              <button class="flex items-center gap-2 rounded-lg bg-cyan-600 px-6 py-3 font-mono text-xs font-bold text-black transition hover:bg-cyan-500 hover:shadow-[0_0_20px_rgba(6,182,212,0.4)]">
                <Play class="h-4 w-4" />
                Send
              </button>
            </div>
          </div>
        </div>

        <!-- ─── DAG View ─── -->
        <div v-else-if="activeView === 'dag'" class="flex h-full items-center justify-center">
          <DeepGlass hoverGlow="violet" class="max-w-md text-center">
            <GitBranch class="mx-auto h-12 w-12 text-white/20" />
            <h3 class="mt-4 text-lg font-medium text-white/60">Pipeline DAG</h3>
            <p class="mt-1 text-sm text-white/30">Visual pipeline editor coming soon.</p>
          </DeepGlass>
        </div>

        <!-- ─── Logs View ─── -->
        <div v-else-if="activeView === 'logs'" class="mx-auto max-w-4xl">
          <h3 class="mb-4 font-mono text-xs uppercase tracking-wider text-white/40">Execution Logs</h3>
          
          <div v-if="pipelineLogs.length === 0">
            <DeepGlass hoverGlow="none" class="text-center">
              <BugOff class="mx-auto h-8 w-8 text-white/20" />
              <p class="mt-2 text-sm text-white/30">No logs yet. Run a pipeline to see activity.</p>
            </DeepGlass>
          </div>
          
          <div v-else class="space-y-2">
            <DeepGlass
              v-for="(log, i) in [...pipelineLogs].reverse()"
              :key="i"
              hoverGlow="none"
              class="!p-0"
            >
              <div class="flex items-start gap-3 px-4 py-3 font-mono text-xs">
                <span class="shrink-0 text-white/30">{{ pipelineLogs.length - i }}</span>
                <span :class="getStageColor(log.stage)" class="shrink-0 font-semibold">{{ log.stage }}</span>
                <span class="text-white/60">{{ log.message }}</span>
              </div>
            </DeepGlass>
          </div>
        </div>

      </div>
    </main>
  </div>
</template>

