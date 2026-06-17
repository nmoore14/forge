<script setup lang="ts">
import {
  BookOpen,
  Bot,
  Box,
  BarChart3,
  FlaskConical,
  FolderOpen,
  Hammer,
  LayoutDashboard,
  RefreshCw,
  Settings,
  Wrench
} from '@lucide/vue';
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import AppShell from './components/AppShell.vue';
import EventRail from './components/EventRail.vue';
import AiMentorView from './views/AiMentorView.vue';
import AnalyticsView from './views/AnalyticsView.vue';
import BuildView from './views/BuildView.vue';
import DashboardView from './views/DashboardView.vue';
import LearnView from './views/LearnView.vue';
import ModuleView from './views/ModuleView.vue';
import PlaygroundView from './views/PlaygroundView.vue';
import PracticeView from './views/PracticeView.vue';
import SettingsView from './views/SettingsView.vue';
import WorkspaceView from './views/WorkspaceView.vue';
import { useAiMentor } from './composables/useAiMentor';
import { useAiProviderConnections } from './composables/useAiProviderConnections';
import { useAnalytics } from './composables/useAnalytics';
import { useBackend } from './composables/useBackend';
import { useEventStream } from './composables/useEventStream';
import { useExercises } from './composables/useExercises';
import { useLessons } from './composables/useLessons';
import { usePlayground } from './composables/usePlayground';
import { useProjects } from './composables/useProjects';
import { useWorkspaceFiles } from './composables/useWorkspaceFiles';
import { fetchWorkspaceCodeContext, requestMentor } from './services/backend';
import type {
  AiMentorMode,
  AiMentorResponse,
  AiProviderConnection,
  AiProviderKind,
  AppView,
  NavItem
} from './types';

const activeView = ref<AppView>('dashboard');
const isPreparingMentorContext = ref(false);
const isWorkspaceModelReacting = ref(false);
const workspaceModelError = ref('');
const workspaceModelLastUpdated = ref('');
const workspaceModelResponse = ref<AiMentorResponse | null>(null);
const lastWorkspaceModelSignature = ref('');
let selectedFilePollId: number | null = null;
let workspaceModelDebounceId: number | null = null;

const navItems: NavItem[] = [
  { id: 'dashboard', label: 'Dashboard', icon: LayoutDashboard },
  { id: 'workspace', label: 'Workspace', icon: FolderOpen },
  { id: 'learn', label: 'Learn', icon: BookOpen },
  { id: 'practice', label: 'Practice', icon: Wrench },
  { id: 'build', label: 'Build', icon: Hammer },
  { id: 'playground', label: 'Playground', icon: FlaskConical },
  { id: 'ai', label: 'AI Mentor', icon: Bot },
  { id: 'analytics', label: 'Analytics', icon: BarChart3 },
  { id: 'settings', label: 'Settings', icon: Settings }
];

const backend = useBackend();
const streamEnabled = computed(() => backend.connectionState.value === 'online');
const eventStream = useEventStream(backend.backendUrl, streamEnabled);
const lessons = useLessons(backend.backendUrl);
const exercises = useExercises(backend.backendUrl);
const projects = useProjects(backend.backendUrl);
const playground = usePlayground(backend.backendUrl);
const aiMentor = useAiMentor(backend.backendUrl);
const aiConnections = useAiProviderConnections();
const analytics = useAnalytics(backend.backendUrl);
const workspaceFiles = useWorkspaceFiles(backend.backendUrl, backend.workspace);

const activeModule = computed(() => {
  return {
    title: 'Build',
    icon: Box,
    items: ['CLI task tracker'],
    empty: 'Guided milestones are ready for the next build-module pass.'
  };
});

const workspaceContextFileCount = computed(() => {
  return workspaceFiles.entries.value.filter((entry) => {
    return (
      entry.kind === 'file' &&
      [
        'c',
        'rust',
        'typescript',
        'javascript',
        'vue',
        'css',
        'toml',
        'markdown',
        'json',
        'yaml',
        'text'
      ].includes(entry.language)
    );
  }).length;
});

