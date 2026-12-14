import { Channel, invoke } from "@tauri-apps/api/core";
import type { Command, RenderResult, Snapshot } from "../types";

export interface RenderBackend {
  snapshot(): Promise<Snapshot>;
  savePng(path: string): Promise<string>;
  dispatchAndRender(
    command: Command,
    frameId: number,
    onFrame: (buffer: ArrayBuffer) => void,
  ): Promise<RenderResult>;
}

export const tauriBackend: RenderBackend = {
  snapshot: () => invoke<Snapshot>("snapshot"),
  savePng: (path) => invoke<string>("save_png", { path }),
  dispatchAndRender: (command, frameId, onFrame) => {
    const channel = new Channel<ArrayBuffer>();
    channel.onmessage = onFrame;
    return invoke<RenderResult>("dispatch_and_render", {
      command,
      frameId,
      onFrame: channel,
    });
  },
};
