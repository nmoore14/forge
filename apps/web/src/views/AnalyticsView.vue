<script setup lang="ts">
import { BarChart3, CircleAlert, LoaderCircle, RefreshCw } from '@lucide/vue';
import type { AnalyticsReport } from '../types';

defineProps<{
  errorMessage: string;
  isLoadingReport: boolean;
  report: AnalyticsReport | null;
}>();

defineEmits<{
  refreshReport: [];
}>();
</script>

<template>
  <div class="analytics-view">
    <section class="form-panel analytics-summary">
      <div class="section-title-row">
        <div>
          <p class="eyebrow">Analytics</p>
          <h2>Learning report</h2>
        </div>
        <button class="secondary-button" type="button" @click="$emit('refreshReport')">
          <RefreshCw :size="16" aria-hidden="true" />
          Refresh
        </button>
      </div>

      <p v-if="errorMessage" class="inline-error">
        <CircleAlert :size="15" aria-hidden="true" />
        {{ errorMessage }}
      </p>

      <div v-if="isLoadingReport" class="loading-row">
        <LoaderCircle class="spin" :size="17" aria-hidden="true" />
        Loading analytics
      </div>

      <div v-if="report" class="metric-row">
        <article>
          <span>Completion</span>
          <strong>{{ report.overview.completion_rate }}%</strong>
          <small>{{ report.overview.completed_items }} / {{ report.overview.total_items }} items</small>
        </article>
        <article>
          <span>Exercise pass rate</span>
          <strong>{{ report.overview.exercise_pass_rate }}%</strong>
          <small>Passed exercises against indexed exercises</small>
        </article>
        <article>
          <span>Project completion</span>
          <strong>{{ report.overview.project_completion_rate }}%</strong>
          <small>Completed milestones across guided projects</small>
        </article>
      </div>

      <div v-if="!report && !isLoadingReport" class="empty-state">
        <BarChart3 :size="24" aria-hidden="true" />
        <p>No analytics report loaded</p>
        <span>Start the backend, then refresh the local learning report.</span>
      </div>
    </section>

    <section class="analytics-grid" v-if="report">
      <article class="form-panel">
        <p class="eyebrow">Mastery</p>
        <h2>By language</h2>
        <div class="mastery-list">
          <div v-for="score in report.mastery" :key="score.language" class="mastery-item">
            <div>
              <strong>{{ score.language }}</strong>
              <span>{{ score.completed_items }} / {{ score.total_items }} complete</span>
            </div>
            <meter min="0" max="100" :value="score.score">{{ score.score }}%</meter>
            <b>{{ score.score }}%</b>
          </div>
        </div>
      </article>

      <article class="form-panel">
        <p class="eyebrow">Recommendations</p>
        <h2>Next work</h2>
        <ol class="recommendation-list">
          <li v-for="item in report.recommendations" :key="`${item.content_type}:${item.content_id}`">
            <span>{{ item.content_type.replace('_', ' ') }}</span>
            <strong>{{ item.title }}</strong>
            <p>{{ item.reason }}</p>
          </li>
        </ol>
      </article>
    </section>
  </div>
</template>
