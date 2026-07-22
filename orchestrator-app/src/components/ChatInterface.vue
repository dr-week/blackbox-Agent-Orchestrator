<script setup lang="ts">
import { ref, nextTick, watch } from 'vue';

const props = defineProps<{
  messages: Array<{ role: string; text: string; timestamp: Date }>;
  isAutopilot: boolean;
  apiKey: string;
}>();

const emit = defineEmits<{
  (e: 'send-prompt', prompt: string): void;
  (e: 'dispatch-plan', plan: string): void;
  (e: 'discover-commands'): void;
  (e: 'update:api-key', value: string): void;
}>();

const inputText = ref('');
const chatContainer = ref<HTMLElement | null>(null);
const pendingPlan = ref('');

// Auto-scroll when new messages arrive
watch(() => props.messages.length, async () => {
  await nextTick();
  if (chatContainer.value) {
    chatContainer.value.scrollTop = chatContainer.value.scrollHeight;
  }
});

function handleSubmit() {
  const text = inputText.value.trim();
  if (!text) return;
  emit('send-prompt', text);
  inputText.value = '';
}

function getLastAssistantPlan(): string {
  // Find the last assistant message for dispatch
  for (let i = props.messages.length - 1; i >= 0; i--) {
    if (props.messages[i].role === 'assistant') {
      return props.messages[i].text;
    }
  }
  return '';
}

function handleDispatch() {
  const plan = getLastAssistantPlan();
  if (plan) {
    emit('dispatch-plan', plan);
  }
}

function formatTime(date: Date): string {
  return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
}

function getMessageClass(role: string): string {
  switch (role) {
    case 'user': return 'msg-user';
    case 'assistant': return 'msg-assistant';
    case 'stitch': return 'msg-stitch';
    case 'system': return 'msg-system';
    default: return 'msg-system';
  }
}

function getMessageLabel(role: string): string {
  switch (role) {
    case 'user': return 'You';
    case 'assistant': return 'Gemini';
    case 'stitch': return 'Stitch UI';
    case 'system': return 'System';
    default: return role;
  }
}
</script>

<template>
  <main class="chat-area">
    <!-- Messages Container -->
    <div ref="chatContainer" class="messages-container">
      <div
        v-for="(msg, index) in messages"
        :key="index"
        :class="['message', getMessageClass(msg.role)]"
      >
        <div class="message-header">
          <span class="message-label">{{ getMessageLabel(msg.role) }}</span>
          <span class="message-time">{{ formatTime(msg.timestamp) }}</span>
        </div>
        <div class="message-content markdown-body">
          <pre v-if="msg.role === 'assistant' || msg.role === 'stitch'" class="plan-content">{{ msg.text }}</pre>
          <p v-else>{{ msg.text }}</p>
        </div>
      </div>

      <!-- Empty state -->
      <div v-if="messages.length === 0" class="empty-state">
        <div class="empty-icon">&#9681;</div>
        <h2>Agent Orchestrator</h2>
        <p>Send a prompt to begin. The orchestrator will route it through Gemini and VS Code.</p>
      </div>
    </div>

    <!-- API Key Input -->
    <div class="api-key-bar">
      <span class="api-key-label">Gemini API Key:</span>
      <input
        :value="apiKey"
        @input="emit('update:api-key', ($event.target as HTMLInputElement).value)"
        type="password"
        class="api-key-input"
        placeholder="Enter your Gemini API key..."
      />
    </div>

    <!-- Input Area -->
    <div class="input-area">
      <div class="input-row">
        <input
          v-model="inputText"
          type="text"
          class="chat-input"
          placeholder="Enter your development prompt..."
          @keydown.enter="handleSubmit"
        />
        <button class="send-btn" @click="handleSubmit" :disabled="!inputText.trim()">
          <!-- Hand-drawn style SVG Send icon -->
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" class="send-icon">
            <path d="M3.5 21L21.5 12L3.5 3L3.5 10L17.5 12L3.5 14L3.5 21Z"
                  stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"
                  stroke-linecap="round" fill="none" />
          </svg>
        </button>
      </div>
      <div class="action-row">
        <button
          class="action-btn"
          @click="handleDispatch"
          :disabled="!getLastAssistantPlan()"
        >
          Dispatch to VS Code
        </button>
        <button
          class="action-btn debug-btn"
          @click="emit('discover-commands')"
        >
          Discover VS Code Commands
        </button>
      </div>
    </div>
  </main>
</template>

<style scoped>
.chat-area {
  flex: 1;
  display: flex;
  flex-direction: column;
  background: transparent;
}

