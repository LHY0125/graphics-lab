<script setup lang="ts">
import { PAGES } from "../config/pages";
import type { Page } from "../types";

defineProps<{ page: Page; disabled: boolean }>();
const emit = defineEmits<{ select: [page: Page] }>();

function select(index: number): void {
  emit("select", index as Page);
}
</script>

<template>
  <nav class="tabs" aria-label="页面">
    <button
      v-for="(name, index) in PAGES"
      :key="name"
      type="button"
      :class="{ active: page === index }"
      :disabled="disabled"
      @click="select(index)"
    >
      <span class="tab-index">{{ index + 1 }}</span>
      {{ name }}
    </button>
  </nav>
</template>
