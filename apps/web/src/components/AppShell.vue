<script setup lang="ts">
import { computed, ref } from 'vue';
import { ChevronLeft, ChevronRight, Cpu, PlugZap } from '@lucide/vue';
import type { AppView, ConnectionState, NavItem } from '../types';

defineProps<{
  activeView: AppView;
  connectionState: ConnectionState;
  navItems: NavItem[];
  statusText: string;
}>();

defineEmits<{
  'update:activeView': [value: AppView];
}>();

const isTraceOpen = ref(false);
const traceButtonTitle = computed(() => (isTraceOpen.value ? 'Hide live trace' : 'Show live trace'));
</script>

<template>
  <main class="app-shell">
    <aside class="sidebar" aria-label="Forge navigation">
      <div class="brand">
        <span class="brand-mark"><Cpu :size="19" aria-hidden="true" /></span>
        <div>
          <p class="product-name">Forge</p>
          <p class="tagline">Learn. Practice. Build.</p>
        </div>
      </div>

      <nav class="nav-list">
        <button
          v-for="item in navItems"
          :key="item.id"
          :class="['nav-item', { active: item.id === activeView }]"
          type="button"
          @click="$emit('update:activeView', item.id)"
        >
          <component :is="item.icon" :size="18" aria-hidden="true" />
          <span>{{ item.label }}</span>
        </button>
      </nav>

      <div class="sidebar-status">
        <span :class="['status-dot', connectionState]" />
        <div>
          <p>Backend</p>
          <strong>{{ statusText }}</strong>
        </div>
      </div>
    </aside>

    <section class="main-column">
      <header class="topbar">
        <div>
          <p class="eyebrow">Desktop companion</p>
          <h1>Workspace signals shaped into learning feedback.</h1>
        </div>
        <div class="topbar-actions">
          <slot name="actions" />
        </div>
      </header>

      <div class="workbench">
        <section class="view-pane">
          <slot />
        </section>
      </div>

      <button
        class="trace-pull-tab"
        type="button"
        :aria-expanded="isTraceOpen"
        aria-controls="trace-drawer"
        :title="traceButtonTitle"
        @click="isTraceOpen = !isTraceOpen"
      >
        <ChevronLeft v-if="!isTraceOpen" :size="18" aria-hidden="true" />
        <ChevronRight v-else :size="18" aria-hidden="true" />
        <PlugZap :size="17" aria-hidden="true" />
        <span>Trace</span>
      </button>

      <div v-if="isTraceOpen" class="trace-backdrop" @click="isTraceOpen = false" />
      <aside
        id="trace-drawer"
        :class="['event-drawer', { open: isTraceOpen }]"
        aria-label="Live event stream"
      >
        <div class="rail-heading">
          <PlugZap :size="17" aria-hidden="true" />
          <span>Live trace</span>
          <button class="icon-button icon-only" type="button" title="Hide live trace" @click="isTraceOpen = false">
            <ChevronRight :size="17" aria-hidden="true" />
          </button>
        </div>
        <slot name="rail" />
      </aside>
    </section>
  </main>
</template>
