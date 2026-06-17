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
    if (path) {
      workspacePath.value = path;
    }
  }
);

watch(
  () => props.capabilities,
  (capabilities) => {
    if (!capabilities.length) {
      return;
    }
    if (!capabilities.some((entry) => entry.language === selectedLanguage.value)) {
      selectedLanguage.value = capabilities[0].language;
    }
  },
  { immediate: true }
);

const availableActions = computed(() => {
  return (
    props.capabilities.find((entry) => entry.language === selectedLanguage.value)?.actions ?? []
  );
});

watch(
  availableActions,
  (actions) => {
    if (!actions.length) {
      return;
    }
    if (!actions.some((action) => action.id === selectedAction.value)) {
      selectedAction.value = actions[0].id;
    }
  },
  { immediate: true }
);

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
  <div class="practice-view playground-view">
    <section class="practice-index">
      <div class="section-title-row">
        <div>
          <p class="eyebrow">Playground</p>
          <h2>Experiment</h2>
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

      <p class="eyebrow playground-label">Language</p>
      <button
        v-for="capability in capabilities"
        :key="capability.language"
        :class="['lesson-tab', { active: capability.language === selectedLanguage }]"
        type="button"
        @click="selectLanguage(capability.language)"
      >
        <FlaskConical :size="17" aria-hidden="true" />
        <span>
          <strong>{{ capability.language }}</strong>
          <small>{{ capability.actions.length }} actions</small>
        </span>
      </button>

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
    </section>

    <article class="practice-reader">
      <div class="lesson-content">
        <header class="lesson-header">
          <div>
            <p class="eyebrow">Compiler exploration</p>
            <h2>Scratch experiments in your own workspace</h2>
          </div>
        </header>

        <section class="lesson-section">
          <p>
            The Playground runs real compiler, runtime, and formatter commands against a workspace
            you control. Point it at a scratch project, pick a language and an action, and inspect
            exactly what the toolchain reports. Forge never edits your files &mdash; it only runs the
            command and shows you the output.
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

    <aside class="validation-panel">
      <p class="eyebrow">Run</p>
      <h2>Execute in your workspace</h2>
      <label for="playground-workspace">Workspace path</label>
      <input id="playground-workspace" v-model="workspacePath" type="text" />
      <button type="button" :disabled="!canRun" @click="run">
        <LoaderCircle v-if="isRunning" class="spin" :size="17" aria-hidden="true" />
        <Play v-else :size="17" aria-hidden="true" />
        Run {{ selectedAction || 'action' }}
      </button>

      <section v-if="result" :class="['validation-result', result.status]">
        <strong>
          <Terminal :size="15" aria-hidden="true" />
          {{ result.status }}
        </strong>
        <span>{{ result.command }}</span>
        <pre v-if="result.stdout"><code>{{ result.stdout }}</code></pre>
        <pre v-if="result.stderr"><code>{{ result.stderr }}</code></pre>
        <span v-if="!result.stdout && !result.stderr" class="muted">No output produced.</span>
      </section>
    </aside>
  </div>
</template>
