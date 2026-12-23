<script setup lang="ts">
import { computed } from "vue";
import type { Component } from "vue";
import { OVERVIEW_PAGE, PAGE_META } from "../config/pages";
import type { Command, Snapshot } from "../types";
import PrimitivesPanel from "../pages/PrimitivesPanel.vue";
import TransformPanel from "../pages/TransformPanel.vue";
import ClipPanel from "../pages/ClipPanel.vue";
import ModelPanel from "../pages/ModelPanel.vue";
import LightingPanel from "../pages/LightingPanel.vue";
import TexturePanel from "../pages/TexturePanel.vue";
import RaytracePanel from "../pages/RaytracePanel.vue";
import OverviewPanel from "../pages/OverviewPanel.vue";

const PANELS: Record<number, Component> = {
  0: PrimitivesPanel,
  1: TransformPanel,
  2: ClipPanel,
  3: ModelPanel,
  4: LightingPanel,
  5: TexturePanel,
  6: RaytracePanel,
  [OVERVIEW_PAGE]: OverviewPanel,
};

const props = defineProps<{ snapshot: Snapshot | null; disabled: boolean }>();
const emit = defineEmits<{ command: [command: Command]; openModel: [] }>();
const meta = computed(() => PAGE_META[props.snapshot?.page ?? 0]);
const activePanel = computed(() => PANELS[props.snapshot?.page ?? 0]);
</script>

<template>
  <aside class="panel">
    <header class="panel-header">
      <p class="panel-kicker">CONTROL PANEL</p>
      <h2>{{ meta.title }}</h2>
      <p class="panel-subtitle">{{ meta.subtitle }}</p>
    </header>
    <div v-if="!snapshot" class="panel-note">等待 Rust 快照…</div>
    <component
      :is="activePanel"
      v-else
      :snapshot="snapshot"
      :disabled="disabled"
      @command="emit('command', $event)"
      @open-model="emit('openModel')"
    />
  </aside>
</template>
