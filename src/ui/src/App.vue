<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { Channel, invoke } from "@tauri-apps/api/core";

const HEADER_BYTES = 16;
const PAGES = ["图元", "二维变换", "直线裁剪", "模型", "光照", "纹理", "光追"];
const PROJECTIONS = ["onePoint", "twoPoint", "threePoint", "orthographic"] as const;

type Projection = (typeof PROJECTIONS)[number];
type Page = 0 | 1 | 2 | 3 | 4 | 5 | 6;
type FlagName = "cull" | "depth" | "reverse" | "clipTest" | "shadows" | "reflections";

type Flags = {
  cull: boolean;
  depth: boolean;
  reverse: boolean;
  clipTest: boolean;
  shadows: boolean;
  reflections: boolean;
};

type Snapshot = {
  page: Page;
  projection: Projection;
  flags: Flags;
  transform2d: {
    angle: number;
    pivot: [number, number];
    shift: [number, number];
    scale: [number, number];
    shear: number;
    mirror: boolean;
  };
  transform3d: {
    rotation: [number, number, number];
    translation: [number, number, number];
    pivot: [number, number, number];
    scale: [number, number, number];
    mirror: [boolean, boolean, boolean];
    shear: number;
  };
  stats: { rays: number; milliseconds: number };
};

type Command =
  | { kind: "noop" }
  | { kind: "setPage"; page: Page }
  | { kind: "setProjection"; projection: Projection }
  | { kind: "setFlag"; flag: FlagName; value: boolean }
  | { kind: "nudge2d"; field: "angle" | "shiftX" | "shiftY" | "scaleX" | "scaleY" | "shear"; delta: number }
  | { kind: "nudge3d"; field: "rotationX" | "rotationY" | "rotationZ" | "scaleX" | "scaleY" | "scaleZ"; delta: number }
  | { kind: "setRay"; shadows?: boolean; reflections?: boolean }
  | { kind: "resetView" };

type RenderResult = {
  frameId: number;
  width: number;
  height: number;
  page: Page;
  stats: Snapshot["stats"];
  snapshot: Snapshot;
};

const canvasRef = ref<HTMLCanvasElement | null>(null);
const snapshot = ref<Snapshot | null>(null);
const stats = ref<Snapshot["stats"] | null>(null);
const status = ref("正在连接 Rust 核心…");
const errorText = ref("");
const busy = ref(false);
const frameNumber = ref(0);
let context: CanvasRenderingContext2D | null = null;
let nextFrameId = 0;

const page = computed(() => snapshot.value?.page ?? 0);
const pageTitle = computed(() => PAGES[page.value] ?? "未知页");

function drawFrame(buffer: ArrayBuffer): void {
  if (buffer.byteLength < HEADER_BYTES) {
    throw new Error(`帧太短: ${buffer.byteLength} 字节`);
  }
  const view = new DataView(buffer);
  const magic = String.fromCharCode(
    view.getUint8(0),
    view.getUint8(1),
    view.getUint8(2),
    view.getUint8(3),
  );
  if (magic !== "GLF2") {
    throw new Error(`帧 magic 错误: ${magic}`);
  }
  const width = view.getUint16(4, true);
  const height = view.getUint16(6, true);
  if (buffer.byteLength !== HEADER_BYTES + width * height * 4) {
    throw new Error(`帧长度错误: ${buffer.byteLength}`);
  }
  const canvas = canvasRef.value;
  if (!canvas || !context) {
    throw new Error("Canvas 尚未初始化");
  }
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
    context.imageSmoothingEnabled = false;
  }
  const rgba = new Uint8ClampedArray(buffer, HEADER_BYTES);
  context.putImageData(new ImageData(rgba, width, height), 0, 0);
  frameNumber.value = view.getUint32(12, true);
}

