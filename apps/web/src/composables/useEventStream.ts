import { computed, onBeforeUnmount, ref, watch, type Ref } from 'vue';
import { eventStreamUrl } from '../services/backend';
import type { WireEvent } from '../shared/events';

export type EventStreamState = 'idle' | 'connecting' | 'connected' | 'disconnected';

export function useEventStream(backendUrl: Ref<string>, enabled: Ref<boolean>) {
  const events = ref<WireEvent[]>([]);
  const state = ref<EventStreamState>('idle');
  const lastError = ref('');
  let socket: WebSocket | null = null;

  const latestEvents = computed(() => events.value.slice(0, 16));

  function disconnect() {
    socket?.close();
    socket = null;
    if (state.value !== 'idle') {
      state.value = 'disconnected';
    }
  }

  function connect() {
    disconnect();

    if (!enabled.value) {
      state.value = 'idle';
      return;
    }

    state.value = 'connecting';
    lastError.value = '';
    socket = new WebSocket(eventStreamUrl(backendUrl.value));

    socket.addEventListener('open', () => {
      state.value = 'connected';
    });

    socket.addEventListener('message', (message) => {
      try {
        const parsed = JSON.parse(message.data as string) as WireEvent;
        events.value = [parsed, ...events.value].slice(0, 50);
      } catch {
        lastError.value = 'Received an unreadable event';
      }
    });

    socket.addEventListener('close', () => {
      socket = null;
      state.value = enabled.value ? 'disconnected' : 'idle';
    });

    socket.addEventListener('error', () => {
      lastError.value = 'Event stream connection failed';
      state.value = 'disconnected';
    });
  }

  watch([backendUrl, enabled], connect, { immediate: true });
  onBeforeUnmount(disconnect);

  return {
    events,
    latestEvents,
    lastError,
    state,
    connect,
    disconnect
  };
}

