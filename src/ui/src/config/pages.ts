import type { Page } from "../types";

export const PAGES = ["图元", "二维变换", "直线裁剪", "模型", "光照", "纹理", "光追", "真实感"] as const;

export const PAGE_COUNT = PAGES.length;
export const OVERVIEW_PAGE = 7;
export const OVERVIEW_LABELS = [
  "Model",
  "Model + Shading",
  "Model + Shading + Textures",
  "Model + Shading + Textures + Shadow",
] as const;

export const PAGE_META: Record<Page, { title: string; subtitle: string }> = {
  0: { title: "基本图元", subtitle: "Bresenham 直线、中点圆、边函数三角形" },
  1: { title: "二维变换", subtitle: "平移、旋转、缩放、错切、镜像与任意中心" },
  2: { title: "直线裁剪", subtitle: "Cohen–Sutherland 与 Liang–Barsky 对照" },
  3: { title: "三维模型", subtitle: "Blender OBJ、四种投影、消隐与完整三维管线" },
  4: { title: "光照", subtitle: "Flat / Gouraud / Phong 三种着色并列比较" },
  5: { title: "纹理", subtitle: "颜色棋盘、正弦凹凸与环境反射" },
  6: { title: "光线跟踪", subtitle: "Whitted 光线跟踪、硬阴影与递归反射" },
  [OVERVIEW_PAGE]: { title: "图形真实感", subtitle: "同一花瓶：线框 → 光照 → 纹理 → 阴影" },
};

export const KEY_HINTS =
  `1–${PAGE_COUNT} 切页 · P 投影 · Shift+1/2 光追 · Shift+5/6/7 镜像 · S 保存 · 输入框聚焦时快捷键暂停`;
