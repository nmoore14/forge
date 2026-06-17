import { ref, type Ref } from 'vue';
import { fetchProject, fetchProjects, runProjectAcceptance } from '../services/backend';
import type { ProjectDetail, ProjectSummary, ValidationResult } from '../types';

export function useProjects(backendUrl: Ref<string>) {
  const projects = ref<ProjectSummary[]>([]);
  const selectedProject = ref<ProjectDetail | null>(null);
  const acceptanceResult = ref<ValidationResult | null>(null);
  const isLoadingProject = ref(false);
  const isLoadingProjects = ref(false);
  const isRunningAcceptance = ref(false);
  const errorMessage = ref('');

  async function loadProjects() {
    isLoadingProjects.value = true;
    errorMessage.value = '';

    try {
      projects.value = await fetchProjects(backendUrl.value);
      if (!selectedProject.value && projects.value.length > 0) {
        await loadProject(projects.value[0].id);
      }
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not load projects';
    } finally {
      isLoadingProjects.value = false;
    }
  }

  async function loadProject(id: string) {
    isLoadingProject.value = true;
    acceptanceResult.value = null;
    errorMessage.value = '';

    try {
      selectedProject.value = await fetchProject(backendUrl.value, id);
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Could not load project';
    } finally {
      isLoadingProject.value = false;
    }
  }

  async function runAcceptance(workspacePath: string, language?: string) {
    if (!selectedProject.value) {
      errorMessage.value = 'Select a project first';
      return;
    }

    isRunningAcceptance.value = true;
    errorMessage.value = '';

    try {
      acceptanceResult.value = await runProjectAcceptance(
        backendUrl.value,
        selectedProject.value.id,
        workspacePath,
        language
      );
    } catch (error) {
      errorMessage.value =
        error instanceof Error ? error.message : 'Could not run acceptance tests';
    } finally {
      isRunningAcceptance.value = false;
    }
  }

  return {
    acceptanceResult,
    errorMessage,
    isLoadingProject,
    isLoadingProjects,
    isRunningAcceptance,
    projects,
    selectedProject,
    loadProject,
    loadProjects,
    runAcceptance
  };
}