async function applyCommand(command: Command, label: string): Promise<void> {
  if (busy.value) return;
  busy.value = true;
  errorText.value = "";
  const frameId = ++nextFrameId;
  let received = false;
  const channel = new Channel<ArrayBuffer>();
  let resolveFrame: (() => void) | undefined;
  const frameArrived = new Promise<void>((resolve) => {
    resolveFrame = resolve;
  });
  channel.onmessage = (buffer) => {
    try {
      drawFrame(buffer);
      received = true;
      resolveFrame?.();
    } catch (error) {
      errorText.value = error instanceof Error ? error.message : String(error);
    }
  };

  try {
    const result = await invoke<RenderResult>("dispatch_and_render", {
      command,
      frameId,
      onFrame: channel,
    });
    await Promise.race([
      frameArrived,
      new Promise((resolve) => window.setTimeout(resolve, 1500)),
    ]);
    if (frameId < nextFrameId) return;
    snapshot.value = result.snapshot;
    stats.value = result.stats;
    if (!received) {
      throw new Error("命令返回成功，但没有收到渲染帧");
    }
    status.value = label;
  } catch (error) {
    errorText.value = error instanceof Error ? error.message : String(error);
    status.value = "渲染失败";
  } finally {
    busy.value = false;
  }
}

 function selectPage(next: Page): void {
   if (next === page.value) return;
   void applyCommand({ kind: "setPage", page: next }, `已切换到 ${PAGES[next]}`);
 }

 function selectPageAt(index: number): void {
   selectPage(index as Page);
 }

function setFlag(flag: FlagName, value: boolean): void {
  void applyCommand({ kind: "setFlag", flag, value }, `${flag} = ${value ? "开" : "关"}`);
}

function nudge2d(
  field: "angle" | "shiftX" | "shiftY" | "scaleX" | "scaleY" | "shear",
  delta: number,
): void {
  void applyCommand({ kind: "nudge2d", field, delta }, `${field} ${delta > 0 ? "+" : ""}${delta}`);
}

function nudge3d(
  field: "rotationX" | "rotationY" | "rotationZ" | "scaleX" | "scaleY" | "scaleZ",
  delta: number,
): void {
  void applyCommand({ kind: "nudge3d", field, delta }, `${field} ${delta > 0 ? "+" : ""}${delta}`);
}

function cycleProjection(): void {
  if (!snapshot.value) return;
  const index = PROJECTIONS.indexOf(snapshot.value.projection);
  const projection = PROJECTIONS[(index + 1) % PROJECTIONS.length];
  void applyCommand({ kind: "setProjection", projection }, `投影：${projection}`);
}

function resetView(): void {
  void applyCommand({ kind: "resetView" }, "已重置视图");
}

function onKeydown(event: KeyboardEvent): void {
  const target = event.target as HTMLElement | null;
  if (target?.closest("input, textarea, select, [contenteditable='true']")) return;
  if (/^[1-7]$/.test(event.key)) {
    selectPage((Number(event.key) - 1) as Page);
    event.preventDefault();
    return;
  }
  if (!snapshot.value || busy.value) return;
  if (snapshot.value.page === 1) {
    if (event.key === "ArrowLeft") nudge2d("angle", -0.08);
    if (event.key === "ArrowRight") nudge2d("angle", 0.08);
    if (event.key === "ArrowUp") nudge2d("shiftY", 4);
    if (event.key === "ArrowDown") nudge2d("shiftY", -4);
  }
  if (snapshot.value.page === 3) {
    if (event.key === "ArrowLeft") nudge3d("rotationY", -0.08);
    if (event.key === "ArrowRight") nudge3d("rotationY", 0.08);
    if (event.key === "ArrowUp") nudge3d("rotationX", -0.08);
    if (event.key === "ArrowDown") nudge3d("rotationX", 0.08);
  }
}

