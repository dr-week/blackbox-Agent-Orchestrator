<!-- components/effects/GradientMesh.vue -->
<script setup lang="ts">
// No logic needed, purely a visual composite layer
</script>

<template>
  <div class="pointer-events-none fixed inset-0 z-0 h-full w-full overflow-hidden bg-[#05040a]">
    
    <!-- Animated Gradient Shift Loop -->
    <div class="absolute inset-0 animate-gradient-shift bg-gradient-to-br from-cyan-900/40 via-violet-900/20 to-blue-900/40 transform-gpu" />

    <!-- Breathing Radial Glows -->
    <div class="absolute -top-32 -left-32 h-[500px] w-[500px] animate-pulse-glow rounded-full bg-cyan-600/20 blur-[120px] transform-gpu" />
    <div class="absolute bottom-10 right-10 h-[600px] w-[600px] animate-pulse-glow rounded-full bg-violet-600/20 blur-[150px] transform-gpu" style="animation-delay: 2s;" />

    <!-- Analog Grain Overlay -->
    <svg class="pointer-events-none absolute inset-0 h-full w-full opacity-10 mix-blend-overlay z-10">
      <filter id="mesh-grain">
        <feTurbulence type="fractalNoise" baseFrequency="0.8" numOctaves="3" stitchTiles="stitch" />
      </filter>
      <rect width="100%" height="100%" filter="url(#mesh-grain)" />
    </svg>
    
  </div>
</template>

