<script setup lang="ts">
import { onBeforeUnmount, onMounted } from "vue";
import { open, save } from "@tauri-apps/plugin-dialog";
import AppShell from "./components/AppShell.vue";
import ControlPanel from "./components/ControlPanel.vue";
import PageTabs from "./components/PageTabs.vue";
import StatusBar from "./components/StatusBar.vue";
import Viewport from "./components/Viewport.vue";
import { tauriBackend } from "./lib/backend";
import { commandForKey, isEditableTarget } from "./lib/keyboard";
import { createSceneStore } from "./stores/scene";
import type { Command, Page } from "./types";

const {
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
  savePng,
} = createSceneStore(tauriBackend);

function onCommand(command: Command): void {
  void run(command);
}

function onSelect(next: Page): void {
  void setPage(next);
}

function onKeydown(event: KeyboardEvent): void {
  if (isEditableTarget(event.target) || busy.value) return;
  if (event.key.toLowerCase() === "s") {
    event.preventDefault();
    void saveCurrent();
    return;
  }
  const command = commandForKey(event.key, page.value, snapshot.value ?? undefined, event.shiftKey);
  if (!command) return;
  event.preventDefault();
  void run(command);
}

async function openModel(): Promise<void> {
  if (busy.value) return;
  const path = await open({
    multiple: false,
    filters: [{ name: "OBJ 模型", extensions: ["obj"] }],
  });
  if (typeof path === "string") await run({ kind: "loadObj", path });
}

async function saveCurrent(): Promise<void> {
  if (busy.value) return;
  const path = await save({
    defaultPath: `graphics-lab-page-${page.value + 1}.png`,
    filters: [{ name: "PNG 图片", extensions: ["png"] }],
  });
  if (path) await savePng(path);
}

onMounted(() => {
  window.addEventListener("keydown", onKeydown);
  void connect();
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <AppShell>
    <header class="topbar">
      <div>
        <p class="eyebrow">COMPUTER GRAPHICS / RUST CPU</p>
        <h1>图形学绘制实验台</h1>
      </div>
      <div class="topbar-actions">
        <span class="status">{{ status }}</span>
        <button type="button" class="save-button" :disabled="busy" @click="saveCurrent">
          保存 PNG
        </button>
      </div>
    </header>

    <PageTabs :page="page" :disabled="busy" @select="onSelect" />

    <section class="workspace">
      <Viewport :frame="frame" :page="page" />
      <ControlPanel :snapshot="snapshot" :disabled="busy" @command="onCommand" @open-model="openModel" />
    </section>

    <StatusBar
      :status="status"
      :error="errorText"
      :frame-number="frameNumber"
      :stats="stats"
    />
  </AppShell>
</template>
