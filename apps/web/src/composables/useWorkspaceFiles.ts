import { ref, type Ref } from 'vue';
import { fetchWorkspaceFiles, readWorkspaceFile } from '../services/backend';
import type { WorkspaceFileEntry, WorkspaceFileResponse, WorkspaceResponse } from '../types';

export function useWorkspaceFiles(backendUrl: Ref<string>, workspace: Ref<WorkspaceResponse | null>) {
  const entries = ref<WorkspaceFileEntry[]>([]);
  const selectedFile = ref<WorkspaceFileResponse | null>(null);
  const errorMessage = ref('');
  const isLoadingFiles = ref(false);
  const isReadingFile = ref(false);

  async function loadFiles() {
    if (!workspace.value) {
      entries.value = [];
      selectedFile.value = null;
      return;
    }

    isLoadingFiles.value = true;
    errorMessage.value = '';

    try {
      const response = await fetchWorkspaceFiles(backendUrl.value, workspace.value.root_path);
      entries.value = response.entries;
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not load workspace files';
    } finally {
      isLoadingFiles.value = false;
    }
  }

  async function openFile(path: string) {
    if (!workspace.value) {
      return null;
    }

    isReadingFile.value = true;
    errorMessage.value = '';

    try {
      selectedFile.value = await readWorkspaceFile(backendUrl.value, workspace.value.root_path, path);
      return selectedFile.value;
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not read workspace file';
      return null;
    } finally {
      isReadingFile.value = false;
    }
  }

  async function refreshSelectedFile(): Promise<{ file: WorkspaceFileResponse; changed: boolean } | null> {
    if (!workspace.value || !selectedFile.value) {
      return null;
    }

    try {
      const nextFile = await readWorkspaceFile(
        backendUrl.value,
        workspace.value.root_path,
        selectedFile.value.path
      );
      const changed =
        nextFile.contents !== selectedFile.value.contents ||
        nextFile.size_bytes !== selectedFile.value.size_bytes;
      selectedFile.value = nextFile;
      return { file: nextFile, changed };
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not refresh selected file';
      return null;
    }
  }

  return {
    entries,
    errorMessage,
    isLoadingFiles,
    isReadingFile,
    loadFiles,
    openFile,
    refreshSelectedFile,
    selectedFile
  };
}
