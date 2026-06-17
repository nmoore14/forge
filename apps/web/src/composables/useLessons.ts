import { ref, type Ref } from 'vue';
import { fetchLesson, fetchLessons } from '../services/backend';
import type { LessonDetail, LessonSummary } from '../types';

export function useLessons(backendUrl: Ref<string>) {
  const lessons = ref<LessonSummary[]>([]);
  const selectedLesson = ref<LessonDetail | null>(null);
  const isLoadingLessons = ref(false);
  const isLoadingLesson = ref(false);
  const errorMessage = ref('');

  async function loadLessons() {
    isLoadingLessons.value = true;
    errorMessage.value = '';

    try {
      lessons.value = await fetchLessons(backendUrl.value);
      if (!selectedLesson.value && lessons.value.length > 0) {
        await loadLesson(lessons.value[0].id);
      }
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not load lessons';
    } finally {
      isLoadingLessons.value = false;
    }
  }

  async function loadLesson(id: string) {
    isLoadingLesson.value = true;
    errorMessage.value = '';

    try {
      selectedLesson.value = await fetchLesson(backendUrl.value, id);
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not load lesson';
    } finally {
      isLoadingLesson.value = false;
    }
  }

  return {
    errorMessage,
    isLoadingLesson,
    isLoadingLessons,
    lessons,
    selectedLesson,
    loadLesson,
    loadLessons
  };
}

