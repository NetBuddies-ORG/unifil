export interface Camera {
  x: number;
  y: number;
  k: number;
}

/** Texte agrandi sur le web : un zoom CSS de toute la page (`bridge.setZoom`) ; 1 sur desktop. Le pointeur, la molette,
 * `getBoundingClientRect` et `window.innerWidth` sont en pixels de la fenêtre ; une vue (`Camera`) et ce qu'on place en
 * CSS, en pixels de mise en page, `uiZoom` fois plus petits. */
export const uiZoom = () => Number(document.documentElement.style.zoom) || 1;

export const ZOOM_MAX = 3;
const ZOOM_MIN = 0.02;
/** En dessous, les textes du schéma ne se lisent plus : la vue automatique ne descend pas plus bas (24 décembre 2026). */
export const ZOOM_READ = 0.75;

/** Tout le schéma, aussi petit qu'il le faut. */
export function fitCamera(
  scene: { width: number; height: number },
  viewport: { width: number; height: number },
  maxZoom: number,
  padding: number,
): Camera {
  const k = Math.max(ZOOM_MIN, Math.min(maxZoom, (viewport.width - 2 * padding) / scene.width, (viewport.height - 2 * padding) / scene.height));
  return {
    k,
    x: Math.max(padding / 2, (viewport.width - scene.width * k) / 2),
    y: Math.max(padding / 2, (viewport.height - scene.height * k) * 0.45),
  };
}

/** La vue de départ : tout le schéma s'il reste lisible, sinon une taille lisible autour de `focus` (le compteur). */
export function openCamera(
  scene: { width: number; height: number },
  viewport: { width: number; height: number },
  maxZoom: number,
  padding: number,
  focus: { x: number; y: number },
): Camera {
  const whole = fitCamera(scene, viewport, maxZoom, padding);
  if (whole.k >= ZOOM_READ) return whole;
  const k = ZOOM_READ;
  // Un sens où tout tient garde le centrage habituel ; dans l'autre, le compteur se place au premier tiers, sans vide au bord.
  const axis = (content: number, room: number, at: number, centre: number) => content * k + 2 * padding <= room
    ? (room - content * k) * centre
    : Math.min(padding, Math.max(room - padding - content * k, room / 3 - at * k));
  return { k, x: axis(scene.width, viewport.width, focus.x, 0.5), y: axis(scene.height, viewport.height, focus.y, 0.45) };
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
  return Math.max(ZOOM_MIN, Math.min(0.5, fit * 0.8));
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

/** Le point du dessin sous le pointeur (pixels de la fenêtre). `ui` : la taille du texte (`uiZoom`). */
export function scenePoint(
  clientX: number,
  clientY: number,
  viewport: { left: number; top: number },
  camera: Camera,
  ui = 1,
): { x: number; y: number } {
  return {
    x: ((clientX - viewport.left) / ui - camera.x) / camera.k,
    y: ((clientY - viewport.top) / ui - camera.y) / camera.k,
  };
}