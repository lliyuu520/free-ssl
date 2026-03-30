<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{
  status: string;
}>();

const type = computed(() => {
  if (props.status === "healthy" || props.status === "success") {
    return "success";
  }
  if (props.status === "error" || props.status === "failed") {
    return "danger";
  }
  if (props.status === "running") {
    return "warning";
  }
  return "info";
});
</script>

<template>
  <el-tag :type="type" effect="light" round>{{ status }}</el-tag>
</template>