onMounted(() => {
  void hydrateWorkspace();
  void lessons.loadLessons();
  void exercises.loadExercises();
  void projects.loadProjects();
  void playground.loadCapabilities();
  void analytics.loadReport();
  selectedFilePollId = window.setInterval(() => {
    void refreshSelectedFileForModel();
  }, 3500);
});

watch(
  () => eventStream.events.value[0],
  (event) => {
    if (!event?.type.startsWith('watcher.')) {
      return;
    }
    void handleWatcherEvent(event.type, event.payload);
  }
);

onUnmounted(() => {
  if (selectedFilePollId !== null) {
    window.clearInterval(selectedFilePollId);
  }
  if (workspaceModelDebounceId !== null) {
    window.clearTimeout(workspaceModelDebounceId);
  }
});

async function openWorkspaceAndLoadFiles(path: string) {
  await backend.openWorkspacePath(path);
  await workspaceFiles.loadFiles();
}

async function openFileAndReact(path: string) {
  const file = await workspaceFiles.openFile(path);
  if (file) {
    scheduleWorkspaceModelReaction('selected');
  }
}

async function hydrateWorkspace() {
  await backend.checkHealth();
  if (backend.connectionState.value !== 'online' || !backend.savedWorkspacePath.value) {
    return;
  }

  try {
    await openWorkspaceAndLoadFiles(backend.savedWorkspacePath.value);
  } catch {
    // The backend composable already exposes the failure to the current view.
  }
}

async function askMentorWithWorkspace(
  mode: AiMentorMode,
  prompt: string,
  manualWorkspaceContext: string,
  provider: AiProviderKind,
  connection: AiProviderConnection | null
) {
  isPreparingMentorContext.value = true;

  try {
    const workspaceContext = await buildMentorWorkspaceContext(manualWorkspaceContext);
    await aiMentor.askMentor(mode, prompt, workspaceContext, provider, connection);
  } catch (error) {
    const message = error instanceof Error ? error.message : 'Could not load workspace context';
    aiMentor.setErrorMessage(`Could not load workspace code context: ${message}`);
  } finally {
    isPreparingMentorContext.value = false;
  }
}

async function buildMentorWorkspaceContext(manualWorkspaceContext: string): Promise<string> {
  const sections = [];
  const manual = manualWorkspaceContext.trim();
  if (manual) {
    sections.push(`User-provided workspace notes:\n${manual}`);
  }

  if (backend.workspace.value) {
    const codeContext = await fetchWorkspaceCodeContext(
      backend.backendUrl.value,
      backend.workspace.value.root_path,
      workspaceFiles.selectedFile.value?.path ?? null
    );
    const includedFiles = codeContext.files.map((file) => file.path).join(', ');
    sections.push(
      [
        codeContext.context,
        `Included workspace files: ${includedFiles || 'none'}`,
        codeContext.truncated ? 'Workspace context was truncated to fit the model context budget.' : ''
      ]
        .filter(Boolean)
        .join('\n')
    );
  }

  return sections.join('\n\n');
}

function scheduleWorkspaceModelReaction(reason: 'selected' | 'changed' | 'manual') {
  if (workspaceModelDebounceId !== null) {
    window.clearTimeout(workspaceModelDebounceId);
  }

  const delay = reason === 'manual' ? 0 : 650;
  workspaceModelDebounceId = window.setTimeout(() => {
    void reactToSelectedFile(reason);
  }, delay);
}

async function refreshSelectedFileForModel() {
  if (activeView.value !== 'workspace' || !workspaceFiles.selectedFile.value) {
    return;
  }

  const refreshed = await workspaceFiles.refreshSelectedFile();
  if (refreshed?.changed) {
    scheduleWorkspaceModelReaction('changed');
  }
}

async function handleWatcherEvent(type: string, payload: unknown) {
  if (!backend.workspace.value || !isWatcherPayload(payload)) {
    return;
  }

  if (type === 'watcher.file_created' || type === 'watcher.file_deleted') {
    await workspaceFiles.loadFiles();
  }

  if (payload.path === workspaceFiles.selectedFile.value?.path) {
    const refreshed = await workspaceFiles.refreshSelectedFile();
    if (type === 'watcher.file_changed' && refreshed?.changed) {
      scheduleWorkspaceModelReaction('changed');
    }
  }
}

