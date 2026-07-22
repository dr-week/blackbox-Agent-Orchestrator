<script setup lang="ts">
defineProps<{
  isConnected: boolean;
  isAutopilot: boolean;
  currentGoal: string;
  pipelineLogs?: Array<{ stage: string; message: string }>;
}>();

const emit = defineEmits<{
  (e: 'toggle-autopilot'): void;
  (e: 'clear-logs'): void;
}>();

function getStageClass(stage: string): string {
  switch (stage) {
    case 'STITCH_CLI': return 'stage-stitch';
    case 'GEMINI': return 'stage-gemini';
    case 'DISPATCH': return 'stage-dispatch';
    default: return 'stage-other';
  }
}
</script>

<template>
  <aside class="sidebar">
    <div class="sidebar-header">
      <h1 class="title">Agent Orchestrator</h1>
      <div class="version">v0.1.0</div>
    </div>

    <div class="status-section">
      <div class="status-item">
        <span class="status-label">Bridge</span>
        <span :class="['status-indicator', isConnected ? 'connected' : 'disconnected']">
          {{ isConnected ? 'Connected' : 'Disconnected' }}
        </span>
      </div>
      <div class="status-item">
        <span class="status-label">Autopilot</span>
        <span :class="['status-indicator', isAutopilot ? 'active' : 'inactive']">
          {{ isAutopilot ? 'Active' : 'Inactive' }}
        </span>
      </div>
    </div>

    <div class="controls-section">
      <button
        :class="['control-btn', isAutopilot ? 'btn-warning' : 'btn-primary']"
        @click="emit('toggle-autopilot')"
      >
        {{ isAutopilot ? 'Stop Autopilot' : 'Start Autopilot' }}
      </button>
    </div>

    <div v-if="currentGoal" class="goal-section">
      <div class="goal-label">Current Goal</div>
      <div class="goal-text">{{ currentGoal }}</div>
    </div>

    <!-- Tactile Pipeline Log Feed -->
    <div v-if="pipelineLogs && pipelineLogs.length > 0" class="pipeline-section">
      <div class="pipeline-header">
        <div class="pipeline-label">Pipeline Log</div>
        <button class="clear-logs-btn" @click="emit('clear-logs')">Clear Logs</button>
      </div>
      <div class="pipeline-feed">
        <div
          v-for="(log, index) in pipelineLogs"
          :key="index"
          :class="['pipeline-entry', getStageClass(log.stage)]"
        >
          <span class="pipeline-stage">{{ log.stage }}</span>
          <span class="pipeline-msg">{{ log.message }}</span>
        </div>
      </div>
    </div>

    <div class="info-section">
      <div class="info-item">
        <span class="info-label">Port</span>
        <span class="info-value">5813</span>
      </div>
      <div class="info-item">
        <span class="info-label">Status</span>
        <span class="info-value">Ready</span>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: var(--sidebar-width);
  min-width: var(--sidebar-width);
  background: rgba(255, 255, 255, 0.05);
  backdrop-filter: blur(24px);
  -webkit-backdrop-filter: blur(24px);
  border-right: 1px solid rgba(255, 255, 255, 0.08);
  display: flex;
  flex-direction: column;
  padding: 16px;
  gap: 20px;
  overflow-y: auto;
}

.sidebar-header {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
}

.version {
  font-size: 11px;
  color: var(--text-secondary);
  text-transform: uppercase;
  letter-spacing: 1px;
}

.status-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px;
  background: rgba(255, 255, 255, 0.05);
  border-radius: 6px;
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.06);
}

.status-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.status-label {
  font-size: 12px;
  color: var(--text-secondary);
}

.status-indicator {
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 4px;
  font-weight: 500;
}

.status-indicator.connected {
  background: rgba(78, 201, 176, 0.15);
  color: var(--success);
}

.status-indicator.disconnected {
  background: rgba(244, 71, 71, 0.15);
  color: var(--error);
}

