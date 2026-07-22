---
name: vue-architecture
description: Strict guidelines for writing Vue 3 frontend components, routing, and state management in the Agent Orchestrator project.
---
# Vue 3 Frontend Engineering Rules

## Instructions
1. ALWAYS use Vue 3 Composition API with `<script setup lang="ts">`.
2. NEVER use Options API (`export default { data() {} }`).
3. State management must use Vue `ref` or `reactive` for local state, and `Pinia` for global state.
4. CSS must be implemented using CSS variables (defined in `styles.css`) or scoped styles; avoid inline styles.
5. Extract reusable logic into composables (`useSomething.ts`) inside a `/composables` directory.
6. All component props and API responses MUST be typed using TypeScript interfaces or type aliases.
7. Keep templates logic-less; compute all values inside `<script setup>` using `computed()`.

## Examples

### Correct Component Structure
```vue
<script setup lang="ts">
import { ref, computed } from 'vue';
import { useBridgeStore } from '@/stores/bridge';

interface Props {
  title: string;
  status: 'connected' | 'disconnected';
}

const props = defineProps<Props>();
const bridgeStore = useBridgeStore();
const isLoading = ref(false);

const statusColor = computed(() => 
  props.status === 'connected' ? 'var(--success)' : 'var(--error)'
);
</script>

<template>
  <div class="flex flex-col p-4 rounded-lg" :style="{ borderColor: statusColor }">
    <h1 class="text-xl font-bold">{{ title }}</h1>
  </div>
</template>

<style scoped>
.flex { display: flex; }
.flex-col { flex-direction: column; }
.p-4 { padding: 16px; }
.rounded-lg { border-radius: 8px; }
.text-xl { font-size: 20px; }
.font-bold { font-weight: 700; }
</style>
```

## Best Practices
- Use TypeScript interfaces for all component Props and API responses.
- Prefer `computed()` over method calls in templates.
- Use `defineEmits` with type-safe signatures.
- Import types using `import type { X } from '...'` syntax.

