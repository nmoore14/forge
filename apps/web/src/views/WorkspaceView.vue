<script setup lang="ts">
import {
  Bot,
  CircleAlert,
  FileCode2,
  Folder,
  FolderOpen,
  LoaderCircle,
  RefreshCw,
  Send,
  Trash2
} from '@lucide/vue';
import { computed, ref, watch } from 'vue';
import type {
  AiMentorResponse,
  WorkspaceFileEntry,
  WorkspaceFileResponse,
  WorkspaceResponse
} from '../types';

const props = defineProps<{
  errorMessage: string;
  files: WorkspaceFileEntry[];
  isOpening: boolean;
  isLoadingFiles: boolean;
  isModelReacting: boolean;
  isReadingFile: boolean;
  modelErrorMessage: string;
  modelLastUpdated: string;
  modelResponse: AiMentorResponse | null;
  savedWorkspacePath: string;
  selectedFile: WorkspaceFileResponse | null;
  workspace: WorkspaceResponse | null;
}>();

const emit = defineEmits<{
  clearSavedWorkspace: [];
  loadFiles: [];
  openFile: [path: string];
  openWorkspace: [path: string];
  reactToFile: [];
}>();

const workspacePath = ref('');
const fileFilter = ref('');
const activeFileTab = ref<'preview' | 'model'>('preview');

const filteredFiles = computed(() => {
  const query = fileFilter.value.trim().toLowerCase();
  if (!query) {
    return props.files;
  }

  return props.files.filter((file) => file.path.toLowerCase().includes(query));
});

const hasSavedWorkspace = computed(() => props.savedWorkspacePath.trim().length > 0);
const currentWorkspaceIsSaved = computed(() => {
  return props.workspace?.root_path === props.savedWorkspacePath;
});

watch(
  () => props.workspace?.root_path ?? props.savedWorkspacePath,
  (path) => {
    if (path && !workspacePath.value.trim()) {
      workspacePath.value = path;
    }
  },
  { immediate: true }
);

function submitWorkspace() {
  const path = workspacePath.value.trim();
  if (path) {
    emit('openWorkspace', path);
  }
}

function openSavedWorkspace() {
  const path = props.savedWorkspacePath.trim();
  if (path) {
    workspacePath.value = path;
    emit('openWorkspace', path);
  }
}

function formatSize(value: number | null): string {
  if (value === null) {
    return '';
  }
  if (value < 1024) {
    return `${value} B`;
  }
  if (value < 1024 * 1024) {
    return `${Math.round(value / 1024)} KiB`;
  }
  return `${(value / (1024 * 1024)).toFixed(1)} MiB`;
}
</script>

