<script setup lang="ts">
import { Box, CircleAlert, LoaderCircle, Play, RefreshCw } from '@lucide/vue';
import { ref, watch } from 'vue';
import MarkdownContent from '../components/MarkdownContent.vue';
import type { ProjectDetail, ProjectSummary, ValidationResult, WorkspaceResponse } from '../types';

const props = defineProps<{
  acceptanceResult: ValidationResult | null;
  errorMessage: string;
  isLoadingProject: boolean;
  isLoadingProjects: boolean;
  isRunningAcceptance: boolean;
  projects: ProjectSummary[];
  selectedProject: ProjectDetail | null;
  workspace: WorkspaceResponse | null;
}>();

defineEmits<{
  loadProject: [id: string];
  refreshProjects: [];
  runAcceptance: [workspacePath: string, language?: string];
}>();

const workspacePath = ref(props.workspace?.root_path ?? '');
const acceptanceLanguage = ref('rust');

watch(
  () => props.workspace?.root_path,
  (path) => {
    if (path) {
      workspacePath.value = path;
    }
  }
);

watch(
  () => props.selectedProject?.language,
  (language) => {
    acceptanceLanguage.value = language === 'c' ? 'c' : 'rust';
  },
  { immediate: true }
);
</script>

<template>
  <div class="build-view">
    <section class="practice-index">
      <div class="section-title-row">
        <div>
          <p class="eyebrow">Build</p>
          <h2>Projects</h2>
        </div>
        <button class="secondary-button" type="button" @click="$emit('refreshProjects')">
          <RefreshCw :size="16" aria-hidden="true" />
          Refresh
        </button>
      </div>

      <p v-if="errorMessage" class="inline-error">
        <CircleAlert :size="15" aria-hidden="true" />
        {{ errorMessage }}
      </p>

      <div v-if="isLoadingProjects" class="loading-row">
        <LoaderCircle class="spin" :size="17" aria-hidden="true" />
        Loading projects
      </div>

      <button
        v-for="project in projects"
        :key="project.id"
        :class="['lesson-tab', { active: project.id === selectedProject?.id }]"
        type="button"
        @click="$emit('loadProject', project.id)"
      >
        <Box :size="17" aria-hidden="true" />
        <span>
          <strong>{{ project.title }}</strong>
          <small>{{ project.language }}</small>
        </span>
      </button>
    </section>

    <article class="practice-reader">
      <div v-if="selectedProject" class="lesson-content">
        <header class="lesson-header">
          <div>
            <p class="eyebrow">{{ selectedProject.language }} · {{ selectedProject.difficulty }}</p>
            <h2>{{ selectedProject.title }}</h2>
          </div>
          <div class="tag-row">
            <span v-for="tag in selectedProject.tags" :key="tag">{{ tag }}</span>
          </div>
        </header>

        <section class="lesson-section">
          <h3>Overview</h3>
          <MarkdownContent :source="selectedProject.overview" />
        </section>

        <section class="milestone-board">
          <h3>Milestones</h3>
          <ol>
            <li v-for="milestone in selectedProject.milestones" :key="milestone.id">
              <span>{{ milestone.position }}</span>
              <strong>{{ milestone.title }}</strong>
            </li>
          </ol>
        </section>

        <section class="exercise-split">
          <div class="checkpoint-panel">
            <p class="eyebrow">Acceptance tests</p>
            <ol>
              <li v-for="test in selectedProject.acceptance_tests" :key="test">{{ test }}</li>
            </ol>
          </div>
          <div class="checkpoint-panel">
            <p class="eyebrow">Stretch goals</p>
            <ol>
              <li v-for="goal in selectedProject.stretch_goals" :key="goal">{{ goal }}</li>
            </ol>
          </div>
        </section>
      </div>
      <div v-else class="empty-state">
        <p>No project selected</p>
        <span>Start the backend and refresh the project index.</span>
      </div>
    </article>

    <aside class="validation-panel">
      <p class="eyebrow">Acceptance</p>
      <h2>Run project tests</h2>

      <label for="acceptance-workspace">Workspace path</label>
      <input id="acceptance-workspace" v-model="workspacePath" type="text" />

      <label for="acceptance-language">Test command</label>
      <select id="acceptance-language" v-model="acceptanceLanguage">
        <option value="rust">cargo test</option>
        <option value="c">make test</option>
      </select>

      <button
        type="button"
        :disabled="isRunningAcceptance || !selectedProject || !workspacePath.trim()"
        @click="$emit('runAcceptance', workspacePath, acceptanceLanguage)"
      >
        <LoaderCircle v-if="isRunningAcceptance" class="spin" :size="17" aria-hidden="true" />
        <Play v-else :size="17" aria-hidden="true" />
        Run acceptance
      </button>

      <section v-if="acceptanceResult" :class="['validation-result', acceptanceResult.status]">
        <strong>{{ acceptanceResult.status }}</strong>
        <span>{{ acceptanceResult.command }}</span>
        <pre v-if="acceptanceResult.stdout"><code>{{ acceptanceResult.stdout }}</code></pre>
        <pre v-if="acceptanceResult.stderr"><code>{{ acceptanceResult.stderr }}</code></pre>
      </section>
    </aside>
  </div>
</template>
