<template>
  <div class="panel-section">
    <p class="panel-note">
      同一花瓶模型、同一相机与光照，按“线框 → 光照 → 纹理 → 阴影”四阶段展示图形真实感。
    </p>
    <div class="info-card">
      <strong>Model</strong>
      <span>线框：模型读取、三维变换、观察/投影、齐次裁剪与直线光栅化。</span>
    </div>
    <div class="info-card">
      <strong>Model + Shading</strong>
      <span>实体着色：背面剔除、Z 缓冲与 Blinn–Phong 光照。</span>
    </div>
    <div class="info-card">
      <strong>Model + Shading + Textures</strong>
      <span>纹理：基色、法线、AO、粗糙度与金属度 PBR 贴图。</span>
    </div>
    <div class="info-card">
      <strong>Model + Shading + Textures + Shadow</strong>
      <span>阴影：方向光将同一花瓶投影到地面形成硬阴影。</span>
    </div>
    <p class="panel-note">第8页把图元光栅化、变换、投影、消隐、光照、纹理、阴影串联到同一场景。</p>
  </div>
</template>
