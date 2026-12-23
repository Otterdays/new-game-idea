// [TRACE: ARCHITECTURE.md]
// Bun HTTP gateway: serves the browser client, static .glb assets, and runtime config API.

import { join, normalize } from "node:path";

const PROJECT_ROOT = join(import.meta.dir, "..", "..");
const CLIENT_DIR = join(PROJECT_ROOT, "client");
const DIST_DIR = join(CLIENT_DIR, "dist");
const ASSETS_DIR = join(CLIENT_DIR, "public", "assets");

const HOST = Bun.env.GATEWAY_HOST ?? "127.0.0.1";
const PORT = Number(Bun.env.GATEWAY_PORT ?? "3000");
const PUBLIC_WS_URL = Bun.env.PUBLIC_WS_URL ?? "ws://127.0.0.1:9001";

const MIME_TYPES: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".map": "application/json; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".glb": "model/gltf-binary",
  ".gltf": "model/gltf+json",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
};

function getContentType(path: string): string {
  const dot = path.lastIndexOf(".");
  if (dot === -1) return "application/octet-stream";
  return MIME_TYPES[path.slice(dot).toLowerCase()] ?? "application/octet-stream";
}

function safeJoin(baseDir: string, relativePath: string): string | null {
  const clean = normalize(relativePath).replace(/^(\.\.(\/|\\|$))+/, "");
  const full = join(baseDir, clean);
  return full.startsWith(baseDir) ? full : null;
}

async function serveFile(fullPath: string): Promise<Response | null> {
  const file = Bun.file(fullPath);
  if (!(await file.exists())) return null;
  return new Response(file, {
    headers: { "Content-Type": getContentType(fullPath) },
  });
}

async function handleRequest(req: Request): Promise<Response> {
  const url = new URL(req.url);
  const { pathname } = url;

  if (pathname === "/api/health") {
    return Response.json({ status: "ok", service: "gateway" });
  }

  if (pathname === "/api/config") {
    return Response.json({ wsUrl: PUBLIC_WS_URL });
  }

  if (pathname.startsWith("/assets/")) {
    const target = safeJoin(ASSETS_DIR, pathname.slice("/assets/".length));
    const res = target ? await serveFile(target) : null;
    if (res) return res;
    return new Response("Asset not found", { status: 404 });
  }

  if (pathname.startsWith("/dist/")) {
    const target = safeJoin(DIST_DIR, pathname.slice("/dist/".length));
    const res = target ? await serveFile(target) : null;
    if (res) return res;
    return new Response("Bundle file not found", { status: 404 });
  }

  if (pathname === "/styles.css") {
    const res = await serveFile(join(CLIENT_DIR, "styles.css"));
    if (res) return res;
  }

  if (pathname === "/" || pathname === "/index.html") {
    const res = await serveFile(join(CLIENT_DIR, "index.html"));
    if (res) return res;
  }

  return new Response("Not found", { status: 404 });
}

if (!Number.isFinite(PORT) || PORT <= 0) {
  throw new Error(`Invalid GATEWAY_PORT: ${Bun.env.GATEWAY_PORT}`);
}

const server = Bun.serve({
  hostname: HOST,
  port: PORT,
  fetch: handleRequest,
});

console.log(`Gateway listening on http://${server.hostname}:${server.port}`);
console.log(`Advertising game server WS: ${PUBLIC_WS_URL}`);