function isWatcherPayload(payload: unknown): payload is { path: string } {
  return (
    typeof payload === 'object' &&
    payload !== null &&
    'path' in payload &&
    typeof (payload as { path: unknown }).path === 'string'
  );
}

async function reactToSelectedFile(reason: 'selected' | 'changed' | 'manual') {
  const selectedFile = workspaceFiles.selectedFile.value;
  if (!selectedFile || !backend.workspace.value || isWorkspaceModelReacting.value) {
    return;
  }

  const signature = `${selectedFile.path}:${selectedFile.size_bytes}:${selectedFile.contents}`;
  if (reason !== 'manual' && signature === lastWorkspaceModelSignature.value) {
    return;
  }

  isWorkspaceModelReacting.value = true;
  workspaceModelError.value = '';

  try {
    const context = await buildMentorWorkspaceContext(
      [
        `Current file: ${selectedFile.path}`,
        'React to the latest file contents. Pay special attention to comments, TODOs, FIXME notes, questions, compiler notes, and recently edited code.'
      ].join('\n')
    );
    const connection = selectedAiConnection();
    const provider: AiProviderKind = connection?.provider ?? 'mock';
    workspaceModelResponse.value = await requestMentor(
      backend.backendUrl.value,
      'reviewer',
      `React to updates and comments in ${selectedFile.path}.`,
      context,
      provider,
      connection
    );
    lastWorkspaceModelSignature.value = signature;
    workspaceModelLastUpdated.value = new Date().toLocaleTimeString();
  } catch (error) {
    workspaceModelError.value = error instanceof Error ? error.message : 'Could not react to file';
  } finally {
    isWorkspaceModelReacting.value = false;
  }
}

function selectedAiConnection(): AiProviderConnection | null {
  return aiConnections.selectedConnectionId.value === 'mock'
    ? null
    : aiConnections.connections.value.find((item) => item.id === aiConnections.selectedConnectionId.value) ?? null;
}
</script>

