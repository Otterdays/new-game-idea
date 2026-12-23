// [TRACE: ARCHITECTURE.md]
// WebGPU renderer wrapper (Three.js WebGPURenderer automatically falls back to WebGL2).

import { ACESFilmicToneMapping, type Camera, type Scene, WebGPURenderer } from "three/webgpu";

export class EngineRenderer {
  private readonly renderer: WebGPURenderer;
  private readonly canvas: HTMLCanvasElement;
  private backendLabel = "Initializing";

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.renderer = new WebGPURenderer({
      canvas,
      antialias: true,
    });
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    this.renderer.toneMapping = ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1.05;
  }

  async init(): Promise<void> {
    await this.renderer.init();
    const backend = this.renderer.backend as { isWebGPUBackend?: boolean } | undefined;
    this.backendLabel = backend?.isWebGPUBackend ? "WebGPU" : "WebGL2 fallback";
    this.resize();
  }

  get backendName(): string {
    return this.backendLabel;
  }

  resize(): void {
    const width = this.canvas.clientWidth || window.innerWidth;
    const height = this.canvas.clientHeight || window.innerHeight;
    this.renderer.setSize(width, height, false);
  }

  render(scene: Scene, camera: Camera): void {
    this.renderer.render(scene, camera);
  }
}
