import { ref, type Ref } from 'vue';
import { fetchExercise, fetchExercises, validateExercise } from '../services/backend';
import type { ExerciseDetail, ExerciseSummary, ValidationResult } from '../types';

export function useExercises(backendUrl: Ref<string>) {
  const exercises = ref<ExerciseSummary[]>([]);
  const selectedExercise = ref<ExerciseDetail | null>(null);
  const validationResult = ref<ValidationResult | null>(null);
  const isLoadingExercise = ref(false);
  const isLoadingExercises = ref(false);
  const isValidating = ref(false);
  const errorMessage = ref('');

  async function loadExercises() {
    isLoadingExercises.value = true;
    errorMessage.value = '';

    try {
      exercises.value = await fetchExercises(backendUrl.value);
      if (!selectedExercise.value && exercises.value.length > 0) {
        await loadExercise(exercises.value[0].id);
      }
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not load exercises';
    } finally {
      isLoadingExercises.value = false;
    }
  }

  async function loadExercise(id: string) {
    isLoadingExercise.value = true;
    validationResult.value = null;
    errorMessage.value = '';

    try {
      selectedExercise.value = await fetchExercise(backendUrl.value, id);
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not load exercise';
    } finally {
      isLoadingExercise.value = false;
    }
  }

  async function runValidation(workspacePath: string) {
    if (!selectedExercise.value) {
      errorMessage.value = 'Select an exercise first';
      return;
    }

    isValidating.value = true;
    errorMessage.value = '';

    try {
      validationResult.value = await validateExercise(
        backendUrl.value,
        selectedExercise.value.id,
        workspacePath
      );
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not validate exercise';
    } finally {
      isValidating.value = false;
    }
  }

  return {
    errorMessage,
    exercises,
    isLoadingExercise,
    isLoadingExercises,
    isValidating,
    selectedExercise,
    validationResult,
    loadExercise,
    loadExercises,
    runValidation
  };
}

