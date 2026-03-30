<script setup lang="ts">
defineProps<{
  title: string;
  value: number;
  hint: string;
}>();
</script>

<template>
  <div class="summary-card">
    <span class="summary-card__title">{{ title }}</span>
    <strong class="summary-card__value">{{ value }}</strong>
    <span class="summary-card__hint">{{ hint }}</span>
  </div>
</template>
