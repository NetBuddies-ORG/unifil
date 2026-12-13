export interface Camera {
  x: number;
  y: number;
  k: number;
}

export const ZOOM_MAX = 3;

export function fitCamera(
  scene: { width: number; height: number },
  viewport: { width: number; height: number },
  maxZoom: number,
  padding: number,
): Camera {
  const k = Math.max(0.25, Math.min(maxZoom, (viewport.width - 2 * padding) / scene.width, (viewport.height - 2 * padding) / scene.height));
  return {
    k,
    x: Math.max(padding / 2, (viewport.width - scene.width * k) / 2),
    y: Math.max(padding / 2, (viewport.height - scene.height * k) * 0.45),
  };
}

export function minZoom(
  scene: { width: number; height: number },
  room: { width: number; height: number },
  padding: number,
): number {
  const fit = Math.min(
    (room.width - 2 * padding) / Math.max(1, scene.width),
    (room.height - 2 * padding) / Math.max(1, scene.height),
  );
  return Math.max(0.02, Math.min(0.5, fit * 0.8));
}

export function zoomSpeed(zoom: number, minimum: number): number {
  const span = 1 - minimum;
  if (span <= 0) return 1;
  const distance = Math.max(0, Math.min(1, (1 - zoom) / span));
  return 1 + 1.5 * distance;
}

export function zoomCameraAt(
  camera: Camera,
  factor: number,
  x: number,
  y: number,
  minimum: number,
  maximum = ZOOM_MAX,
): Camera {
  const k = Math.max(minimum, Math.min(maximum, camera.k * factor));
  return {
    k,
    x: x - (x - camera.x) * k / camera.k,
    y: y - (y - camera.y) * k / camera.k,
  };
}

export function clampCamera(
  camera: Camera,
  scene: { width: number; height: number },
  room: { width: number; height: number },
  margin = 80,
): Camera {
  const clampAxis = (position: number, content: number, viewport: number) => {
    const min = margin - content;
    const max = viewport - margin;
    return min > max ? (viewport - content) / 2 : Math.max(min, Math.min(max, position));
  };
  return {
    ...camera,
    x: clampAxis(camera.x, scene.width * camera.k, room.width),
    y: clampAxis(camera.y, scene.height * camera.k, room.height),
  };
}

export function scenePoint(
  clientX: number,
  clientY: number,
  viewport: { left: number; top: number },
  camera: Camera,
): { x: number; y: number } {
  return {
    x: (clientX - viewport.left - camera.x) / camera.k,
    y: (clientY - viewport.top - camera.y) / camera.k,
  };
}