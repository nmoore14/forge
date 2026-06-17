import { ref, type Ref } from 'vue';
import { fetchPlaygroundCapabilities, runPlayground } from '../services/backend';
import type { PlaygroundCapability, PlaygroundRunResult } from '../types';

const MAX_HISTORY = 5;

export function usePlayground(backendUrl: Ref<string>) {
  const capabilities = ref<PlaygroundCapability[]>([]);
  const result = ref<PlaygroundRunResult | null>(null);
  const history = ref<PlaygroundRunResult[]>([]);
  const isLoadingCapabilities = ref(false);
  const isRunning = ref(false);
  const errorMessage = ref('');

  async function loadCapabilities() {
    isLoadingCapabilities.value = true;
    errorMessage.value = '';

    try {
      capabilities.value = await fetchPlaygroundCapabilities(backendUrl.value);
    } catch (error) {
      errorMessage.value =
        error instanceof Error ? error.message : 'Could not load playground capabilities';
    } finally {
      isLoadingCapabilities.value = false;
    }
  }

  async function run(workspacePath: string, language: string, action: string) {
    if (!workspacePath.trim()) {
      errorMessage.value = 'Open or enter a workspace path first';
      return;
    }

    isRunning.value = true;
    errorMessage.value = '';

    try {
      const runResult = await runPlayground(backendUrl.value, workspacePath, language, action);
      result.value = runResult;
      history.value = [runResult, ...history.value].slice(0, MAX_HISTORY);
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not run playground';
    } finally {
      isRunning.value = false;
    }
  }

  return {
    capabilities,
    errorMessage,
    history,
    isLoadingCapabilities,
    isRunning,
    result,
    loadCapabilities,
    run
  };
}
