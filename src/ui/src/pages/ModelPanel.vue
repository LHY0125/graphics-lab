<script setup lang="ts">
import SliderRow from "../components/SliderRow.vue";
import ToggleRow from "../components/ToggleRow.vue";
import type { CameraField, Command, Field3d, Projection, Snapshot } from "../types";

const PROJECTION_LABELS: Record<Projection, string> = {
  onePoint: "一点",
  twoPoint: "两点",
  threePoint: "三点",
  orthographic: "正交",
};

const props = defineProps<{ snapshot: Snapshot; disabled: boolean }>();
const emit = defineEmits<{ command: [command: Command]; openModel: [] }>();
const rotationFields: Field3d[] = ["rotationX", "rotationY", "rotationZ"];

function set3d(field: Field3d, value: number): void {
  emit("command", { kind: "set3d", field, value });
}

function setRotation(axis: number, value: number): void {
  set3d(rotationFields[axis], (value * Math.PI) / 180);
}

function setProjection(projection: Projection): void {
  emit("command", { kind: "setProjection", projection });
}

function setFlag(flag: "cull" | "depth" | "reverse", value: boolean): void {
  emit("command", { kind: "setFlag", flag, value });
}

function setMirror(axis: 0 | 1 | 2, value: boolean): void {
  emit("command", { kind: "setMirror3d", axis, value });
}

function setCamera(field: CameraField, value: number): void {
  emit("command", { kind: "setCamera", field, value });
}

function setCameraAngle(field: "yaw" | "pitch", degrees: number): void {
  setCamera(field, (degrees * Math.PI) / 180);
}
</script>

<template>
  <div class="panel-section">
    <div class="segmented" role="group" aria-label="投影方式">
      <button
        v-for="projection in (Object.keys(PROJECTION_LABELS) as Projection[])"
        :key="projection"
        type="button"
        :class="{ active: props.snapshot.projection === projection }"
        :disabled="disabled"
        @click="setProjection(projection)"
      >
        {{ PROJECTION_LABELS[projection] }}
      </button>
    </div>
    <p class="panel-note">切换投影会重置相机并对齐模型轴；手动调整后可点“对齐投影轴”恢复模型旋转。</p>

    <h3>观察相机</h3>
    <div class="control-grid">
      <SliderRow
        label="偏航"
        unit="°"
        :model-value="(props.snapshot.camera.yaw * 180) / Math.PI"
        :min="-180"
        :max="180"
        :step="1"
        :disabled="disabled"
        @update="(value) => setCameraAngle('yaw', value)"
      />
      <SliderRow
        label="俯仰"
        unit="°"
        :model-value="(props.snapshot.camera.pitch * 180) / Math.PI"
        :min="-80"
        :max="80"
        :step="1"
        :disabled="disabled"
        @update="(value) => setCameraAngle('pitch', value)"
      />
      <SliderRow
        label="距离"
        :model-value="props.snapshot.camera.distance"
        :min="2.5"
        :max="20"
        :step="0.05"
        :disabled="disabled"
        @update="(value) => setCamera('distance', value)"
      />
      <SliderRow
        label="FOV（透视）"
        unit="°"
        :model-value="props.snapshot.camera.fov"
        :min="20"
        :max="100"
        :step="1"
        :disabled="disabled || props.snapshot.projection === 'orthographic'"
        @update="(value) => setCamera('fov', value)"
      />
    </div>

    <div class="toggle-grid">
      <ToggleRow
        label="背面剔除"
        :model-value="props.snapshot.flags.cull"
        :disabled="disabled"
        @update="(value) => setFlag('cull', value)"
      />
      <ToggleRow
        label="Z 缓冲"
        :model-value="props.snapshot.flags.depth"
        :disabled="disabled"
        @update="(value) => setFlag('depth', value)"
      />
      <ToggleRow
        label="反向绘制"
        :model-value="props.snapshot.flags.reverse"
        :disabled="disabled"
        @update="(value) => setFlag('reverse', value)"
      />
    </div>

    <h3>旋转（度）</h3>
    <div class="control-grid">
      <SliderRow
        v-for="(axis, index) in ['X', 'Y', 'Z']"
        :key="axis"
        :label="`旋转 ${axis}`"
        unit="°"
        :model-value="(props.snapshot.transform3d.rotation[index] * 180) / Math.PI"
        :min="-180"
        :max="180"
        :step="1"
        :disabled="disabled"
        @update="(value) => setRotation(index, value)"
      />
    </div>

    <h3>平移</h3>
    <div class="control-grid">
      <SliderRow
        v-for="(axis, index) in ['X', 'Y', 'Z']"
        :key="axis"
        :label="`平移 ${axis}`"
        :model-value="props.snapshot.transform3d.translation[index]"
        :min="-2"
        :max="2"
        :step="0.01"
        :disabled="disabled"
        @update="(value) => set3d(index === 0 ? 'translationX' : index === 1 ? 'translationY' : 'translationZ', value)"
      />
    </div>

    <h3>变换中心</h3>
    <div class="control-grid">
      <SliderRow
        v-for="(axis, index) in ['X', 'Y', 'Z']"
        :key="axis"
        :label="`中心 ${axis}`"
        :model-value="props.snapshot.transform3d.pivot[index]"
        :min="-2"
        :max="2"
        :step="0.01"
        :disabled="disabled"
        @update="(value) => set3d(index === 0 ? 'pivotX' : index === 1 ? 'pivotY' : 'pivotZ', value)"
      />
    </div>

    <h3>非均匀缩放</h3>
    <div class="control-grid">
      <SliderRow
        v-for="(axis, index) in ['X', 'Y', 'Z']"
        :key="axis"
        :label="`缩放 ${axis}`"
        :model-value="props.snapshot.transform3d.scale[index]"
        :min="0.25"
        :max="2.5"
        :step="0.05"
        :disabled="disabled"
        @update="(value) => set3d(index === 0 ? 'scaleX' : index === 1 ? 'scaleY' : 'scaleZ', value)"
      />
    </div>

    <SliderRow
      label="错切"
      :model-value="props.snapshot.transform3d.shear"
      :min="-0.8"
      :max="0.8"
      :step="0.01"
      :disabled="disabled"
      @update="(value) => set3d('shear', value)"
    />

    <div class="toggle-grid">
      <ToggleRow
        v-for="(axis, index) in ['X', 'Y', 'Z']"
        :key="axis"
        :label="`镜像 ${axis}`"
        :model-value="props.snapshot.transform3d.mirror[index]"
        :disabled="disabled"
        @update="(value) => setMirror(index as 0 | 1 | 2, value)"
      />
    </div>

    <button type="button" class="secondary" :disabled="disabled" @click="emit('openModel')">
      打开 OBJ…
    </button>
    <button type="button" class="secondary" :disabled="disabled" @click="emit('command', { kind: 'alignProjection' })">
      对齐投影轴
    </button>
    <button type="button" class="secondary" :disabled="disabled" @click="emit('command', { kind: 'resetPage' })">
      重置本页
    </button>
  </div>
</template>
