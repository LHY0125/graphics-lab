import fs from "node:fs";
import path from "node:path";

const outDir = path.resolve(process.env.CAPTURE_OUT ?? "docs/assets/tauri");
const endpoint = process.env.CDP_ENDPOINT ?? "http://127.0.0.1:9222";
const targets = await (await fetch(`${endpoint}/json`)).json();
const target = targets.find((entry) => entry.type === "page" && (entry.url.includes("tauri.localhost") || entry.url.includes(":1420")));
if (!target) throw new Error("未找到 Tauri WebView2 页面；请用 --remote-debugging-port=9222 启动");
const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => { socket.onopen = resolve; socket.onerror = reject; });
let nextId = 1;
const pending = new Map();
socket.onmessage = (event) => {
  const message = JSON.parse(event.data);
  if (pending.has(message.id)) {
    pending.get(message.id)(message);
    pending.delete(message.id);
  }
};
function call(method, params = {}) {
  const id = nextId++;
  socket.send(JSON.stringify({ id, method, params }));
  return new Promise((resolve) => pending.set(id, resolve));
}
async function evaluate(expression) {
  const result = await call("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
  if (result.result?.exceptionDetails) throw new Error(JSON.stringify(result.result.exceptionDetails));
  return result.result?.result?.value;
}
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
async function waitIdle(timeout = 120000) {
  const start = Date.now();
  while (Date.now() - start < timeout) {
    const busy = await evaluate(`[...document.querySelectorAll(".tabs button")].some((b) => b.disabled)`);
    if (!busy) return;
    await sleep(200);
  }
  throw new Error("等待渲染超时");
}
await call("Page.enable");
await call("Runtime.enable");
await waitIdle();
fs.mkdirSync(outDir, { recursive: true });
const names = ["primitives", "transforms", "clipping", "model", "lighting", "textures", "raytrace", "overview"];
for (let index = 0; index < names.length; index++) {
  await evaluate(`document.querySelectorAll(".tabs button")[${index}].click()`);
  await waitIdle();
  await sleep(300);
  const shot = await call("Page.captureScreenshot", { format: "png", fromSurface: true });
  const file = path.join(outDir, `${index + 1}-${names[index]}.png`);
  fs.writeFileSync(file, Buffer.from(shot.result.data, "base64"));
  console.log(`captured ${file}`);
}
socket.close();
