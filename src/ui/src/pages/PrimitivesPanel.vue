<template>
  <div class="panel-section">
    <p class="panel-note">本页展示三种基础图元；像素由 Rust 直接写入视口。</p>
    <div class="info-card">
      <strong>Bresenham 直线</strong>
      <span>整数误差项，覆盖全部八个象限。</span>
    </div>
    <div class="info-card">
      <strong>中点圆</strong>
      <span>八分对称迭代，避免三角函数采样。</span>
    </div>
    <div class="info-card">
      <strong>边函数三角形</strong>
      <span>逐像素重心判断填充，并叠加边界对照。</span>
    </div>
  </div>
</template>