onMounted(async () => {
  const canvas = canvasRef.value;
  if (!canvas) {
    errorText.value = "找不到 canvas";
    return;
  }
  context = canvas.getContext("2d", { alpha: false });
  if (!context) {
    errorText.value = "无法创建 2D 上下文";
    return;
  }
  context.imageSmoothingEnabled = false;
  window.addEventListener("keydown", onKeydown);
  try {
    snapshot.value = await invoke<Snapshot>("snapshot");
    await applyCommand({ kind: "noop" }, "已连接到 Rust 核心");
  } catch (error) {
    errorText.value = error instanceof Error ? error.message : String(error);
    status.value = "连接失败";
  }
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <main class="shell">
    <header class="topbar">
      <div>
        <p class="eyebrow">Phase 3 / Rust CoreSession</p>
        <h1>图形学绘制实验台</h1>
      </div>
      <span class="status">{{ status }}</span>
    </header>

    <nav class="tabs" aria-label="页面">
      <button
        v-for="(name, index) in PAGES"
        :key="name"
        type="button"
        :class="{ active: page === index }"
        :disabled="busy"
         @click="selectPageAt(index)"
      >
        {{ index + 1 }} {{ name }}
      </button>
    </nav>

    <section class="workspace">
      <div class="stage" aria-label="Rust 渲染视口">
        <canvas ref="canvasRef" width="1005" height="726"></canvas>
      </div>

      <aside class="panel">
        <h2>{{ pageTitle }}</h2>
        <p v-if="!snapshot" class="note">等待快照…</p>
        <template v-else>
          <p class="note">帧 {{ frameNumber }} · {{ stats?.milliseconds.toFixed(1) ?? "0.0" }} ms</p>
          <p class="note">光追光线 {{ stats?.rays ?? 0 }}</p>

          <template v-if="page === 1">
            <div class="control-row">
              <button type="button" :disabled="busy" @click="nudge2d('angle', -0.08)">左旋</button>
              <button type="button" :disabled="busy" @click="nudge2d('angle', 0.08)">右旋</button>
            </div>
            <div class="control-row">
              <button type="button" :disabled="busy" @click="nudge2d('shiftX', -8)">左移</button>
              <button type="button" :disabled="busy" @click="nudge2d('shiftX', 8)">右移</button>
            </div>
            <div class="control-row">
              <button type="button" :disabled="busy" @click="nudge2d('scaleX', 0.1)">放大</button>
              <button type="button" :disabled="busy" @click="nudge2d('scaleX', -0.1)">缩小</button>
            </div>
          </template>

          <template v-if="page === 2">
            <button type="button" :disabled="busy" @click="setFlag('clipTest', !snapshot.flags.clipTest)">
              裁剪算法：{{ snapshot.flags.clipTest ? "Liang-Barsky" : "Cohen-Sutherland" }}
            </button>
          </template>

          <template v-if="page === 3">
            <button type="button" :disabled="busy" @click="cycleProjection">
              投影：{{ snapshot.projection }}
            </button>
            <div class="control-row">
              <button type="button" :disabled="busy" @click="setFlag('cull', !snapshot.flags.cull)">
                剔除 {{ snapshot.flags.cull ? "开" : "关" }}
              </button>
              <button type="button" :disabled="busy" @click="setFlag('depth', !snapshot.flags.depth)">
                深度 {{ snapshot.flags.depth ? "开" : "关" }}
              </button>
            </div>
            <div class="control-row">
              <button type="button" :disabled="busy" @click="nudge3d('rotationY', -0.08)">左转</button>
              <button type="button" :disabled="busy" @click="nudge3d('rotationY', 0.08)">右转</button>
            </div>
            <div class="control-row">
              <button type="button" :disabled="busy" @click="nudge3d('scaleX', 0.1)">放大</button>
              <button type="button" :disabled="busy" @click="nudge3d('scaleX', -0.1)">缩小</button>
            </div>
          </template>

          <template v-if="page === 6">
            <button type="button" :disabled="busy" @click="setFlag('shadows', !snapshot.flags.shadows)">
              阴影 {{ snapshot.flags.shadows ? "开" : "关" }}
            </button>
            <button type="button" :disabled="busy" @click="setFlag('reflections', !snapshot.flags.reflections)">
              反射 {{ snapshot.flags.reflections ? "开" : "关" }}
            </button>
            <button type="button" :disabled="busy" @click="applyCommand({ kind: 'noop' }, '已重新渲染')">
              重新渲染
            </button>
          </template>

          <button type="button" class="secondary" :disabled="busy" @click="resetView">重置视图</button>
        </template>
      </aside>
    </section>

    <p v-if="errorText" class="note error">{{ errorText }}</p>
    <p v-else class="note">Rust 生成 RGBA；Vue 只调用 putImageData。数字键 1–7 切页。</p>
  </main>
</template>
