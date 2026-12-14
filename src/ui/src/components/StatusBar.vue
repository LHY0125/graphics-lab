<script setup lang="ts">
import { KEY_HINTS } from "../config/pages";
import type { Stats } from "../types";

defineProps<{
  status: string;
  error: string;
  frameNumber: number;
  stats: Stats | null;
}>();
</script>

<template>
  <footer class="statusbar">
    <span class="status">{{ status }}</span>
    <span class="status-meta">帧 {{ frameNumber }} · {{ stats?.milliseconds.toFixed(1) ?? "0.0" }} ms</span>
    <span v-if="error" class="error">{{ error }}</span>
    <span v-else class="hint">{{ KEY_HINTS }}</span>
  </footer>
</template>
