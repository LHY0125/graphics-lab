import { describe, expect, it } from "vitest";
import { commandForPage, commandLabel, createSceneStore, isStaleFrame } from "./scene";
import { commandForKey, isEditableTarget } from "../lib/keyboard";
import { PAGES, PAGE_META } from "../config/pages";

describe("scene command mapping", () => {
  it("maps page numbers to setPage commands", () => {
    expect(commandForPage(2)).toEqual({ kind: "setPage", page: 2 });
    expect(commandForPage(6)).toEqual({ kind: "setPage", page: 6 });
    expect(commandLabel({ kind: "resetPage" })).toBe("已重置本页");
    expect(commandLabel({ kind: "alignProjection" })).toBe("已对齐投影轴");
    expect(commandLabel({ kind: "setCamera", field: "yaw", value: 0.5 })).toBe("观察相机：yaw");
    expect(commandLabel({ kind: "loadObj", path: "C:/models/crate.obj" })).toBe("加载 OBJ：crate.obj");
    expect(commandLabel({ kind: "setRay", mode: "pathTracing", ior: 1.5 })).toBe("更新光追参数");
  });

  it("saves a PNG through the backend", async () => {
    const saved: string[] = [];
    const store = createSceneStore({
      snapshot: async () => {
        throw new Error("not used");
      },
      savePng: async (path) => {
        saved.push(path);
        return path;
      },
      dispatchAndRender: async () => {
        throw new Error("not used");
      },
    });
    await store.savePng("/tmp/viewport.png");
    expect(saved).toEqual(["/tmp/viewport.png"]);
    expect(store.status.value).toContain("已保存");
  });

  it("drops frames older than the latest request", () => {
    expect(isStaleFrame(1, 2)).toBe(true);
    expect(isStaleFrame(2, 2)).toBe(false);
    expect(isStaleFrame(3, 2)).toBe(false);
  });

  it("maps numeric keys to pages", () => {
    expect(commandForKey("3", 0)).toEqual({ kind: "setPage", page: 2 });
    expect(commandForKey("7", 3)).toEqual({ kind: "setPage", page: 6 });
    expect(commandForKey("8", 0)).toEqual({ kind: "setPage", page: 7 });
  });

  it("exposes the eighth realism page", () => {
    expect(PAGES).toHaveLength(8);
    expect(PAGE_META[7].title).toBe("图形真实感");
  });

  it("maps page-specific arrow keys to transforms", () => {
    expect(commandForKey("ArrowRight", 1)).toEqual({
      kind: "nudge2d",
      field: "angle",
      delta: 0.03,
    });
    expect(commandForKey("ArrowUp", 3)).toEqual({
      kind: "nudge3d",
      field: "rotationX",
      delta: -0.025,
    });
    expect(commandForKey("m", 1)).toEqual({
      kind: "setMirror2d",
      axis: 0,
      value: true,
    });
    expect(commandForKey("PageUp", 1)).toEqual({
      kind: "nudge2d",
      field: "shearXByY",
      delta: 0.01,
    });
    expect(commandForKey("Escape", 1)).toBeNull();
  });

  it("maps shifted mirror and clipping shortcuts", () => {
    expect(commandForKey("5", 3, undefined, true)).toEqual({
      kind: "setMirror3d",
      axis: 0,
      value: true,
    });
    expect(commandForKey("t", 2)).toEqual({
      kind: "setFlag",
      flag: "clipTest",
      value: true,
    });
  });

  it("ignores shortcuts while an input is focused", () => {
    const input = document.createElement("input");
    document.body.append(input);
    expect(isEditableTarget(input)).toBe(true);
    expect(isEditableTarget(document.body)).toBe(false);
    input.remove();
  });
});
