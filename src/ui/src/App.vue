<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Channel, invoke } from "@tauri-apps/api/core";

const WIDTH = 1005;
const HEIGHT = 726;
const HEADER_BYTES = 16;
const BENCH_FRAMES = 60;

type SpikeResult = {
  frameId: number;
  width: number;
  height: number;
  bytes: number;
  renderMs: number;
};

type Benchmark = {
  frames: number;
  received: number;
  elapsedMs: number;
  fps: number;
  drawMs: number;
};

type StreamResult = {
  frames: number;
  bytesPerFrame: number;
  totalBytes: number;
  renderMs: number;
};

const canvasRef = ref<HTMLCanvasElement | null>(null);
const status = ref("等待 Rust 帧");
const errorText = ref("");
const metrics = ref<SpikeResult | null>(null);
const benchmark = ref<Benchmark | null>(null);
const stream = ref<StreamResult | null>(null);
const busy = ref(false);

let context: CanvasRenderingContext2D | null = null;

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
  const expected = HEADER_BYTES + width * height * 4;
  if (buffer.byteLength !== expected) {
    throw new Error(`帧长度错误: ${buffer.byteLength} != ${expected}`);
  }
  if (!context) {
    throw new Error("Canvas 尚未初始化");
  }
  const rgba = new Uint8ClampedArray(buffer, HEADER_BYTES);
  context.putImageData(new ImageData(rgba, width, height), 0, 0);
}

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => window.setTimeout(resolve, ms));
}

async function sendOne(): Promise<void> {
  if (busy.value) return;
  busy.value = true;
  errorText.value = "";
  status.value = "请求 Rust 测试帧…";
  let received = false;
  let resolveFrame: (() => void) | undefined;
  const frameArrived = new Promise<void>((resolve) => {
    resolveFrame = resolve;
  });

  const channel = new Channel<ArrayBuffer>();
  channel.onmessage = (buffer) => {
    drawFrame(buffer);
    received = true;
    resolveFrame?.();
  };

  try {
    const result = await invoke<SpikeResult>("send_test_frame", {
      frameId: 1,
      onFrame: channel,
    });
    await Promise.race([frameArrived, delay(1500)]);
    metrics.value = result;
    if (!received) {
      throw new Error("命令返回成功，但没有收到 Channel 帧");
    }
    status.value = "原始字节帧已显示";
  } catch (error) {
    errorText.value = error instanceof Error ? error.message : String(error);
    status.value = "Phase 0 验证失败";
  } finally {
    busy.value = false;
  }
}

async function runStreamBenchmark(): Promise<void> {
  if (busy.value) return;
  busy.value = true;
  errorText.value = "";
  stream.value = null;
  status.value = `流式接收 ${BENCH_FRAMES} 帧…`;
  let received = 0;
  let drawMs = 0;
  let resolveAll: (() => void) | undefined;
  const allArrived = new Promise<void>((resolve) => {
    resolveAll = resolve;
  });

  const channel = new Channel<ArrayBuffer>();
  channel.onmessage = (buffer) => {
    const drawStarted = performance.now();
    drawFrame(buffer);
    drawMs += performance.now() - drawStarted;
    received += 1;
    if (received === BENCH_FRAMES) {
      resolveAll?.();
    }
  };

  const started = performance.now();
  try {
    const result = await invoke<StreamResult>("stream_test_frames", {
      frames: BENCH_FRAMES,
      onFrame: channel,
    });
    const invokeMs = performance.now() - started;
    await Promise.race([allArrived, delay(5000)]);
    const elapsedMs = performance.now() - started;
    stream.value = result;
    benchmark.value = {
      frames: BENCH_FRAMES,
      received,
      elapsedMs,
      fps: received > 0 ? (received * 1000) / elapsedMs : 0,
      drawMs,
    };
    status.value =
      received === BENCH_FRAMES
        ? `流式完成 · invoke ${invokeMs.toFixed(0)} ms`
        : `只收到 ${received}/${BENCH_FRAMES} 帧`;
  } catch (error) {
    errorText.value = error instanceof Error ? error.message : String(error);
    status.value = "流式基准失败";
  } finally {
    busy.value = false;
  }
}

