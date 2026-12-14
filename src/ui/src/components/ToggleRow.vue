<script setup lang="ts">
defineProps<{ label: string; modelValue: boolean; disabled: boolean }>();
const emit = defineEmits<{ update: [value: boolean] }>();
</script>

<template>
  <button
    type="button"
    class="toggle-row"
    :class="{ on: modelValue }"
    :disabled="disabled"
    :aria-pressed="modelValue"
    @click="emit('update', !modelValue)"
  >
    <span>{{ label }}</span>
    <span class="switch" aria-hidden="true"><i></i></span>
  </button>
</template>
