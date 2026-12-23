<script setup lang="ts">
import { computed } from "vue";
import SliderRow from "../components/SliderRow.vue";
import ToggleRow from "../components/ToggleRow.vue";
import type { Command, Snapshot } from "../types";

type RayOptions = Omit<Extract<Command, { kind: "setRay" }>, "kind">;

const props = defineProps<{ snapshot: Snapshot; disabled: boolean }>();
const emit = defineEmits<{ command: [command: Command] }>();

const glassActive = computed(
  () => props.snapshot.rayRefraction || props.snapshot.rayMode === "pathTracing",
);
const softShadowActive = computed(() => props.snapshot.rayLightRadius > 0);

function setRay(options: RayOptions): void {
  emit("command", { kind: "setRay", ...options });
}
</script>

<template>
  <div class="panel-section">
    <div class="segmented" role="group" aria-label="光追渲染模式">
      <button
        type="button"
        :class="{ active: props.snapshot.rayMode === 'whitted' }"
        :disabled="disabled"
        @click="setRay({ mode: 'whitted' })"
      >
        Whitted
      </button>
      <button
        type="button"
        :class="{ active: props.snapshot.rayMode === 'pathTracing' }"
        :disabled="disabled"
        @click="setRay({ mode: 'pathTracing' })"
      >
        路径追踪
      </button>
    </div>
    <p class="panel-note">
      Whitted 保留原有硬阴影/镜像反射；路径追踪按采样估计间接光、软阴影与透明折射。
    </p>

    <div class="toggle-grid">
      <ToggleRow
        label="硬/软阴影"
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
      <ToggleRow
        label="透明/折射"
        :model-value="glassActive"
        :disabled="disabled || props.snapshot.rayMode === 'pathTracing'"
        @update="(value) => setRay({ refraction: value })"
      />
      <ToggleRow
        label="软阴影"
        :model-value="softShadowActive"
        :disabled="disabled"
        @update="(value) => setRay({ lightRadius: value ? 0.25 : 0 })"
      />
    </div>

    <h3>折射与透明</h3>
    <div class="control-grid">
      <SliderRow
        label="折射率 IOR"
        :model-value="props.snapshot.rayIor"
        :min="1"
        :max="2.5"
        :step="0.01"
        :disabled="disabled || !glassActive"
        @update="(value) => setRay({ ior: value })"
      />
      <SliderRow
        label="透射率"
        :model-value="props.snapshot.rayTransmission"
        :min="0"
        :max="1"
        :step="0.01"
        :disabled="disabled || !glassActive"
        @update="(value) => setRay({ transmission: value })"
      />
    </div>

    <h3>软阴影与路径追踪</h3>
    <SliderRow
      label="光源半径"
      :model-value="props.snapshot.rayLightRadius"
      :min="0"
      :max="1"
      :step="0.01"
      :disabled="disabled || !softShadowActive"
      @update="(value) => setRay({ lightRadius: value })"
    />
    <SliderRow
      label="阴影采样"
      :model-value="props.snapshot.rayShadowSamples"
      :min="1"
      :max="16"
      :step="1"
      :disabled="disabled || !softShadowActive || props.snapshot.rayMode === 'pathTracing'"
      @update="(value) => setRay({ shadowSamples: value })"
    />
    <SliderRow
      label="路径反弹"
      :model-value="props.snapshot.rayPathDepth"
      :min="1"
      :max="6"
      :step="1"
      :disabled="disabled || props.snapshot.rayMode !== 'pathTracing'"
      @update="(value) => setRay({ pathDepth: value })"
    />
    <SliderRow
      label="每像素采样"
      :model-value="props.snapshot.raySamples"
      :min="1"
      :max="4"
      :step="1"
      :disabled="disabled"
      @update="(value) => setRay({ samples: value })"
    />
    <button type="button" :disabled="disabled" @click="setRay({})">
      重新渲染
    </button>
    <div class="info-card">
      <strong>模式</strong>
      <span>{{ props.snapshot.rayMode === "pathTracing" ? "路径追踪" : "Whitted" }}</span>
      <strong>光线数</strong>
      <span>{{ props.snapshot.stats.rays.toLocaleString() }}</span>
      <strong>耗时</strong>
      <span>{{ props.snapshot.stats.milliseconds.toFixed(1) }} ms</span>
    </div>
    <p class="panel-note">
      3 球体 + 棋盘地面；阴影可采样区域光，透明球按 Fresnel/折射衰减；路径追踪每像素按 1–4 每轴采样，反弹深度 1–6。
    </p>
  </div>
</template>
