<template>
  <div class="panel-section">
    <p class="panel-note">同一球体、同一光源，三种着色方式并列比较。</p>
    <div class="info-card"><strong>Flat</strong><span>每个三角形使用面法线。</span></div>
    <div class="info-card"><strong>Gouraud</strong><span>顶点着色后插值颜色。</span></div>
    <div class="info-card"><strong>Phong</strong><span>逐像素插值并归一化法线。</span></div>
    <p class="panel-note">Blinn–Phong，环境光 0.16，一个方向光，高光 0.55。</p>
  </div>
</template>
