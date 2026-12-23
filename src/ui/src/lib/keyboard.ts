import type { Command, Field3d, Page, Projection, Snapshot } from "../types";
import { PAGE_COUNT } from "../config/pages";

/// 输入框聚焦时，数字键和方向键不应触发渲染快捷键。
export function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  return Boolean(target.closest("input, textarea, select, [contenteditable='true']"));
}

const PROJECTIONS: Projection[] = ["onePoint", "twoPoint", "threePoint", "orthographic"];

function nextProjection(current: Projection): Projection {
  return PROJECTIONS[(PROJECTIONS.indexOf(current) + 1) % PROJECTIONS.length];
}

/// 将键盘事件映射为命令；`snapshot` 用于切换投影和开关。
export function commandForKey(
  key: string,
  page: Page,
  snapshot?: Snapshot,
  shift = false,
): Command | null {
  if (shift && /^[12]$/.test(key)) {
    return key === "1"
      ? { kind: "setRay", shadows: snapshot ? !snapshot.flags.shadows : true }
      : { kind: "setRay", reflections: snapshot ? !snapshot.flags.reflections : true };
  }
  if (shift && /^[567]$/.test(key)) {
    const axis = (Number(key) - 5) as 0 | 1 | 2;
    return {
      kind: "setMirror3d",
      axis,
      value: snapshot ? !snapshot.transform3d.mirror[axis] : true,
    };
  }
  const pageNumber = Number(key);
  if (
    key.length === 1 &&
    Number.isInteger(pageNumber) &&
    pageNumber >= 1 &&
    pageNumber <= PAGE_COUNT
  ) {
    return { kind: "setPage", page: (pageNumber - 1) as Page };
  }
  if (key === "p" || key === "P") {
    return snapshot ? { kind: "setProjection", projection: nextProjection(snapshot.projection) } : null;
  }
  if (page === 1) {
    if (key === "ArrowLeft") return { kind: "nudge2d", field: "angle", delta: -0.03 };
    if (key === "ArrowRight") return { kind: "nudge2d", field: "angle", delta: 0.03 };
    if (key === "ArrowUp") return { kind: "nudge2d", field: "pivotY", delta: -1 };
    if (key === "ArrowDown") return { kind: "nudge2d", field: "pivotY", delta: 1 };
    if (key === "a" || key === "A") return { kind: "nudge2d", field: "pivotX", delta: -1 };
    if (key === "d" || key === "D") return { kind: "nudge2d", field: "pivotX", delta: 1 };
    if (key === "i" || key === "I") return { kind: "nudge2d", field: "shiftY", delta: -1 };
    if (key === "k" || key === "K") return { kind: "nudge2d", field: "shiftY", delta: 1 };
    if (key === "j" || key === "J") return { kind: "nudge2d", field: "shiftX", delta: -1 };
    if (key === "l" || key === "L") return { kind: "nudge2d", field: "shiftX", delta: 1 };
    if (key === "q" || key === "Q") return { kind: "nudge2d", field: "scaleX", delta: -0.01 };
    if (key === "e" || key === "E") return { kind: "nudge2d", field: "scaleX", delta: 0.01 };
    if (key === "u" || key === "U") return { kind: "nudge2d", field: "scaleY", delta: -0.01 };
    if (key === "o" || key === "O") return { kind: "nudge2d", field: "scaleY", delta: 0.01 };
    if (key === "m" || key === "M") {
      return {
        kind: "setMirror2d",
        axis: 0,
        value: snapshot ? !snapshot.transform2d.mirror[0] : true,
      };
    }
    if (key === "PageUp") return { kind: "nudge2d", field: "shearXByY", delta: 0.01 };
    if (key === "PageDown") return { kind: "nudge2d", field: "shearXByY", delta: -0.01 };
  }
  if (page === 2 && (key === "t" || key === "T")) {
    return { kind: "setFlag", flag: "clipTest", value: snapshot ? !snapshot.flags.clipTest : true };
  }
  const letter = key.length === 1 ? key.toLowerCase() : key;
  if (page === 3) {
    if (key === "c" || key === "C") {
      return { kind: "setFlag", flag: "cull", value: snapshot ? !snapshot.flags.cull : true };
    }
    if (key === "z" || key === "Z") {
      return { kind: "setFlag", flag: "depth", value: snapshot ? !snapshot.flags.depth : true };
    }
    if (key === "r" || key === "R") {
      return { kind: "setFlag", flag: "reverse", value: snapshot ? !snapshot.flags.reverse : true };
    }
    const rotate: Record<string, [Field3d, number]> = {
      ArrowLeft: ["rotationY", -0.025],
      ArrowRight: ["rotationY", 0.025],
      ArrowUp: ["rotationX", -0.025],
      ArrowDown: ["rotationX", 0.025],
      j: ["rotationY", -0.025],
      l: ["rotationY", 0.025],
    };
    const pivot: Record<string, [Field3d, number]> = {
      ArrowLeft: ["pivotX", -0.01],
      ArrowRight: ["pivotX", 0.01],
      ArrowUp: ["pivotY", 0.01],
      ArrowDown: ["pivotY", -0.01],
      j: ["pivotX", -0.01],
      l: ["pivotX", 0.01],
    };
    const entry = (shift ? pivot : rotate)[letter];
    if (entry) {
      return { kind: "nudge3d", field: entry[0], delta: entry[1] };
    }
    const scale: Record<string, [Field3d, number]> = {
      q: ["scaleX", -0.01],
      e: ["scaleX", 0.01],
      u: ["scaleY", -0.01],
      o: ["scaleY", 0.01],
      "[": ["scaleZ", -0.01],
      "]": ["scaleZ", 0.01],
    };
    const scaleEntry = scale[letter];
    if (scaleEntry) return { kind: "nudge3d", field: scaleEntry[0], delta: scaleEntry[1] };
    const translate: Record<string, [Field3d, number]> = {
      i: ["translationY", 0.01],
      k: ["translationY", -0.01],
      h: ["translationX", -0.01],
      ";": ["translationX", 0.01],
      n: ["translationZ", 0.01],
      b: ["translationZ", -0.01],
    };
    const translateEntry = translate[letter];
    if (translateEntry) {
      return { kind: "nudge3d", field: translateEntry[0], delta: translateEntry[1] };
    }
    if (key === "PageUp") return { kind: "nudge3d", field: "shear", delta: 0.002 };
    if (key === "PageDown") return { kind: "nudge3d", field: "shear", delta: -0.002 };
  }
  if (page === 6 && (key === "r" || key === "R")) {
    return { kind: "noop" };
  }
  return null;
}
