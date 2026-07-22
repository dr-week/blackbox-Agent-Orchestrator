<script setup lang="ts">
import { ref } from 'vue'

defineProps<{
  title: string
  subtitle?: string
}>()

const isHovered = ref(false)
</script>

<template>
  <div 
    @mouseenter="isHovered = true"
    @mouseleave="isHovered = false"
    class="group relative w-full overflow-hidden rounded-[28px] border border-white/10 bg-[#0b0914]/90 p-8 text-white backdrop-blur-2xl transition-all duration-500 hover:border-violet-500/50 hover:shadow-[0_0_60px_-10px_rgba(139,92,246,0.4)]"
  >
    <!-- Background Radial Neon Mesh (Volumetric Glow) -->
    <div 
      class="pointer-events-none absolute -top-24 -left-24 h-72 w-72 rounded-full bg-blue-600/30 blur-[90px] transition-all duration-700 group-hover:bg-cyan-500/40" 
    />
    <div 
      class="pointer-events-none absolute -bottom-24 -right-24 h-72 w-72 rounded-full bg-violet-600/30 blur-[90px] transition-all duration-700 group-hover:bg-magenta-500/40" 
    />

    <!-- Retro Analog Paper Grain Texture Overlay Layer -->
    <svg class="pointer-events-none absolute inset-0 h-full w-full opacity-15 mix-blend-overlay z-20">
      <filter id="retro-paper-grain">
        <feTurbulence type="fractalNoise" baseFrequency="0.65" numOctaves="4" stitchTiles="stitch" />
        <feColorMatrix type="saturate" values="0" />
      </filter>
      <rect width="100%" height="100%" filter="url(#retro-paper-grain)" />
    </svg>

    <!-- Retro-Futuristic Neon Bar Accent -->
    <div class="relative z-10 flex items-start gap-6">
      <div class="h-16 w-1.5 rounded-full bg-gradient-to-b from-cyan-400 via-blue-500 to-violet-600 shadow-[0_0_15px_rgba(0,240,255,0.8)]" />

      <div class="flex-1">
        <h2 class="font-sans text-3xl font-extrabold tracking-tight text-white drop-shadow-[0_2px_10px_rgba(255,255,255,0.2)]">
          {{ title }}
        </h2>
        <p v-if="subtitle" class="mt-2 font-mono text-sm text-white/60">
          {{ subtitle }}
        </p>
      </div>
    </div>

    <!-- Inner Slot Content Container -->
    <div class="relative z-10 mt-6 rounded-2xl border border-white/5 bg-black/40 p-5 backdrop-blur-md">
      <slot />
    </div>

    <!-- Bottom Action Pill with Deep Glow -->
    <div class="relative z-10 mt-6 flex justify-end">
      <button 
        class="relative overflow-hidden rounded-xl bg-gradient-to-r from-blue-600 to-violet-600 px-6 py-2.5 font-mono text-xs font-semibold uppercase tracking-wider text-white shadow-[0_0_25px_rgba(37,99,235,0.6)] transition-all duration-300 hover:scale-105 hover:shadow-[0_0_35px_rgba(139,92,246,0.8)]"
      >
        <span class="relative z-10">Execute Patch</span>
      </button>
    </div>
  </div>
</template>

