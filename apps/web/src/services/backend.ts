import type {
  BackendHealth,
  AnalyticsReport,
  AiProviderConnection,
  AiMentorMode,
  AiMentorResponse,
  AiProviderKind,
  ExerciseDetail,
  ExerciseSummary,
  LessonDetail,
  LessonSummary,
  PlaygroundCapability,
  PlaygroundRunResult,
  ProjectDetail,
  ProjectSummary,
  ValidationResult,
  WorkspaceCodeContextResponse,
  WorkspaceFileResponse,
  WorkspaceFilesResponse,
  WorkspaceResponse
} from '../types';

export const DEFAULT_BACKEND_URL = 'http://127.0.0.1:4848';

export function normalizeBackendUrl(value: string): string {
  return value.trim().replace(/\/$/, '') || DEFAULT_BACKEND_URL;
}

export function eventStreamUrl(backendUrl: string): string {
  const url = new URL('/ws/events', normalizeBackendUrl(backendUrl));
  url.protocol = url.protocol === 'https:' ? 'wss:' : 'ws:';
  url.searchParams.set('replay_ready', 'true');
  return url.toString();
}

export async function fetchHealth(backendUrl: string): Promise<BackendHealth> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/health`);
  if (!response.ok) {
    throw new Error(`Health check failed with ${response.status}`);
  }
  return response.json() as Promise<BackendHealth>;
}

export async function openWorkspace(
  backendUrl: string,
  path: string
): Promise<WorkspaceResponse> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/workspaces/open`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({ path })
  });

  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Open workspace failed with ${response.status}`);
  }

  return response.json() as Promise<WorkspaceResponse>;
}

export async function fetchWorkspaceFiles(
  backendUrl: string,
  rootPath: string
): Promise<WorkspaceFilesResponse> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/workspaces/files`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({ root_path: rootPath })
  });

  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Workspace file list failed with ${response.status}`);
  }

  return response.json() as Promise<WorkspaceFilesResponse>;
}

export async function readWorkspaceFile(
  backendUrl: string,
  rootPath: string,
  path: string
): Promise<WorkspaceFileResponse> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/workspaces/files/read`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({ root_path: rootPath, path })
  });

  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Workspace file read failed with ${response.status}`);
  }

  return response.json() as Promise<WorkspaceFileResponse>;
}

export async function fetchWorkspaceCodeContext(
  backendUrl: string,
  rootPath: string,
  focusedPath: string | null = null
): Promise<WorkspaceCodeContextResponse> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/workspaces/context`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({ root_path: rootPath, focused_path: focusedPath })
  });

  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Workspace context failed with ${response.status}`);
  }

  return response.json() as Promise<WorkspaceCodeContextResponse>;
}

export async function fetchLessons(backendUrl: string): Promise<LessonSummary[]> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/lessons`);
  if (!response.ok) {
    throw new Error(`Lesson index failed with ${response.status}`);
  }
  return response.json() as Promise<LessonSummary[]>;
}

export async function fetchLesson(backendUrl: string, id: string): Promise<LessonDetail> {
  const response = await fetch(
    `${normalizeBackendUrl(backendUrl)}/api/lessons/${encodeURIComponent(id)}`
  );
  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Lesson load failed with ${response.status}`);
  }
  return response.json() as Promise<LessonDetail>;
}

export async function fetchExercises(backendUrl: string): Promise<ExerciseSummary[]> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/exercises`);
  if (!response.ok) {
    throw new Error(`Exercise index failed with ${response.status}`);
  }
  return response.json() as Promise<ExerciseSummary[]>;
}

export async function fetchExercise(backendUrl: string, id: string): Promise<ExerciseDetail> {
  const response = await fetch(
    `${normalizeBackendUrl(backendUrl)}/api/exercises/${encodeURIComponent(id)}`
  );
  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Exercise load failed with ${response.status}`);
  }
  return response.json() as Promise<ExerciseDetail>;
}

export async function validateExercise(
  backendUrl: string,
  id: string,
  workspacePath: string
): Promise<ValidationResult> {
  const response = await fetch(
    `${normalizeBackendUrl(backendUrl)}/api/exercises/${encodeURIComponent(id)}/validate`,
    {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json'
      },
      body: JSON.stringify({ workspace_path: workspacePath })
    }
  );

  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Validation failed with ${response.status}`);
  }

  return response.json() as Promise<ValidationResult>;
}

export async function fetchProjects(backendUrl: string): Promise<ProjectSummary[]> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/projects`);
  if (!response.ok) {
    throw new Error(`Project index failed with ${response.status}`);
  }
  return response.json() as Promise<ProjectSummary[]>;
}

export async function fetchProject(backendUrl: string, id: string): Promise<ProjectDetail> {
  const response = await fetch(
    `${normalizeBackendUrl(backendUrl)}/api/projects/${encodeURIComponent(id)}`
  );
  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Project load failed with ${response.status}`);
  }
  return response.json() as Promise<ProjectDetail>;
}

export async function runProjectAcceptance(
  backendUrl: string,
  id: string,
  workspacePath: string,
  language?: string
): Promise<ValidationResult> {
  const response = await fetch(
    `${normalizeBackendUrl(backendUrl)}/api/projects/${encodeURIComponent(id)}/acceptance`,
    {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json'
      },
      body: JSON.stringify({ workspace_path: workspacePath, language })
    }
  );

  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Acceptance tests failed with ${response.status}`);
  }

  return response.json() as Promise<ValidationResult>;
}

export async function fetchPlaygroundCapabilities(
  backendUrl: string
): Promise<PlaygroundCapability[]> {
  const response = await fetch(
    `${normalizeBackendUrl(backendUrl)}/api/playground/capabilities`
  );
  if (!response.ok) {
    throw new Error(`Playground capabilities failed with ${response.status}`);
  }
  return response.json() as Promise<PlaygroundCapability[]>;
}

export async function runPlayground(
  backendUrl: string,
  workspacePath: string,
  language: string,
  action: string
): Promise<PlaygroundRunResult> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/playground/run`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({ workspace_path: workspacePath, language, action })
  });

  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Playground run failed with ${response.status}`);
  }

  return response.json() as Promise<PlaygroundRunResult>;
}

export async function requestMentor(
  backendUrl: string,
  mode: AiMentorMode,
  prompt: string,
  workspaceContext: string,
  provider: AiProviderKind = 'mock',
  connection: AiProviderConnection | null = null
): Promise<AiMentorResponse> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/ai/mentor`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({
      mode,
      prompt,
      workspace_context: workspaceContext || null,
      provider,
      connection: connection
        ? {
            name: connection.name,
            provider: connection.provider,
            base_url: connection.base_url,
            model: connection.model
          }
        : null
    })
  });

  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `AI mentor request failed with ${response.status}`);
  }

  return response.json() as Promise<AiMentorResponse>;
}

export async function fetchAnalyticsReport(backendUrl: string): Promise<AnalyticsReport> {
  const response = await fetch(`${normalizeBackendUrl(backendUrl)}/api/analytics/report`);
  if (!response.ok) {
    const message = await response.text();
    throw new Error(message || `Analytics report failed with ${response.status}`);
  }
  return response.json() as Promise<AnalyticsReport>;
}
