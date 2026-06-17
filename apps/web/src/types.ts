import type { Component } from 'vue';

export type AppView =
  | 'dashboard'
  | 'workspace'
  | 'learn'
  | 'practice'
  | 'build'
  | 'playground'
  | 'ai'
  | 'analytics'
  | 'settings';

export type NavItem = {
  id: AppView;
  label: string;
  icon: Component;
};

export type BackendHealth = {
  status: string;
};

export type WorkspaceResponse = {
  root_path: string;
  detected_languages: string[];
};

export type WorkspaceFileEntry = {
  path: string;
  name: string;
  kind: 'directory' | 'file';
  language: string;
  size_bytes: number | null;
};

export type WorkspaceFilesResponse = {
  root_path: string;
  entries: WorkspaceFileEntry[];
};

export type WorkspaceFileResponse = {
  path: string;
  language: string;
  contents: string;
  size_bytes: number;
};

export type WorkspaceContextFile = {
  path: string;
  language: string;
  size_bytes: number;
};

export type WorkspaceCodeContextResponse = {
  root_path: string;
  context: string;
  files: WorkspaceContextFile[];
  truncated: boolean;
};

export type ConnectionState = 'checking' | 'online' | 'offline';

export type LessonSummary = {
  id: string;
  title: string;
  language: string;
  difficulty: string;
  source_path: string;
};

export type LessonSection = {
  heading: string;
  body: string;
};

export type LessonDetail = LessonSummary & {
  tags: string[];
  sections: LessonSection[];
  quiz_questions: string[];
};

export type ExerciseSummary = {
  id: string;
  title: string;
  language: string;
  difficulty: string;
  source_path: string;
};

export type StarterFile = {
  path: string;
  language: string;
  contents: string;
};

export type ExerciseTest = {
  language: string;
  contents: string;
};

export type ExerciseDetail = ExerciseSummary & {
  tags: string[];
  prompt: string;
  starter_files: StarterFile[];
  tests: ExerciseTest[];
  hints: string[];
};

export type ValidationResult = {
  exercise_id: string;
  command: string;
  status: 'passed' | 'failed' | 'cancelled';
  exit_code: number | null;
  stdout: string;
  stderr: string;
};

export type ProjectSummary = {
  id: string;
  title: string;
  language: string;
  source_path: string;
};

export type ProjectMilestone = {
  id: string;
  title: string;
  position: number;
};

export type ProjectDetail = ProjectSummary & {
  difficulty: string;
  tags: string[];
  overview: string;
  milestones: ProjectMilestone[];
  acceptance_tests: string[];
  stretch_goals: string[];
};

export type AiMentorMode = 'tutor' | 'reviewer' | 'debugger' | 'architect';

export type AiProviderKind =
  | 'open_ai'
  | 'anthropic'
  | 'open_router'
  | 'ollama'
  | 'lm_studio'
  | 'mock';

export type AiMentorResponse = {
  provider: AiProviderKind;
  mode: AiMentorMode;
  summary: string;
  guidance: string[];
  recommended_lessons: string[];
  connection_name: string | null;
};

export type LocalAiProviderKind = 'ollama' | 'lm_studio';

export type AiProviderConnection = {
  id: string;
  name: string;
  provider: LocalAiProviderKind;
  base_url: string;
  model: string | null;
};

export type AnalyticsContentType = 'lesson' | 'exercise' | 'project_milestone';

export type AnalyticsOverview = {
  total_items: number;
  completed_items: number;
  completion_rate: number;
  exercise_pass_rate: number;
  project_completion_rate: number;
};

export type MasteryScore = {
  language: string;
  total_items: number;
  completed_items: number;
  score: number;
};

export type LearningRecommendation = {
  content_id: string;
  content_type: AnalyticsContentType;
  title: string;
  reason: string;
};

export type AnalyticsReport = {
  overview: AnalyticsOverview;
  mastery: MasteryScore[];
  recommendations: LearningRecommendation[];
};

export type PlaygroundLanguage = 'c' | 'rust';

export type PlaygroundAction = {
  id: string;
  label: string;
};

export type PlaygroundCapability = {
  language: string;
  actions: PlaygroundAction[];
};

export type PlaygroundRunResult = {
  language: string;
  action: string;
  command: string;
  status: 'passed' | 'failed' | 'cancelled';
  exit_code: number | null;
  stdout: string;
  stderr: string;
};
