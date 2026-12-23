// Tracks keyboard movement state without coupling to Three.js or networking.

import { FLAG_SPRINT } from "./protocol";

export interface InputSample {
  moveX: number;
  moveZ: number;
  flags: number;
}

export class InputController {
  private readonly pressed = new Set<string>();
  private readonly onKeyDownBound = (e: KeyboardEvent) => this.handleKeyDown(e);
  private readonly onKeyUpBound = (e: KeyboardEvent) => this.handleKeyUp(e);
  private readonly onBlurBound = () => this.pressed.clear();

  attach(): void {
    window.addEventListener("keydown", this.onKeyDownBound);
    window.addEventListener("keyup", this.onKeyUpBound);
    window.addEventListener("blur", this.onBlurBound);
  }

  detach(): void {
    window.removeEventListener("keydown", this.onKeyDownBound);
    window.removeEventListener("keyup", this.onKeyUpBound);
    window.removeEventListener("blur", this.onBlurBound);
    this.pressed.clear();
  }

  sample(): InputSample {
    const left = this.pressed.has("KeyA") || this.pressed.has("ArrowLeft");
    const right = this.pressed.has("KeyD") || this.pressed.has("ArrowRight");
    const forward = this.pressed.has("KeyW") || this.pressed.has("ArrowUp");
    const back = this.pressed.has("KeyS") || this.pressed.has("ArrowDown");
    const sprint = this.pressed.has("ShiftLeft") || this.pressed.has("ShiftRight");

    return {
      moveX: (right ? 1 : 0) - (left ? 1 : 0),
      moveZ: (back ? 1 : 0) - (forward ? 1 : 0),
      flags: sprint ? FLAG_SPRINT : 0,
    };
  }

  private handleKeyDown(event: KeyboardEvent): void {
    if (
      event.code === "ArrowUp" ||
      event.code === "ArrowDown" ||
      event.code === "ArrowLeft" ||
      event.code === "ArrowRight"
    ) {
      event.preventDefault();
    }
    this.pressed.add(event.code);
  }

  private handleKeyUp(event: KeyboardEvent): void {
    this.pressed.delete(event.code);
  }
}
