<script setup lang="ts">
import AppShell from './components/AppShell.vue'
</script>

<template>
  <div class="liquid-glass-shell">
    <!-- Analog Noise / Paper Grain Overlay -->
    <div class="noise-overlay" aria-hidden="true"></div>

    <!-- Paper grain SVG overlay -->
    <svg class="pointer-events-none absolute inset-0 h-full w-full opacity-15 mix-blend-overlay z-20">
      <filter id="app-noise">
        <feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="4" stitchTiles="stitch" />
        <feColorMatrix type="saturate" values="0" />
      </filter>
      <rect width="100%" height="100%" filter="url(#app-noise)" />
    </svg>

    <!-- 3-Pane App Shell -->
    <div class="relative z-10 h-full w-full">
      <AppShell />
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
  background-color: #050505;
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
  opacity: 0.12;
  background-image: url("data:image/svg+xml,%3Csvg viewBox='0 0 256 256' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='noise'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='4' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23noise)'/%3E%3C/svg%3E");
  background-repeat: repeat;
  background-size: 256px 256px;
}
</style>

