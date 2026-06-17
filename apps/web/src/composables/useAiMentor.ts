import { ref, type Ref } from 'vue';
import { requestMentor } from '../services/backend';
import type { AiMentorMode, AiMentorResponse, AiProviderConnection, AiProviderKind } from '../types';

export function useAiMentor(backendUrl: Ref<string>) {
  const response = ref<AiMentorResponse | null>(null);
  const isRequesting = ref(false);
  const errorMessage = ref('');

  async function askMentor(
    mode: AiMentorMode,
    prompt: string,
    workspaceContext: string,
    provider: AiProviderKind,
    connection: AiProviderConnection | null
  ) {
    isRequesting.value = true;
    errorMessage.value = '';

    try {
      response.value = await requestMentor(
        backendUrl.value,
        mode,
        prompt,
        workspaceContext,
        provider,
        connection
      );
    } catch (error) {
      response.value = null;
      errorMessage.value = error instanceof Error ? error.message : 'Could not ask mentor';
    } finally {
      isRequesting.value = false;
    }
  }

  function setErrorMessage(message: string) {
    errorMessage.value = message;
  }

  return {
    errorMessage,
    isRequesting,
    response,
    askMentor,
    setErrorMessage
  };
}
