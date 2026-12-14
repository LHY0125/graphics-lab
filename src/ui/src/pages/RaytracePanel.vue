<script setup lang="ts">
import SliderRow from "../components/SliderRow.vue";
import ToggleRow from "../components/ToggleRow.vue";
import type { Command, Snapshot } from "../types";

const props = defineProps<{ snapshot: Snapshot; disabled: boolean }>();
const emit = defineEmits<{ command: [command: Command] }>();

function setRay(options: { shadows?: boolean; reflections?: boolean; samples?: number }): void {
  emit("command", { kind: "setRay", ...options });
}
</script>

<template>
  <div class="panel-section">
    <div class="toggle-grid">
      <ToggleRow
        label="硬阴影"
        :model-value="props.snapshot.flags.shadows"
        :disabled="disabled"
        @update="(value) => setRay({ shadows: value })"
      />
      <ToggleRow
        label="递归反射"
        :model-value="props.snapshot.flags.reflections"
        :disabled="disabled"
        @update="(value) => setRay({ reflections: value })"
      />
    </div>
    <SliderRow
      label="每像素采样"
      :model-value="props.snapshot.raySamples"
      :min="1"
      :max="4"
      :step="1"
      :disabled="disabled"
      @update="(value) => setRay({ samples: value })"
    />
    <button type="button" :disabled="disabled" @click="emit('command', { kind: 'noop' })">
      重新渲染
    </button>
    <div class="info-card">
      <strong>光线数</strong>
      <span>{{ props.snapshot.stats.rays.toLocaleString() }}</span>
      <strong>耗时</strong>
      <span>{{ props.snapshot.stats.milliseconds.toFixed(1) }} ms</span>
    </div>
    <p class="panel-note">3 球体 + 棋盘地面，阴影射线按光源距离截断，反射递归三次。</p>
  </div>
</template>
