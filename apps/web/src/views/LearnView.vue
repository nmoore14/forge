<script setup lang="ts">
import { BookOpen, CircleAlert, LoaderCircle, RefreshCw } from '@lucide/vue';
import MarkdownContent from '../components/MarkdownContent.vue';
import type { LessonDetail, LessonSummary } from '../types';

const props = defineProps<{
  errorMessage: string;
  isLoadingLesson: boolean;
  isLoadingLessons: boolean;
  lessons: LessonSummary[];
  selectedLesson: LessonDetail | null;
}>();

defineEmits<{
  loadLesson: [id: string];
  refreshLessons: [];
}>();
</script>

<template>
  <div class="learn-view">
    <section class="learn-index">
      <div class="section-title-row">
        <div>
          <p class="eyebrow">Learn</p>
          <h2>Lessons</h2>
        </div>
        <button class="secondary-button" type="button" @click="$emit('refreshLessons')">
          <RefreshCw :size="16" aria-hidden="true" />
          Refresh
        </button>
      </div>

      <p v-if="errorMessage" class="inline-error">
        <CircleAlert :size="15" aria-hidden="true" />
        {{ errorMessage }}
      </p>

      <div v-if="isLoadingLessons" class="loading-row">
        <LoaderCircle class="spin" :size="17" aria-hidden="true" />
        Loading lessons
      </div>

      <button
        v-for="lesson in lessons"
        :key="lesson.id"
        :class="['lesson-tab', { active: lesson.id === selectedLesson?.id }]"
        type="button"
        @click="$emit('loadLesson', lesson.id)"
      >
        <BookOpen :size="17" aria-hidden="true" />
        <span>
          <strong>{{ lesson.title }}</strong>
          <small>{{ lesson.language }} · {{ lesson.difficulty }}</small>
        </span>
      </button>
    </section>

    <article class="lesson-reader">
      <div v-if="selectedLesson" class="lesson-content">
        <header class="lesson-header">
          <div>
            <p class="eyebrow">{{ selectedLesson.language }} · {{ selectedLesson.difficulty }}</p>
            <h2>{{ selectedLesson.title }}</h2>
          </div>
          <div class="tag-row">
            <span v-for="tag in selectedLesson.tags" :key="tag">{{ tag }}</span>
          </div>
        </header>

        <div v-if="isLoadingLesson" class="loading-row">
          <LoaderCircle class="spin" :size="17" aria-hidden="true" />
          Loading lesson
        </div>

        <section v-for="section in selectedLesson.sections" :key="section.heading" class="lesson-section">
          <h3>{{ section.heading }}</h3>
          <MarkdownContent :source="section.body" />
        </section>

        <section class="checkpoint-panel">
          <p class="eyebrow">Checkpoint</p>
          <h3>Questions to answer before moving on</h3>
          <ol>
            <li v-for="question in selectedLesson.quiz_questions" :key="question">
              {{ question }}
            </li>
          </ol>
        </section>
      </div>

      <div v-else class="empty-state">
        <p>No lesson selected</p>
        <span>Start the backend and refresh the lesson index.</span>
      </div>
    </article>
  </div>
</template>
