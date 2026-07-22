<!-- components/layout/DeepGlass.vue -->
<script setup lang="ts">
defineProps<{
  hoverGlow?: 'cyan' | 'violet' | 'none'
  floating?: boolean
}>()
</script>

<template>
  <div 
    class="relative overflow-hidden border border-white/10 bg-[#0a0a0c]/60 backdrop-blur-2xl shadow-[inset_0_1px_1px_rgba(255,255,255,0.2)] transition-all duration-500 rounded-[24px_12px_24px_12px/12px_24px_12px_24px]"
    :class="[
      floating ? 'animate-float-slow transform-gpu' : '',
      hoverGlow === 'cyan' ? 'hover:border-cyan-500/50 hover:shadow-[0_0_30px_-5px_rgba(6,182,212,0.3)]' : '',
      hoverGlow === 'violet' ? 'hover:border-violet-500/50 hover:shadow-[0_0_30px_-5px_rgba(139,92,246,0.3)]' : ''
    ]"
  >
    <!-- Inner Glass Highlight for 3D bevel effect -->
    <div class="pointer-events-none absolute inset-0 rounded-[inherit] border border-white/5 mix-blend-overlay" />
    
    <!-- Slot for Content -->
    <div class="relative z-10 p-6">
      <slot />
    </div>
  </div>
</template>

