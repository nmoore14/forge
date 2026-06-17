<script setup lang="ts">
import { Bot, CircleAlert, LoaderCircle, Send } from '@lucide/vue';
import { computed, ref } from 'vue';
import type {
  AiMentorMode,
  AiMentorResponse,
  AiProviderConnection,
  AiProviderKind,
  WorkspaceResponse
} from '../types';

const props = defineProps<{
  aiConnections: AiProviderConnection[];
  selectedConnectionId: string;
  errorMessage: string;
  isLoadingWorkspaceContext: boolean;
  isRequesting: boolean;
  response: AiMentorResponse | null;
  selectedFilePath: string | null;
  workspace: WorkspaceResponse | null;
  workspaceContextFileCount: number;
}>();

defineEmits<{
  askMentor: [
    mode: AiMentorMode,
    prompt: string,
    workspaceContext: string,
    provider: AiProviderKind,
    connection: AiProviderConnection | null
  ];
  selectConnection: [id: string];
}>();

const mode = ref<AiMentorMode>('debugger');
const prompt = ref('borrow of moved value in my Rust function');
const workspaceContext = ref('');

const selectedConnection = computed(() => {
  return props.selectedConnectionId === 'mock'
    ? null
    : props.aiConnections.find((item) => item.id === props.selectedConnectionId) ?? null;
});

const connectionLabel = computed(() => {
  if (!selectedConnection.value) {
    return 'Mock mentor';
  }

  return `${selectedConnection.value.name} · ${selectedConnection.value.provider}`;
});

const connectionDetail = computed(() => {
  if (!selectedConnection.value) {
    return 'Deterministic local guidance; no model server is contacted.';
  }

  const model = selectedConnection.value.model || 'default model';
  return `${selectedConnection.value.base_url} · ${model}`;
});

function ask() {
  const connection = selectedConnection.value;
  const provider: AiProviderKind = connection?.provider ?? 'mock';

  return [mode.value, prompt.value, workspaceContext.value, provider, connection] as const;
}

function selectConnection(event: Event) {
  return (event.target as HTMLSelectElement).value;
}
</script>

<template>
  <div class="ai-view">
    <section class="form-panel ai-compose">
      <div>
        <p class="eyebrow">AI Mentor</p>
        <h2>Ask for focused systems-programming help.</h2>
        <p>Select mock guidance, local Ollama, local LM Studio, or a remote machine you can reach.</p>
      </div>

      <div class="ai-controls">
        <label for="mentor-mode">Mode</label>
        <select id="mentor-mode" v-model="mode">
          <option value="tutor">Tutor</option>
          <option value="reviewer">Reviewer</option>
          <option value="debugger">Debugger</option>
          <option value="architect">Architect</option>
        </select>

        <label for="mentor-provider">Connection</label>
        <select
          id="mentor-provider"
          :value="selectedConnectionId"
          @change="$emit('selectConnection', selectConnection($event))"
        >
          <option value="mock">Mock mentor</option>
          <option v-for="connection in aiConnections" :key="connection.id" :value="connection.id">
            {{ connection.name }} · {{ connection.provider }}
          </option>
        </select>
      </div>

      <div class="mentor-provider-status">
        <span>{{ connectionLabel }}</span>
        <small>{{ connectionDetail }}</small>
      </div>

      <label for="mentor-prompt">Question or compiler output</label>
      <textarea id="mentor-prompt" v-model="prompt" rows="7" />

      <label for="mentor-context">Workspace context</label>
      <textarea
        id="mentor-context"
        v-model="workspaceContext"
        rows="4"
        :placeholder="workspace ? 'Optional notes to add to the automatic code context' : 'Optional path, command, or notes'"
      />

      <div class="mentor-context-status">
        <span v-if="workspace">
          Workspace code will be attached from {{ workspace.root_path }}
        </span>
        <span v-else>No workspace code is attached</span>
        <small v-if="workspace">
          {{ workspaceContextFileCount }} files available<span v-if="selectedFilePath">
            · focused file: {{ selectedFilePath }}</span
          >
        </small>
      </div>

      <button
        type="button"
        :disabled="isRequesting || !prompt.trim()"
        @click="$emit('askMentor', ...ask())"
      >
        <LoaderCircle v-if="isRequesting" class="spin" :size="17" aria-hidden="true" />
        <Send v-else :size="17" aria-hidden="true" />
        {{ isLoadingWorkspaceContext ? 'Reading workspace' : 'Ask mentor' }}
      </button>

      <p v-if="errorMessage" class="inline-error">
        <CircleAlert :size="15" aria-hidden="true" />
        {{ errorMessage }}
      </p>
    </section>

    <section class="mentor-response">
      <div v-if="response" class="lesson-content">
        <header class="lesson-header">
          <div>
            <p class="eyebrow">{{ response.provider }} · {{ response.mode }}</p>
            <h2>{{ response.summary }}</h2>
            <span v-if="response.connection_name">{{ response.connection_name }}</span>
          </div>
          <Bot :size="26" aria-hidden="true" />
        </header>

        <section class="checkpoint-panel">
          <p class="eyebrow">Guidance</p>
          <ol>
            <li v-for="item in response.guidance" :key="item">{{ item }}</li>
          </ol>
        </section>

        <section class="lesson-section">
          <h3>Recommended lessons</h3>
          <div v-if="response.recommended_lessons.length" class="tag-row">
            <span v-for="lesson in response.recommended_lessons" :key="lesson">{{ lesson }}</span>
          </div>
          <p v-else>No lesson recommendation for this prompt yet.</p>
        </section>
      </div>

      <div v-else class="empty-state">
        <p>No mentor response yet</p>
        <span>Ask a question, paste an error, or request a review.</span>
      </div>
    </section>
  </div>
</template>
