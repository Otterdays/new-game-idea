// Simple requestAnimationFrame loop with clamped delta time to prevent tab-switch jumps.

const MAX_DT_SECONDS = 0.1;

export type FrameCallback = (dt: number) => void;

export class GameLoop {
  private rafId: number | null = null;
  private lastTimeMs = 0;
  private readonly onFrame: FrameCallback;

  constructor(onFrame: FrameCallback) {
    this.onFrame = onFrame;
  }

  start(): void {
    if (this.rafId !== null) return;
    this.lastTimeMs = performance.now();
    const tick = (nowMs: number) => {
      const rawDt = (nowMs - this.lastTimeMs) / 1000;
      this.lastTimeMs = nowMs;
      const dt = Math.min(MAX_DT_SECONDS, Math.max(0, rawDt));
      this.onFrame(dt);
      this.rafId = requestAnimationFrame(tick);
    };
    this.rafId = requestAnimationFrame(tick);
  }

  stop(): void {
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
  }
}
