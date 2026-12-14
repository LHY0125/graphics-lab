import type { Command, Page } from "../types";

/// 输入框聚焦时，数字键和方向键不应触发渲染快捷键。
export function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  return Boolean(target.closest("input, textarea, select, [contenteditable='true']"));
}

/// 将键盘事件映射为页面或基础变换命令；返回 null 表示不处理。
export function commandForKey(key: string, page: Page): Command | null {
  if (/^[1-7]$/.test(key)) {
    return { kind: "setPage", page: (Number(key) - 1) as Page };
  }
  if (page === 1) {
    if (key === "ArrowLeft") return { kind: "nudge2d", field: "angle", delta: -0.08 };
    if (key === "ArrowRight") return { kind: "nudge2d", field: "angle", delta: 0.08 };
    if (key === "ArrowUp") return { kind: "nudge2d", field: "shiftY", delta: 4 };
    if (key === "ArrowDown") return { kind: "nudge2d", field: "shiftY", delta: -4 };
  }
  if (page === 3) {
    if (key === "ArrowLeft") return { kind: "nudge3d", field: "rotationY", delta: -0.08 };
    if (key === "ArrowRight") return { kind: "nudge3d", field: "rotationY", delta: 0.08 };
    if (key === "ArrowUp") return { kind: "nudge3d", field: "rotationX", delta: -0.08 };
    if (key === "ArrowDown") return { kind: "nudge3d", field: "rotationX", delta: 0.08 };
  }
  return null;
}
