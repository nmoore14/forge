<script setup lang="ts">
import VueMarkdown from 'vue-markdown-render';

defineProps<{
  source: string;
}>();

const markdownOptions = {
  breaks: true,
  html: false,
  linkify: true
};
</script>

<template>
  <VueMarkdown class="markdown-content" :source="source" :options="markdownOptions" />
</template>
