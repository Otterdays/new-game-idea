// [TRACE: ARCHITECTURE.md]
// Transport abstraction so WebSockets can be swapped or augmented with WebTransport later.

import {
  type ClientInput,
  type ServerMessage,
  decodeServerMessage,
  encodeClientInput,
} from "./protocol";

export type ConnectionState = "connecting" | "open" | "closed" | "error";

export interface TransportHandlers {
  onStateChange: (state: ConnectionState) => void;
  onMessage: (msg: ServerMessage) => void;
}

export interface GameTransport {
  connect(url: string): void;
  sendInput(input: ClientInput): void;
  disconnect(): void;
}

export class WebSocketTransport implements GameTransport {
  private socket: WebSocket | null = null;
  private readonly handlers: TransportHandlers;

  constructor(handlers: TransportHandlers) {
    this.handlers = handlers;
  }

  connect(url: string): void {
    this.disconnect();
    this.handlers.onStateChange("connecting");

    const ws = new WebSocket(url);
    ws.binaryType = "arraybuffer";

    ws.addEventListener("open", () => {
      this.handlers.onStateChange("open");
    });

    ws.addEventListener("message", (event: MessageEvent) => {
      if (!(event.data instanceof ArrayBuffer)) return;
      const msg = decodeServerMessage(event.data);
      if (msg) {
        this.handlers.onMessage(msg);
      }
    });

    ws.addEventListener("close", () => {
      this.handlers.onStateChange("closed");
    });

    ws.addEventListener("error", () => {
      this.handlers.onStateChange("error");
    });

    this.socket = ws;
  }

  sendInput(input: ClientInput): void {
    if (!this.socket || this.socket.readyState !== WebSocket.OPEN) return;
    this.socket.send(encodeClientInput(input));
  }

  disconnect(): void {
    if (this.socket) {
      this.socket.close();
      this.socket = null;
    }
  }
}