async function runBenchmark(): Promise<void> {
  if (busy.value) return;
  busy.value = true;
  errorText.value = "";
  benchmark.value = null;
  status.value = `接收 ${BENCH_FRAMES} 帧…`;
  let received = 0;
  let drawMs = 0;
  const started = performance.now();

  try {
    for (let index = 0; index < BENCH_FRAMES; index += 1) {
      let resolveFrame: (() => void) | undefined;
      const frameArrived = new Promise<void>((resolve) => {
        resolveFrame = resolve;
      });
      const channel = new Channel<ArrayBuffer>();
      channel.onmessage = (buffer) => {
        const drawStarted = performance.now();
        drawFrame(buffer);
        drawMs += performance.now() - drawStarted;
        received += 1;
        resolveFrame?.();
      };

      const result = await invoke<SpikeResult>("send_test_frame", {
        frameId: index + 1,
        onFrame: channel,
      });
      if (index === 0) {
        metrics.value = result;
      }
      await Promise.race([frameArrived, delay(1500)]);
    }

    const elapsedMs = performance.now() - started;
    benchmark.value = {
      frames: BENCH_FRAMES,
      received,
      elapsedMs,
      fps: received > 0 ? (received * 1000) / elapsedMs : 0,
      drawMs,
    };
    status.value =
      received === BENCH_FRAMES
        ? "60 帧基准完成"
        : `只收到 ${received}/${BENCH_FRAMES} 帧`;
  } catch (error) {
    errorText.value = error instanceof Error ? error.message : String(error);
    status.value = "基准运行失败";
  } finally {
    busy.value = false;
  }
}

onMounted(() => {
  const canvas = canvasRef.value;
  if (!canvas) {
    errorText.value = "找不到 canvas";
    return;
  }
  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  context = canvas.getContext("2d", { alpha: false });
  if (!context) {
    errorText.value = "无法创建 2D 上下文";
    return;
  }
  context.imageSmoothingEnabled = false;
  void sendOne();
});
</script>

<template>
  <main class="shell">
    <header class="topbar">
      <div>
        <p class="eyebrow">Phase 0 / Tauri + Vue spike</p>
        <h1>图形学绘制实验台</h1>
      </div>
      <span class="status">{{ status }}</span>
    </header>

    <section class="actions" aria-label="Phase 0 操作">
      <button type="button" :disabled="busy" @click="sendOne">发送单帧</button>
      <button type="button" :disabled="busy" @click="runBenchmark">
        单帧往返 × 60
      </button>
      <button type="button" :disabled="busy" @click="runStreamBenchmark">
        流式 60 帧
      </button>
      <span class="note">Rust 生成 RGBA；Vue 只调用 putImageData。</span>
    </section>

    <section class="stage" aria-label="Rust 帧预览">
      <canvas ref="canvasRef" :width="WIDTH" :height="HEIGHT"></canvas>
    </section>

    <dl class="metrics">
      <div class="metric">
        <dt>帧号</dt>
        <dd>{{ metrics?.frameId ?? "—" }}</dd>
      </div>
      <div class="metric">
        <dt>分辨率</dt>
        <dd>{{ metrics ? `${metrics.width} × ${metrics.height}` : "—" }}</dd>
      </div>
      <div class="metric">
        <dt>字节数</dt>
        <dd>{{ metrics ? metrics.bytes.toLocaleString() : "—" }}</dd>
      </div>
      <div class="metric">
        <dt>Rust 构造耗时</dt>
        <dd>{{ metrics ? `${metrics.renderMs.toFixed(1)} ms` : "—" }}</dd>
      </div>
      <div class="metric">
        <dt>接收 / FPS</dt>
        <dd>
          {{
            benchmark
              ? `${benchmark.received}/${benchmark.frames} · ${benchmark.fps.toFixed(1)}`
              : "—"
          }}
        </dd>
      </div>
      <div class="metric">
        <dt>流式 Rust 构造</dt>
        <dd>{{ stream ? `${stream.renderMs.toFixed(0)} ms` : "—" }}</dd>
      </div>
    </dl>

    <p v-if="errorText" class="note" style="color: #ff8b8b">{{ errorText }}</p>
    <p v-else class="note">
      固定 16 字节头 + RGBA8；Windows 窗口捕获结果记录在
      docs/tauri-spike.md。
    </p>
  </main>
</template>
