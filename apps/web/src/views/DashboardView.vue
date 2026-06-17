<script setup lang="ts">
import { BarChart3, Bot, Cable, FolderOpen, Radio, Route, Settings } from '@lucide/vue';
import MetricTile from '../components/MetricTile.vue';
import type { ConnectionState, WorkspaceResponse } from '../types';
import type { EventStreamState } from '../composables/useEventStream';

defineProps<{
  connectionState: ConnectionState;
  eventCount: number;
  eventStreamState: EventStreamState;
  statusText: string;
  workspace: WorkspaceResponse | null;
}>();

defineEmits<{
  openWorkspace: [];
  openSettings: [];
}>();
</script>

<template>
  <div class="dashboard-view">
    <section class="summary-grid">
      <MetricTile
        :icon="Cable"
        label="Backend"
        :tone="connectionState === 'online' ? 'good' : 'warn'"
        :value="statusText"
      />
      <MetricTile
        :icon="FolderOpen"
        label="Workspace"
        :value="workspace?.root_path ?? 'No workspace opened'"
      />
      <MetricTile :icon="Radio" label="Event stream" :value="eventStreamState" />
      <MetricTile :icon="Route" label="Events received" :value="String(eventCount)" />
    </section>

    <section class="dashboard-band">
      <div>
        <p class="eyebrow">Next action</p>
        <h2>Open a real project folder, then watch Forge react from the side.</h2>
        <p>
          The Phase 9 workbench connects content, projects, runner feedback, and
          mentor events while keeping the editor out of the app.
        </p>
      </div>
      <div class="action-stack">
        <button type="button" @click="$emit('openWorkspace')">
          <FolderOpen :size="17" aria-hidden="true" />
          Open workspace
        </button>
        <button class="secondary-button" type="button" @click="$emit('openSettings')">
          <Settings :size="17" aria-hidden="true" />
          Backend settings
        </button>
      </div>
    </section>

    <section class="module-grid">
      <article>
        <strong>Learn</strong>
        <p>Lessons render from local Markdown with quiz checkpoints.</p>
      </article>
      <article>
        <strong>Practice</strong>
        <p>Exercises validate against the learner's existing workspace.</p>
      </article>
      <article>
        <strong>Build</strong>
        <p>The CLI task tracker project is available for guided milestone work.</p>
      </article>
      <article>
        <strong>AI Mentor</strong>
        <p>
          <Bot :size="15" aria-hidden="true" />
          Mock mentor guidance is available for tutor, review, debug, and architecture modes.
        </p>
      </article>
      <article>
        <strong>Analytics</strong>
        <p>
          <BarChart3 :size="15" aria-hidden="true" />
          Local progress powers mastery scores, reporting, and recommendations.
        </p>
      </article>
    </section>
  </div>
</template>
