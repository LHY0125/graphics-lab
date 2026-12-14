<script setup lang="ts">
const props = withDefaults(
  defineProps<{
    label: string;
    modelValue: number;
    min: number;
    max: number;
    step: number;
    unit?: string;
    disabled?: boolean;
  }>(),
  { unit: "", disabled: false },
);
const emit = defineEmits<{ update: [value: number] }>();

function onInput(event: Event): void {
  const value = Number((event.target as HTMLInputElement).value);
  if (Number.isFinite(value)) emit("update", value);
}
</script>

<template>
  <label class="slider-row">
    <span class="slider-label">
      {{ props.label }}
      <b>{{ props.modelValue.toFixed(2) }}{{ props.unit }}</b>
    </span>
    <input
      type="range"
      :min="props.min"
      :max="props.max"
      :step="props.step"
      :value="props.modelValue"
      :disabled="props.disabled"
      @input="onInput"
    />
  </label>
</template>
