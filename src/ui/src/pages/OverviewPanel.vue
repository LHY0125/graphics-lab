<script setup lang="ts">
import { OVERVIEW_LABELS } from "../config/pages";

const stageDescriptions = [
  "线框：模型读取、三维变换、观察/投影、齐次裁剪与直线光栅化。",
  "实体着色：背面剔除、Z 缓冲与 Blinn–Phong 光照。",
  "纹理：基色、法线、AO、粗糙度与金属度 PBR 贴图。",
  "阴影：方向光将同一花瓶投影到地面形成硬阴影。",
] as const;
</script>

<template>
  <div class="panel-section">
    <p class="panel-note">
      同一花瓶模型、同一相机与光照，按“线框 → 光照 → 纹理 → 阴影”四阶段展示图形真实感。
    </p>
    <div v-for="(label, index) in OVERVIEW_LABELS" :key="label" class="info-card">
      <strong>{{ label }}</strong>
      <span>{{ stageDescriptions[index] }}</span>
    </div>
    <p class="panel-note">第8页把图元光栅化、变换、投影、消隐、光照、纹理、阴影串联到同一场景。</p>
  </div>
</template>
