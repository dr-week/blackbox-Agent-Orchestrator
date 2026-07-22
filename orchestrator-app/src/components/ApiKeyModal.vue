<script setup lang="ts">
import { ref } from 'vue'
import { useOrchestratorStore } from '@/stores/orchestrator'

const store = useOrchestratorStore()
const inputKey = ref('')
const isSaving = ref(false)

const emit = defineEmits<{
  (e: 'key-configured'): void
}>()

async function saveKey() {
  if (!inputKey.value.trim()) return

  isSaving.value = true
  try {
    await store.initStitchKey(inputKey.value.trim())
    emit('key-configured')
  } catch (err) {
    console.error('[ApiKeyModal] Failed to save key:', err)
  } finally {
    isSaving.value = false
  }
}
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-[#05040a]/90 backdrop-blur-xl">
    <div class="relative w-full max-w-md overflow-hidden rounded-[28px] border border-white/10 bg-[#0b0914]/95 p-6 shadow-2xl shadow-cyan-500/10">
      <!-- Volumetric glow background -->
      <div class="pointer-events-none absolute -top-32 -left-32 h-80 w-80 rounded-full bg-cyan-500/20 blur-[120px]" />
      <div class="pointer-events-none absolute -bottom-32 -right-32 h-80 w-80 rounded-full bg-violet-600/20 blur-[120px]" />

      <!-- Paper grain overlay -->
      <svg class="pointer-events-none absolute inset-0 h-full w-full opacity-10 mix-blend-overlay">
        <filter id="api-key-grain">
          <feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="4" stitchTiles="stitch" />
          <feColorMatrix type="saturate" values="0" />
        </filter>
        <rect width="100%" height="100%" filter="url(#api-key-grain)" />
      </svg>

      <!-- Content -->
      <div class="relative z-10">
        <!-- Neon accent bar -->
        <div class="mb-6 h-1.5 w-16 rounded-full bg-gradient-to-r from-cyan-400 via-blue-500 to-violet-600 shadow-[0_0_20px_rgba(0,240,255,0.6)]" />

        <h2 class="font-sans text-2xl font-bold tracking-tight text-white drop-shadow-[0_2px_8px_rgba(255,255,255,0.15)]">
          Welcome to AI Sandwich
        </h2>
        <p class="mt-3 font-mono text-xs leading-relaxed text-white/50">
          Enter your Google Stitch API Key to enable UI generation and agent orchestration. Your key is encrypted and stored locally on your device.
        </p>

        <div class="mt-6 space-y-4">
          <input
            v-model="inputKey"
            type="password"
            placeholder="Paste your Stitch API Key..."
            class="w-full rounded-[225px_15px_255px_15px/15px_225px_15px_255px] border border-white/10 bg-black/60 px-5 py-3 font-mono text-sm text-white placeholder:text-white/25 focus:border-cyan-500/50 focus:outline-none focus:shadow-[0_0_25px_rgba(6,182,212,0.15)] transition-all duration-300"
            @keydown.enter="saveKey"
          />

          <button
            @click="saveKey"
            :disabled="!inputKey.trim() || isSaving"
            class="relative w-full overflow-hidden rounded-xl bg-gradient-to-r from-cyan-500 to-blue-600 py-3 font-mono text-xs font-bold uppercase tracking-[0.15em] text-black shadow-[0_0_25px_rgba(6,182,212,0.4)] transition-all duration-300 hover:scale-[1.02] hover:shadow-[0_0_35px_rgba(6,182,212,0.6)] disabled:opacity-40 disabled:cursor-not-allowed disabled:hover:scale-100"
          >
            <span class="relative z-10">{{ isSaving ? 'Saving...' : 'Save &amp; Continue' }}</span>
          </button>
        </div>

        <p class="mt-4 text-center font-mono text-[10px] text-white/20">
          Your key never touches the frontend bundle. It's stored securely in Rust-backed memory.
        </p>
      </div>
    </div>
  </div>
</template>