<template>
  <AppShell
    v-model:active-view="activeView"
    :connection-state="backend.connectionState.value"
    :nav-items="navItems"
    :status-text="backend.statusText.value"
  >
    <template #actions>
      <button class="icon-button" type="button" title="Refresh backend status" @click="backend.checkHealth">
        <RefreshCw :size="17" aria-hidden="true" />
        <span>Refresh</span>
      </button>
    </template>

    <DashboardView
      v-if="activeView === 'dashboard'"
      :connection-state="backend.connectionState.value"
      :event-count="eventStream.events.value.length"
      :event-stream-state="eventStream.state.value"
      :status-text="backend.statusText.value"
      :workspace="backend.workspace.value"
      @open-workspace="activeView = 'workspace'"
      @open-settings="activeView = 'settings'"
    />

    <WorkspaceView
      v-else-if="activeView === 'workspace'"
      :error-message="backend.errorMessage.value || workspaceFiles.errorMessage.value"
      :files="workspaceFiles.entries.value"
      :is-opening="backend.isOpeningWorkspace.value"
      :is-loading-files="workspaceFiles.isLoadingFiles.value"
      :is-model-reacting="isWorkspaceModelReacting"
      :is-reading-file="workspaceFiles.isReadingFile.value"
      :model-error-message="workspaceModelError"
      :model-last-updated="workspaceModelLastUpdated"
      :model-response="workspaceModelResponse"
      :saved-workspace-path="backend.savedWorkspacePath.value"
      :selected-file="workspaceFiles.selectedFile.value"
      :workspace="backend.workspace.value"
      @clear-saved-workspace="backend.clearSavedWorkspacePath"
      @react-to-file="scheduleWorkspaceModelReaction('manual')"
      @load-files="workspaceFiles.loadFiles"
      @open-file="openFileAndReact"
      @open-workspace="openWorkspaceAndLoadFiles"
    />

    <SettingsView
      v-else-if="activeView === 'settings'"
      :ai-connections="aiConnections.connections.value"
      :backend-url="backend.backendUrl.value"
      :connection-state="backend.connectionState.value"
      :error-message="backend.errorMessage.value"
      @add-ai-connection="aiConnections.addConnection"
      @check-health="backend.checkHealth"
      @remove-ai-connection="aiConnections.removeConnection"
      @save-backend-url="backend.saveBackendUrl"
    />

    <LearnView
      v-else-if="activeView === 'learn'"
      :error-message="lessons.errorMessage.value"
      :is-loading-lesson="lessons.isLoadingLesson.value"
      :is-loading-lessons="lessons.isLoadingLessons.value"
      :lessons="lessons.lessons.value"
      :selected-lesson="lessons.selectedLesson.value"
      @load-lesson="lessons.loadLesson"
      @refresh-lessons="lessons.loadLessons"
    />

    <PracticeView
      v-else-if="activeView === 'practice'"
      :error-message="exercises.errorMessage.value"
      :exercises="exercises.exercises.value"
      :is-loading-exercise="exercises.isLoadingExercise.value"
      :is-loading-exercises="exercises.isLoadingExercises.value"
      :is-validating="exercises.isValidating.value"
      :selected-exercise="exercises.selectedExercise.value"
      :validation-result="exercises.validationResult.value"
      :workspace="backend.workspace.value"
      @load-exercise="exercises.loadExercise"
      @refresh-exercises="exercises.loadExercises"
      @run-validation="exercises.runValidation"
    />

    <BuildView
      v-else-if="activeView === 'build'"
      :acceptance-result="projects.acceptanceResult.value"
      :error-message="projects.errorMessage.value"
      :is-loading-project="projects.isLoadingProject.value"
      :is-loading-projects="projects.isLoadingProjects.value"
      :is-running-acceptance="projects.isRunningAcceptance.value"
      :projects="projects.projects.value"
      :selected-project="projects.selectedProject.value"
      :workspace="backend.workspace.value"
      @load-project="projects.loadProject"
      @refresh-projects="projects.loadProjects"
      @run-acceptance="projects.runAcceptance"
    />

    <PlaygroundView
      v-else-if="activeView === 'playground'"
      :capabilities="playground.capabilities.value"
      :error-message="playground.errorMessage.value"
      :history="playground.history.value"
      :is-loading-capabilities="playground.isLoadingCapabilities.value"
      :is-running="playground.isRunning.value"
      :result="playground.result.value"
      :workspace="backend.workspace.value"
      @refresh-capabilities="playground.loadCapabilities"
      @run-playground="playground.run"
    />

    <AiMentorView
      v-else-if="activeView === 'ai'"
      :ai-connections="aiConnections.connections.value"
      :error-message="aiMentor.errorMessage.value"
      :is-loading-workspace-context="isPreparingMentorContext"
      :is-requesting="aiMentor.isRequesting.value || isPreparingMentorContext"
      :response="aiMentor.response.value"
      :selected-connection-id="aiConnections.selectedConnectionId.value"
      :selected-file-path="workspaceFiles.selectedFile.value?.path ?? null"
      :workspace="backend.workspace.value"
      :workspace-context-file-count="workspaceContextFileCount"
      @ask-mentor="askMentorWithWorkspace"
      @select-connection="aiConnections.selectConnection"
    />

    <AnalyticsView
      v-else-if="activeView === 'analytics'"
      :error-message="analytics.errorMessage.value"
      :is-loading-report="analytics.isLoadingReport.value"
      :report="analytics.report.value"
      @refresh-report="analytics.loadReport"
    />

    <ModuleView
      v-else
      :empty-message="activeModule.empty"
      :icon="activeModule.icon"
      :items="activeModule.items"
      :title="activeModule.title"
    />

    <template #rail>
      <EventRail
        :events="eventStream.latestEvents.value"
        :last-error="eventStream.lastError.value"
        :state="eventStream.state.value"
      />
    </template>
  </AppShell>
</template>