.status-indicator.active {
  background: rgba(78, 201, 176, 0.15);
  color: var(--success);
}

.status-indicator.inactive {
  background: rgba(150, 150, 150, 0.15);
  color: var(--text-secondary);
}

.controls-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.control-btn {
  width: 100%;
  padding: 8px 16px;
  border: none;
  border-radius: 4px;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease;
}

.control-btn:active {
  transform: translateY(2px);
  box-shadow: inset 0 3px 5px rgba(0, 0, 0, 0.5);
}

.btn-primary {
  background: rgba(0, 122, 204, 0.8);
  backdrop-filter: blur(8px);
  color: white;
}

.btn-primary:hover {
  background: rgba(0, 122, 204, 1);
}

.btn-warning {
  background: rgba(220, 220, 170, 0.2);
  backdrop-filter: blur(8px);
  color: var(--warning);
  border: 1px solid var(--warning);
}

.btn-warning:hover {
  background: rgba(220, 220, 170, 0.3);
}

.goal-section {
  padding: 12px;
  background: rgba(255, 255, 255, 0.05);
  border-radius: 6px;
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.06);
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.goal-label {
  font-size: 11px;
  color: var(--text-secondary);
  text-transform: uppercase;
  letter-spacing: 1px;
}

.goal-text {
  font-size: 12px;
  color: var(--accent);
  word-break: break-word;
}

/* Pipeline Log Feed with analog textures */
.pipeline-section {
  padding: 12px;
  background: rgba(255, 255, 255, 0.05);
  border-radius: 6px;
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.06);
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.pipeline-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.pipeline-label {
  font-size: 11px;
  color: var(--text-secondary);
  text-transform: uppercase;
  letter-spacing: 1px;
}

.clear-logs-btn {
  font-size: 10px;
  padding: 4px 10px;
  background: rgba(244, 71, 71, 0.15);
  color: var(--error);
  border: 1px solid rgba(244, 71, 71, 0.3);
  border-radius: 4px;
  cursor: pointer;
  transition: all 0.15s ease;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  font-weight: 500;
}

.clear-logs-btn:hover {
  background: rgba(244, 71, 71, 0.25);
}

.clear-logs-btn:active {
  transform: translateY(2px);
  box-shadow: inset 0 3px 5px rgba(0, 0, 0, 0.5);
  background: rgba(244, 71, 71, 0.35);
}

.pipeline-feed {
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 200px;
  overflow-y: auto;
}

.pipeline-entry {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 8px 10px;
  border-radius: 255px 15px 225px 15px / 15px 225px 15px 255px;
  font-size: 11px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
  transition: all 0.15s ease;
}

.pipeline-entry:hover {
  background: rgba(255, 255, 255, 0.08);
}

.pipeline-entry.stage-stitch {
  background: rgba(0, 200, 150, 0.08);
  border-left-color: rgba(0, 200, 150, 0.4);
}

.pipeline-entry.stage-gemini {
  background: rgba(100, 150, 255, 0.08);
  border-left-color: rgba(100, 150, 255, 0.4);
}

.pipeline-entry.stage-dispatch {
  background: rgba(220, 220, 170, 0.08);
  border-left-color: rgba(220, 220, 170, 0.4);
}

.pipeline-entry.stage-other {
  background: rgba(150, 150, 150, 0.08);
  border-left-color: rgba(150, 150, 150, 0.3);
}

.pipeline-stage {
  font-weight: 600;
  font-size: 10px;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  opacity: 0.8;
}

.pipeline-msg {
  font-size: 11px;
  opacity: 0.9;
  word-break: break-word;
}

.info-section {
  margin-top: auto;
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 12px;
  background: rgba(255, 255, 255, 0.05);
  border-radius: 6px;
  backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.06);
}

.info-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.info-label {
  font-size: 11px;
  color: var(--text-secondary);
}

.info-value {
  font-size: 11px;
  color: var(--text-primary);
  font-family: 'Cascadia Code', 'Fira Code', monospace;
}
</style>