<template>
  <div class="workspace-view workspace-browser">
    <section class="form-panel workspace-open-panel">
      <div>
        <p class="eyebrow">Workspace</p>
        <h2>Point Forge at a project folder.</h2>
        <p>Use an absolute path. Forge watches, lists, and previews files without replacing your editor.</p>
      </div>

      <form class="workspace-form" @submit.prevent="submitWorkspace">
        <label for="workspace-path">Workspace path</label>
        <div class="input-row">
          <input
            id="workspace-path"
            v-model="workspacePath"
            placeholder="/Users/name/dev/systems-project"
            type="text"
          />
          <button type="submit" :disabled="isOpening">
            <LoaderCircle v-if="isOpening" class="spin" :size="17" aria-hidden="true" />
            <FolderOpen v-else :size="17" aria-hidden="true" />
            Open
          </button>
        </div>
      </form>

      <div v-if="hasSavedWorkspace" class="saved-workspace-row">
        <div>
          <span>Saved workspace</span>
          <strong>{{ savedWorkspacePath }}</strong>
        </div>
        <button
          class="secondary-button"
          type="button"
          :disabled="isOpening || currentWorkspaceIsSaved"
          @click="openSavedWorkspace"
        >
          <FolderOpen :size="16" aria-hidden="true" />
          Reopen
        </button>
        <button
          class="icon-button icon-only"
          type="button"
          title="Clear saved workspace"
          @click="$emit('clearSavedWorkspace')"
        >
          <Trash2 :size="16" aria-hidden="true" />
        </button>
      </div>

      <p v-if="errorMessage" class="inline-error">
        <CircleAlert :size="15" aria-hidden="true" />
        {{ errorMessage }}
      </p>
    </section>

    <section class="workspace-details">
      <div v-if="workspace">
        <div class="section-title-row">
          <div>
            <p class="eyebrow">Current workspace</p>
            <h3>{{ workspace.root_path }}</h3>
          </div>
          <button class="secondary-button" type="button" @click="$emit('loadFiles')">
            <RefreshCw :size="16" aria-hidden="true" />
            Refresh
          </button>
        </div>
        <div class="language-row">
          <span v-for="language in workspace.detected_languages" :key="language">{{ language }}</span>
        </div>
      </div>
      <div v-else class="empty-state">
        <p>No workspace opened</p>
        <span>Open a folder with C or Rust files to populate this panel.</span>
      </div>
    </section>

    <section class="workspace-file-list">
      <div class="section-title-row">
        <div>
          <p class="eyebrow">Files</p>
          <h2>Browse workspace</h2>
        </div>
        <LoaderCircle v-if="isLoadingFiles" class="spin" :size="18" aria-hidden="true" />
      </div>

      <input v-model="fileFilter" type="search" placeholder="Filter files" :disabled="!workspace" />

      <div v-if="workspace && filteredFiles.length" class="file-list">
        <button
          v-for="file in filteredFiles"
          :key="file.path"
          :class="['file-row', { active: file.path === selectedFile?.path }]"
          type="button"
          :disabled="file.kind === 'directory' || isReadingFile"
          @click="$emit('openFile', file.path)"
        >
          <Folder v-if="file.kind === 'directory'" :size="16" aria-hidden="true" />
          <FileCode2 v-else :size="16" aria-hidden="true" />
          <span>
            <strong>{{ file.name }}</strong>
            <small>{{ file.path }}</small>
          </span>
          <em>{{ formatSize(file.size_bytes) }}</em>
        </button>
      </div>

      <div v-else class="empty-state">
        <p>{{ workspace ? 'No files found' : 'No workspace files' }}</p>
        <span>{{ workspace ? 'Refresh the file list or adjust the filter.' : 'Open a workspace first.' }}</span>
      </div>
    </section>

    <section class="workspace-file-preview">
      <div class="workspace-file-tabs">
        <button
          type="button"
          :class="{ active: activeFileTab === 'preview' }"
          @click="activeFileTab = 'preview'"
        >
          <FileCode2 :size="16" aria-hidden="true" />
          Preview
        </button>
        <button
          type="button"
          :class="{ active: activeFileTab === 'model' }"
          @click="activeFileTab = 'model'"
        >
          <Bot :size="16" aria-hidden="true" />
          Model
        </button>
      </div>

      <div v-if="selectedFile && activeFileTab === 'preview'" class="lesson-content">
        <header class="lesson-header">
          <div>
            <p class="eyebrow">{{ selectedFile.language }} · {{ formatSize(selectedFile.size_bytes) }}</p>
            <h2>{{ selectedFile.path }}</h2>
          </div>
          <LoaderCircle v-if="isReadingFile" class="spin" :size="20" aria-hidden="true" />
        </header>

        <pre><code>{{ selectedFile.contents }}</code></pre>
      </div>
      <div v-else-if="selectedFile && activeFileTab === 'model'" class="workspace-model-panel">
        <header class="lesson-header">
          <div>
            <p class="eyebrow">Current file model reaction</p>
            <h2>{{ selectedFile.path }}</h2>
            <span v-if="modelLastUpdated">Updated {{ modelLastUpdated }}</span>
          </div>
          <LoaderCircle v-if="isModelReacting" class="spin" :size="20" aria-hidden="true" />
          <Bot v-else :size="24" aria-hidden="true" />
        </header>

        <div class="model-action-row">
          <p>
            The selected model watches this file while the workspace view is open and reacts when the
            file changes on disk.
          </p>
          <button type="button" :disabled="isModelReacting" @click="$emit('reactToFile')">
            <LoaderCircle v-if="isModelReacting" class="spin" :size="17" aria-hidden="true" />
            <Send v-else :size="17" aria-hidden="true" />
            React now
          </button>
        </div>

        <p v-if="modelErrorMessage" class="inline-error">
          <CircleAlert :size="15" aria-hidden="true" />
          {{ modelErrorMessage }}
        </p>

        <div v-if="modelResponse" class="model-response-card">
          <p class="eyebrow">{{ modelResponse.provider }} · {{ modelResponse.mode }}</p>
          <h3>{{ modelResponse.summary }}</h3>
          <ol>
            <li v-for="item in modelResponse.guidance" :key="item">{{ item }}</li>
          </ol>
        </div>

        <div v-else class="empty-state">
          <p>No model reaction yet</p>
          <span>Select a file or press React now to analyze its comments and latest contents.</span>
        </div>
      </div>
      <div v-else class="empty-state">
        <p>No file selected</p>
        <span>Select a text file to preview it. Edits stay in your own editor.</span>
      </div>
    </section>
  </div>
</template>
