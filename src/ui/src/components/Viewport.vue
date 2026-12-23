<script setup lang="ts">
import { onMounted, ref, watch } from "vue";

import { OVERVIEW_LABELS, OVERVIEW_PAGE } from "../config/pages";

const props = defineProps<{ frame: ArrayBuffer | null; page: number }>();
const canvasRef = ref<HTMLCanvasElement | null>(null);
let context: CanvasRenderingContext2D | null = null;

function draw(buffer: ArrayBuffer): void {
  const canvas = canvasRef.value;
  if (!canvas || buffer.byteLength < 16) return;
  const view = new DataView(buffer);
  const width = view.getUint16(4, true);
  const height = view.getUint16(6, true);
  if (buffer.byteLength !== 16 + width * height * 4) return;
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
    context = canvas.getContext("2d", { alpha: false });
    if (context) context.imageSmoothingEnabled = false;
  }
  if (!context) context = canvas.getContext("2d", { alpha: false });
  if (!context) return;
  context.putImageData(
    new ImageData(new Uint8ClampedArray(buffer, 16), width, height),
    0,
    0,
  );
}

watch(
  () => props.frame,
  (buffer) => {
    if (buffer) draw(buffer);
  },
  { immediate: true },
);

onMounted(() => {
  const canvas = canvasRef.value;
  if (!canvas) return;
  if (props.frame) {
    draw(props.frame);
    return;
  }
  context = canvas.getContext("2d", { alpha: false });
  if (context) context.imageSmoothingEnabled = false;
});
</script>

<template>
  <div class="stage" aria-label="Rust 渲染视口">
    <div class="viewport-wrap">
      <canvas ref="canvasRef"></canvas>
      <div v-if="props.page === OVERVIEW_PAGE" class="overview-labels" aria-hidden="true">
        <span
          v-for="(label, index) in OVERVIEW_LABELS"
          :key="label"
          :class="['overview-label', `overview-phase-${index}`]"
        >
          {{ label }}
        </span>
      </div>
    </div>
    <span class="stage-page">第 {{ props.page + 1 }} 页</span>
  </div>
</template>
