<script setup lang="ts">
import { CircleAlert, Radio, Unplug } from '@lucide/vue';
import type { WireEvent } from '../shared/events';
import type { EventStreamState } from '../composables/useEventStream';

defineProps<{
  events: WireEvent[];
  lastError: string;
  state: EventStreamState;
}>();
</script>

<template>
  <section class="event-rail">
    <div :class="['stream-state', state]">
      <Radio v-if="state === 'connected'" :size="16" aria-hidden="true" />
      <Unplug v-else :size="16" aria-hidden="true" />
      <span>{{ state }}</span>
    </div>

    <p v-if="lastError" class="inline-error">
      <CircleAlert :size="15" aria-hidden="true" />
      {{ lastError }}
    </p>

    <ol v-if="events.length" class="event-list">
      <li v-for="(event, index) in events" :key="`${event.type}-${index}`">
        <code>{{ event.type }}</code>
        <pre>{{ JSON.stringify(event.payload, null, 2) }}</pre>
      </li>
    </ol>

    <div v-else class="empty-trace">
      <p>No events yet</p>
      <span>Open a workspace or start the backend stream.</span>
    </div>
  </section>
</template>

