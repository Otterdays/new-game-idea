// [TRACE: ARCHITECTURE.md]
// Starter Zone 3D scene: hub plaza landmarks, lighting, and interpolated player avatars.

import {
  BoxGeometry,
  CapsuleGeometry,
  Color,
  DirectionalLight,
  FogExp2,
  GridHelper,
  Group,
  HemisphereLight,
  Mesh,
  MeshStandardMaterial,
  OctahedronGeometry,
  PerspectiveCamera,
  PlaneGeometry,
  Scene,
  Vector3,
} from "three/webgpu";
import type { EntityState } from "../engine/protocol";

interface EntityVisual {
  group: Group;
  targetPos: Vector3;
  targetYaw: number;
  isLocal: boolean;
}

const WORLD_SIZE = 80;
const INTERP_SPEED = 14;
const CAMERA_OFFSET = new Vector3(0, 7.5, 11.5);
const CAMERA_LOOK_HEIGHT = 1.1;

function createPlayerMesh(isLocal: boolean): Group {
  const group = new Group();
  const bodyColor = isLocal ? 0x38bdf8 : 0xfb923c;
  const bodyMat = new MeshStandardMaterial({ color: bodyColor, roughness: 0.4, metalness: 0.15 });
  const body = new Mesh(new CapsuleGeometry(0.45, 0.9, 6, 12), bodyMat);
  body.position.y = 0.9;
  group.add(body);

  // Visor indicates +Z forward in local space; yaw = atan2(dx, dz) aligns with server.
  const visorMat = new MeshStandardMaterial({ color: 0x0f172a, roughness: 0.2, metalness: 0.6 });
  const visor = new Mesh(new BoxGeometry(0.55, 0.2, 0.25), visorMat);
  visor.position.set(0, 1.32, 0.36);
  group.add(visor);

  return group;
}

export class StarterZoneScene {
  readonly scene: Scene;
  readonly camera: PerspectiveCamera;

  private readonly entities = new Map<number, EntityVisual>();
  private readonly beacon: Mesh;
  private localPlayerId: number | null = null;
  private readonly desiredCamPos = new Vector3();
  private readonly lookTarget = new Vector3();

  constructor(aspect: number) {
    this.scene = new Scene();
    this.scene.background = new Color(0x162238);
    this.scene.fog = new FogExp2(0x162238, 0.015);

    this.camera = new PerspectiveCamera(60, aspect, 0.1, 200);
    this.camera.position.copy(CAMERA_OFFSET);
    this.camera.lookAt(0, CAMERA_LOOK_HEIGHT, 0);

    this.setupLighting();
    this.setupGround();
    this.beacon = this.setupLandmarks();
  }

  setLocalPlayerId(id: number): void {
    this.localPlayerId = id;
    const existing = this.entities.get(id);
    if (existing && !existing.isLocal) {
      this.scene.remove(existing.group);
      const next = createPlayerMesh(true);
      next.position.copy(existing.group.position);
      next.rotation.y = existing.group.rotation.y;
      this.scene.add(next);
      existing.group = next;
      existing.isLocal = true;
    }
  }

  applySnapshot(states: EntityState[]): void {
    const aliveIds = new Set<number>();

    for (const s of states) {
      aliveIds.add(s.id);
      let visual = this.entities.get(s.id);
      if (!visual) {
        const isLocal = this.localPlayerId !== null && s.id === this.localPlayerId;
        const group = createPlayerMesh(isLocal);
        group.position.set(s.x, s.y, s.z);
        group.rotation.y = s.yaw;
        this.scene.add(group);
        visual = {
          group,
          targetPos: new Vector3(s.x, s.y, s.z),
          targetYaw: s.yaw,
          isLocal,
        };
        this.entities.set(s.id, visual);
      } else {
        visual.targetPos.set(s.x, s.y, s.z);
        visual.targetYaw = s.yaw;
      }
    }

    for (const [id] of this.entities) {
      if (!aliveIds.has(id)) {
        this.removePlayer(id);
      }
    }
  }

  removePlayer(id: number): void {
    const visual = this.entities.get(id);
    if (!visual) return;
    this.scene.remove(visual.group);
    this.entities.delete(id);
  }

  update(dt: number): void {
    const alpha = 1 - Math.exp(-INTERP_SPEED * dt);

    for (const visual of this.entities.values()) {
      visual.group.position.lerp(visual.targetPos, alpha);
      visual.group.rotation.y = lerpAngle(visual.group.rotation.y, visual.targetYaw, alpha);
    }

    this.beacon.rotation.y += dt * 0.7;
    this.beacon.position.y = 3.2 + Math.sin(performance.now() * 0.002) * 0.25;

    const local = this.localPlayerId !== null ? this.entities.get(this.localPlayerId) : undefined;
    if (local) {
      this.desiredCamPos.copy(local.group.position).add(CAMERA_OFFSET);
      this.camera.position.lerp(this.desiredCamPos, Math.min(1, dt * 8));
      this.lookTarget.set(
        local.group.position.x,
        local.group.position.y + CAMERA_LOOK_HEIGHT,
        local.group.position.z,
      );
      this.camera.lookAt(this.lookTarget);
    }
  }

  setAspect(width: number, height: number): void {
    if (height <= 0) return;
    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();
  }

  get playerCount(): number {
    return this.entities.size;
  }

  private setupLighting(): void {
    const hemi = new HemisphereLight(0xb9d8ff, 0x263246, 0.9);
    this.scene.add(hemi);

    const sun = new DirectionalLight(0xfff4df, 1.8);
    sun.position.set(18, 28, 16);
    this.scene.add(sun);
  }

  private setupGround(): void {
    const groundMat = new MeshStandardMaterial({ color: 0x233146, roughness: 0.9, metalness: 0.05 });
    const ground = new Mesh(new PlaneGeometry(WORLD_SIZE, WORLD_SIZE), groundMat);
    ground.rotation.x = -Math.PI / 2;
    this.scene.add(ground);

    const grid = new GridHelper(WORLD_SIZE, 40, 0x4b6a94, 0x2f435e);
    grid.position.y = 0.02;
    this.scene.add(grid);
  }

  private setupLandmarks(): Mesh {
    const stoneMat = new MeshStandardMaterial({ color: 0x52647d, roughness: 0.8 });
    const pillarGeo = new BoxGeometry(1.4, 4.2, 1.4);
    const pillarOffsets: Array<[number, number]> = [
      [-10, -10],
      [10, -10],
      [-10, 10],
      [10, 10],
    ];
    for (const [x, z] of pillarOffsets) {
      const pillar = new Mesh(pillarGeo, stoneMat);
      pillar.position.set(x, 2.1, z);
      this.scene.add(pillar);
    }

    const pedestal = new Mesh(new BoxGeometry(2.2, 1.1, 2.2), stoneMat);
    pedestal.position.set(0, 0.55, 0);
    this.scene.add(pedestal);

    const beaconMat = new MeshStandardMaterial({
      color: 0x67e8f9,
      emissive: 0x0891b2,
      emissiveIntensity: 0.65,
      roughness: 0.25,
      metalness: 0.4,
    });
    const beacon = new Mesh(new OctahedronGeometry(0.65), beaconMat);
    beacon.position.set(0, 3.2, 0);
    this.scene.add(beacon);
    return beacon;
  }
}

function lerpAngle(current: number, target: number, alpha: number): number {
  let diff = ((target - current + Math.PI) % (Math.PI * 2)) - Math.PI;
  if (diff < -Math.PI) diff += Math.PI * 2;
  return current + diff * alpha;
}
