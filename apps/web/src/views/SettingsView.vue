<script setup lang="ts">
import { CircleAlert, Plug, Save, Server, Trash2, Wifi } from '@lucide/vue';
import { ref, watch } from 'vue';
import type { AiProviderConnection, ConnectionState, LocalAiProviderKind } from '../types';

const props = defineProps<{
  aiConnections: AiProviderConnection[];
  backendUrl: string;
  connectionState: ConnectionState;
  errorMessage: string;
}>();

const emit = defineEmits<{
  addAiConnection: [input: { name: string; provider: LocalAiProviderKind; base_url: string; model: string }];
  checkHealth: [];
  removeAiConnection: [id: string];
  saveBackendUrl: [url: string];
}>();

const draftUrl = ref(props.backendUrl);
const aiName = ref('Ollama on another machine');
const aiProvider = ref<LocalAiProviderKind>('ollama');
const aiBaseUrl = ref('http://127.0.0.1:11434');
const aiModel = ref('llama3.1');

watch(
  () => props.backendUrl,
  (value) => {
    draftUrl.value = value;
  }
);

function save() {
  emit('saveBackendUrl', draftUrl.value);
  emit('checkHealth');
}

function addAiConnection() {
  emit('addAiConnection', {
    name: aiName.value,
    provider: aiProvider.value,
    base_url: aiBaseUrl.value,
    model: aiModel.value
  });

  aiName.value = aiProvider.value === 'ollama' ? 'Ollama on another machine' : 'LM Studio on another machine';
  aiBaseUrl.value = aiProvider.value === 'ollama' ? 'http://127.0.0.1:11434' : 'http://127.0.0.1:1234';
  aiModel.value = aiProvider.value === 'ollama' ? 'llama3.1' : 'local-model';
}

watch(aiProvider, (provider) => {
  aiName.value = provider === 'ollama' ? 'Ollama on another machine' : 'LM Studio on another machine';
  aiBaseUrl.value = provider === 'ollama' ? 'http://127.0.0.1:11434' : 'http://127.0.0.1:1234';
  aiModel.value = provider === 'ollama' ? 'llama3.1' : 'local-model';
});
</script>

<template>
  <div class="settings-view">
    <section class="form-panel">
      <div>
        <p class="eyebrow">Settings</p>
        <h2>Backend connection</h2>
        <p>Point the frontend at the local Forge backend service.</p>
      </div>

      <label for="backend-url">Backend URL</label>
      <div class="input-row">
        <input id="backend-url" v-model="draftUrl" type="url" />
        <button type="button" @click="save">
          <Save :size="17" aria-hidden="true" />
          Save
        </button>
      </div>

      <div class="settings-actions">
        <button class="secondary-button" type="button" @click="$emit('checkHealth')">
          <Wifi :size="17" aria-hidden="true" />
          Check health
        </button>
      </div>

      <p v-if="errorMessage" class="inline-error">
        <CircleAlert :size="15" aria-hidden="true" />
        {{ errorMessage }}
      </p>
    </section>

    <section class="settings-card">
      <Server :size="20" aria-hidden="true" />
      <div>
        <p>Connection state</p>
        <strong>{{ connectionState }}</strong>
      </div>
    </section>

    <section class="form-panel">
      <div>
        <p class="eyebrow">AI providers</p>
        <h2>Ollama and LM Studio connections</h2>
        <p>Add a local URL on this host or a remote URL on another machine you can reach.</p>
      </div>

      <div class="settings-ai-grid">
        <label for="ai-provider">Provider</label>
        <select id="ai-provider" v-model="aiProvider">
          <option value="ollama">Ollama</option>
          <option value="lm_studio">LM Studio</option>
        </select>

        <label for="ai-name">Connection name</label>
        <input id="ai-name" v-model="aiName" type="text" />

        <label for="ai-base-url">Base URL</label>
        <input
          id="ai-base-url"
          v-model="aiBaseUrl"
          placeholder="http://127.0.0.1:11434 or http://192.168.1.20:1234"
          type="url"
        />

        <label for="ai-model">Default model</label>
        <input id="ai-model" v-model="aiModel" type="text" />
      </div>

      <button type="button" @click="addAiConnection">
        <Plug :size="17" aria-hidden="true" />
        Add connection
      </button>

      <div class="connection-list">
        <article v-for="connection in aiConnections" :key="connection.id">
          <div>
            <strong>{{ connection.name }}</strong>
            <span>{{ connection.provider }} · {{ connection.base_url }}</span>
            <small v-if="connection.model">{{ connection.model }}</small>
          </div>
          <button
            class="icon-only secondary-button"
            type="button"
            title="Remove connection"
            @click="$emit('removeAiConnection', connection.id)"
          >
            <Trash2 :size="16" aria-hidden="true" />
          </button>
        </article>
      </div>
    </section>
  </div>
</template>
