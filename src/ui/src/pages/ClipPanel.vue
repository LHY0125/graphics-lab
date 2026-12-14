<script setup lang="ts">
import type { Command, Snapshot } from "../types";

const props = defineProps<{ snapshot: Snapshot; disabled: boolean }>();
const emit = defineEmits<{ command: [command: Command] }>();

function choose(useLiang: boolean): void {
  emit("command", { kind: "setFlag", flag: "clipTest", value: useLiang });
}
</script>

<template>
  <div class="panel-section">
    <p class="panel-note">同一组线段、同一裁剪矩形，对比两种裁剪器。</p>
    <div class="segmented" role="group" aria-label="裁剪算法">
      <button
        type="button"
        :class="{ active: !props.snapshot.flags.clipTest }"
        :disabled="disabled"
        @click="choose(false)"
      >
        Cohen–Sutherland
      </button>
      <button
        type="button"
        :class="{ active: props.snapshot.flags.clipTest }"
        :disabled="disabled"
        @click="choose(true)"
      >
        Liang–Barsky
      </button>
    </div>
    <div class="info-card">
      <strong>测试线</strong>
      <span>两点在外、上下穿过、一端在外、与边界共线。</span>
    </div>
    <p class="panel-note">两种算法输出相同的可见线段，只改变内部判定方式。</p>
  </div>
</template>
