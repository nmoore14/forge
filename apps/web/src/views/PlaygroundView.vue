<script setup lang="ts">
import { CircleAlert, FlaskConical, LoaderCircle, Play, RefreshCw, Terminal } from '@lucide/vue';
import { computed, ref, watch } from 'vue';
import type {
  PlaygroundCapability,
  PlaygroundRunResult,
  WorkspaceResponse
} from '../types';

const props = defineProps<{
  capabilities: PlaygroundCapability[];
  errorMessage: string;
  history: PlaygroundRunResult[];
  isLoadingCapabilities: boolean;
  isRunning: boolean;
  result: PlaygroundRunResult | null;
  workspace: WorkspaceResponse | null;
}>();

const emit = defineEmits<{
  refreshCapabilities: [];
  runPlayground: [workspacePath: string, language: string, action: string];
}>();

const workspacePath = ref(props.workspace?.root_path ?? '');
const selectedLanguage = ref('');
const selectedAction = ref('');

watch(
  () => props.workspace?.root_path,
  (path) => {
    workspacePath.value = path ?? '';
  }
);

const selectedCapability = computed(() => {
  return props.capabilities.find((entry) => entry.language === selectedLanguage.value) ?? null;
});

watch(
  () => props.capabilities,
  (capabilities) => {
    if (!capabilities.length) {
      selectedLanguage.value = '';
      selectedAction.value = '';
      return;
    }
    if (!capabilities.some((entry) => entry.language === selectedLanguage.value)) {
      selectedLanguage.value = capabilities[0].language;
    }
  },
  { immediate: true }
);

const availableActions = computed(() => {
  return selectedCapability.value?.actions ?? [];
});

watch(
  [selectedLanguage, availableActions],
  ([, actions]) => {
    if (!actions.length) {
      selectedAction.value = '';
      return;
    }
    if (!actions.some((action) => action.id === selectedAction.value)) {
      selectedAction.value = actions[0].id;
    }
  },
  { immediate: true }
);

const selectedActionLabel = computed(() => {
  return availableActions.value.find((action) => action.id === selectedAction.value)?.label ?? '';
});

const selectionSummary = computed(() => {
  const pieces = [selectedLanguage.value || 'No language selected'];
  if (selectedActionLabel.value) {
    pieces.push(selectedActionLabel.value);
  }
  return pieces.join(' · ');
});

const canRun = computed(() => {
  return (
    !props.isRunning &&
    Boolean(workspacePath.value.trim()) &&
    Boolean(selectedLanguage.value) &&
    Boolean(selectedAction.value)
  );
});

function selectLanguage(language: string) {
  selectedLanguage.value = language;
}

function selectAction(action: string) {
  selectedAction.value = action;
}

function run() {
  if (!canRun.value) {
    return;
  }
  emit('runPlayground', workspacePath.value, selectedLanguage.value, selectedAction.value);
}
</script>

<template>
  <div class="playground-view">
    <section class="playground-index">
      <div class="section-title-row">
        <div>
          <p class="eyebrow">Playground</p>
          <h2>Run compiler commands</h2>
        </div>
        <button class="secondary-button" type="button" @click="emit('refreshCapabilities')">
          <RefreshCw :size="16" aria-hidden="true" />
          Refresh
        </button>
      </div>

      <p v-if="errorMessage" class="inline-error">
        <CircleAlert :size="15" aria-hidden="true" />
        {{ errorMessage }}
      </p>

      <div v-if="isLoadingCapabilities" class="loading-row">
        <LoaderCircle class="spin" :size="17" aria-hidden="true" />
        Loading capabilities
      </div>

      <div class="playground-group">
        <p class="eyebrow playground-label">Language</p>
        <div v-if="capabilities.length" class="playground-language-grid">
          <button
            v-for="capability in capabilities"
            :key="capability.language"
            :class="['playground-language-card', { active: capability.language === selectedLanguage }]"
            type="button"
            @click="selectLanguage(capability.language)"
          >
            <FlaskConical :size="17" aria-hidden="true" />
            <span>
              <strong>{{ capability.language }}</strong>
              <small>{{ capability.actions.length }} actions available</small>
            </span>
          </button>
        </div>
        <div v-else class="empty-state">
          <p>No capabilities loaded</p>
          <span>Refresh after the backend is online to load compiler actions.</span>
        </div>
      </div>

      <div class="playground-group">
        <p class="eyebrow playground-label">Action</p>
        <div class="playground-segment">
          <button
            v-for="action in availableActions"
            :key="action.id"
            :class="['playground-chip', { active: action.id === selectedAction }]"
            type="button"
            @click="selectAction(action.id)"
          >
            {{ action.label }}
          </button>
        </div>
      </div>

      <div class="playground-group">
        <p class="eyebrow playground-label">Workspace</p>
        <label for="playground-workspace">Workspace path</label>
        <input id="playground-workspace" v-model="workspacePath" type="text" />
      </div>
    </section>

    <article class="playground-reader">
      <div class="lesson-content">
        <header class="lesson-header">
          <div>
            <p class="eyebrow">Compiler exploration</p>
            <h2>Run the selected toolchain against your workspace</h2>
          </div>
        </header>

        <section class="lesson-section">
          <p>
            The playground runs real compiler, runtime, and formatter commands against the
            workspace you point it at. Pick a language and action, then inspect the exact command,
            output, and exit status the toolchain returns.
          </p>
        </section>

        <section class="lesson-section">
          <h3>Recent runs</h3>
          <p v-if="!history.length" class="muted">No experiments yet. Run an action to start.</p>
          <article
            v-for="(entry, index) in history"
            :key="`${entry.command}-${index}`"
            class="code-card"
          >
            <strong>
              <span :class="['run-badge', entry.status]">{{ entry.status }}</span>
              {{ entry.language }} &middot; {{ entry.action }}
            </strong>
            <pre><code>{{ entry.command }}</code></pre>
          </article>
        </section>
      </div>
    </article>

    <aside class="playground-runner">
      <p class="eyebrow">Run</p>
      <h2>Execute selected command</h2>
      <div class="playground-summary">
        <span>{{ selectionSummary }}</span>
        <small>{{ availableActions.length ? `${availableActions.length} actions available` : 'No action selected' }}</small>
      </div>
      <button type="button" :disabled="!canRun" @click="run">
        <LoaderCircle v-if="isRunning" class="spin" :size="17" aria-hidden="true" />
        <Play v-else :size="17" aria-hidden="true" />
        Run {{ selectedActionLabel || 'action' }}
      </button>

      <section v-if="result" :class="['playground-result', result.status]">
        <div class="playground-result-header">
          <strong>
            <Terminal :size="15" aria-hidden="true" />
            {{ result.status }}
          </strong>
          <span v-if="result.exit_code !== null">Exit code {{ result.exit_code }}</span>
        </div>
        <span class="playground-command">{{ result.command }}</span>
        <div class="playground-result-body">
          <pre v-if="result.stdout"><code>{{ result.stdout }}</code></pre>
          <pre v-if="result.stderr"><code>{{ result.stderr }}</code></pre>
          <span v-if="!result.stdout && !result.stderr" class="muted">No output produced.</span>
        </div>
      </section>
    </aside>
  </div>
</template>
