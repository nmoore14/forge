<script setup lang="ts">
import { CircleAlert, LoaderCircle, Play, RefreshCw, Wrench } from '@lucide/vue';
import { ref, watch } from 'vue';
import MarkdownContent from '../components/MarkdownContent.vue';
import type { ExerciseDetail, ExerciseSummary, ValidationResult, WorkspaceResponse } from '../types';

const props = defineProps<{
  errorMessage: string;
  exercises: ExerciseSummary[];
  isLoadingExercise: boolean;
  isLoadingExercises: boolean;
  isValidating: boolean;
  selectedExercise: ExerciseDetail | null;
  validationResult: ValidationResult | null;
  workspace: WorkspaceResponse | null;
}>();

defineEmits<{
  loadExercise: [id: string];
  refreshExercises: [];
  runValidation: [workspacePath: string];
}>();

const workspacePath = ref(props.workspace?.root_path ?? '');

watch(
  () => props.workspace?.root_path,
  (path) => {
    if (path) {
      workspacePath.value = path;
    }
  }
);

</script>

<template>
  <div class="practice-view">
    <section class="practice-index">
      <div class="section-title-row">
        <div>
          <p class="eyebrow">Practice</p>
          <h2>Exercises</h2>
        </div>
        <button class="secondary-button" type="button" @click="$emit('refreshExercises')">
          <RefreshCw :size="16" aria-hidden="true" />
          Refresh
        </button>
      </div>

      <p v-if="errorMessage" class="inline-error">
        <CircleAlert :size="15" aria-hidden="true" />
        {{ errorMessage }}
      </p>

      <div v-if="isLoadingExercises" class="loading-row">
        <LoaderCircle class="spin" :size="17" aria-hidden="true" />
        Loading exercises
      </div>

      <button
        v-for="exercise in exercises"
        :key="exercise.id"
        :class="['lesson-tab', { active: exercise.id === selectedExercise?.id }]"
        type="button"
        @click="$emit('loadExercise', exercise.id)"
      >
        <Wrench :size="17" aria-hidden="true" />
        <span>
          <strong>{{ exercise.title }}</strong>
          <small>{{ exercise.language }} · {{ exercise.difficulty }}</small>
        </span>
      </button>
    </section>

    <article class="practice-reader">
      <div v-if="selectedExercise" class="lesson-content">
        <header class="lesson-header">
          <div>
            <p class="eyebrow">{{ selectedExercise.language }} · {{ selectedExercise.difficulty }}</p>
            <h2>{{ selectedExercise.title }}</h2>
          </div>
          <div class="tag-row">
            <span v-for="tag in selectedExercise.tags" :key="tag">{{ tag }}</span>
          </div>
        </header>

        <section class="lesson-section">
          <h3>Prompt</h3>
          <MarkdownContent :source="selectedExercise.prompt" />
        </section>

        <section class="exercise-split">
          <div>
            <h3>Starter files</h3>
            <article v-for="file in selectedExercise.starter_files" :key="file.path" class="code-card">
              <strong>{{ file.path }}</strong>
              <pre><code>{{ file.contents }}</code></pre>
            </article>
          </div>
          <div>
            <h3>Tests</h3>
            <article v-for="test in selectedExercise.tests" :key="test.contents" class="code-card">
              <strong>{{ test.language }}</strong>
              <pre><code>{{ test.contents }}</code></pre>
            </article>
          </div>
        </section>

        <section class="checkpoint-panel">
          <p class="eyebrow">Hints</p>
          <ol>
            <li v-for="hint in selectedExercise.hints" :key="hint">{{ hint }}</li>
          </ol>
        </section>
      </div>
      <div v-else class="empty-state">
        <p>No exercise selected</p>
        <span>Start the backend and refresh the exercise index.</span>
      </div>
    </article>

    <aside class="validation-panel">
      <p class="eyebrow">Validate</p>
      <h2>Run tests in your workspace</h2>
      <label for="validation-workspace">Workspace path</label>
      <input id="validation-workspace" v-model="workspacePath" type="text" />
      <button
        type="button"
        :disabled="isValidating || !selectedExercise || !workspacePath.trim()"
        @click="$emit('runValidation', workspacePath)"
      >
        <LoaderCircle v-if="isValidating" class="spin" :size="17" aria-hidden="true" />
        <Play v-else :size="17" aria-hidden="true" />
        Run tests
      </button>

      <section v-if="validationResult" :class="['validation-result', validationResult.status]">
        <strong>{{ validationResult.status }}</strong>
        <span>{{ validationResult.command }}</span>
        <pre v-if="validationResult.stdout"><code>{{ validationResult.stdout }}</code></pre>
        <pre v-if="validationResult.stderr"><code>{{ validationResult.stderr }}</code></pre>
      </section>
    </aside>
  </div>
</template>
