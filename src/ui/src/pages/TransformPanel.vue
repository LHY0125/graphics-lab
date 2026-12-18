<script setup lang="ts">
import { computed } from "vue";
import SliderRow from "../components/SliderRow.vue";
import ToggleRow from "../components/ToggleRow.vue";
import type { Command, Field2d, Snapshot } from "../types";

const props = defineProps<{ snapshot: Snapshot; disabled: boolean }>();
const emit = defineEmits<{ command: [command: Command] }>();
const angle = computed(() => (props.snapshot.transform2d.angle * 180) / Math.PI);

function set2d(field: Field2d, value: number): void {
  emit("command", { kind: "set2d", field, value });
}

function setAngle(value: number): void {
  set2d("angle", (value * Math.PI) / 180);
}

function setMirror(axis: 0 | 1, value: boolean): void {
  emit("command", { kind: "setMirror2d", axis, value });
}
</script>

<template>
  <div class="panel-section">
    <SliderRow
      label="旋转"
      unit="°"
      :model-value="angle"
      :min="-180"
      :max="180"
      :step="1"
      :disabled="disabled"
      @update="setAngle"
    />
    <div class="control-grid">
      <SliderRow
        label="中心 X"
        :model-value="snapshot.transform2d.pivot[0]"
        :min="0"
        :max="670"
        :step="1"
        :disabled="disabled"
        @update="(value) => set2d('pivotX', value)"
      />
      <SliderRow
        label="中心 Y"
        :model-value="snapshot.transform2d.pivot[1]"
        :min="0"
        :max="484"
        :step="1"
        :disabled="disabled"
        @update="(value) => set2d('pivotY', value)"
      />
      <SliderRow
        label="平移 X"
        :model-value="snapshot.transform2d.shift[0]"
        :min="-200"
        :max="200"
        :step="1"
        :disabled="disabled"
        @update="(value) => set2d('shiftX', value)"
      />
      <SliderRow
        label="平移 Y"
        :model-value="snapshot.transform2d.shift[1]"
        :min="-200"
        :max="200"
        :step="1"
        :disabled="disabled"
        @update="(value) => set2d('shiftY', value)"
      />
      <SliderRow
        label="缩放 X"
        :model-value="snapshot.transform2d.scale[0]"
        :min="0.2"
        :max="3"
        :step="0.05"
        :disabled="disabled"
        @update="(value) => set2d('scaleX', value)"
      />
      <SliderRow
        label="缩放 Y"
        :model-value="snapshot.transform2d.scale[1]"
        :min="0.2"
        :max="3"
        :step="0.05"
        :disabled="disabled"
        @update="(value) => set2d('scaleY', value)"
      />
    </div>
    <SliderRow
      label="错切 X←Y"
      :model-value="snapshot.transform2d.shear[0]"
      :min="-1"
      :max="1"
      :step="0.02"
      :disabled="disabled"
      @update="(value) => set2d('shearXByY', value)"
    />
    <SliderRow
      label="错切 Y←X"
      :model-value="snapshot.transform2d.shear[1]"
      :min="-1"
      :max="1"
      :step="0.02"
      :disabled="disabled"
      @update="(value) => set2d('shearYByX', value)"
    />
    <div class="toggle-grid">
      <ToggleRow
        label="镜像 X 轴"
        :model-value="snapshot.transform2d.mirror[0]"
        :disabled="disabled"
        @update="(value) => setMirror(0, value)"
      />
      <ToggleRow
        label="镜像 Y 轴"
        :model-value="snapshot.transform2d.mirror[1]"
        :disabled="disabled"
        @update="(value) => setMirror(1, value)"
      />
    </div>
    <button type="button" class="secondary" :disabled="disabled" @click="emit('command', { kind: 'resetPage' })">
      重置本页
    </button>
  </div>
</template>
