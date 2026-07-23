<script setup lang="ts">
import GradientMesh from '@/components/effects/GradientMesh.vue'
import AppShell from '@/components/AppShell.vue'
</script>

<template>
  <main class="relative h-screen w-full overflow-hidden bg-[#05040a] font-sans text-white">
    
    <!-- 1. Animated Ambient Background -->
    <GradientMesh />

    <!-- 2. UI Content Layer -->
    <div class="relative z-10 h-full w-full">
      <AppShell />
    </div>

  </main>
</template>

<style>
@import './styles.css';
</style>

