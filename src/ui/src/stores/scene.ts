import { computed, ref } from "vue";
import type { Command, Field2d, Field3d, FlagName, Page, RenderResult, Snapshot } from "../types";
import type { RenderBackend } from "../lib/backend";

/** 旧的 Channel 帧不应覆盖已经发出的新请求。 */
export function isStaleFrame(frameId: number, latestFrameId: number): boolean {
  return frameId < latestFrameId;
}

export function commandForPage(page: Page): Command {
  return { kind: "setPage", page };
}

export function commandLabel(command: Command): string {
  switch (command.kind) {
    case "setPage":
      return `切换到第 ${command.page + 1} 页`;
    case "setProjection":
      return `投影：${command.projection}`;
    case "alignProjection":
      return "已对齐投影轴";
    case "setCamera":
      return `观察相机：${command.field}`;
    case "setFlag":
      return `${command.flag} = ${command.value ? "开" : "关"}`;
    case "nudge2d":
    case "set2d":
      return `二维 ${command.field}`;
    case "nudge3d":
    case "set3d":
      return `三维 ${command.field}`;
    case "setMirror2d":
      return `二维镜像轴 ${command.axis} ${command.value ? "开" : "关"}`;
    case "setMirror3d":
      return `镜像轴 ${command.axis} ${command.value ? "开" : "关"}`;
    case "setRay":
      return "更新光追参数";
    case "loadObj": {
      const name = command.path.split(/[\\/]/).pop() || command.path;
      return `加载 OBJ：${name}`;
    }
    case "resetPage":
      return "已重置本页";
    default:
      return "已重新渲染";
  }
}

export function createSceneStore(backend: RenderBackend) {
  const snapshot = ref<Snapshot | null>(null);
  const stats = ref<Snapshot["stats"] | null>(null);
  const frame = ref<ArrayBuffer | null>(null);
  const frameNumber = ref(0);
  const status = ref("正在连接 Rust 核心…");
  const errorText = ref("");
  const busy = ref(false);
  let nextFrameId = 0;

  async function connect(): Promise<void> {
    errorText.value = "";
    try {
      snapshot.value = await backend.snapshot();
      await run({ kind: "noop" }, "已连接到 Rust 核心");
    } catch (error) {
      errorText.value = error instanceof Error ? error.message : String(error);
      status.value = "连接失败";
    }
  }

  async function run(command: Command, label = commandLabel(command)): Promise<boolean> {
    if (busy.value) return false;
    busy.value = true;
    errorText.value = "";
    const frameId = ++nextFrameId;
    try {
      const result: RenderResult = await backend.dispatchAndRender(command, frameId, (buffer) => {
        if (isStaleFrame(frameId, nextFrameId)) return;
        frame.value = buffer;
      });
      if (isStaleFrame(frameId, nextFrameId)) return false;
      snapshot.value = result.snapshot;
      stats.value = result.stats;
      frameNumber.value = result.frameId;
      status.value = label;
      return true;
    } catch (error) {
      errorText.value = error instanceof Error ? error.message : String(error);
      status.value = "渲染失败";
      return false;
    } finally {
      busy.value = false;
    }
  }

  function setPage(page: Page): Promise<boolean> {
    return run(commandForPage(page));
  }

  function setFlag(flag: FlagName, value: boolean): Promise<boolean> {
    return run({ kind: "setFlag", flag, value });
  }

  function set2d(field: Field2d, value: number): Promise<boolean> {
    return run({ kind: "set2d", field, value });
  }

  function set3d(field: Field3d, value: number): Promise<boolean> {
    return run({ kind: "set3d", field, value });
  }

  function setMirror2d(axis: 0 | 1, value: boolean): Promise<boolean> {
    return run({ kind: "setMirror2d", axis, value });
  }

  function setMirror3d(axis: 0 | 1 | 2, value: boolean): Promise<boolean> {
    return run({ kind: "setMirror3d", axis, value });
  }

  function setRay(options: { shadows?: boolean; reflections?: boolean; samples?: number }) {
    return run({ kind: "setRay", ...options });
  }

  function resetPage(): Promise<boolean> {
    return run({ kind: "resetPage" });
  }

  async function savePng(path: string): Promise<boolean> {
    if (busy.value) return false;
    busy.value = true;
    errorText.value = "";
    status.value = "正在保存视口 PNG…";
    try {
      await backend.savePng(path);
      status.value = `已保存 ${path}`;
      return true;
    } catch (error) {
      errorText.value = error instanceof Error ? error.message : String(error);
      status.value = "保存失败";
      return false;
    } finally {
      busy.value = false;
    }
  }

  const page = computed<Page>(() => snapshot.value?.page ?? 0);

  return {
    snapshot,
    stats,
    frame,
    frameNumber,
    status,
    errorText,
    busy,
    page,
    connect,
    run,
    setPage,
    setFlag,
    set2d,
    set3d,
    setMirror2d,
    setMirror3d,
    setRay,
    resetPage,
    savePng,
  };
}
