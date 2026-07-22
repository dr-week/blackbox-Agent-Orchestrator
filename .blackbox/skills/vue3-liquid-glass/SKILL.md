---
name: vue3-liquid-glass
description: Trigger when creating or editing Vue 3 components, specifically for the AI Sandwich Orchestrator UI pipeline (Stitch CLI -> Gemini -> Blackbox).
---

# Code Editing Protocol

IF modifying an existing Vue file:
1. NEVER attempt partial regex or string-matching replacements.
2. ALWAYS rewrite the complete `<script setup>`, `<template>`, and `<style>` blocks entirely.
3. Read the complete file before making any changes.
4. Preserve all existing props, emits, imports, and reactive state.
5. Use `create_file` or full-content overwrite — never `edit_file` for partial diffs.

IF creating a new Vue component:
1. Use the reference template at `references/base-component.vue`.
2. Follow the Composition API with `<script setup lang="ts">`.
3. Define typed props with `defineProps<Interface>()`.
4. Define typed emits with `defineEmits<{ (e: 'name', arg: Type): void }>()`.

IF generating a component for the Stitch-Gemini-Blackbox pipeline:
1. The component MUST accept a `messages` prop typed as `Array<{ role: string; text: string; timestamp: Date }>`.
2. The component MUST support these message roles: `'user'`, `'assistant'`, `'system'`, `'stitch'`.
3. Always use scoped `<style scoped>` with CSS custom properties from `styles.css`.

## General Rules
- Use `ref()` for mutable state, `computed()` for derived state.
- Use `defineProps` + TypeScript generics for props (never runtime `props: {}`).
- Use `defineEmits` with type-safe signatures.
- Use `await invoke('command', { args })` from `@tauri-apps/api/core` for Rust backend calls.
- Use `v-for` with `:key` binding on all iterated elements.

