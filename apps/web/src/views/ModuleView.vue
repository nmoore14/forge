<script setup lang="ts">
import type { Component } from 'vue';

defineProps<{
  emptyMessage: string;
  icon: Component;
  items: string[];
  title: string;
}>();
</script>

<template>
  <div class="module-view">
    <section class="module-header">
      <component :is="icon" :size="24" aria-hidden="true" />
      <div>
        <p class="eyebrow">Module</p>
        <h2>{{ title }}</h2>
      </div>
    </section>

    <section class="module-list">
      <article v-for="item in items" :key="item">
        <strong>{{ item }}</strong>
        <p>{{ emptyMessage }}</p>
      </article>
    </section>
  </div>
</template>

