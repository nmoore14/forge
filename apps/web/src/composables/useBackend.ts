import { computed, ref } from 'vue';
import { fetchHealth, normalizeBackendUrl, openWorkspace } from '../services/backend';
import type { ConnectionState, WorkspaceResponse } from '../types';

const BACKEND_URL_STORAGE_KEY = 'forge.backendUrl';
const WORKSPACE_STORAGE_KEY = 'forge.savedWorkspacePath';

export function useBackend() {
  const backendUrl = ref(localStorage.getItem(BACKEND_URL_STORAGE_KEY) ?? 'http://127.0.0.1:4848');
  const connectionState = ref<ConnectionState>('checking');
  const statusText = ref('Checking backend');
  const workspace = ref<WorkspaceResponse | null>(null);
  const savedWorkspacePath = ref(localStorage.getItem(WORKSPACE_STORAGE_KEY) ?? '');
  const errorMessage = ref('');
  const isOpeningWorkspace = ref(false);

  const isOnline = computed(() => connectionState.value === 'online');

  function saveBackendUrl(value: string) {
    backendUrl.value = normalizeBackendUrl(value);
    localStorage.setItem(BACKEND_URL_STORAGE_KEY, backendUrl.value);
  }

  function saveWorkspacePath(path: string) {
    const normalizedPath = path.trim();
    savedWorkspacePath.value = normalizedPath;
    if (normalizedPath) {
      localStorage.setItem(WORKSPACE_STORAGE_KEY, normalizedPath);
    } else {
      localStorage.removeItem(WORKSPACE_STORAGE_KEY);
    }
  }

  function clearSavedWorkspacePath() {
    savedWorkspacePath.value = '';
    localStorage.removeItem(WORKSPACE_STORAGE_KEY);
  }

  async function checkHealth() {
    connectionState.value = 'checking';
    errorMessage.value = '';

    try {
      const health = await fetchHealth(backendUrl.value);
      statusText.value = health.status;
      connectionState.value = 'online';
    } catch (error) {
      statusText.value = 'Backend offline';
      connectionState.value = 'offline';
      errorMessage.value = error instanceof Error ? error.message : 'Could not reach backend';
    }
  }

  async function openWorkspacePath(path: string) {
    isOpeningWorkspace.value = true;
    errorMessage.value = '';

    try {
      workspace.value = await openWorkspace(backendUrl.value, path);
      saveWorkspacePath(workspace.value.root_path);
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not open workspace';
      throw error;
    } finally {
      isOpeningWorkspace.value = false;
    }
  }

  return {
    backendUrl,
    connectionState,
    errorMessage,
    isOnline,
    isOpeningWorkspace,
    savedWorkspacePath,
    statusText,
    workspace,
    checkHealth,
    clearSavedWorkspacePath,
    openWorkspacePath,
    saveBackendUrl,
    saveWorkspacePath
  };
}
