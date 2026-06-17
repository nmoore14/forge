export type Language = 'c' | 'rust' | 'unknown';

export type AiMentorMode = 'tutor' | 'reviewer' | 'debugger' | 'architect';

export type ForgeEvent =
  | {
      type: 'system.ready';
      payload: { version: string };
    }
  | {
      type: 'workspace.opened';
      payload: { path: string };
    }
  | {
      type: 'workspace.closed';
      payload: { path: string };
    }
  | {
      type: 'workspace.language_detected';
      payload: { path: string; language: Language };
    }
  | {
      type: 'watcher.file_created' | 'watcher.file_changed' | 'watcher.file_deleted';
      payload: { path: string };
    }
  | {
      type: 'runner.started';
      payload: { command: string };
    }
  | {
      type: 'runner.finished';
      payload: { status: 'passed' | 'failed' | 'cancelled'; exitCode?: number };
    }
  | {
      type: 'content.lesson_indexed' | 'content.exercise_indexed' | 'content.project_indexed';
      payload: { id: string };
    }
  | {
      type:
        | 'progress.lesson_completed'
        | 'progress.exercise_completed'
        | 'progress.project_milestone_completed';
      payload: { contentId: string; projectId?: string; milestoneId?: string };
    }
  | {
      type: 'ai.hint_requested';
      payload: { mode: AiMentorMode };
    }
  | {
      type: 'ai.explanation_ready';
      payload: { topic: string };
    };

export type WireEvent = {
  type: ForgeEvent['type'];
  payload: unknown;
};
