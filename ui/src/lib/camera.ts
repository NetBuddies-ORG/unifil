export interface Camera {
  x: number;
  y: number;
  k: number;
}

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

export function zoomCameraAt(camera: Camera, factor: number, x: number, y: number): Camera {
  const k = Math.max(0.25, Math.min(3, camera.k * factor));
  return {
    k,
    x: x - (x - camera.x) * k / camera.k,
    y: y - (y - camera.y) * k / camera.k,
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