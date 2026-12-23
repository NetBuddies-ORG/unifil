<script lang="ts">
  // Vue 3D d'un niveau (docs/adr/0053-vue-3d.md), prototype : une autre façon de regarder le plan, jamais une donnée de
  // plus. Chargée à la demande par `Plan.svelte`, avec Three.js. Rien ne tourne en boucle : une image n'est dessinée
  // que lorsque la caméra, le plan ou la sélection change.
  import { untrack } from 'svelte';
  import {
    AmbientLight, BufferGeometry, CanvasTexture, Color, DirectionalLight, DoubleSide, Float32BufferAttribute, Group, Mesh, MeshLambertMaterial,
    PCFShadowMap, PerspectiveCamera, PlaneGeometry, Raycaster, RepeatWrapping, Scene, Spherical, SRGBColorSpace, Vector2, Vector3, WebGLRenderer,
  } from 'three';
  import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
  import { between, CEILING, house, OUTLET_PITCH, roomBox, type Floor, type Flooring, type Matter, type Piece, type Prism, type Thing } from './house';
  import { t } from './i18n';
  import { controlArcPath } from './plan-snap';
  import models from './models3d.gen.json';
  import type { PlanScene } from './types';

  // `highlight` : les symboles du circuit suivi ; `links` : ce que commande l'élément choisi, ou ce qui le commande. Les
  // deux sont calculés par le plan, qui montre la même chose à plat.
  let { plan, items, highlight, links, selected, onselect, onclose }: { plan: PlanScene; items: PlanScene['items']; highlight: Set<number> | null; links: { from: number; to: number }[]; selected: number | null; onselect: (item: number | null) => void; onclose: () => void } = $props();

  type Part = { p: number[]; n: number[]; i: number[] };
  const MODELS = models as unknown as Record<string, Record<string, Part>>;
  /** Un objet de 8 cm se perd dans une maison de 10 m : ceux du mur sont dessinés un peu plus grands que nature. */
  const SMALL = new Set(['socket', 'data_socket', 'switch', 'switch_double', 'dimmer', 'pushbutton', 'detector', 'spot', 'ceiling_detector']);
  const SMALL_SCALE = 1.5;
  const M = 0.01;

  let canvas = $state<HTMLCanvasElement>();
  let w = $state(0), h = $state(0);
  let failed = $state(false);
  let tags = $state<HTMLButtonElement[]>([]);
  let names = $state<HTMLButtonElement[]>([]);
  let arcs = $state<SVGPathElement[]>([]);
  /** La pièce cadrée ; vide : tout le niveau ; `free` : l'utilisateur a bougé la vue depuis. */
  let room = $state('');
  const linked = $derived(new Set(links.flatMap((l) => [l.from, l.to])));
  const built = $derived(house({ ...plan, items }));

  const paint = (color: string, extra: object = {}) => new MeshLambertMaterial({ color, ...extra });
  const matter: Record<Matter | 'top' | 'ground', MeshLambertMaterial> = {
    wall: paint('#f4f2ec'), top: paint('#59616e'), ground: paint('#e9e6de'), leaf: paint('#c9a77c'), stair: paint('#d5cdbf'), furniture: paint('#cdd6de'),
    glass: paint('#9cc8e4', { transparent: true, opacity: 0.4, depthWrite: false }),
  };
  const skins: Record<string, MeshLambertMaterial> = {
    plate: paint('#ffffff', { emissive: '#30343a' }), inset: paint('#b4bcc7'), dark: paint('#1f242b'), metal: paint('#8b939e'), body: paint('#dfe3e8'),
    glow: paint('#ffd873', { emissive: '#7a5a10' }),
    wood: paint('#b98f63'), fabric: paint('#7f93aa'), linen: paint('#ece7dc'), ceramic: paint('#fafafa'), worktop: paint('#5c5f66'), paint: paint('#5b7690'),
    glass: matter.glass,
  };
  const FLOOR_M = 1.2;
  /** Un sol dessiné ici, sans image à charger : des planches, des carreaux de 60 cm, ou un béton uni. */
  function flooringPaint(kind: Flooring): MeshLambertMaterial {
    if (kind === 'concrete') return paint('#d3d4d3');
    const c = document.createElement('canvas'), g = c.getContext('2d');
    c.width = c.height = 512;
    if (!g) return paint('#e6d3b8');
    if (kind === 'wood') {
      const tones = ['#dfd3c0', '#d8cab4', '#e4d9c8', '#dbcfbb'], n = 8, h = 512 / n;
      for (let i = 0; i < n; i++) {
        g.fillStyle = tones[(i * 3) % 4]; g.fillRect(0, i * h, 512, h);
        g.fillStyle = 'rgba(105, 90, 70, .26)'; g.fillRect(0, i * h, 512, 2); g.fillRect((i * 197) % 512, i * h, 2, h);
      }
    } else {
      g.fillStyle = '#e9edef'; g.fillRect(0, 0, 512, 512);
      g.fillStyle = '#c3cbd0';
      for (const at of [0, 256]) { g.fillRect(at, 0, 4, 512); g.fillRect(0, at, 512, 4); }
    }
    const map = new CanvasTexture(c);
    map.wrapS = map.wrapT = RepeatWrapping;
    map.colorSpace = SRGBColorSpace;
    map.anisotropy = 8;
    return paint('#ffffff', { map });
  }
  const floorings: Partial<Record<Flooring, MeshLambertMaterial>> = {};
  /** Un mur effacé garde une trace : on sait qu'il est là, on voit ce qu'il cachait. */
  const ghosts = new Map(Object.values(matter).map((m) => [m, paint('#' + m.color.getHexString(), { transparent: true, opacity: m === matter.top ? 0.35 : 0.1, depthWrite: false, side: DoubleSide })]));
  let through = $state(true);
  const picked = paint('#3b82f6', { emissive: '#12306a' });
  const followed = paint('#3769be', { emissive: '#16305e' });
  const joined = paint('#f5b301', { emissive: '#6b4a00' });
  const faint = paint('#c3c8cf', { transparent: true, opacity: 0.25, depthWrite: false });

  const scene = new Scene();
  const camera = new PerspectiveCamera(38, 1, 0.1, 400);
  // `shell` : ce qui cache ; `decor` : sols et meubles, seulement à voir.
  const shell = new Group(), decor = new Group(), objects = new Group();
  const sun = new DirectionalLight('#ffffff', 2.1);
  let renderer: WebGLRenderer | null = null;
  let controls: OrbitControls | null = null;
  let frame = 0;
  const shapes = new Map<string, BufferGeometry>();

  /** Un maillage par matière et par mur ; tout le reste du niveau tient en quelques appels de dessin. */
  function solid(prisms: Prism[], wall?: number): Mesh[] {
    const points = new Map<Matter | 'top', number[]>();
    for (const { poly, y0, y1, matter: m } of prisms) {
      let area = 0;
      poly.forEach(([x, y], i) => { const [nx, ny] = poly[(i + 1) % poly.length]; area += x * ny - nx * y; });
      const ring = area > 0 ? poly : [...poly].reverse();
      const side = points.get(m) ?? points.set(m, []).get(m)!;
      const cap: Matter | 'top' = m === 'wall' && y1 === CEILING ? 'top' : m;
      const top = points.get(cap) ?? points.set(cap, []).get(cap)!;
      const v = (out: number[], [x, y]: [number, number], z: number) => out.push(x * M, z * M, y * M);
      ring.forEach((a, i) => {
        const b = ring[(i + 1) % ring.length];
        v(side, a, y0); v(side, a, y1); v(side, b, y1); v(side, a, y0); v(side, b, y1); v(side, b, y0);
        if (i > 1) {
          v(top, ring[0], y1); v(top, a, y1); v(top, ring[i - 1], y1);
          v(side, ring[0], y0); v(side, ring[i - 1], y0); v(side, a, y0);
        }
      });
    }
    return [...points].map(([name, list]) => {
      const g = new BufferGeometry();
      g.setAttribute('position', new Float32BufferAttribute(list, 3));
      g.computeVertexNormals();
      const mesh = new Mesh(g, matter[name]);
      mesh.userData = { wall, solid: matter[name] };
      mesh.castShadow = name !== 'glass';
      mesh.receiveShadow = true;
      // Un meuble se voit par son modèle ; ses volumes simples ne servent qu'à savoir ce qu'il cache.
      mesh.visible = name !== 'furniture';
      return mesh;
    });
  }

  function shape(model: string, skin: string, part: Part): BufferGeometry {
    const key = model + ':' + skin;
    let g = shapes.get(key);
    if (!g) {
      g = new BufferGeometry();
      g.setAttribute('position', new Float32BufferAttribute(part.p.map((v) => v / 10000), 3));
      g.setAttribute('normal', new Float32BufferAttribute(part.n.map((v) => v / 100), 3));
      g.setIndex(part.i);
      shapes.set(key, g);
    }
    return g;
  }

  function object(thing: Thing): Group {
    const g = new Group(), scale = SMALL.has(thing.model) ? SMALL_SCALE : 1;
    for (let i = 0; i < thing.count; i++) {
      for (const [skin, part] of Object.entries(MODELS[thing.model] ?? MODELS.device)) {
        const mesh = new Mesh(shape(thing.model, skin, part), skins[skin] ?? skins.body);
        mesh.position.x = (i - (thing.count - 1) / 2) * OUTLET_PITCH * M;
        mesh.userData = { item: thing.id, skin };
        g.add(mesh);
      }
    }
    g.scale.setScalar(scale);
    g.position.set(thing.x * M, thing.height * M, thing.y * M);
    g.rotation.y = Math.atan2(thing.nx, thing.ny);
    return g;
  }

  function furniture(piece: Piece): Group {
    const g = new Group();
    for (const [skin, part] of Object.entries(MODELS[piece.model])) {
      const mesh = new Mesh(shape(piece.model, skin, part), skins[skin] ?? skins.body);
      mesh.castShadow = skin !== 'glass';
      mesh.receiveShadow = true;
      g.add(mesh);
    }
    g.position.set(piece.x * M, 0, piece.y * M);
    g.rotation.y = (-piece.angle * Math.PI) / 180;
    g.scale.set(piece.sx, 1, piece.sz);
    return g;
  }

  function floorMesh(floor: Floor): Mesh {
    const at: number[] = [], up: number[] = [], uv: number[] = [];
    for (const [x0, y0, x1, y1] of floor.rects) for (const [x, y] of [[x0, y0], [x0, y1], [x1, y1], [x0, y0], [x1, y1], [x1, y0]]) {
      at.push(x * M, 0.002, y * M); up.push(0, 1, 0); uv.push((x * M) / FLOOR_M, (y * M) / FLOOR_M);
    }
    const g = new BufferGeometry();
    g.setAttribute('position', new Float32BufferAttribute(at, 3));
    g.setAttribute('normal', new Float32BufferAttribute(up, 3));
    g.setAttribute('uv', new Float32BufferAttribute(uv, 2));
    const mesh = new Mesh(g, (floorings[floor.flooring] ??= flooringPaint(floor.flooring)));
    mesh.receiveShadow = true;
    return mesh;
  }

  /** Le soleil éclaire tout le niveau ; ses ombres ne se calculent qu'ici, quand le plan change, jamais en tournant. */
  function light({ x0, y0, x1, y1 }: { x0: number; y0: number; x1: number; y1: number }) {
    const x = ((x0 + x1) / 2) * M, z = ((y0 + y1) / 2) * M, r = Math.max(3, (Math.hypot(x1 - x0, y1 - y0) / 2) * M + 1);
    sun.target.position.set(x, 0, z);
    sun.position.set(x + r * 0.55, r * 1.7, z + r * 0.8);
    const c = sun.shadow.camera;
    c.left = c.bottom = -r; c.right = c.top = r; c.near = 0.1; c.far = r * 4;
    c.updateProjectionMatrix();
    if (renderer) renderer.shadowMap.needsUpdate = true;
  }

  function clear(group: Group, geometry: boolean) {
    for (const c of group.children) if (geometry && c instanceof Mesh) c.geometry.dispose();
    group.clear();
  }

  /** Une image au plus par rafraîchissement, et seulement si quelque chose a changé. */
  function draw() {
    if (!frame) frame = requestAnimationFrame(() => { frame = 0; render(); });
  }

  /** Efface les murs entre l'œil et ce qu'on regarde ; vu presque d'aplomb, aucun ne gêne. */
  function cutWalls() {
    const target = controls!.target, eye = camera.position;
    const flat = Math.hypot(eye.x - target.x, eye.z - target.z) < (eye.y - target.y) * 0.25;
    const cut = new Set(through && !flat ? plan.walls.filter((x) => between(x, [eye.x / M, eye.z / M], [target.x / M, target.z / M])).map((x) => x.id) : []);
    for (const m of shell.children as Mesh[]) {
      const own = m.userData.solid as MeshLambertMaterial | undefined;
      if (own) m.material = cut.has(m.userData.wall) ? ghosts.get(own)! : own;
    }
  }
  const opaque = (x: { object: unknown }) => !((x.object as Mesh).material as MeshLambertMaterial).transparent;
  const ray = new Raycaster();
  /** Un mur, un meuble ou une porte cache-t-il ce point ? Une vitre ou un mur effacé, non. */
  function hidden(at: Vector3, far: number): boolean {
    ray.set(camera.position, at.clone().sub(camera.position).normalize());
    ray.far = far - 0.05;
    return ray.intersectObjects(shell.children, false).some(opaque);
  }
  /** Les repères que montre la dernière image : l'image enregistrée porte les mêmes. */
  let shown: { x: number; y: number; text: string; look: 'tag' | 'on' | 'linked' | 'hl' | 'warn' | 'room' }[] = [];
  function render() {
    if (!renderer || !w || !h) return;
    cutWalls();
    renderer.render(scene, camera);
    // Les repères sont du texte ordinaire, posé sur l'image : nets, traduits et lus par un lecteur d'écran.
    const spot = (at: Vector3) => {
      const p = at.clone().project(camera);
      return { x: ((p.x + 1) / 2) * w, y: ((1 - p.y) / 2) * h, far: camera.position.distanceTo(at), out: p.z > 1 || Math.abs(p.x) > 1 || Math.abs(p.y) > 1 };
    };
    const show = (el: HTMLElement | undefined, p: { x: number; y: number } | null) => {
      if (!el) return;
      el.style.visibility = p ? 'visible' : 'hidden';
      if (p) el.style.transform = `translate(-50%, -100%) translate(${p.x}px, ${p.y}px)`;
    };
    // Du plus proche au plus loin : un repère derrière un mur ou sur un autre repère ne se montre pas ; celui de
    // l'élément choisi passe toujours. En s'approchant, tous apparaissent.
    const taken: { x: number; y: number; half: number }[] = [];
    // Les noms de pièces servent à s'orienter, et un clic dessus cadre la pièce : ils ne cèdent qu'à ce qu'on suit.
    const nameRooms = () => plan.rooms.forEach((r, i) => {
      const at = new Vector3(r.x * M, 0.02, r.y * M), p = spot(at), half = 9 + r.name.length * 4;
      const seen = !p.out && !taken.some((o) => Math.abs(o.x - p.x) < o.half + half && Math.abs(o.y - p.y) < 21) && !hidden(at, p.far);
      if (seen) { taken.push({ ...p, half }); shown.push({ x: p.x, y: p.y, text: r.name, look: 'room' }); }
      show(names[i], seen ? p : null);
    });
    /** Ce qu'on suit passe avant le reste, et se montre même derrière un mur. */
    const alerts = new Set(built.things.filter((x) => x.alert).map((x) => x.id));
    const rank = (id: number) => (id === selected ? 2 : linked.has(id) || highlight?.has(id) || (!highlight && alerts.has(id)) ? 1 : 0);
    const places = new Map<number, ReturnType<typeof spot>>();
    const tagged = built.things.map((x, i) => {
      const at = new Vector3((x.x + x.nx * 6) * M, (x.height + (x.height === CEILING ? -8 : 12)) * M, (x.y + x.ny * 6) * M);
      return { i, id: x.id, at, ...spot(at), half: 9 + x.label.length * 4 };
    }).sort((a, b) => rank(b.id) - rank(a.id) || a.far - b.far);
    let named = false;
    shown = [];
    for (const l of tagged) {
      if (!named && !rank(l.id)) { named = true; nameRooms(); }
      places.set(l.id, l);
      const level = rank(l.id), faded = !!highlight && !highlight.has(l.id) && !level;
      const free = !l.out && !faded && (l.id === selected || !taken.some((o) => Math.abs(o.x - l.x) < o.half + l.half && Math.abs(o.y - l.y) < 21));
      const seen = free && (level > 0 || !hidden(l.at, l.far));
      if (seen) { taken.push(l); shown.push({ x: l.x, y: l.y, text: (alerts.has(l.id) ? '! ' : '') + (built.things[l.i].label || '•'), look: l.id === selected ? 'on' : linked.has(l.id) ? 'linked' : highlight?.has(l.id) ? 'hl' : alerts.has(l.id) ? 'warn' : 'tag' }); }
      show(tags[l.i], seen ? l : null);
    }
    if (!named) nameRooms();
    links.forEach((l, i) => { const a = places.get(l.from), b = places.get(l.to); arcs[i]?.setAttribute('d', a && b && !a.out && !b.out ? controlArcPath(a, b) : ''); });
  }

  /** La vue telle qu'elle est à l'écran, avec ses repères, en PNG assez fin pour être imprimé. */
  export async function image(): Promise<Blob | null> {
    if (!renderer || !w || !h) return null;
    // Sous les limites du cœur (`picture.rs`) : 4 000 pixels de côté, 12 millions en tout.
    const k = Math.min(3, 2400 / w, 3900 / h, Math.sqrt(11e6 / (w * h)));
    const page = document.createElement('canvas'), g = page.getContext('2d');
    page.width = Math.round(w * k); page.height = Math.round(h * k);
    if (!g) return null;
    g.fillStyle = '#ffffff';
    g.fillRect(0, 0, page.width, page.height);
    const ratio = renderer.getPixelRatio();
    try {
      renderer.setPixelRatio(k);
      render();
      g.drawImage(renderer.domElement, 0, 0, page.width, page.height);
    } finally {
      renderer.setPixelRatio(ratio);
      render();
    }
    g.scale(k, k);
    g.strokeStyle = '#b27d00'; g.lineWidth = 2; g.setLineDash([5, 4]);
    for (const a of arcs) if (a?.getAttribute('d')) g.stroke(new Path2D(a.getAttribute('d')!));
    g.setLineDash([]); g.lineWidth = 1; g.textAlign = 'center'; g.textBaseline = 'middle';
    const font = getComputedStyle(renderer.domElement).fontFamily, LOOK = { tag: ['#ffffff', '#8b939e', '#1f242b'], on: ['#2563eb', '#2563eb', '#ffffff'], linked: ['#fff3cd', '#b27d00', '#1f242b'], hl: ['#ffffff', '#3769be', '#1f4f9e'], warn: ['#fff4e5', '#b45309', '#7c3a06'] };
    // Le plus proche en dernier, comme à l'écran.
    for (const s of [...shown].reverse()) {
      g.font = `${s.look === 'room' ? 600 : 650} ${s.look === 'room' ? 13 : 12}px ${font}`;
      if (s.look === 'room') { g.fillStyle = '#4b5563'; g.fillText(s.text, s.x, s.y - 12); continue; }
      const [back, line, ink] = LOOK[s.look], wide = Math.max(24, g.measureText(s.text).width + 14);
      g.beginPath(); g.roundRect(s.x - wide / 2, s.y - 20, wide, 20, 10);
      g.fillStyle = back; g.fill(); g.strokeStyle = line; g.stroke();
      g.fillStyle = ink; g.fillText(s.text, s.x, s.y - 9.5);
    }
    return new Promise((done) => page.toBlob(done, 'image/png'));
  }

  /** Tout le niveau dans la vue, d'en haut et de biais. */
  function fit() {
    frameBox(built.box, 0.72, 0.45);
    room = '';
  }
  /** Une pièce dans la vue, sans changer le côté d'où on regarde ; les murs qui la cachent s'effacent. */
  function frameRoom(id: string) {
    const r = plan.rooms.find((x) => String(x.id) === id);
    if (!r || !controls) { fit(); return; }
    frameBox(built.floors.find((f) => f.room === r.id)?.box ?? roomBox(r, plan.walls), 0.6, new Spherical().setFromVector3(camera.position.clone().sub(controls.target)).theta, 0.75);
    room = id;
  }
  function frameBox({ x0, y0, x1, y1 }: { x0: number; y0: number; x1: number; y1: number }, phi: number, theta: number, near = 0.9) {
    if (!controls) return;
    const radius = Math.max(1.5, Math.hypot(x1 - x0, y1 - y0, CEILING) / 2 * M);
    const half = (camera.fov * Math.PI) / 360, wide = Math.atan(Math.tan(half) * camera.aspect);
    controls.target.set(((x0 + x1) / 2) * M, 1, ((y0 + y1) / 2) * M);
    camera.position.copy(controls.target).add(new Vector3().setFromSpherical(new Spherical((radius / Math.sin(Math.min(half, wide))) * near, phi, theta)));
    controls.maxDistance = Math.max(radius * 12, controls.maxDistance === Infinity ? 0 : controls.maxDistance);
    controls.update();
    draw();
  }
  function orbit(turn: number, tilt: number, zoom = 1) {
    if (!controls) return;
    const s = new Spherical().setFromVector3(camera.position.clone().sub(controls.target));
    s.theta += turn;
    s.phi = Math.min(controls.maxPolarAngle, Math.max(0.02, s.phi + tilt));
    s.radius = Math.min(controls.maxDistance, Math.max(controls.minDistance, s.radius * zoom));
    camera.position.copy(controls.target).add(new Vector3().setFromSpherical(s));
    controls.update();
    draw();
  }

  let downAt = { x: 0, y: 0 };
  function click(e: MouseEvent) {
    if (!canvas || Math.hypot(e.clientX - downAt.x, e.clientY - downAt.y) > 4) return;
    const r = canvas.getBoundingClientRect();
    ray.far = Infinity;
    ray.setFromCamera(new Vector2(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2), camera);
    const hit = ray.intersectObjects([...shell.children, ...objects.children], true).find(opaque);
    onselect((hit?.object.userData.item as number | undefined) ?? null);
  }

  $effect(() => {
    const el = canvas;
    if (!el) return;
    return untrack(() => {
      const lost = (e: Event) => { e.preventDefault(); failed = true; };
      try {
        renderer = new WebGLRenderer({ canvas: el, antialias: true, alpha: true });
      } catch {
        failed = true;
        return;
      }
      renderer.shadowMap.enabled = true;
      renderer.shadowMap.type = PCFShadowMap;
      renderer.shadowMap.autoUpdate = false;
      sun.castShadow = true;
      sun.shadow.mapSize.set(2048, 2048);
      sun.shadow.normalBias = 0.03;
      sun.shadow.radius = 3;
      sun.shadow.intensity = 0.55;
      scene.add(new AmbientLight('#ffffff', 1.7), sun, sun.target, shell, decor, objects);
      for (const m of [...Object.values(matter)]) m.side = DoubleSide;
      controls = new OrbitControls(camera, el);
      controls.maxPolarAngle = 1.5;
      // On s'approche de ce que la souris montre, en glissant au ras du sol, et on s'arrête avant d'entrer dans les murs.
      controls.minDistance = 2.5;
      controls.zoomToCursor = true;
      controls.screenSpacePanning = false;
      controls.addEventListener('change', () => { room = 'free'; draw(); });
      el.addEventListener('webglcontextlost', lost);
      return () => {
        cancelAnimationFrame(frame);
        frame = 0;
        el.removeEventListener('webglcontextlost', lost);
        controls?.dispose();
        clear(shell, true);
        clear(decor, true);
        clear(objects, false);
        sun.dispose();
        for (const m of Object.values(floorings)) { m.map?.dispose(); m.dispose(); }
        for (const g of shapes.values()) g.dispose();
        for (const m of [...Object.values(matter), ...ghosts.values(), ...Object.values(skins), picked, followed, joined, faint]) m.dispose();
        renderer?.dispose();
        renderer?.forceContextLoss();
        renderer = null;
        controls = null;
      };
    });
  });

  $effect(() => {
    if (!renderer || !w || !h) return;
    // Au-delà de deux, les pixels coûtent de la mémoire sans se voir.
    renderer.setPixelRatio(Math.min(2, devicePixelRatio));
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    draw();
  });

  $effect(() => {
    const now = built;
    if (!canvas) return;
    clear(shell, true);
    clear(decor, true);
    clear(objects, false);
    const parts = new Map<number | undefined, Prism[]>();
    for (const p of now.prisms) (parts.get(p.wall) ?? parts.set(p.wall, []).get(p.wall)!).push(p);
    for (const [wall, prisms] of parts) shell.add(...solid(prisms, wall));
    const { x0, y0, x1, y1 } = now.box, edge = 60;
    const ground = new Mesh(new PlaneGeometry((x1 - x0 + 2 * edge) * M, (y1 - y0 + 2 * edge) * M), matter.ground);
    ground.rotation.x = -Math.PI / 2;
    ground.position.set(((x0 + x1) / 2) * M, -0.005, ((y0 + y1) / 2) * M);
    ground.receiveShadow = true;
    shell.add(ground);
    decor.add(...now.floors.map(floorMesh), ...now.pieces.map(furniture));
    light(now.box);
    if (now.things.length) objects.add(...now.things.map(object));
    draw();
  });

  // Le cadrage repart du niveau entier quand on change de niveau, pas quand on modifie un élément.
  $effect(() => {
    void plan.floor;
    if (w && h && canvas) untrack(fit);
  });

  $effect(() => { void through; draw(); });

  $effect(() => {
    void built;
    const id = selected, on = highlight, ends = linked;
    for (const g of objects.children) for (const c of g.children) {
      if (!(c instanceof Mesh)) continue;
      const item = c.userData.item as number;
      c.material = item === id ? picked : ends.has(item) ? joined : on?.has(item) ? followed : on ? faint : skins[c.userData.skin] ?? skins.body;
    }
    draw();
  });
