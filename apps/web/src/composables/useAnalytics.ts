import { ref, type Ref } from 'vue';
import { fetchAnalyticsReport } from '../services/backend';
import type { AnalyticsReport } from '../types';

export function useAnalytics(backendUrl: Ref<string>) {
  const report = ref<AnalyticsReport | null>(null);
  const isLoadingReport = ref(false);
  const errorMessage = ref('');

  async function loadReport() {
    isLoadingReport.value = true;
    errorMessage.value = '';

    try {
      report.value = await fetchAnalyticsReport(backendUrl.value);
    } catch (error) {
      errorMessage.value = error instanceof Error ? error.message : 'Analytics report failed';
    } finally {
      isLoadingReport.value = false;
    }
  }

  return {
    errorMessage,
    isLoadingReport,
    loadReport,
    report
  };
}