.messages-container {
  flex: 1;
  overflow-y: auto;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.message {
  max-width: 85%;
  padding: 12px 16px;
  border-radius: 12px;
  animation: fadeIn 0.2s ease;
  backdrop-filter: blur(16px);
  -webkit-backdrop-filter: blur(16px);
  border: 1px solid rgba(255, 255, 255, 0.08);
}

@keyframes fadeIn {
  from { opacity: 0; transform: translateY(4px); }
  to { opacity: 1; transform: translateY(0); }
}

.msg-user {
  align-self: flex-end;
  background: rgba(0, 122, 204, 0.25);
  border: 1px solid rgba(0, 122, 204, 0.3);
  color: var(--text-primary);
}

.msg-assistant {
  align-self: flex-start;
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.msg-stitch {
  align-self: flex-start;
  background: rgba(0, 200, 150, 0.08);
  border: 1px solid rgba(0, 200, 150, 0.25);
  max-width: 80%;
  font-size: 12px;
}

.msg-system {
  align-self: center;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(255, 255, 255, 0.06);
  max-width: 70%;
  font-size: 12px;
}

.message-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 6px;
}

.message-label {
  font-size: 11px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  opacity: 0.8;
}

.message-time {
  font-size: 10px;
  opacity: 0.6;
}

.message-content {
  font-size: 13px;
  line-height: 1.5;
  word-break: break-word;
}

.plan-content {
  white-space: pre-wrap;
  font-family: 'Cascadia Code', 'Fira Code', monospace;
  font-size: 12px;
  line-height: 1.6;
  color: var(--success);
}

.empty-state {
  align-self: center;
  text-align: center;
  padding: 40px;
  color: var(--text-secondary);
}

.empty-icon {
  font-size: 48px;
  margin-bottom: 16px;
  opacity: 0.3;
}

.empty-state h2 {
  font-size: 20px;
  margin-bottom: 8px;
  color: var(--text-primary);
}

.empty-state p {
  font-size: 13px;
  max-width: 400px;
}

.input-area {
  padding: 16px 20px;
  border-top: 1px solid rgba(255, 255, 255, 0.06);
  background: rgba(255, 255, 255, 0.03);
  backdrop-filter: blur(12px);
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.input-row {
  display: flex;
  gap: 8px;
}

.chat-input {
  flex: 1;
  padding: 10px 14px;
  background: rgba(255, 255, 255, 0.05);
  border-width: 1px 2px 1.5px 1px;
  border-style: solid;
  border-color: rgba(255, 255, 255, 0.1);
  border-radius: 8px;
  color: var(--text-primary);
  font-size: 13px;
  outline: none;
  transition: border-color 0.2s;
}

.chat-input:focus {
  border-color: rgba(0, 122, 204, 0.5);
}

.chat-input::placeholder {
  color: var(--text-secondary);
}

.send-btn {
  padding: 10px 16px;
  background: rgba(0, 122, 204, 0.6);
  backdrop-filter: blur(8px);
  color: white;
  border: none;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s;
  display: flex;
  align-items: center;
  justify-content: center;
}

.send-btn:hover:not(:disabled) {
  background: rgba(0, 122, 204, 0.8);
}

.send-btn:disabled {
  opacity: 0.3;
  cursor: not-allowed;
}

.send-icon {
  display: block;
}

.send-icon path {
  fill: none;
}

.action-row {
  display: flex;
  gap: 8px;
  justify-content: center;
  flex-wrap: wrap;
}

.action-btn {
  padding: 8px 24px;
  background: rgba(255, 255, 255, 0.05);
  color: var(--accent);
  border: 1px solid rgba(0, 122, 204, 0.3);
  backdrop-filter: blur(8px);
  border-radius: 6px;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s;
}

.action-btn:hover:not(:disabled) {
  background: rgba(0, 122, 204, 0.2);
  color: white;
}

.action-btn:disabled {
  opacity: 0.3;
  cursor: not-allowed;
}

.debug-btn {
  color: var(--warning);
  border-color: rgba(220, 220, 170, 0.3);
}

.debug-btn:hover:not(:disabled) {
  background: rgba(220, 220, 170, 0.15);
  color: var(--warning);
}

.api-key-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 20px;
  background: rgba(255, 255, 255, 0.03);
  backdrop-filter: blur(8px);
  border-top: 1px solid rgba(255, 255, 255, 0.05);
  border-bottom: 1px solid rgba(255, 255, 255, 0.05);
}

.api-key-label {
  font-size: 11px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  color: var(--text-secondary);
  white-space: nowrap;
}

.api-key-input {
  flex: 1;
  padding: 6px 10px;
  background: rgba(0, 0, 0, 0.2);
  border-radius: 4px;
  color: var(--text-primary);
  font-size: 12px;
  font-family: monospace;
  outline: none;
  transition: border-color 0.2s;
  border-width: 1px 1.5px 1px 1px;
  border-style: solid;
  border-color: rgba(255, 255, 255, 0.08);
}

.api-key-input:focus {
  border-color: rgba(0, 122, 204, 0.4);
}

.api-key-input::placeholder {
  color: var(--text-secondary);
  font-family: inherit;
}
</style>

