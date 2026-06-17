<script setup lang="ts">
import type { Component } from 'vue';

defineProps<{
  icon: Component;
  label: string;
  value: string;
  tone?: 'good' | 'warn' | 'quiet';
}>();
</script>

<template>
  <article :class="['metric-tile', tone ?? 'quiet']">
    <component :is="icon" :size="18" aria-hidden="true" />
    <div>
      <p>{{ label }}</p>
      <strong>{{ value }}</strong>
    </div>
  </article>
</template>

