<script setup lang="ts">
import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';

// ─── Props ──────────────────────────────────────────────────────────────────
interface Props {
  messages: Array<{ role: string; text: string; timestamp: Date }>;
  isAutopilot: boolean;
  apiKey: string;
}

const props = defineProps<Props>();

// ─── Emits ───────────────────────────────────────────────────────────────────
const emit = defineEmits<{
  (e: 'send-prompt', prompt: string): void;
  (e: 'dispatch-plan', plan: string): void;
  (e: 'update:api-key', value: string): void;
}>();

// ─── State ───────────────────────────────────────────────────────────────────
const inputText = ref('');

// ─── Computed ────────────────────────────────────────────────────────────────
const hasApiKey = computed(() => props.apiKey.length > 0);
const isInputValid = computed(() => inputText.value.trim().length > 0);

// ─── Methods ─────────────────────────────────────────────────────────────────
function handleSubmit() {
  if (!isInputValid.value) return;
  emit('send-prompt', inputText.value.trim());
  inputText.value = '';
}

async function callBackend(): Promise<string> {
  try {
    return await invoke<string>('some_command', { arg: 'value' });
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    console.error('Backend error:', msg);
    return '';
  }
}
</script>

<template>
  <div class="component-root">
    <!-- Messages Feed -->
    <div class="messages-feed">
      <div
        v-for="(msg, index) in messages"
        :key="index"
        :class="['message-bubble', `role-${msg.role}`]"
      >
        <span class="message-label">{{ msg.role }}</span>
        <p class="message-text">{{ msg.text }}</p>
        <span class="message-time">{{ new Date(msg.timestamp).toLocaleTimeString() }}</span>
      </div>
    </div>

    <!-- Input Bar -->
    <div class="input-bar">
      <input
        v-model="inputText"
        type="text"
        class="text-input"
        placeholder="Enter your prompt..."
        @keydown.enter="handleSubmit"
      />
      <button
        class="send-button"
        :disabled="!isInputValid"
        @click="handleSubmit"
      >
        Send
      </button>
    </div>
  </div>
</template>

<style scoped>

