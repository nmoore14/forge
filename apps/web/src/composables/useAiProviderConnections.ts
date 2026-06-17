import { computed, ref } from 'vue';
import type { AiProviderConnection, LocalAiProviderKind } from '../types';

const STORAGE_KEY = 'forge.aiProviderConnections';

const DEFAULT_CONNECTIONS: AiProviderConnection[] = [
  {
    id: 'default-ollama-local',
    name: 'Ollama on this machine',
    provider: 'ollama',
    base_url: 'http://127.0.0.1:11434',
    model: 'llama3.1'
  },
  {
    id: 'default-lm-studio-local',
    name: 'LM Studio on this machine',
    provider: 'lm_studio',
    base_url: 'http://127.0.0.1:1234',
    model: 'local-model'
  }
];

export function useAiProviderConnections() {
  const connections = ref<AiProviderConnection[]>(loadConnections());
  const selectedConnectionId = ref(localStorage.getItem(`${STORAGE_KEY}.selected`) ?? 'mock');

  const selectedConnection = computed(() => {
    return connections.value.find((connection) => connection.id === selectedConnectionId.value) ?? null;
  });

  function addConnection(input: {
    name: string;
    provider: LocalAiProviderKind;
    base_url: string;
    model: string;
  }) {
    const connection: AiProviderConnection = {
      id: `ai-${Date.now().toString(36)}`,
      name: input.name.trim() || providerLabel(input.provider),
      provider: input.provider,
      base_url: normalizeProviderUrl(input.base_url, input.provider),
      model: input.model.trim() || null
    };

    connections.value = [...connections.value, connection];
    selectedConnectionId.value = connection.id;
    persist();
  }

  function removeConnection(id: string) {
    connections.value = connections.value.filter((connection) => connection.id !== id);
    if (selectedConnectionId.value === id) {
      selectedConnectionId.value = 'mock';
    }
    persist();
  }

  function selectConnection(id: string) {
    selectedConnectionId.value = id;
    localStorage.setItem(`${STORAGE_KEY}.selected`, id);
  }

  function persist() {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(connections.value));
    localStorage.setItem(`${STORAGE_KEY}.selected`, selectedConnectionId.value);
  }

  return {
    addConnection,
    connections,
    removeConnection,
    selectConnection,
    selectedConnection,
    selectedConnectionId
  };
}

function loadConnections(): AiProviderConnection[] {
  const raw = localStorage.getItem(STORAGE_KEY);
  if (!raw) {
    return DEFAULT_CONNECTIONS;
  }

  try {
    const parsed = JSON.parse(raw) as AiProviderConnection[];
    if (!Array.isArray(parsed)) {
      return DEFAULT_CONNECTIONS;
    }
    return parsed.filter(isConnection);
  } catch {
    return DEFAULT_CONNECTIONS;
  }
}

function isConnection(value: AiProviderConnection): value is AiProviderConnection {
  return (
    typeof value?.id === 'string' &&
    typeof value.name === 'string' &&
    (value.provider === 'ollama' || value.provider === 'lm_studio') &&
    typeof value.base_url === 'string'
  );
}

function normalizeProviderUrl(value: string, provider: LocalAiProviderKind): string {
  const trimmed = value.trim();
  if (trimmed) {
    return trimmed.replace(/\/$/, '');
  }

  return provider === 'ollama' ? 'http://127.0.0.1:11434' : 'http://127.0.0.1:1234';
}

function providerLabel(provider: LocalAiProviderKind): string {
  return provider === 'ollama' ? 'Ollama connection' : 'LM Studio connection';
}