</script>

<!-- Rien de ce qui se passe ici ne doit atteindre le plan, dessous : il y verrait un déplacement ou un zoom. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="house" bind:clientWidth={w} bind:clientHeight={h} onpointerdown={(e) => e.stopPropagation()} onwheel={(e) => e.stopPropagation()}
  oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); }}>
  {#if failed}
    <div class="failed" role="alert"><p>{t('house.failed')}</p><button class="primary" onclick={onclose}>{t('house.back')}</button></div>
  {:else}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <canvas bind:this={canvas} aria-label={t('house.label')} onpointerdown={(e) => (downAt = { x: e.clientX, y: e.clientY })} onclick={click}></canvas>
    <!-- Un repère est posé sur l'image : la molette le traverse. -->
    <div class="over" onwheel={(e) => { e.preventDefault(); e.stopPropagation(); canvas?.dispatchEvent(new WheelEvent('wheel', e)); }}>
      <svg class="arcs" width={w} height={h} aria-hidden="true">{#each links as l, i (l.from + '-' + l.to)}<path bind:this={arcs[i]} />{/each}</svg>
      {#each plan.rooms as r, i (r.id)}<button class="room" bind:this={names[i]} title={t('house.room', { name: r.name })} onclick={() => frameRoom(String(r.id))}>{r.name}</button>{/each}
      {#each built.things as x, i (x.id)}
        <button class="tag" class:on={x.id === selected} class:linked={linked.has(x.id)} class:hl={!!highlight?.has(x.id)} class:warn={x.alert} bind:this={tags[i]} title={x.alert ? t(x.name) + ' : ' + t('hidden.mark') : t(x.name)} aria-label={[t(x.name), x.label, x.alert ? '(' + t('hidden.mark') + ')' : ''].filter(Boolean).join(' ')} onclick={() => onselect(x.id)}>{#if x.alert}<b class="bang" aria-hidden="true">!</b>{/if}{x.label || '•'}</button>
      {/each}
    </div>
    {#if !highlight}<p class="notice glass">{t('house.notice')}</p>{/if}
    <div class="moves glass" role="group" aria-label={t('house.label')}>
      <button class="primary" onclick={onclose}>{t('house.back')}</button>
      <button title={t('house.left')} aria-label={t('house.left')} onclick={() => orbit(-0.4, 0)}>⟲</button>
      <button title={t('house.right')} aria-label={t('house.right')} onclick={() => orbit(0.4, 0)}>⟳</button>
      <button title={t('house.up')} aria-label={t('house.up')} onclick={() => orbit(0, -0.2)}>↑</button>
      <button title={t('house.down')} aria-label={t('house.down')} onclick={() => orbit(0, 0.2)}>↓</button>
      <button title={t('zoom.out')} aria-label={t('zoom.out')} onclick={() => orbit(0, 0, 1.25)}>−</button>
      <button title={t('zoom.in')} aria-label={t('zoom.in')} onclick={() => orbit(0, 0, 0.8)}>+</button>
      <button aria-pressed={through} class:on={through} title={t('house.throughTip')} onclick={() => (through = !through)}>{t('house.through')}</button>
      <select aria-label={t('house.rooms')} title={t('house.rooms')} value={room} onchange={(e) => frameRoom(e.currentTarget.value)}>
        <option value="free" hidden>{t('house.free')}</option>
        <option value="">{t('house.allRooms')}</option>
        {#each plan.rooms as r (r.id)}<option value={String(r.id)}>{r.name}</option>{/each}
      </select>
    </div>
  {/if}
</div>

<style>
  .house { position: relative; min-width: 0; min-height: 0; overflow: hidden; background: var(--paper); }
  canvas { position: absolute; inset: 0; display: block; width: 100%; height: 100%; cursor: grab; touch-action: none; }
  canvas:active { cursor: grabbing; }
  .over { position: absolute; inset: 0; overflow: hidden; pointer-events: none; }
  .tag, .room { position: absolute; top: 0; left: 0; visibility: hidden; white-space: nowrap; }
  .tag { min-height: 0; min-width: 24px; padding: 1px 6px; border: 1px solid var(--line-strong); border-radius: 999px; background: #fff; color: var(--text); font-size: 12px; font-weight: 650; pointer-events: auto; }
  .tag.on { background: #2563eb; border-color: #2563eb; color: #fff; z-index: 1; }
  .bang { margin-right: 4px; }
  .tag.warn:not(.on) { background: #fff4e5; border-color: #b45309; color: #7c3a06; }
  .tag.linked:not(.on) { background: #fff3cd; border-color: #b27d00; }
  .tag.hl:not(.on) { border-color: #3769be; color: #1f4f9e; }
  .room { min-height: 24px; padding: 2px 6px; border: 0; background: transparent; color: var(--text-2); font-size: 13px; font-weight: 600; pointer-events: auto; }
  .room:hover { background: #fff; text-decoration: underline; }
  .arcs { position: absolute; inset: 0; }
  .arcs path { fill: none; stroke: #b27d00; stroke-width: 2px; stroke-dasharray: 5 4; stroke-linecap: round; }
  .moves select { width: 146px; min-height: 36px; }
  .notice { position: absolute; top: 12px; left: 12px; margin: 0; padding: 6px 12px; font-size: 13px; }
  .moves { position: absolute; bottom: 16px; left: 50%; transform: translateX(-50%); display: flex; flex-wrap: wrap; justify-content: center; gap: 2px; width: max-content; max-width: calc(100% - 24px); padding: 4px; white-space: nowrap; }
  .moves button { min-width: 36px; min-height: 36px; padding: 0 10px; }
  .moves .on { background: var(--accent-bg); font-weight: 620; }
  .failed { display: grid; place-content: center; justify-items: center; gap: 12px; height: 100%; padding: 24px; text-align: center; }
</style>
