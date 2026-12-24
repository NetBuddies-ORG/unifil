// Les images 3D de la fin du dossier (docs/adr/0054-images-3d-dans-le-dossier.md) : la vue 3D de chaque niveau, montée hors de
// l'écran le temps de la photographier. Le cœur dit ce qu'il faut montrer (`album_plans`) et range les images (`set_album`).
import { flushSync, mount, unmount } from 'svelte';
import type { AlbumShot, PlanScene, View } from './types';

let able: boolean | undefined;
/** Cet appareil sait dessiner la vue 3D (WebGL 2). Demandé une fois. */
export function canDraw(): boolean {
  if (able === undefined) {
    const gl = document.createElement('canvas').getContext('webgl2');
    able = !!gl;
    gl?.getExtension('WEBGL_lose_context')?.loseContext();
  }
  return able;
}

// La dernière fois qu'on a touché à l'écran, au clavier ou à la souris.
let touched = 0;
const touch = () => (touched = performance.now());
const TOUCHES = ['pointerdown', 'pointermove', 'wheel', 'keydown'] as const;
/** Laisse passer une image de l'écran ; avant un morceau lourd, attend aussi un court répit, une seconde au plus. */
async function breathe(heavy: boolean) {
  // Un onglet caché ne dessine plus : la minuterie prend le relais.
  await new Promise<void>((done) => { const late = setTimeout(done, 60); requestAnimationFrame(() => { clearTimeout(late); setTimeout(done); }); });
  for (let i = 0; heavy && i < 10 && performance.now() - touched < 150; i++) await new Promise((done) => setTimeout(done, 100));
}

/** Toutes les images, ou `null` si `stopped` a demandé d'arrêter. `hurry` : un PDF les attend, on ne ménage plus l'écran. Lève une erreur si la vue 3D ne se dessine pas. */
export async function shoot(plans: PlanScene[], doc: View['document'], onprogress: (done: number, total: number) => void, stopped: () => boolean, hurry: () => boolean): Promise<AlbumShot[] | null> {
  const House = (await import('./House3d.svelte')).default;
  const total = plans.reduce((n, p) => n + 1 + p.rooms.length, 0), shots: AlbumShot[] = [];
  let before = 0;
  onprogress(0, total);
  const pause = (heavy = false) => (hurry() ? new Promise<void>((done) => setTimeout(done)) : breathe(heavy));
  for (const e of TOUCHES) addEventListener(e, touch, { passive: true, capture: true });
  try {
    for (const plan of plans) {
      await pause(true);
      if (stopped()) return null;
      // Hors de l'écran, du clavier et des lecteurs d'écran.
      const host = document.createElement('div');
      host.inert = true;
      host.style.cssText = 'position:fixed;left:-10000px;top:0;width:320px;height:200px;overflow:hidden;visibility:hidden';
      document.body.append(host);
      const nothing = () => {};
      const view = mount(House, { target: host, props: { plan, items: plan.items, highlight: null, links: [], selected: null, doc, trial: null, onlight: nothing, onact: async () => {}, onrun: nothing, onselect: nothing, onclose: nothing } });
      try {
        flushSync();
        const whole = await view.album((shot) => {
          shots.push({ floor: plan.floor, ...shot });
          const i = plan.rooms.findIndex((r) => r.id === shot.room);
          onprogress(before + i + 2, total);
        }, stopped, pause);
        if (stopped()) return null;
        if (!whole) throw new Error('3d');
      } finally {
        await unmount(view);
        host.remove();
      }
      before += 1 + plan.rooms.length;
    }
  } finally {
    for (const e of TOUCHES) removeEventListener(e, touch, { capture: true });
  }
  return shots;
}
