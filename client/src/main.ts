// [TRACE: ARCHITECTURE.md]
// Client entrypoint: initializes WebGPU engine, connects binary transport, drives Starter Zone.

import { GameLoop } from "./engine/game-loop";
import { InputController } from "./engine/input";
import { EngineRenderer } from "./engine/renderer";
import { WebSocketTransport } from "./engine/transport";
import { StarterZoneScene } from "./scenes/starter-zone";

interface RuntimeConfig {
  wsUrl: string;
}

const INPUT_SEND_INTERVAL_S = 1 / 20;

function getRequiredElement<T extends HTMLElement>(id: string): T {
  const el = document.getElementById(id);
  if (!el) throw new Error(`Missing required DOM element: #${id}`);
  return el as T;
}

async function fetchConfig(): Promise<RuntimeConfig> {
  const res = await fetch("/api/config");
  if (!res.ok) {
    throw new Error(`Failed to fetch /api/config: HTTP ${res.status}`);
  }
  return (await res.json()) as RuntimeConfig;
}

async function bootstrap(): Promise<void> {
  const canvas = getRequiredElement<HTMLCanvasElement>("game-canvas");
  const statusEl = getRequiredElement<HTMLElement>("hud-status");
  const backendEl = getRequiredElement<HTMLElement>("hud-backend");
  const playerIdEl = getRequiredElement<HTMLElement>("hud-player-id");
  const playerCountEl = getRequiredElement<HTMLElement>("hud-player-count");
  const tickEl = getRequiredElement<HTMLElement>("hud-tick");

  const renderer = new EngineRenderer(canvas);
  await renderer.init();
  backendEl.textContent = renderer.backendName;

  const scene = new StarterZoneScene(window.innerWidth / Math.max(1, window.innerHeight));
  const input = new InputController();
  input.attach();

  let inputSeq = 0;
  let sendAccumulator = 0;

  const transport = new WebSocketTransport({
    onStateChange: (state) => {
      statusEl.textContent = state;
    },
    onMessage: (msg) => {
      if (msg.type === "welcome") {
        scene.setLocalPlayerId(msg.playerId);
        playerIdEl.textContent = String(msg.playerId);
      } else if (msg.type === "snapshot") {
        scene.applySnapshot(msg.entities);
        tickEl.textContent = String(msg.serverTick);
        playerCountEl.textContent = String(scene.playerCount);
      } else if (msg.type === "playerLeft") {
        scene.removePlayer(msg.playerId);
        playerCountEl.textContent = String(scene.playerCount);
      }
    },
  });

  try {
    const config = await fetchConfig();
    transport.connect(config.wsUrl);
  } catch (err) {
    statusEl.textContent = "Config error";
    console.error(err);
  }

  const onResize = () => {
    renderer.resize();
    scene.setAspect(window.innerWidth, window.innerHeight);
  };
  window.addEventListener("resize", onResize);

  const loop = new GameLoop((dt) => {
    sendAccumulator += dt;
    if (sendAccumulator >= INPUT_SEND_INTERVAL_S) {
      sendAccumulator = 0;
      const sample = input.sample();
      transport.sendInput({
        seq: ++inputSeq,
        moveX: sample.moveX,
        moveZ: sample.moveZ,
        flags: sample.flags,
      });
    }

    scene.update(dt);
    renderer.render(scene.scene, scene.camera);
  });
  loop.start();

  window.addEventListener("beforeunload", () => {
    loop.stop();
    input.detach();
    transport.disconnect();
    window.removeEventListener("resize", onResize);
  });
}

bootstrap().catch((err) => {
  console.error("Fatal client bootstrap error:", err);
  const statusEl = document.getElementById("hud-status");
  if (statusEl) statusEl.textContent = "Init failed";
});
