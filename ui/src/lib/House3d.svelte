<script module lang="ts">
  export { warm } from './garden';
  /** Ce qu'on montre, choisi dans le menu « Affichage » du plan : jamais gardé dans le projet. `labels` : les repères vus
   *  d'en haut ; `marks` : les mêmes pendant la visite ; `listed` : les commandes d'éclairage de la pièce. */
  export type HouseLook = { labels: boolean; marks: boolean; grounds: boolean; through: boolean; night: boolean; listed: boolean };
  export const LOOK: HouseLook = { labels: false, marks: false, grounds: true, through: false, night: false, listed: false };
</script>

<script lang="ts">
  // Vue 3D d'un niveau (docs/adr/0053-vue-3d.md), prototype : une autre façon de regarder le plan, jamais une donnée de
  // plus. Chargée à la demande par `Plan.svelte`, avec Three.js. Rien ne tourne en boucle : une image n'est dessinée
  // que lorsque la caméra, le plan ou la sélection change.
  import { flushSync, untrack } from 'svelte';
  import {
    AmbientLight, BasicShadowMap, BufferGeometry, CanvasTexture, Color, DirectionalLight, DoubleSide, Float32BufferAttribute, Group, Mesh, MeshLambertMaterial, MOUSE,
    DataTexture, DataUtils, HalfFloatType, LinearFilter, NeutralToneMapping, NoToneMapping, PCFShadowMap, PerspectiveCamera, PointLight, Raycaster, RepeatWrapping, Scene, ShaderChunk, Spherical, SpotLight, Sprite, SpriteMaterial, AdditiveBlending, SRGBColorSpace, Vector2, Vector3, Vector4, WebGLRenderer,
  } from 'three';
  import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
  import { between, CEILING, cut, fromBelow, heightOn, house, links as stairLinks, onRamp, OUTLET_PITCH, roomBox, thing, type Floor, type Flooring, type Matter, type Piece, type Prism, type Thing } from './house';
  import { daylight, panes as outside } from './daylight';
  import { garden, looks, uproot } from './garden';
  import { t } from './i18n';
  import { photoSteps } from './photo';
  import { controlArcPath } from './plan-snap';
  import { adapt, bounce, candela, flux, ground, isLamp, lamp, opened, owners, pick, roomAt, tint, toward, type Lamp } from './lighting';
  import { onGround, outdoors } from './outdoors';
  import LampChoice from './LampChoice.svelte';
  import { once, rows, type Row } from './switches';
  import { unpack, type Part } from './models3d';
  import models from './models3d.gen.json';
  import type { Command, Part as Act, PlanScene, Point, Power, View } from './types';
  import HousePlan from './HousePlan.svelte';
  import { FOV, WHOLE } from './waiting';
  import { climb, CROSS, entering, EYE, heading, nearSpot, stride, visit, type Climb, type Way } from './visit';

  // `highlight` : les symboles du circuit suivi ; `links` : ce que commande l'élément choisi, ou ce qui le commande. Les
  // deux sont calculés par le plan, qui montre la même chose à plat.
  // `enter` : la pièce où commencer la visite, quand on l'a demandée depuis sa fiche sur le plan ; `any` : la première.
  let { plan, items, highlight, links, selected, enter = null, look: wish = LOOK, ongrounds = () => {}, doc, trial, onlight, onact, onrun, onselect, onvisit, onfloor = () => {}, onready = () => {}, onclose }: { /** La première image est à l'écran, ou la vue ne s'affichera pas. */ onready?: () => void; /** On passe à un autre niveau par l'escalier. */ onfloor?: (floor: number) => void; onvisit?: (within: boolean) => void; plan: PlanScene; items: PlanScene['items']; highlight: Set<number> | null; links: { from: number; to: number }[]; selected: number | null; enter?: number | 'any' | null; look?: HouseLook; /** Ce niveau a, ou non, un jardin à montrer. */ ongrounds?: (has: boolean) => void; doc: View['document']; /** Ce qui est allumé (`View.trial`), demandé au cœur tant que dure la visite. */ trial: Power | null; onlight: (on: boolean) => void; onact: (part: Act) => Promise<void>; /** Un réglage gardé dans le projet : teinte et force d'une lampe. */ onrun: (command: Command) => unknown; onselect: (item: number | null) => void; onclose: () => void } = $props();

  const MODELS = unpack(models);
  /** Un objet de 8 cm se perd dans une maison de 10 m : ceux du mur sont dessinés un peu plus grands que nature. */
  const SMALL = new Set(['socket', 'data_socket', 'switch', 'switch_double', 'dimmer', 'pushbutton', 'detector', 'spot', 'ceiling_detector']);
  const SMALL_SCALE = 1.5;
  const M = 0.01;

  let canvas = $state<HTMLCanvasElement>();
  let w = $state(0), h = $state(0);
  let failed = $state(false), ready = false;
  /** Où en sont les matières de la première image. */
  let compiled: 'no' | 'busy' | 'yes' = 'no';
  $effect(() => { if (failed) untrack(onready); });
  let tags = $state<HTMLButtonElement[]>([]);
  let names = $state<HTMLButtonElement[]>([]);
  let arcs = $state<SVGPathElement[]>([]);
  /** La pièce cadrée ; vide : tout le niveau ; `free` : l'utilisateur a bougé la vue depuis. */
  let room = $state('');
  const linked = $derived(new Set(links.flatMap((l) => [l.from, l.to])));
  /** Dans la maison, à hauteur d'yeux ; sinon, vue d'en haut. */
  let within = $state(false);
  $effect(() => onvisit?.(within));
  /** Où mènent les escaliers de ce niveau, déduit du plan des autres. */
  const leads = $derived(stairLinks(doc.floors, plan.floor));
  const built = $derived(house({ ...plan, items }, within, fromBelow(doc.floors, plan.floor), new Set(leads.filter((l) => l.dir === 'up' && l.mate !== null).map((l) => l.stair))));
  // Les abords : un décor du rez-de-chaussée, déduit des murs et des portes (`outdoors.ts`). Le choix de les masquer n'est
  // pas gardé dans le projet.
  const around = $derived(onGround(doc.floors.find((f) => f.id === plan.floor)?.name ?? '', doc.floors.length) ? outdoors(plan, built) : null);
  const yard = $derived(wish.grounds ? around : null);
  $effect(() => ongrounds(!!around));
  // La visite de l'intérieur : calculée quand on y entre. `near` : l'endroit fixe le plus proche, qui dit la pièce et les sorties.
  let near = $state(0);
  const tour = $derived(within ? visit(built, plan) : null);
  const ways = $derived(tour?.ways[near] ?? []);
  const roomName = (id: number) => plan.rooms.find((r) => r.id === id)?.name ?? t('house.passage');
  const standing = $derived(tour?.spots[near]);
  const wayLabel = (way: Way) => roomName(tour!.spots[way.to].room);
  const wayName = (way: Way) => (tour!.spots[way.to].room === standing?.room ? t('house.further') : t('house.goTo', { name: roomName(tour!.spots[way.to].room) }));
  let steps = $state<HTMLButtonElement[]>([]);
  // Les escaliers à prendre. `stop` : pourquoi on ne peut pas (rien de dessiné là-bas, ou aucune pièce nommée où arriver).
  type Stairs = Climb & { name: string; stop: string };
  const climbs = $derived(tour?.spots.length ? leads.flatMap((l): Stairs[] => {
    const stair = plan.stairs.find((x) => x.id === l.stair), to = doc.floors.find((f) => f.id === l.to);
    if (!stair || !to) return [];
    const name = to.name || t('floor.default');
    return [{ ...climb(l, stair, tour!), name, stop: l.mate === null ? t('house.stairMissing', { name }) : to.rooms.length ? '' : t('house.stairRooms', { name }) }];
  }) : []);
  /** Ceux qu'on voit d'où l'on est : leur repère mène au niveau d'à côté. */
  const stairs = $derived(standing ? climbs.filter((c) => Math.hypot(c.start[0] - standing.x, c.start[1] - standing.y) < 700 && tour!.sees([standing.x, standing.y], c.start)) : []);
  const stairName = (c: Stairs) => t(c.link.dir === 'up' ? 'house.goUp' : 'house.goDown', { name: c.name });
  let stairTags = $state<HTMLButtonElement[]>([]);

  // La lumière renvoyée par les murs, pièce par pièce (`lighting.ts`) : une seule lecture de texture par pixel, quel que
  // soit le nombre de lampes. Lue un peu devant la surface, pour prendre la pièce que le mur regarde.
  const roomLight = { map: { value: null as DataTexture | null }, box: { value: new Vector4(0, 0, 1, 1) } };
  // La lumière du jour, qui n'entre que par les vitrages (`daylight.ts`) : clarté et direction, case par case. `open` : la
  // clarté dehors ; à zéro, vu d'en haut ou la nuit, rien ne s'ajoute.
  const dayLight = { map: { value: null as DataTexture | null }, box: { value: new Vector4(0, 0, 1, 1) }, open: { value: 0 } };
  // D'où part la lumière de chaque source ronde, et par où elle sort (`Lamp.line`, `Lamp.shape`) : un tube éclaire sur
  // toute sa longueur, un abat-jour coupe la lumière à son bord. `axis` : demi-longueur du tube (m), puis le dedans de l'abat-jour.
  const lampAxis = { value: Array.from({ length: 6 }, () => new Vector4()) }, lampCone = { value: Array.from({ length: 6 }, () => new Vector4(-3, -2, 2, 3)) };
  // Les lampes en trop pour avoir une ombre : la même lumière, gardée dans leur pièce et celles qu'aucun mur
  // n'en sépare (`moreRoom` ; la pièce de chaque case est dans l'alpha de `roomMap`). Sans texture de
  // plus : une matière n'a droit qu'à 16 (ombres comprises).
  const MORE = 12, vectors = () => ({ value: Array.from({ length: MORE }, () => new Vector4()) });
  const more = { morePlace: vectors(), moreColor: vectors(), moreAxis: vectors(), moreCone: vectors(), moreAim: vectors(), moreRoom: vectors(), moreCount: { value: 0 } };
  const LAMP_INFO = `#include <lights_pars_begin>
    #if NUM_POINT_LIGHTS > 0
    uniform vec4 lampAxis[NUM_POINT_LIGHTS];
    uniform vec4 lampCone[NUM_POINT_LIGHTS];
    uniform vec4 morePlace[${MORE}], moreColor[${MORE}], moreAxis[${MORE}], moreCone[${MORE}], moreAim[${MORE}], moreRoom[${MORE}];
    uniform int moreCount;
    void lampInfo(const in PointLight lamp, const in vec4 axis, const in vec4 cone, const in vec3 at, out IncidentLight light) {
      vec3 to = lamp.position - at, along = (viewMatrix * vec4(axis.xyz, 0.0)).xyz, v;
      float away = length(to), reach = length(along);
      if (reach > 0.001) {
        // L'éclairement exact d'un segment lumineux, sans échantillons.
        vec3 u = along / reach;
        float s = dot(to, u), a = s - reach, b = s + reach;
        vec3 d = to - s * u;
        float d2 = max(dot(d, d), 0.0004), la = sqrt(d2 + a * a), lb = sqrt(d2 + b * b);
        v = (d * (b / lb - a / la) / d2 + u * (1.0 / la - 1.0 / lb)) / (2.0 * reach);
      } else v = to / (max(away, 0.001) * max(away * away, 0.01));
      float power = length(v);
      light.direction = v / max(power, 0.000001);
      float c = dot(light.direction, viewMatrix[1].xyz), open = smoothstep(cone.x, cone.y, c) + smoothstep(cone.z, cone.w, -c);
      if (axis.w > 0.0) open = mix(1.0, open, smoothstep(axis.w, axis.w * 1.4, away));
      light.color = lamp.color * power * open;
      light.visible = true;
    }
    #endif`;
  const LAMP_LOOP = ShaderChunk.lights_fragment_begin.replace('getPointLightInfo( pointLight, geometryPosition, directLight )', 'lampInfo( pointLight, lampAxis[ i ], lampCone[ i ], geometryPosition, directLight )') + `
    #if NUM_POINT_LIGHTS > 0
    float ownRoom = -9.0;
    if (moreCount > 0) {
      vec2 own = (vRoom.xz + (vec4(normal, 0.0) * viewMatrix).xz * 0.14 - roomBox.xy) * roomBox.zw;
      if (own.x > 0.0 && own.y > 0.0 && own.x < 1.0 && own.y < 1.0) ownRoom = texelFetch(roomMap, ivec2(own * vec2(textureSize(roomMap, 0))), 0).a;
    }
    for (int k = 0; k < ${MORE}; k++) {
      if (k >= moreCount) break;
      if (!any(lessThan(abs(moreRoom[k] - ownRoom), vec4(0.5)))) continue;
      PointLight extra;
      extra.position = (viewMatrix * vec4(morePlace[k].xyz, 1.0)).xyz; extra.color = moreColor[k].rgb;
      lampInfo(extra, moreAxis[k], moreCone[k], geometryPosition, directLight);
      vec4 aim = moreAim[k];
      if (aim.w > -1.0) directLight.color *= smoothstep(aim.w, 1.0, dot(normalize(vRoom - morePlace[k].xyz), aim.xyz));
      RE_Direct(directLight, geometryPosition, geometryNormal, geometryViewDir, geometryClearcoatNormal, material, reflectedLight);
    }
    #endif`;
  /** `open` : dehors, le jour vient de partout, sans la clarté calculée pour les pièces. */
  function paint(color: string, extra: object = {}, open = false) {
    const m = new MeshLambertMaterial({ color, dithering: true, ...extra });
    // Sans cette clé, Three.js donnerait le même programme aux deux : il ne compare que le texte de la fonction.
    m.customProgramCacheKey = () => (open ? 'open' : 'room');
    m.onBeforeCompile = (s) => {
      s.uniforms.roomMap = roomLight.map; s.uniforms.roomBox = roomLight.box;
      Object.assign(s.uniforms, more); s.uniforms.lampAxis = lampAxis; s.uniforms.lampCone = lampCone;
      s.uniforms.dayMap = dayLight.map; s.uniforms.dayBox = dayLight.box; s.uniforms.dayOpen = dayLight.open;
      s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 vRoom;').replace('#include <project_vertex>', '#include <project_vertex>\nvRoom = (modelMatrix * vec4(transformed, 1.0)).xyz;');
      s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying vec3 vRoom;\nuniform sampler2D roomMap;\nuniform vec4 roomBox;\nuniform sampler2D dayMap;\nuniform vec4 dayBox;\nuniform float dayOpen;')
        .replace('#include <lights_pars_begin>', LAMP_INFO).replace('#include <lights_fragment_begin>', LAMP_LOOP)
        .replace('#include <lights_fragment_maps>', `#include <lights_fragment_maps>
          vec3 roomSide = (vec4(normal, 0.0) * viewMatrix).xyz;
          vec2 roomAt = (vRoom.xz + roomSide.xz * 0.14 - roomBox.xy) * roomBox.zw;
          if (${!open} && roomAt.x > 0.0 && roomAt.y > 0.0 && roomAt.x < 1.0 && roomAt.y < 1.0) irradiance += texture2D(roomMap, roomAt).rgb * (1.0 - 0.18 * max(0.0, -roomSide.y));
          if (dayOpen > 0.0) {
            vec2 dayAt = (vRoom.xz + roomSide.xz * 0.14 - dayBox.xy) * dayBox.zw;
            vec4 day = ${!open} && dayAt.x > 0.0 && dayAt.y > 0.0 && dayAt.x < 1.0 && dayAt.y < 1.0 ? texture2D(dayMap, dayAt) : vec4(1.0, 0.0, 0.0, 1.0);
            irradiance += dayOpen * day.r * max(0.15, 1.0 + 0.6 * dot(roomSide.xz, day.gb) - 0.2 * max(0.0, -roomSide.y)) * vec3(0.97, 1.0, 1.04);
          }`);
    };
    return m;
  }
  /** Un miroir sans vrai reflet : clair vers le haut, plus sombre vers le sol, avec des lueurs en biais qui glissent quand on
   *  bouge. Redessiner la pièce pour chaque miroir coûterait une image de plus (ADR 0053). */
  function silver() {
    const m = paint('#d3e0e8', { emissive: '#1c2327' }), base = m.onBeforeCompile;
    m.customProgramCacheKey = () => 'mirror';
    m.onBeforeCompile = (s, r) => {
      base.call(m, s, r);
      s.fragmentShader = s.fragmentShader.replace('#include <normal_fragment_maps>', `#include <normal_fragment_maps>
        vec3 glassSide = (vec4(normal, 0.0) * viewMatrix).xyz, glassBack = (vec4(reflect(-normalize(vViewPosition), normal), 0.0) * viewMatrix).xyz;
        vec2 glassAlong = vec2(-glassSide.z, glassSide.x);
        float sheen = fract((vRoom.y + dot(vRoom.xz, glassAlong) + 0.6 * dot(glassBack.xz, glassAlong)) / 0.9);
        float streak = smoothstep(0.30, 0.34, sheen) * (1.0 - smoothstep(0.52, 0.56, sheen)) + 0.7 * smoothstep(0.62, 0.64, sheen) * (1.0 - smoothstep(0.68, 0.70, sheen));
        diffuseColor.rgb *= mix(0.62, 0.95, smoothstep(-0.7, 0.5, glassBack.y)) + 0.22 * streak;`);
    };
    return m;
  }
  const matter: Record<Matter | 'top' | 'ground', MeshLambertMaterial> = {
    wall: paint('#f4f2ec'), top: paint('#59616e'), ground: paint('#e9e6de'), leaf: paint('#c9a77c'), front: paint('#5a4032'), stair: paint('#efece5'), tread: paint('#c8a47c'), rail: paint('#2b2f35'), furniture: paint('#cdd6de'), frame: paint('#fbfaf7'), metal: paint('#8b939e'), mirror: silver(),
    glass: paint('#9cc8e4', { transparent: true, opacity: 0.4, depthWrite: false }),
  };
  const skins: Record<string, MeshLambertMaterial> = {
    plate: paint('#ffffff', { emissive: '#30343a' }), inset: paint('#b4bcc7'), dark: paint('#1f242b'), metal: paint('#8b939e'), body: paint('#dfe3e8'),
    glow: paint('#ffd873', { emissive: '#7a5a10' }),
    wood: paint('#b98f63'), fabric: paint('#7f93aa'), linen: paint('#ece7dc'), ceramic: paint('#fafafa'), worktop: paint('#5c5f66'), paint: paint('#5b7690'),
    glass: matter.glass,
  };
  const FLOOR_M = 1.2;
  /** Un sol dessiné ici, sans image à charger : des planches, de grands carreaux effet pierre, ou un béton uni. */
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
      // Des carreaux de 60 × 120 cm, effet pierre claire, à joints fins ton sur ton. L'image couvre 2,40 m ; chaque carreau a
      // son nuage et sa nuance, tirés toujours pareil.
      c.width = c.height = 1024;
      let seed = 7;
      const any = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
      const tones = ['#dcd8d0', '#d8d4cc', '#dfdbd4', '#dad6cf'];
      for (let i = 0; i < 8; i++) {
        const x = (i % 2) * 512, y = Math.floor(i / 2) * 256;
        g.save();
        g.beginPath(); g.rect(x, y, 512, 256); g.clip();
        g.fillStyle = tones[(i * 3) % 4]; g.fillRect(x, y, 512, 256);
        for (let k = 0; k < 26; k++) {
          const cx = x + any() * 512, cy = y + any() * 256, r = 40 + any() * 130, cloud = g.createRadialGradient(cx, cy, 0, cx, cy, r), tone = any() < 0.5 ? '255, 253, 248' : '150, 142, 130';
          cloud.addColorStop(0, `rgba(${tone}, .045)`); cloud.addColorStop(1, `rgba(${tone}, 0)`);
          g.fillStyle = cloud; g.fillRect(x, y, 512, 256);
        }
        g.restore();
      }
      const px = g.getImageData(0, 0, 1024, 1024);
      for (let k = 0; k < px.data.length; k += 4) { const grain = (any() - 0.5) * 5; for (let j = 0; j < 3; j++) px.data[k + j] += grain; }
      g.putImageData(px, 0, 0);
      g.fillStyle = 'rgba(122, 116, 106, .62)';
      for (const at of [0, 512]) g.fillRect(at, 0, 2, 1024);
      for (const at of [0, 256, 512, 768]) g.fillRect(0, at, 1024, 2);
    }
    const map = new CanvasTexture(c);
    map.wrapS = map.wrapT = RepeatWrapping;
    map.colorSpace = SRGBColorSpace;
    map.anisotropy = 8;
    if (kind === 'tile') map.repeat.setScalar(0.5);
    return paint('#ffffff', { map });
  }
  const floorings: Partial<Record<Flooring, MeshLambertMaterial>> = {};
  /** Un mur effacé garde une trace : on sait qu'il est là, on voit ce qu'il cachait. */
  const ghosts = new Map(Object.values(matter).map((m) => [m, paint('#' + m.color.getHexString(), { transparent: true, opacity: m === matter.top ? 0.35 : 0.1, depthWrite: false, side: DoubleSide })]));
  const plaster = paint('#fbfaf6', { side: DoubleSide }), lawn = paint('#dfe3da'), sky = new Color('#e3edf4');
  const outdoor = looks((color, extra) => paint(color, extra, true));
  const picked = paint('#3b82f6', { emissive: '#12306a' });
  const followed = paint('#3769be', { emissive: '#16305e' });
  const joined = paint('#f5b301', { emissive: '#6b4a00' });
  const faint = paint('#c3c8cf', { transparent: true, opacity: 0.25, depthWrite: false });

  const scene = new Scene();
  const FOV_IN = 66;
  const camera = new PerspectiveCamera(FOV, 1, 0.1, 400);
  /** Le regard, dedans : `yaw` comme `Spot.look`, `pitch` vers le haut. */
  let yaw = 0, pitch = 0;
  /** À peine vers le bas, comme on regarde une pièce : on voit le sol et les meubles. */
  const LEVEL = -0.16;
  // `shell` : ce qui cache ; `decor` : sols et meubles, seulement à voir.
  const shell = new Group(), decor = new Group(), objects = new Group();
  // Plafond, couloirs sans nom et dehors : seulement pendant la visite, sans ombre portée.
  const indoor = new Group();
  let park: ReturnType<typeof garden> | null = null;
  const ambient = new AmbientLight('#ffffff', 1.7);
  const lights = new Group();
  const sun = new DirectionalLight('#ffffff', 2.1);
  let renderer: WebGLRenderer | null = null;
  let controls: OrbitControls | null = null;
  let frame = 0;
  const shapes = new Map<string, BufferGeometry>();

  /** Un maillage par matière et par mur ; tout le reste du niveau tient en quelques appels de dessin. */
  function solid(prisms: Prism[], wall?: number): Mesh[] {
    const points = new Map<Matter | 'top', number[]>();
    for (const { poly, y0, y1, slope, matter: m } of prisms) {
      let area = 0;
      poly.forEach(([x, y], i) => { const [nx, ny] = poly[(i + 1) % poly.length]; area += x * ny - nx * y; });
      const ring = area > 0 ? poly : [...poly].reverse(), lift = slope && (area > 0 ? slope : [...slope].reverse());
      const side = points.get(m) ?? points.set(m, []).get(m)!;
      const cap: Matter | 'top' = m === 'wall' && y1 === CEILING ? 'top' : m;
      const top = points.get(cap) ?? points.set(cap, []).get(cap)!;
      const v = (out: number[], [x, y]: [number, number], z: number) => out.push(x * M, z * M, y * M);
      const h = (i: number) => lift?.[i % ring.length] ?? 0;
      ring.forEach((a, i) => {
        const b = ring[(i + 1) % ring.length], ha = h(i), hb = h(i + 1);
        v(side, a, y0 + ha); v(side, a, y1 + ha); v(side, b, y1 + hb); v(side, a, y0 + ha); v(side, b, y1 + hb); v(side, b, y0 + hb);
        if (i > 1) {
          v(top, ring[0], y1 + h(0)); v(top, a, y1 + ha); v(top, ring[i - 1], y1 + h(i - 1));
          v(side, ring[0], y0 + h(0)); v(side, ring[i - 1], y0 + h(i - 1)); v(side, a, y0 + ha);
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
    const g = new Group(), scale = SMALL.has(thing.model) && !within ? SMALL_SCALE : 1;
    for (let i = 0; i < thing.count; i++) {
      for (const [skin, part] of Object.entries(MODELS[thing.model] ?? MODELS.device)) {
        const mesh = new Mesh(shape(thing.model, skin, part), skins[skin] ?? skins.body);
        mesh.position.x = (i - (thing.count - 1) / 2) * OUTLET_PITCH * M;
        mesh.userData = { item: thing.id, skin, lamp: isLamp(thing.name) };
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
    g.position.set(piece.x * M, piece.up * M, piece.y * M);
    g.rotation.y = (-piece.angle * Math.PI) / 180;
    g.scale.set(piece.sx, piece.sy, piece.sz);
    return g;
  }

  /** Un plafond se regarde par son envers : à double face, sa normale est retournée vers le bas au dessin. */
  function floorMesh(floor: Pick<Floor, 'rects'> & Partial<Floor>, y = 0.002, material?: MeshLambertMaterial): Mesh {
    const at: number[] = [], up: number[] = [], uv: number[] = [];
    for (const [x0, y0, x1, y1] of floor.rects) for (const [x, z] of [[x0, y0], [x0, y1], [x1, y1], [x0, y0], [x1, y1], [x1, y0]]) {
      at.push(x * M, y, z * M); up.push(0, 1, 0); uv.push((x * M) / FLOOR_M, (z * M) / FLOOR_M);
    }
    const g = new BufferGeometry();
    g.setAttribute('position', new Float32BufferAttribute(at, 3));
    g.setAttribute('normal', new Float32BufferAttribute(up, 3));
    g.setAttribute('uv', new Float32BufferAttribute(uv, 2));
    const mesh = new Mesh(g, material ?? (floorings[floor.flooring ?? 'wood'] ??= flooringPaint(floor.flooring ?? 'wood')));
    // Le plafond aussi : sinon une applique du hall éclaire celui du garage, à travers le mur.
    mesh.receiveShadow = true;
    return mesh;
  }

  /** Le soleil éclaire tout le niveau ; ses ombres ne se calculent qu'ici, quand le plan change, jamais en tournant. */
  function light({ x0, y0, x1, y1 }: { x0: number; y0: number; x1: number; y1: number }, low = false) {
    // Avec un jardin, le soleil éclaire aussi ses arbres : leurs ombres sont de vraies ombres.
    const wide = yard ? 5.5 : 1;
    const x = ((x0 + x1) / 2) * M, z = ((y0 + y1) / 2) * M, r = Math.max(3, (Math.hypot(x1 - x0, y1 - y0) / 2) * M + wide);
    sun.target.position.set(x, 0, z);
    // Pendant la visite il est plus bas : il entre par les fenêtres et dessine sa tache au sol.
    sun.position.set(x + r * 0.55, r * (low ? 0.95 : 1.7), z + r * 0.8);
    const c = sun.shadow.camera;
    c.left = c.bottom = -r; c.right = c.top = r; c.near = 0.1; c.far = r * 4;
    c.updateProjectionMatrix();
    sun.shadow.needsUpdate = true;
    for (const s of pool) s.light.shadow.needsUpdate = true;
    if (renderer) renderer.shadowMap.needsUpdate = true;
  }

  function clear(group: Group, geometry: boolean) {
    for (const c of group.children) if (geometry && c instanceof Mesh) c.geometry.dispose();
    group.clear();
  }

  /** Une image au plus par rafraîchissement, et seulement si quelque chose a changé. */
  function draw() {
    if (!frame) frame = requestAnimationFrame((now) => {
      frame = 0;
      if (weak && !walk) {
        if (now - drawn < 200) follow(now - drawn);
        drawn = now;
        sharpness(true);
        clearTimeout(rest);
        rest = window.setTimeout(() => { if (!walk && !frame) { fine(); render(); } }, 250);
      }
      render();
    });
  }

  // Sans carte graphique, le processeur calcule chaque pixel : ni bords lissés ni ombres douces, et un nombre de pixels
  // compté tant que la vue bouge. Dès qu'elle s'arrête, une seule image plus fine, dont les bords sont nets.
  let weak = false, rest = 0, drawn = 0;
  const MOVING = 500_000, RESTING = 2_500_000;
  function unaided(): boolean {
    const gl = document.createElement('canvas').getContext('webgl2', { failIfMajorPerformanceCaveat: true });
    if (!gl) return true;
    const info = gl.getExtension('WEBGL_debug_renderer_info'), name = String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
    gl.getExtension('WEBGL_lose_context')?.loseContext();
    return /swiftshader|llvmpipe|softpipe|software|basic render/i.test(name);
  }

  /** Efface les murs entre l'œil et ce qu'on regarde ; vu presque d'aplomb, aucun ne gêne. */
  function cutWalls() {
    const target = controls!.target, eye = camera.position;
    const flat = Math.hypot(eye.x - target.x, eye.z - target.z) < (eye.y - target.y) * 0.25;
    const cut = new Set(!within && wish.through && !flat ? plan.walls.filter((x) => between(x, [eye.x / M, eye.z / M], [target.x / M, target.z / M])).map((x) => x.id) : []);
    for (const m of shell.children as Mesh[]) {
      const own = m.userData.solid as MeshLambertMaterial | undefined;
      if (own) m.material = cut.has(m.userData.wall) ? ghosts.get(own)! : own;
    }
    cutPlants();
  }
  /** Un arbre ou une haie entre l'œil et la maison s'efface, avec son ombre, dès qu'il la cacherait. */
  function cutPlants() {
    if (!park) return;
    const { x0, y0, x1, y1 } = built.box, eye = camera.position, dx = eye.x - ((x0 + x1) / 2) * M, dz = eye.z - ((y0 + y1) / 2) * M, slope = eye.y / Math.max(0.01, Math.hypot(dx, dz));
    let changed = false;
    for (const g of park.plants.children) {
      if (!g.userData.tall) continue;
      const { x, z } = g.position, gap = Math.hypot(Math.max(x0 * M - x, 0, x - x1 * M), Math.max(y0 * M - z, 0, z - y1 * M));
      const before = (x - ((x0 + x1) / 2) * M) * dx + (z - ((y0 + y1) / 2) * M) * dz > 0;
      const seen = within || !before || slope * gap > g.userData.height;
      if (seen !== g.visible) { g.visible = seen; changed = true; }
    }
    if (changed && renderer) sun.shadow.needsUpdate = renderer.shadowMap.needsUpdate = true;
  }
  const opaque = (x: { object: unknown }) => !((x.object as Mesh).material as MeshLambertMaterial).transparent;
  const ray = new Raycaster();
  /** Un mur, un meuble ou une porte cache-t-il ce point ? Une vitre ou un mur effacé, non. */
  function hidden(at: Vector3, far: number, walls = false): boolean {
    ray.set(camera.position, at.clone().sub(camera.position).normalize());
    ray.far = far - 0.05;
    return ray.intersectObjects(shell.children, false).some((x) => opaque(x) && (!walls || (x.object as Mesh).material === matter.wall));
  }
  /** Les commandes posées sur l'image : ni repère, ni flèche de passage ne va dessous. `bare` : l'image enregistrée n'en a pas. */
  let hud = $state<HTMLElement>();
  /** Le conseil du haut s'efface au premier geste. */
  let begun = $state(false), strolled = $state(false);
  /** D'où l'on regarde, pour le petit plan. */
  let facing = $state(WHOLE.theta);
  /** Où l'on est et où l'on regarde pendant la visite, pour le petit plan (cm, radians). */
  let eye = $state.raw({ x: 0, y: 0, yaw: 0, spread: 1 });
  let panes: { x0: number; y0: number; x1: number; y1: number }[] = [], bare = false;
  const covered = (p: { x: number; y: number }, half: number) => !bare && panes.some((o) => p.x + half > o.x0 && p.x - half < o.x1 && p.y > o.y0 && p.y - 21 < o.y1);
  /** La hauteur libre entre les commandes du haut et celles du bas, pour ce qui va de `x0` à `x1`. */
  function lane(x0: number, x1: number) {
    let top = 36, bottom = h - 36;
    for (const o of panes) if (x1 > o.x0 && x0 < o.x1) { if (o.y0 < h / 2) top = Math.max(top, o.y1 + 28); else bottom = Math.min(bottom, o.y0 - 28); }
    return { top, bottom };
  }
  $effect(() => {
    void within; void begun; void strolled; void said; void wish.listed;
    const el = hud;
    if (!el) return;
    const all = [...el.querySelectorAll('.pane')];
    const watch = new ResizeObserver(() => {
      // Avec le texte agrandi (`zoom` CSS), un rectangle mesuré n'a pas l'échelle de `w` et `h`.
      const from = el.getBoundingClientRect(), k = el.clientWidth / Math.max(1, from.width);
      panes = all.map((x) => { const r = x.getBoundingClientRect(); return { x0: (r.left - from.left) * k, y0: (r.top - from.top) * k, x1: (r.right - from.left) * k, y1: (r.bottom - from.top) * k }; });
      draw();
    });
    for (const x of [el, ...all]) watch.observe(x);
    return () => watch.disconnect();
  });
  /** Les repères que montre la dernière image : l'image enregistrée porte les mêmes. */
  let shown: { x: number; y: number; text: string; look: 'tag' | 'on' | 'linked' | 'hl' | 'warn' | 'room' }[] = [];
  function render() {
    if (!renderer || !w || !h || shooting) return;
    if (within) camera.lookAt(camera.position.x + Math.cos(yaw) * Math.cos(pitch), camera.position.y + Math.sin(pitch), camera.position.z + Math.sin(yaw) * Math.cos(pitch));
    camera.updateMatrixWorld();
    if (within) {
      placeMenu(); shine();
      const x = camera.position.x / M, y = camera.position.z / M, spread = Math.atan(Math.tan((camera.fov * Math.PI) / 360) * camera.aspect);
      if (Math.hypot(x - eye.x, y - eye.y) > 1 || Math.abs(yaw - eye.yaw) > 0.005 || Math.abs(spread - eye.spread) > 0.005) eye = { x, y, yaw, spread };
    }
    else if (controls) {
      const from = controls.getAzimuthalAngle();
      if (Math.abs(from - facing) > 0.003) facing = from;
    }
    cutWalls();
    if (compiled !== 'yes') {
      // La carte graphique prépare les matières de son côté ; demandées au moment de dessiner, elles figeraient la page.
      if (compiled === 'no') {
        compiled = 'busy';
        const go = () => { if (compiled === 'busy') { compiled = 'yes'; draw(); } };
        renderer.compileAsync(scene, camera).then(go, go);
        setTimeout(go, 8000);
      }
      return;
    }
    renderer.render(scene, camera);
    if (!ready) { ready = true; requestAnimationFrame(() => onready()); }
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
    const inside = within;
    if (inside) showWays(spot, fingers ? taken : []);
    // Les noms de pièces servent à s'orienter, et un clic dessus cadre la pièce : ils ne cèdent qu'à ce qu'on suit.
    const nameRooms = () => plan.rooms.forEach((r, i) => {
      if (inside) { show(names[i], null); return; }
      const at = new Vector3(r.x * M, 0.02, r.y * M), p = spot(at), half = 9 + r.name.length * 4;
      const seen = !p.out && !covered(p, half) && !taken.some((o) => Math.abs(o.x - p.x) < o.half + half && Math.abs(o.y - p.y) < 21) && !hidden(at, p.far);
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
      // Dedans, on regarde une pièce, pas un schéma : les repères se demandent, et rien ne se montre à travers un mur.
      // D'en haut, sans les repères, restent ce qu'on suit, l'élément choisi et les alertes.
      const wanted = (inside ? wish.marks : wish.labels || level > 0) || l.id === selected;
      const free = wanted && !l.out && !covered(l, l.half) && !faded && (l.id === selected || !taken.some((o) => Math.abs(o.x - l.x) < o.half + l.half && Math.abs(o.y - l.y) < 21));
      const seen = free && (level > 0 ? !inside || !hidden(l.at, l.far, true) : !hidden(l.at, l.far));
      if (inside && !seen) places.delete(l.id);
      if (seen) { taken.push(l); shown.push({ x: l.x, y: l.y, text: (alerts.has(l.id) ? '! ' : '') + (built.things[l.i].label || '•'), look: l.id === selected ? 'on' : linked.has(l.id) ? 'linked' : highlight?.has(l.id) ? 'hl' : alerts.has(l.id) ? 'warn' : 'tag' }); }
      show(tags[l.i], seen ? l : null);
    }
    if (!named) nameRooms();
    unnamed = tagged.filter((l) => !l.out && !shown.some((s) => s.x === l.x && s.y === l.y));
    links.forEach((l, i) => { const a = places.get(l.from), b = places.get(l.to); arcs[i]?.setAttribute('d', a && b && !a.out && !b.out ? controlArcPath(a, b) : ''); });
  }

  /** Les appareils dont l'image ne montre pas le repère : le survol le donne. */
  let unnamed: { i: number; id: number; at: Vector3; x: number; y: number; far: number }[] = [];
  let tip = $state<{ id: number; x: number; y: number; label: string; name: string } | null>(null);
  let pointing = 0;
  /** Pendant la visite, rien n'est posé dans la pièce : la porte ou l'escalier que montre la souris dit où il mène, le sol où
   *  l'on ira. Sans souris (`fingers`), portes et escaliers en vue gardent leur nom. */
  const fingers = matchMedia('(hover: none)').matches;
  let aimed = $state.raw<Way | Stairs | null>(null);
  let ring = $state.raw<{ x: number; y: number; w: number; h: number } | null>(null);
  /** Les sorties en vue sur la dernière image. */
  let exits: { what: Way | Stairs; at: Vector3; x: number; y: number; far: number }[] = [];
  function unaim() { cancelAnimationFrame(pointing); if (tip) tip = null; if (aimed) aimed = null; if (ring) ring = null; }
  /** Ce que l'image montre à cet endroit (pixels de la vue). */
  function strike(x: number, y: number) {
    ray.far = Infinity;
    ray.setFromCamera(new Vector2((x / w) * 2 - 1, 1 - (y / h) * 2), camera);
    return ray.intersectObjects([...shell.children, ...objects.children], true).find(opaque);
  }
  /** La sortie que désigne cet endroit : ses marches, son vantail, le sol à son pied, ou l'ouverture elle-même. */
  function exitAt(hit: ReturnType<typeof strike>, x: number, y: number): Way | Stairs | null {
    if (hit) {
      const { point: p } = hit, what = hit.object.userData.solid;
      const c = what === matter.tread || what === matter.stair ? climbs.find((c) => !c.link.hidden && heightOn(c.ramp, [p.x / M, p.z / M]) !== null) : undefined;
      if (c) return c;
      const reach = what === matter.leaf || what === matter.front ? 1.2 : p.y < 0.1 ? 0.6 : 0;
      const near = ways.flatMap((way) => (way.door ? [{ way, d: Math.hypot(p.x - way.door[0] * M, p.z - way.door[1] * M) }] : [])).sort((a, b) => a.d - b.d)[0];
      if (near && near.d < reach) return near.way;
    }
    return exits.map((o) => ({ o, d: Math.hypot(o.x - x, o.y - y) })).filter((o) => o.d < 70).sort((a, b) => a.d - b.d).find((o) => !hidden(o.o.at, o.o.far, true))?.o.what ?? null;
  }
  function point(e: PointerEvent) {
    if (e.buttons || e.pointerType === 'touch' || !canvas || route || pressed.size || crossing) { unaim(); return; }
    const r = canvas.getBoundingClientRect(), k = w / Math.max(1, r.width), x = (e.clientX - r.left) * k, y = (e.clientY - r.top) * k;
    cancelAnimationFrame(pointing);
    pointing = requestAnimationFrame(() => {
      const hit = within ? strike(x, y) : undefined, item = hit?.object.userData.item as number | undefined;
      const near = unnamed.map((l) => ({ l, d: Math.hypot(l.x - x, l.y - y) })).filter((o) => o.d < 30).sort((a, b) => a.d - b.d).find((o) => !hidden(o.l.at, o.l.far))?.l ?? unnamed.find((l) => l.id === item);
      const what = near && built.things.find((o) => o.id === near.id);
      tip = near && what ? { id: near.id, x: Math.min(w - 90, Math.max(90, near.x)), y: Math.max(48, near.y), label: what.label, name: t(what.name) } : null;
      aimed = within && !tip && item === undefined ? exitAt(hit, x, y) : null;
      if (!hit || tip || aimed || item !== undefined || hit.point.y > 0.1 || selected !== null) { ring = null; return; }
      // Un rond de 50 cm posé au sol, tel que l'œil le verrait.
      const far = camera.position.distanceTo(hit.point), wide = Math.min(220, (h / (2 * Math.tan((camera.fov * Math.PI) / 360))) * (0.5 / far));
      ring = { x, y, w: wide, h: Math.max(6, wide * Math.min(1, camera.position.y / far)) };
    });
  }
  $effect(() => { void within; void built; untrack(unaim); return () => cancelAnimationFrame(pointing); });

  /** Les boutons des passages, montrés au clavier, sous la souris ou sans elle : à la porte, à hauteur de poignée ; dans la même pièce, au sol. Ceux qu'on ne voit pas attendent au bord,
   *  du côté où tourner, une fois par pièce : il y a toujours par où aller. */
  function showWays(spot: (at: Vector3) => { x: number; y: number; far: number }, taken: { x: number; y: number; half: number }[]) {
    exits = [];
    const edge = { left: lane(0, 160).top, right: lane(w - 160, w).top }, named = new Set<number>();
    ways.map((way, i) => {
      const el = steps[i], to = tour!.spots[way.to], [x, y] = way.door ?? [to.x, to.y], at = new Vector3(x * M, way.door ? 1 : 0.02, y * M);
      const dx = at.x - camera.position.x, dz = at.z - camera.position.z, ahead = dx * Math.cos(yaw) + dz * Math.sin(yaw);
      const other = way.door || to.room !== standing!.room, half = other ? 28 + wayLabel(way).length * 4 : 28, p = spot(at);
      return { el, what: (other ? way : null) as Way | Stairs | null, at, room: other ? to.room : null, right: dz * Math.cos(yaw) - dx * Math.sin(yaw) > 0, half, seen: ahead > 0.2 && p.x > half + 8 && p.x < w - half - 8, ...p };
    }).concat(stairs.map((c, i) => {
      const at = new Vector3((c.start[0] + Math.cos(c.facing) * 45) * M, 1, (c.start[1] + Math.sin(c.facing) * 45) * M), dx = at.x - camera.position.x, dz = at.z - camera.position.z;
      const half = 28 + stairName(c).length * 4, p = spot(at);
      return { el: stairTags[i], what: c as Way | Stairs | null, at, room: null, right: dz * Math.cos(yaw) - dx * Math.sin(yaw) > 0, half, seen: dx * Math.cos(yaw) + dz * Math.sin(yaw) > 0.2 && p.x > half + 8 && p.x < w - half - 8, ...p };
    })).sort((a, b) => Number(b.seen) - Number(a.seen) || a.far - b.far).forEach((l) => {
      const el = l.el;
      if (!el) return;
      const seen = l.seen, again = !seen && l.room !== null && named.has(l.room);
      el.style.visibility = again ? 'hidden' : 'visible';
      if (again) return;
      if (l.room !== null) named.add(l.room);
      if (seen && l.what) exits.push({ what: l.what, at: l.at, x: l.x, y: l.y, far: l.far });
      const { top, bottom } = lane(l.x - l.half, l.x + l.half);
      let y = Math.max(Math.min(l.y, bottom), top);
      if (seen) {
        while (y > top && taken.some((o) => Math.abs(o.x - l.x) < o.half + l.half && Math.abs(o.y - y) < 44)) y -= 46;
        taken.push({ x: l.x, y, half: l.half });
      } else { const side = l.right ? 'right' : 'left'; y = edge[side]; edge[side] += 46; }
      el.dataset.side = seen ? '' : l.right ? 'right' : 'left';
      el.style.transform = seen ? `translate(-50%, -50%) translate(${l.x}px, ${y}px)` : l.right ? `translate(${w - 12}px, ${y}px) translate(-100%, -50%)` : `translate(12px, ${y}px) translate(0, -50%)`;
    });
  }

  const calm = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
  /** La vue d'ensemble, telle qu'on l'a laissée en entrant. */
  let above: { eye: Vector3; target: Vector3; room: string } | null = null;

  // Marcher : tant qu'une touche est tenue ou qu'un trajet dure, une image par rafraîchissement ; puis plus rien ne tourne.
  // Les vitesses se comptent en temps, pas en images : la marche est la même sur un ordinateur lent.
  const WALK = 170, ROUTE = 260, CLIMB = 110, TURN = 1.9, TILT = 1.1;
  const KEYS: Record<string, string> = { ArrowUp: 'ahead', KeyW: 'ahead', ArrowDown: 'back', KeyS: 'back', ArrowLeft: 'left', ArrowRight: 'right', KeyA: 'aside', KeyD: 'across', PageUp: 'up', PageDown: 'down' };
  const pressed = new Set<string>();
  const speed = { x: 0, y: 0, turn: 0, tilt: 0 };
  /** Un trajet demandé d'un clic ; `solid` : on s'arrête devant ce qui gêne ; `face` : où regarder en chemin. */
  let route: { path: [number, number][]; solid: boolean; face: number | null; stuck: number; /** L'escalier au bout du trajet. */ then?: Stairs } | null = null;
  /** Ce qui reste à tourner après un clic sur un bouton. */
  const owed = { turn: 0, tilt: 0 };
  let walk = 0, last = 0, pace = 16;
  let coarse = false;
  const apart = (a: number) => Math.atan2(Math.sin(a), Math.cos(a));
  const clampPitch = () => { pitch = Math.min(1.2, Math.max(-1.2, pitch)); };

  // Prendre l'escalier : la hauteur des yeux suit les marches, puis, au ras du plafond, l'image fond et l'autre niveau prend
  // la place (docs/adr/0053-vue-3d.md). Une seule scène à la fois : rien ne garantit que deux niveaux soient alignés.
  let on: Stairs | null = null;
  /** Le cap des marches à l'image d'avant. */
  let bend: number | null = null;
  let crossing: { from: number; to: number; mate: number; dir: 'up' | 'down'; side: number; go: boolean; timer: number } | null = null;
  let veiled = $state(false), said = $state('');
  let quiet = 0;
  function say(text: string) { said = text; clearTimeout(quiet); quiet = window.setTimeout(() => (said = ''), 7000); }
  $effect(() => () => { clearTimeout(quiet); clearTimeout(crossing?.timer); });
  /** Ce que l'escalier ajoute à la hauteur des yeux (cm). */
  const lift = (at: [number, number]) => { const up = on && heightOn(on.ramp, at); return on && up !== null ? up - (on.link.dir === 'up' ? 0 : CEILING) : 0; };
  /** Le milieu des marches, d'une hauteur à l'autre. */
  const along = (c: Stairs, from: number, to: number) => { const n = Math.max(1, Math.ceil(Math.abs(to - from) / 12)); return Array.from({ length: n }, (_, i) => onRamp(c.ramp, from + ((to - from) * (i + 1)) / n).at); };
  const bearing = (c: Stairs, height: number) => (c.link.hidden ? c.facing : onRamp(c.ramp, height).heading + (c.link.dir === 'up' ? 0 : Math.PI));
  /** Prend l'escalier depuis son repère, ou d'un clic sur une marche. */
  function take(c: Stairs) {
    if (!tour || crossing) return;
    if (c.stop) { say(c.stop); return; }
    menu = null;
    if (calm()) { halt(); cross(c, true); return; }
    const from: [number, number] = [camera.position.x / M, camera.position.z / M], up = c.link.dir === 'up', here = on?.link === c.link ? heightOn(c.ramp, from) : null;
    const via: [number, number][] = here !== null || tour.sees(from, c.start) ? [] : [[tour.spots[near].x, tour.spots[near].y]];
    owed.turn = owed.tilt = 0;
    // Un peu au-delà du passage : c'est lui qui arrête le trajet, pas l'inverse.
    route = { path: [...via, ...(here === null ? [c.start] : []), ...(c.link.hidden ? [] : along(c, here ?? (up ? 0 : CEILING), up ? CROSS.up + 15 : CROSS.down - 15))], solid: false, face: c.facing, stuck: 0, then: c };
    move();
  }
  function cross(c: Stairs, go: boolean) {
    if (crossing || c.link.mate === null) return;
    route = null; menu = null;
    crossing = { from: plan.floor, to: c.link.to, mate: c.link.mate, dir: c.link.dir, side: calm() ? 0 : apart(yaw - bearing(c, CROSS[c.link.dir])), go, timer: 0 };
    veiled = true;
    const { to } = crossing;
    crossing.timer = window.setTimeout(() => {
      onfloor(to);
      // Le plan de l'autre niveau ne vient pas : on reste ici, au bord de l'escalier.
      if (crossing) crossing.timer = window.setTimeout(() => { crossing = null; on = null; stand(c); veiled = false; }, 5000);
    }, calm() ? 0 : 170);
  }
  const stand = (c: Stairs) => { camera.position.set(c.start[0] * M, EYE * M, c.start[1] * M); draw(); };
  /** De l'autre côté : sur la même volée, à la même hauteur, tourné comme on marchait. Faux si le plan a changé entre-temps. */
  function land(): boolean {
    const was = crossing;
    if (!was || plan.floor !== was.to || !tour) return false;
    clearTimeout(was.timer);
    crossing = null;
    const c = climbs.find((x) => x.link.stair === was.mate && x.link.to === was.from);
    if (!c) { veiled = false; return false; }
    // En quittant les marches, on se tourne vers la pièce, pas vers le mur d'en face.
    const height = CROSS[was.dir], turned = yaw, clear = heading(tour.spots[nearSpot(tour, ...c.start)], c.facing + Math.PI);
    above = null;
    on = bend = null;
    if (c.link.hidden || calm()) {
      yaw = clear;
      if (calm()) pitch = LEVEL;
      stand(c);
    } else {
      const { at, heading: rise } = onRamp(c.ramp, height);
      on = c;
      yaw = apart(rise + (was.dir === 'up' ? 0 : Math.PI) + was.side);
      camera.position.set(at[0] * M, (EYE + lift(at)) * M, at[1] * M);
      if (was.go) route = { path: [...along(c, height, was.dir === 'up' ? CEILING : 0), c.start], solid: false, face: clear, stuck: 0 };
    }
    const cos = Math.cos(yaw - turned), sin = Math.sin(yaw - turned);
    [speed.x, speed.y] = [speed.x * cos - speed.y * sin, speed.x * sin + speed.y * cos];
    near = nearSpot(tour, camera.position.x / M, camera.position.z / M);
    // Deux images : la première compile et calcule les ombres, derrière le voile.
    requestAnimationFrame(() => requestAnimationFrame(() => { veiled = false; if (route || pressed.size) move(); }));
    return true;
  }

  function move() {
    strolled = true;
    if (!within || walk || crossing) return;
    last = performance.now();
    walk = requestAnimationFrame(tick);
  }
  function halt() {
    cancelAnimationFrame(walk);
    walk = 0; route = null; pressed.clear();
    speed.x = speed.y = speed.turn = speed.tilt = owed.turn = owed.tilt = 0;
    fine();
  }
  /** Une image moins fine tant que la vue bouge, si l'ordinateur ne suit pas ; nette dès l'arrêt. */
  function sharpness(moving: boolean) {
    if (!renderer || !w || !h) return;
    const full = Math.min(2, devicePixelRatio), cap = (pixels: number) => Math.sqrt(pixels / (w * h));
    const ratio = (weak ? (moving ? Math.min(full, cap(MOVING)) : Math.min(2, Math.max(1, cap(RESTING)))) : full) * (moving && coarse ? 0.6 : 1);
    if (renderer.getPixelRatio() !== ratio) renderer.setPixelRatio(ratio);
  }
  function fine() { coarse = false; sharpness(false); }
  function follow(gone: number) {
    pace += (Math.min(200, gone) - pace) * 0.15;
    if (pace > 36) coarse = true;
  }
  function tick(now: number) {
    walk = 0;
    if (!within || !tour || crossing) return;
    const gone = Math.max(1, now - last), dt = Math.min(0.1, gone / 1000), smooth = calm() ? 1 : 1 - Math.exp(-dt / 0.11);
    last = now;
    follow(gone);
    unaim();
    const axis = (a: string, b: string) => Number(pressed.has(a)) - Number(pressed.has(b));
    let vx = 0, vy = 0, x = camera.position.x / M, y = camera.position.z / M;
    const ahead = axis('ahead', 'back'), side = axis('across', 'aside');
    if (ahead || side) {
      const k = (on ? CLIMB : WALK) / Math.hypot(ahead, side);
      vx = (Math.cos(yaw) * ahead - Math.sin(yaw) * side) * k; vy = (Math.sin(yaw) * ahead + Math.cos(yaw) * side) * k;
    } else if (route) {
      const [tx, ty] = route.path[0], d = Math.hypot(tx - x, ty - y), end = route.path.length === 1;
      const fast = on ? CLIMB : ROUTE, k = end ? Math.min(fast, d * 4 + 12) : fast;
      if (d > 0.01) { vx = ((tx - x) / d) * k; vy = ((ty - y) / d) * k; }
      if (route.face !== null) {
        // Sur les marches, on regarde où elles vont, un peu plus bas en descendant.
        const up = on && heightOn(on.ramp, [x, y]), climbing = on && up !== null ? onRamp(on.ramp, up).heading : null;
        const rising = climbing === null || vx * Math.cos(climbing) + vy * Math.sin(climbing) >= 0, face = climbing === null ? route.face : climbing + (rising ? 0 : Math.PI);
        yaw += apart(face - yaw) * (1 - Math.exp(-dt / 0.3)); pitch += (LEVEL - (rising ? 0 : 0.3) - pitch) * (1 - Math.exp(-dt / 0.4));
      }
    }
    speed.x += (vx - speed.x) * smooth; speed.y += (vy - speed.y) * smooth;
    speed.turn += (axis('right', 'left') * TURN - speed.turn) * smooth;
    speed.tilt += (axis('up', 'down') * TILT - speed.tilt) * smooth;
    const dx = speed.x * dt, dy = speed.y * dt, toward = climbs.find((c) => entering(c, x, y, speed.x, speed.y));
    if (toward && !toward.stop && (!route || route.solid || route.then === toward)) on = toward;
    else if (toward?.stop && !route && said !== toward.stop) say(toward.stop);
    else if (on && !toward && heightOn(on.ramp, [x, y]) === null) on = null;
    const [nx, ny] = route && !route.solid ? [x + dx, y + dy] : on ? stride(on.blocks, [x, y], dx, dy, on.wide) : stride(tour.blocks, [x, y], dx, dy);
    if (route) {
      const [tx, ty] = route.path[0], end = route.path.length === 1;
      route.stuck = Math.hypot(nx - x, ny - y) < 0.2 * Math.hypot(dx, dy) ? route.stuck + dt : 0;
      if (Math.hypot(tx - nx, ty - ny) < (end ? 2 : 14)) route.path.shift();
      if (!route.path.length || route.stuck > 0.25) {
        const c = route.then;
        route = null;
        if (c) { cross(c, true); return; }
      }
    }
    camera.position.set(nx * M, (EYE + lift([nx, ny])) * M, ny * M);
    const height = on && heightOn(on.ramp, [nx, ny]);
    // Dans un virage, avancer suffit : on tourne avec les marches.
    const bearing = on && height !== null ? onRamp(on.ramp, height).heading : null;
    if (ahead && bearing !== null && bend !== null) owed.turn += apart(bearing - bend);
    bend = bearing;
    if (on && height !== null && (on.link.dir === 'up' ? height >= CROSS.up : height <= CROSS.down)) { const c = on, asked = !!route; render(); cross(c, asked); return; }
    const part = calm() ? 1 : 1 - Math.exp(-dt / 0.09), turn = owed.turn * part, tilt = owed.tilt * part;
    owed.turn -= turn; owed.tilt -= tilt;
    yaw += speed.turn * dt + turn; pitch += speed.tilt * dt + tilt;
    clampPitch();
    near = nearSpot(tour, nx, ny);
    const still = !pressed.size && !route && Math.hypot(speed.x, speed.y) < 2 && Math.abs(speed.turn) < 0.01 && Math.abs(speed.tilt) < 0.01 && Math.abs(owed.turn) + Math.abs(owed.tilt) < 0.002;
    if (still) { speed.x = speed.y = speed.turn = speed.tilt = 0; fine(); } else sharpness(true);
    render();
    if (!still) walk = requestAnimationFrame(tick);
  }

  /** Entre dans la pièce cadrée, sinon dans la première. Faux si aucune pièce ne s'y prête. */
  export const enterHere = () => within || enterRoom(Number(room) || undefined);
  /** Entre dans une pièce, ou passe à une autre par la liste : aussitôt, tourné vers le plus dégagé. */
  export function enterRoom(id?: number): boolean {
    if (!controls || !plan.rooms.length) return false;
    above ??= { eye: camera.position.clone(), target: controls.target.clone(), room };
    controls.enabled = false;
    within = true;
    halt();
    on = null;
    const spots = tour!.spots;
    if (!spots.length) { above = null; within = false; controls.enabled = true; return false; }
    near = Math.max(0, spots.findIndex((s) => s.room === id));
    yaw = spots[near].look; pitch = LEVEL;
    camera.position.set(spots[near].x * M, EYE * M, spots[near].y * M);
    draw();
    return true;
  }
  /** Va jusqu'à un passage, par la porte s'il y en a une ; d'un coup si le système demande moins de mouvement. */
  function go(way: Way) {
    if (!tour) return;
    const to = tour.spots[way.to], from: [number, number] = [camera.position.x / M, camera.position.z / M], first = way.door ?? [to.x, to.y];
    // Sur les marches, on revient d'abord au bord de l'escalier.
    const height = on && heightOn(on.ramp, from), off: [number, number][] = on && height !== null ? [...along(on, height, on.link.dir === 'up' ? 0 : CEILING), on.start] : [];
    const via: [number, number][] = [...off, ...(tour.sees(off.at(-1) ?? from, first) ? [] : [[tour.spots[near].x, tour.spots[near].y] as [number, number]])];
    // On garde le cap en avançant dans la pièce ; en passant une porte, on se tourne vers ce qu'elle ouvre.
    const face = way.door ? heading(to, Math.atan2(to.y - way.door[1], to.x - way.door[0])) : null;
    if (calm()) {
      halt();
      on = null;
      camera.position.set(to.x * M, EYE * M, to.y * M);
      near = way.to;
      if (face !== null) { yaw = face; pitch = LEVEL; }
      draw();
      return;
    }
    owed.turn = owed.tilt = 0;
    route = { path: [...via, ...(way.door ? [way.door] : []), [to.x, to.y]], solid: false, face, stuck: 0 };
    move();
  }
  /** Sort de la pièce et retrouve la vue d'ensemble. Faux si on y était déjà : Échap ramène alors au plan. */
  export function leave(): boolean {
    if (menu) { closeMenu(); return true; }
    if (!within || !controls) return false;
    halt();
    clearTimeout(crossing?.timer);
    crossing = on = null;
    veiled = false; said = '';
    within = false;
    controls.enabled = true;
    // Arrivé par l'escalier, on n'a jamais vu ce niveau d'en haut : on le montre en entier.
    if (above) { camera.position.copy(above.eye); controls.target.copy(above.target); controls.update(); room = above.room; } else { camera.fov = FOV; camera.updateProjectionMatrix(); fit(); }
    above = null;
    draw();
    return true;
  }
  function walkTo(to: [number, number]) {
    if (!calm()) { route = { path: [to], solid: true, face: null, stuck: 0 }; move(); return; }
    // Moins de mouvement : on y est d'un coup, arrêté devant ce qui gêne.
    let at: [number, number] = [camera.position.x / M, camera.position.z / M];
    for (let i = 0; i < 400; i++) {
      const dx = to[0] - at[0], dy = to[1] - at[1], d = Math.hypot(dx, dy), step = Math.min(5, d);
      if (d < 2) break;
      const next = stride(tour!.blocks, at, (dx / d) * step, (dy / d) * step);
      if (Math.hypot(next[0] - at[0], next[1] - at[1]) < step * 0.2) break;
      at = next;
    }
    halt();
    on = null; strolled = true;
    camera.position.set(at[0] * M, EYE * M, at[1] * M);
    near = nearSpot(tour!, ...at);
    draw();
  }
  function look(turn: number, tilt = 0) {
    owed.turn += turn; owed.tilt += tilt;
    if (route) route.face = null;
    move();
  }
  /** Un pas, pour qui active le bouton au clavier ; à la souris ou au doigt, le bouton se tient enfoncé. */
  function step(e: MouseEvent, dir: 1 | -1) {
    if (e.detail) return;
    route = { path: [[camera.position.x / M + Math.cos(yaw) * 70 * dir, camera.position.z / M + Math.sin(yaw) * 70 * dir]], solid: true, face: null, stuck: 0 };
    move();
  }
  function press(what: string) { route = null; pressed.add(what); move(); }
  function lens(k: number) {
    camera.fov = Math.min(75, Math.max(30, camera.fov * k));
    camera.updateProjectionMatrix();
    draw();
  }
  let held: { x: number; y: number } | null = null, button = '';
  function drag(e: PointerEvent) {
    if (!within || !held) return;
    // Le point saisi reste sous la main, comme dans une photo qu'on fait tourner.
    const k = ((camera.fov * Math.PI) / 180) / Math.max(1, h);
    yaw -= (e.clientX - held.x) * k; pitch += (e.clientY - held.y) * k;
    clampPitch();
    if (route) route.face = null;
    held = { x: e.clientX, y: e.clientY };
    unaim();
    draw();
  }
  function release() { held = null; if (button) { pressed.delete(button); button = ''; } }
  // `code` est la place de la touche : ZQSD sur un clavier belge ou français, WASD ailleurs, sans réglage.
  function keydown(e: KeyboardEvent) {
    const what = KEYS[e.code];
    if (!within || posed || !what || e.ctrlKey || e.metaKey || e.altKey || /^(INPUT|SELECT|TEXTAREA)$/.test((e.target as Element).tagName)) return;
    e.preventDefault();
    if (!e.repeat) press(what);
  }
  function keyup(e: KeyboardEvent) { if (KEYS[e.code]) pressed.delete(KEYS[e.code]); }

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
      bare = true;
      render();
      g.drawImage(renderer.domElement, 0, 0, page.width, page.height);
    } finally {
      renderer.setPixelRatio(ratio);
      bare = false;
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

  /** Vrai le temps de l'album : la vue ne se dessine plus d'elle-même. */
  let shooting = false;
  /** Les images de l'annexe du dossier, une à une : le niveau de jour, puis chaque pièce de jour et, si elle a une lampe, de
   *  nuit. Rien de ce qui est posé à l'écran n'y paraît. À appeler sur une vue montée pour cela : elle ne revient pas à
   *  l'état d'avant. Rend la main entre deux images. */
  // Le travail est coupé en morceaux courts, `pause` entre chacun : on continue à se servir de l'application pendant ce temps.
  export async function album(onshot: (shot: { room: number | null; night: boolean; lit: boolean; data: string }) => void, stopped: () => boolean, pause: (heavy?: boolean) => Promise<void>): Promise<boolean> {
    const page = document.createElement('canvas'), g = page.getContext('2d');
    if (!renderer || !controls || !g) return false;
    const wide = 1600, high = 1000;
    page.width = wide; page.height = high;
    shooting = true;
    const gone = () => stopped() || !renderer;
    /** Faux : on a demandé d'arrêter. */
    const shot = async (room: number | null, dark: boolean, shift = 0): Promise<boolean> => {
      camera.aspect = wide / high;
      camera.updateProjectionMatrix(); camera.updateMatrixWorld();
      // L'image glisse, l'œil reste à l'horizontale : les murs restent droits, comme en photo d'architecture.
      camera.projectionMatrix.elements[9] = -shift; camera.projectionMatrixInverse.copy(camera.projectionMatrix).invert();
      if (within) relight();
      renderer!.shadowMap.needsUpdate = true;
      cutWalls();
      // Préparées par la carte graphique pendant ce temps ; demandées au moment de dessiner, elles figeraient l'écran des secondes.
      await Promise.race([renderer!.compileAsync(scene, camera), new Promise((done) => setTimeout(done, 8000))]);
      await pause(true);
      if (gone()) return false;
      if (posed !== 'day') { expose(); await pause(true); if (gone()) return false; }
      renderer!.setPixelRatio(weak ? 1.5 : 2);
      renderer!.setSize(wide, high, false);
      renderer!.render(scene, camera);
      renderer!.toneMappingExposure = 1;
      g.fillStyle = '#ffffff'; g.fillRect(0, 0, wide, high);
      g.imageSmoothingQuality = 'high';
      g.drawImage(renderer!.domElement, 0, 0, wide, high);
      const lit = posed === 'lit', blob = await new Promise<Blob | null>((done) => page.toBlob(done, 'image/jpeg', 0.85));
      if (!blob) throw new Error('jpeg');
      const data = await new Promise<string>((done, fail) => { const r = new FileReader(); r.onload = () => done(r.result as string); r.onerror = () => fail(r.error); r.readAsDataURL(blob); });
      onshot({ room, night: dark, lit, data: data.split(',')[1] });
      await pause();
      return !gone();
    };
    posed = 'day'; within = false; flushSync();
    fit(); fill(wide / high);
    if (!await shot(null, false)) return false;
    if (!plan.rooms.length) return true;
    within = true; controls.enabled = false; flushSync();
    const sunny = new Set(map ? outside(map, built.prisms).map((p) => roomAt(map!, (p.a[0] + p.b[0]) / 2 + p.inward[0] * 35, (p.a[1] + p.b[1]) / 2 + p.inward[1] * 35)) : []), open = map ? opened(map) : [];
    for (const r of plan.rooms) {
      const floor = tour?.floors.find((f) => f.room === r.id), find = floor && photoSteps(built, floor, wide / high, isLamp);
      let step = find?.next();
      for (let until = performance.now() + 8; find && !step!.done; step = find.next()) if (performance.now() > until) {
        await pause();
        if (gone()) return false;
        until = performance.now() + 8;
      }
      const at = step?.done ? step.value : null;
      // Une pièce que rien ne ferme n'a pas de sol, donc pas de bonne place.
      if (!at) continue;
      const lamped = !!map && lamps.some((l) => map!.areas[roomAt(map!, l.x, l.y)]?.room === r.id);
      // Sans fenêtre, ni dans la pièce ni dans celles ouvertes sur elle, jour et nuit se ressemblent : une seule image, lampes allumées.
      const own = map ? map.areas.findIndex((a) => a.room === r.id) : -1, around = [own, ...(open[own] ?? [])];
      const blind = lamped && !around.some((i) => sunny.has(i));
      litRooms = around;
      for (const dark of lamped && !blind ? [false, true] : [false]) {
        posed = dark ? 'night' : blind ? 'lit' : 'day'; near = nearSpot(tour!, at.x, at.y); flushSync();
        camera.fov = at.fov; yaw = at.look; pitch = 0;
        camera.position.set(at.x * M, at.eye * M, at.y * M);
        camera.lookAt(camera.position.x + Math.cos(yaw), camera.position.y, camera.position.z + Math.sin(yaw));
        if (!await shot(r.id, dark, at.shift)) return false;
      }
    }
    return true;
  }
  /** La clarté (linéaire) visée pour ce qu'il y a de plus clair, sauf les lampes elles-mêmes. */
  const BRIGHT = 0.52;
  /** Règle la pose comme un appareil photo : les parties claires restent sous le blanc, une pièce sombre remonte un peu. */
  function expose() {
    const c = document.createElement('canvas'), g = c.getContext('2d', { willReadFrequently: true });
    if (!g || !renderer) return;
    c.width = 64; c.height = 40;
    // Une vignette suffit pour mesurer : l'image entière ne se calcule qu'une fois.
    renderer.setPixelRatio(1); renderer.setSize(160, 100, false);
    let k = 1;
    for (let i = 0; i < 4; i++) {
      renderer.toneMappingExposure = k;
      renderer.render(scene, camera);
      g.drawImage(renderer.domElement, 0, 0, 64, 40);
      const d = g.getImageData(0, 0, 64, 40).data, light: number[] = [];
      for (let j = 0; j < d.length; j += 4) light.push(((0.2126 * d[j] + 0.7152 * d[j + 1] + 0.0722 * d[j + 2]) / 255) ** 2.2);
      light.sort((a, b) => a - b);
      k = Math.min(1.5, Math.max(0.25, k * Math.min(2, Math.max(0.5, BRIGHT / Math.max(0.01, light[Math.floor(light.length * 0.85)])))));
    }
    renderer.toneMappingExposure = k;
  }
  /** Le niveau entier, au plus grand dans l'image : on centre ce que l'œil voit, puis on s'approche. */
  function fill(aspect: number) {
    const { x0, y0, x1, y1 } = built.box, c = controls!;
    camera.fov = FOV; camera.aspect = aspect;
    for (let i = 0; i < 12; i++) {
      camera.updateProjectionMatrix(); camera.updateMatrixWorld();
      const p = [x0, x1].flatMap((x) => [y0, y1].flatMap((y) => [0, CEILING].map((z) => new Vector3(x * M, z * M, y * M).project(camera))));
      const l = Math.min(...p.map((v) => v.x)), r = Math.max(...p.map((v) => v.x)), b = Math.min(...p.map((v) => v.y)), top = Math.max(...p.map((v) => v.y));
      const reach = Math.tan((camera.fov * Math.PI) / 360) * camera.position.distanceTo(c.target);
      const move = new Vector3().setFromMatrixColumn(camera.matrixWorld, 0).multiplyScalar(((l + r) / 2) * reach * aspect).add(new Vector3().setFromMatrixColumn(camera.matrixWorld, 1).multiplyScalar(((b + top) / 2) * reach));
      const from = camera.position.clone().sub(c.target).multiplyScalar(Math.max(r - l, top - b) / 2 / 0.92);
      c.target.add(move); camera.position.copy(c.target).add(from); camera.lookAt(c.target);
    }
  }

  /** Les boutons de la barre d'état, à la même place que sur le plan. */
  export const zoom = (k: number) => (within ? lens(k) : orbit(0, 0, k));
  export const whole = () => fit();
  /** Tout le niveau dans la vue, d'en haut et de biais. */
  function fit() {
    frameBox(built.box, WHOLE.phi, WHOLE.theta, WHOLE.near);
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

  const TURN_LEFT = 'M4 5v5h5M4.6 10A8 8 0 1 1 5 15.5', TURN_RIGHT = 'M20 5v5h-5M19.4 10A8 8 0 1 0 19 15.5', UP = 'M12 19V5M6 11l6-6 6 6', DOWN = 'M12 5v14M6 13l6 6 6-6';
  /** Les flèches du petit plan : tourner et incliner la vue d'en haut ; pendant la visite, tourner et marcher. */
  const moves = $derived(within ? [
    { icon: TURN_LEFT, name: 'house.lookLeft' as const, onclick: () => look(-0.5) },
    { icon: UP, name: 'house.ahead' as const, onclick: (e: MouseEvent) => step(e, 1), onpress: () => press((button = 'ahead')) },
    { icon: DOWN, name: 'house.back1' as const, onclick: (e: MouseEvent) => step(e, -1), onpress: () => press((button = 'back')) },
    { icon: TURN_RIGHT, name: 'house.lookRight' as const, onclick: () => look(0.5) },
  ] : [
    { icon: TURN_LEFT, name: 'house.left' as const, onclick: () => orbit(-0.4, 0) },
    { icon: UP, name: 'house.up' as const, onclick: () => orbit(0, -0.2) },
    { icon: DOWN, name: 'house.down' as const, onclick: () => orbit(0, 0.2) },
    { icon: TURN_RIGHT, name: 'house.right' as const, onclick: () => orbit(0.4, 0) },
  ]);
  let downAt = { x: 0, y: 0 };
  function click(e: MouseEvent) {
    if (!canvas || Math.hypot(e.clientX - downAt.x, e.clientY - downAt.y) > 4) return;
    // Le survol nomme un petit appareil : le clic choisit celui-là, même un peu à côté.
    if (tip) { const { id } = tip; tip = null; touch(id); return; }
    const r = canvas.getBoundingClientRect(), k = w / Math.max(1, r.width), x = (e.clientX - r.left) * k, y = (e.clientY - r.top) * k;
    const hit = strike(x, y), item = hit?.object.userData.item as number | undefined;
    if (within && item === undefined) {
      const way = exitAt(hit, x, y);
      if (way) { unaim(); if ('link' in way) take(way); else go(way); return; }
      // Ailleurs au sol : on y marche, et on s'arrête devant ce qui gêne.
      if (hit && hit.point.y < 0.1 && selected === null) { unaim(); walkTo([hit.point.x / M, hit.point.z / M]); return; }
    }
    touch(item ?? null);
  }

  $effect(() => {
    const el = canvas;
    if (!el) return;
    return untrack(() => {
      const lost = (e: Event) => { e.preventDefault(); failed = true; };
      try {
        weak = unaided();
        renderer = new WebGLRenderer({ canvas: el, antialias: !weak, alpha: true });
      } catch {
        failed = true;
        return;
      }
      renderer.shadowMap.enabled = true;
      renderer.shadowMap.type = weak ? BasicShadowMap : PCFShadowMap;
      renderer.shadowMap.autoUpdate = false;
      sun.castShadow = true;
      sun.shadow.autoUpdate = false;
      light(built.box);
      buildPool();
      sun.shadow.mapSize.set(2048, 2048);
      sun.shadow.normalBias = 0.03;
      sun.shadow.radius = 3;
      sun.shadow.intensity = 0.55;
      scene.add(ambient, lights, sun, sun.target, shell, decor, objects, indoor);
      for (const m of [...Object.values(matter)]) m.side = DoubleSide;
      controls = new OrbitControls(camera, el);
      // Le gauche déplace la vue, comme sur le plan ; le droit la tourne.
      controls.mouseButtons = { LEFT: MOUSE.PAN, MIDDLE: MOUSE.DOLLY, RIGHT: MOUSE.ROTATE };
      controls.maxPolarAngle = 1.5;
      // On s'approche de ce que la souris montre, en glissant au ras du sol, et on s'arrête avant d'entrer dans les murs.
      controls.minDistance = 2.5;
      controls.zoomToCursor = true;
      controls.screenSpacePanning = false;
      controls.addEventListener('change', () => { room = 'free'; draw(); });
      el.addEventListener('webglcontextlost', lost);
      return () => {
        cancelAnimationFrame(frame);
        cancelAnimationFrame(walk);
        clearTimeout(rest);
        frame = 0;
        el.removeEventListener('webglcontextlost', lost);
        controls?.dispose();
        clear(shell, true);
        clear(decor, true);
        clear(indoor, true);
        if (park) uproot(park, new Set(shapes.values()));
        for (const m of Object.values(outdoor)) { m.map?.dispose(); m.dispose(); }
        clear(objects, false);
        sun.dispose();
        for (const s of pool) s.light.dispose();
        pool = [];
        for (const o of halos.splice(0)) o.sprite.material.dispose();
        for (const h of hazes) h.dispose(); hazes = []; hazed = '';
        lights.clear();
        roomLight.map.value?.dispose();
        dayLight.map.value?.dispose();
        for (const m of glows.values()) m.dispose();
        for (const m of Object.values(floorings)) { m.map?.dispose(); m.dispose(); }
        for (const g of shapes.values()) g.dispose();
        for (const m of [...Object.values(matter), ...ghosts.values(), ...Object.values(skins), plaster, lawn, picked, followed, joined, faint]) m.dispose();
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
    renderer.setSize(w, h, false);
    sharpness(false);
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
    const ground = floorMesh({ rects: cut(yard ? yard.indoors : [[x0 - edge, y0 - edge, x1 + edge, y1 + edge]], now.wells) }, -0.005, matter.ground);
    ground.receiveShadow = true;
    shell.add(ground);
    for (const o of [...now.floors.map((f) => floorMesh({ ...f, rects: cut(f.rects, now.wells) })), ...now.pieces.map(furniture)]) decor.add(o);
    light(now.box);
    if (now.things.length) objects.add(...now.things.map(object));
    draw();
  });

  $effect(() => {
    const now = yard, inHouse = within;
    if (!canvas || !now) return;
    const made = (park = garden(now, outdoor, inHouse, built.wells, (name) => Object.entries(MODELS[name]).map(([skin, part]) => [skin, shape(name, skin, part)]), weak ? 0.45 : 1));
    scene.add(made.soil, made.plants, made.sky);
    sun.shadow.needsUpdate = true;
    draw();
    return () => { scene.remove(made.soil, made.plants, made.sky); uproot(made, new Set(shapes.values())); park = null; draw(); };
  });
  // La nuit, pas de ciel, et les plantes ne se dessinent pas dans l'ombre de chaque lampe : trop loin pour s'y voir.
  $effect(() => {
    void yard; void within; void built;
    const dark = within && night;
    if (!park) return;
    park.sky.visible = !dark;
    for (const g of park.plants.children) for (const m of g.children) m.castShadow = !dark;
  });

  let floor: number | undefined;
  // Le cadrage repart du niveau entier quand on change de niveau, pas quand on modifie un élément.
  $effect(() => {
    void plan.floor;
    if (w && h && canvas) untrack(() => {
      if (floor === plan.floor) return;
      floor = plan.floor;
      menu = null;
      if (land()) return;
      // Un autre niveau, choisi dans la liste pendant la visite : elle continue là-bas.
      const inside = within;
      leave();
      fit();
      if (enter === 'any' || inside) enterRoom();
      else if (enter !== null && plan.rooms.some((r) => r.id === enter)) enterRoom(enter);
    });
  });

  // --- L'éclairage pendant la visite : jour ou nuit, lampes allumées, menu des interrupteurs. Un aperçu, pas une étude.
  let busy = $state(false);
  const darkness = new Color('#0b111c');
  /** Pendant l'album du dossier : toutes les lampes, aucune, ou celles de `litRooms` (`lit`, de jour), à pleine puissance,
   *  quel que soit l'essai en cours. */
  let posed = $state<'day' | 'lit' | 'night' | null>(null), litRooms = $state.raw<number[]>([]);
  const night = $derived(posed ? posed === 'night' : wish.night);
  /** Un lux, dans l'unité de la scène : l'œil s'habitue, une lampe se voit bien moins en plein jour. */
  const lux = $derived(night || posed === 'lit' ? 1 / 22 : 1 / 200);
  // Un filtre ou la sélection ne changent pas ce qui éclaire : toutes les lampes du niveau, pas seulement celles montrées.
  const points = $derived(new Map<number, Point>(doc.circuits.flatMap((c) => c.branches.flatMap((b) => b.items.map((p) => [p.id, p] as const)))));
  const lamps = $derived(within ? plan.items.flatMap((i) => { const l = lamp(thing(i), i.what.t === 'point' ? points.get(i.what.point) : undefined); return l && i.what.t === 'point' ? [{ ...l, point: i.what.point }] : []; }) : []);
  const levels = $derived(new Map(posed ? [] : trial?.dimmed.map((d) => [d.point, d.percent])));
  const powered = $derived(new Set(trial?.on));
  const lit = $derived(posed ? (posed === 'night' ? lamps : posed === 'lit' ? lamps.filter((l) => litRooms.includes(roomAt(map!, l.x, l.y))) : []) : lamps.filter((l) => powered.has(l.point)));
  /** Les lampes allumées et leur niveau, par symbole. */
  const glowing = $derived(new Map(lit.map((l) => [l.id, { level: levels.get(l.point) ?? 100, kelvin: l.kelvin }])));
  const map = $derived(tour ? ground(tour.floors, built.prisms) : null);
  $effect(() => { onlight(within); });
  $effect(() => () => onlight(false));

  /** Le verre d'une lampe : pâle éteint, de la teinte de la lampe allumé. Une matière par teinte et par niveau. */
  const glows = new Map<string, MeshLambertMaterial>();
  function glow(item: number): MeshLambertMaterial {
    const on = glowing.get(item), step = on ? Math.ceil(on.level / 10) : 0, key = on ? on.kelvin + ':' + step : '';
    let m = glows.get(key);
    if (!m) {
      m = paint(on ? '#ffffff' : '#d9d7d0');
      if (on) { const [r, g, b] = tint(on.kelvin), k = 0.35 + 0.65 * flux(step * 10); m.emissive.setRGB(r * k, g * k, b * k); }
      glows.set(key, m);
    }
    return m;
  }

  /** De vraies sources, en nombre fixe : changer de lampe ne recompile rien. Chacune ne recalcule son ombre qu'en changeant de place. */
  let pool: { light: SpotLight | PointLight; id: number | null; at: string }[] = [];
  function buildPool() {
    const make = (light: SpotLight | PointLight) => {
      light.visible = false; light.intensity = 0; light.decay = 2;
      light.castShadow = true;
      light.shadow.autoUpdate = false;
      light.shadow.mapSize.setScalar(weak ? 256 : 512);
      light.shadow.camera.near = 0.04; light.shadow.camera.far = 14;
      light.shadow.bias = -0.002; light.shadow.normalBias = 0.02; light.shadow.radius = 3;
      lights.add(light);
      if (light instanceof SpotLight) lights.add(light.target);
      return { light, id: null, at: '' };
    };
    const [round, beam] = weak ? [2, 2] : [6, 5];
    pool = [...Array.from({ length: round }, () => make(new PointLight())), ...Array.from({ length: beam }, () => make(new SpotLight()))];
  }
  /** L'éblouissement autour d'une ampoule allumée : là où l'œil est dans sa lumière, presque rien ailleurs. */
  const halos: { sprite: Sprite; lamp: Lamp; x: number; y: number; z: number; full: number }[] = [];
  let hazes: CanvasTexture[] = [], hazed = '';
  function dazzle() {
    const key = within ? night + '|' + lit.map((l) => [l.id, l.x, l.y, l.height, l.kelvin, glowing.get(l.id)?.level].join(':')).join() : '';
    if (key === hazed) return;
    hazed = key;
    for (const o of halos.splice(0)) { lights.remove(o.sprite); o.sprite.material.dispose(); }
    if (!key) return;
    // Le second sert aux tubes : sans point brillant, pour ne pas y dessiner des ampoules.
    if (!hazes.length) hazes = [[[0, 1], [0.12, 0.55], [0.3, 0.2], [0.6, 0.05], [1, 0]], [[0, 0.3], [0.3, 0.18], [0.6, 0.06], [1, 0]]].map((steps) => {
      const c = document.createElement('canvas'), g = c.getContext('2d')!;
      c.width = c.height = 128;
      const r = g.createRadialGradient(64, 64, 0, 64, 64, 64);
      for (const [at, v] of steps) r.addColorStop(at, `rgba(255,255,255,${v})`);
      g.fillStyle = r; g.fillRect(0, 0, 128, 128);
      return new CanvasTexture(c);
    });
    for (const l of lit) {
      const [r, g, b] = tint(l.kelvin), places = l.line ? [-0.9, -0.6, -0.3, 0, 0.3, 0.6, 0.9].map((k) => [l.line!.x * k, 0, l.line!.y * k]) : l.shape?.up ? [[0, 9, 0], [0, -9, 0]] : [[0, 0, 0]];
      for (const [x, up, z] of places) {
        const sprite = new Sprite(new SpriteMaterial({ map: hazes[l.line ? 1 : 0], blending: AdditiveBlending, depthWrite: false, transparent: true }));
        sprite.material.color.setRGB(r, g, b);
        sprite.scale.setScalar(l.line ? 0.4 : 0.5);
        lights.add(sprite);
        halos.push({ sprite, lamp: l, x: (l.x + x) * M, y: (l.height + up) * M, z: (l.y + z) * M, full: (night ? 0.8 : 0.25) * Math.sqrt(flux(glowing.get(l.id)?.level ?? 100)) / (l.line ? 2 : 1) });
      }
    }
  }
  /** À chaque image : le halo passe un peu devant sa lampe, pour ne pas être coupé par le mur ou le plafond qui la porte. */
  function shine() {
    for (const o of halos) {
      const dx = camera.position.x - o.x, dy = camera.position.y - o.y, dz = camera.position.z - o.z, far = Math.hypot(dx, dy, dz) || 1, k = Math.min(0.12, far / 2) / far;
      o.sprite.position.set(o.x + dx * k, o.y + dy * k, o.z + dz * k);
      o.sprite.material.opacity = o.full * (0.12 + 0.88 * toward(o.lamp, dx / far, dz / far, -dy / far));
    }
  }

  let shown3 = '';
  function relight() {
    if (!renderer || !pool.length) return;
    dazzle(); shine();
    const on = within && !!lit.length && !!map;
    for (const s of pool) if (s.light.visible !== on) s.light.visible = on;
    if (!on) { if (shown3) { shown3 = ''; roomLight.box.value.set(1e6, 1e6, 1, 1); } return; }
    const eye = { x: camera.position.x / M, y: camera.position.z / M };
    const round = pool.filter((s) => s.light instanceof PointLight).length, best = pick(lit, map!, eye, { round, beam: pool.length - round });
    const all = lit.map((l) => ({ lamp: l, level: glowing.get(l.id)?.level ?? 100 })), eyes = adapt(map!, all);
    const chosen = new Set(best.map((l) => l.id));
    for (const s of pool) if (s.id === null || !chosen.has(s.id)) { s.id = null; s.light.intensity = 0; }
    for (const l of best) {
      const s = pool.find((x) => x.id === l.id) ?? pool.find((x) => x.id === null && x.light instanceof SpotLight === !!l.beam);
      if (!s) continue;
      s.id = l.id;
      const [r, g, b] = tint(l.kelvin), at = [l.x, l.y, l.height, l.aim.x, l.aim.y, l.beam, l.line?.x, l.line?.y].join();
      s.light.color.setRGB(r, g, b);
      s.light.intensity = candela(l) * flux(glowing.get(l.id)?.level ?? 100) * lux * (eyes[roomAt(map!, l.x, l.y)] ?? 1);
      if (s.at === at) continue;
      s.at = at;
      s.light.position.set(l.x * M, l.height * M, l.y * M);
      if (s.light instanceof PointLight) {
        const i = pool.indexOf(s), { down, up = [2, 3], inner = 0 } = l.shape ?? { down: [-3, -2] };
        lampAxis.value[i].set((l.line?.x ?? 0) * M, 0, (l.line?.y ?? 0) * M, inner * M);
        lampCone.value[i].set(down[0], down[1], up[0], up[1]);
        // Un tube fait des ombres bien plus floues qu'une ampoule.
        s.light.shadow.radius = l.line ? 9 : 3;
      }
      if (s.light instanceof SpotLight) {
        s.light.target.position.set(l.x * M + l.aim.x, l.height * M - l.aim.down, l.y * M + l.aim.y);
        s.light.angle = (l.beam * Math.PI) / 360; s.light.penumbra = 1;
      }
      s.light.shadow.needsUpdate = true;
      renderer.shadowMap.needsUpdate = true;
    }
    // Sans carte graphique, elles s'étalent au sol avec la lumière renvoyée : chaque source se paie à chaque pixel.
    const extra = weak ? [] : pick(lit.filter((l) => !chosen.has(l.id)), map!, eye, { round: MORE / 2, beam: MORE / 2 }).filter((l) => roomAt(map!, l.x, l.y) >= 0);
    more.moreCount.value = extra.length;
    extra.forEach((l, i) => {
      const at = roomAt(map!, l.x, l.y), open = opened(map!)[at], { down, up = [2, 3], inner = 0 } = l.shape ?? { down: [-3, -2] };
      const power = candela(l) * flux(glowing.get(l.id)?.level ?? 100) * lux * (eyes[at] ?? 1), [r, g, b] = tint(l.kelvin);
      more.morePlace.value[i].set(l.x * M, l.height * M, l.y * M, 0);
      more.moreColor.value[i].set(r * power, g * power, b * power, 0);
      more.moreAxis.value[i].set((l.line?.x ?? 0) * M, 0, (l.line?.y ?? 0) * M, inner * M);
      more.moreCone.value[i].set(down[0], down[1], up[0], up[1]);
      more.moreAim.value[i].set(l.aim.x, -l.aim.down, l.aim.y, l.beam ? Math.cos((l.beam * Math.PI) / 360) : -2);
      more.moreRoom.value[i].set(at + 1, ...[0, 1, 2].map((k) => (open[k] ?? -99) + 1) as [number, number, number]);
      chosen.add(l.id);
    });
    // La lumière renvoyée ne dépend que de ce qui est allumé, pas de l'endroit où l'on marche, sauf pour une lampe qui
    // change de rang.
    const now = lux + '|' + lit.map((l) => l.id + ':' + l.kelvin + ':' + l.lumens + ':' + (glowing.get(l.id)?.level ?? 100) + (chosen.has(l.id) ? 'd' : '')).join();
    if (now === shown3 && bounced === map) return;
    shown3 = now; bounced = map;
    const g = map!, rooms = owners(g), values = bounce(g, all.map((l) => ({ ...l, direct: chosen.has(l.lamp.id) })));
    const data = new Uint16Array(g.cols * g.rows * 4);
    for (let i = 0; i < g.cols * g.rows; i++) {
      for (let k = 0; k < 3; k++) data[i * 4 + k] = DataUtils.toHalfFloat(Math.min(60000, values[i * 3 + k] * lux));
      data[i * 4 + 3] = DataUtils.toHalfFloat(rooms[i]);
    }
    roomLight.map.value?.dispose();
    const texture = new DataTexture(data, g.cols, g.rows);
    texture.type = HalfFloatType; texture.minFilter = texture.magFilter = LinearFilter; texture.needsUpdate = true;
    roomLight.map.value = texture;
    roomLight.box.value.set(g.x0 * M, g.y0 * M, 1 / (g.cols * g.cell * M), 1 / (g.rows * g.cell * M));
  }
  // Refaite quand le plan change, jamais en marchant.
  $effect(() => {
    const g = map;
    if (!g) return;
    const values = daylight(g, built.prisms), data = new Uint16Array(g.cols * g.rows * 4);
    for (let i = 0; i < g.cols * g.rows; i++) for (let k = 0; k < 3; k++) data[i * 4 + k] = DataUtils.toHalfFloat(values[i * 3 + k]);
    dayLight.map.value?.dispose();
    const texture = new DataTexture(data, g.cols, g.rows);
    texture.type = HalfFloatType; texture.minFilter = texture.magFilter = LinearFilter; texture.needsUpdate = true;
    dayLight.map.value = texture;
    dayLight.box.value.set(g.x0 * M, g.y0 * M, 1 / (g.cols * g.cell * M), 1 / (g.rows * g.cell * M));
    draw();
  });
  let bounced: typeof map = null;
  $effect(() => { void lit; void levels; void lux; void map; void near; if (canvas) untrack(() => { relight(); draw(); }); });

  /** Ce qu'on actionne depuis un symbole ; une lampe montre ce qui la commande. */
  const itemRows = (id: number): Row[] => { const i = plan.items.find((x) => x.id === id); return i && trial ? once(rows(i, doc, trial, isLamp(i.name))) : []; };
  let menu = $state<number | null>(null), menuEl = $state<HTMLElement>();
  const menuItem = $derived(menu === null ? undefined : plan.items.find((i) => i.id === menu));
  const menuPoint = $derived(menuItem?.what.t === 'point' && isLamp(menuItem.name) ? points.get(menuItem.what.point) : undefined);
  const menuRows = $derived(menu === null ? [] : itemRows(menu));
  let before: Element | null = null;
  function closeMenu() { menu = null; if (before instanceof HTMLElement && before.isConnected) before.focus(); before = null; draw(); }
  /** Pendant la visite, un interrupteur ou une lampe montre ce qu'on peut en faire ; le reste ouvre sa fiche. */
  function touch(id: number | null) {
    const i = id === null || !within ? undefined : plan.items.find((x) => x.id === id);
    if (i && (isLamp(i.name) || itemRows(i.id).length)) {
      before = document.activeElement;
      menu = i.id;
      draw();
      return;
    }
    if (menu !== null) { menu = null; draw(); if (id === null) return; }
    onselect(id);
  }
  $effect(() => { if (menuEl) untrack(() => { placeMenu(); menuEl!.querySelector<HTMLElement>('.command button, .card')?.focus({ preventScroll: true }); }); });
  $effect(() => { if (menu !== null && (!within || !menuItem)) menu = null; });
  /** Le menu reste à côté de son objet pendant qu'on tourne, et toujours entier à l'écran. */
  function placeMenu() {
    const x = menu === null || !menuEl ? undefined : built.things.find((o) => o.id === menu);
    if (!x || !menuEl) return;
    const p = new Vector3(x.x * M, x.height * M, x.y * M).project(camera), mw = menuEl.offsetWidth, mh = menuEl.offsetHeight, behind = p.z > 1;
    const left = behind ? w - mw - 12 : ((p.x + 1) / 2) * w + 24, top = behind ? (h - mh) / 2 : ((1 - p.y) / 2) * h - mh / 2;
    menuEl.style.transform = `translate(${Math.max(12, Math.min(w - mw - 12, left))}px, ${Math.max(12, Math.min(h - mh - 12, top))}px)`;
  }
  /** Les commandes de la pièce où l'on est, et celles des lampes qui s'y trouvent. */
  const roomRows = $derived.by((): Row[] => {
    if (!map || !trial || !standing) return [];
    const here = map.areas.findIndex((a) => a.room === standing!.room);
    return once(plan.items.filter((i) => { const o = thing(i); return roomAt(map!, o.x + o.nx * 15, o.y + o.ny * 15) === here; }).sort((a, b) => Number(isLamp(a.name)) - Number(isLamp(b.name))).flatMap((i) => itemRows(i.id).map((r) => ({ ...r, tag: i.label }))));
  });
  const roomLamps = $derived(map && standing ? lamps.filter((l) => map!.areas[roomAt(map!, l.x, l.y)]?.room === standing!.room) : []);
  async function act(part: Act) { await onact(part); }
  /** Toute la pièce d'un geste. */
  async function all(on: boolean) {
    if (busy) return;
    busy = true;
    try { for (const r of roomRows) if (r.on !== on) await onact(r.part); } finally { busy = false; }
  }
  /** Pendant qu'on glisse le curseur, seule la dernière valeur part. */
  let sending = false, wanted: Act | null = null;
  async function dim(point: number, percent: number) {
    wanted = { t: 'level', point, percent };
    if (sending) return;
    sending = true;
    try { while (wanted) { const next: Act = wanted; wanted = null; await onact(next); } } finally { sending = false; }
  }

  $effect(() => { void wish.through; void wish.marks; void wish.labels; void ways; draw(); });

  // Dedans : un plafond, un dehors, le jour ou la nuit et un angle de vue proche de celui des yeux.
  $effect(() => {
    const now = tour, named = built;
    clear(indoor, true);
    const dark = !!now && night;
    // La nuit, une vitre ne prend pas la couleur du ciel : elle est presque noire.
    matter.glass.color.set(dark ? '#223040' : '#9cc8e4');
    scene.background = now ? (dark ? darkness : sky) : null;
    ambient.color.set(dark ? '#9db4dc' : '#ffffff');
    // Dedans, de jour, presque rien ne vient de partout : la clarté vient des vitrages, et le soleil ne traverse plus les murs.
    ambient.intensity = now ? (dark ? 0.34 : 0.4) : 1.7;
    dayLight.open.value = now && !dark ? 2.7 : 0;
    sun.shadow.intensity = now ? 1 : 0.55;
    sun.color.set(now ? '#fff0d8' : '#ffffff');
    matter.glass.opacity = now && !dark ? 0.14 : 0.4;
    // Éteint, le soleil ne coûte plus rien : ni son éclairage, ni la lecture de son ombre.
    sun.visible = !dark;
    sun.intensity = now ? 2.3 : 2.1;
    if (renderer) renderer.toneMapping = dark || posed === 'lit' ? NeutralToneMapping : NoToneMapping;
    if (now) {
      const { x0, y0, x1, y1 } = named.box, far = 10000, out = floorMesh({ rects: cut([[x0 - far, y0 - far, x1 + far, y1 + far]], named.wells) }, -0.02, lawn);
      const over = (f: Floor) => ({ ...f, rects: cut(f.rects, named.shafts) });
      out.receiveShadow = false;
      indoor.add(...(yard ? [] : [out]), ...now.floors.flatMap((f) => {
        // Ce qui arrête le soleil est posé un peu au-dessus : un plafond qui se fait de l'ombre se couvre de points noirs près d'une lampe.
        const lid = floorMesh(over(f), (CEILING + 2) * M, plaster);
        lid.castShadow = true;
        return [floorMesh(over(f), (CEILING - 0.5) * M, plaster), lid];
      }), ...now.floors.filter((f) => f.room < 0).map((f) => floorMesh({ ...f, rects: cut(f.rects, named.wells) })));
    }
    light(named.box, !!now && !dark);
    draw();
  });
  $effect(() => {
    camera.fov = within ? FOV_IN : FOV;
    camera.updateProjectionMatrix();
    draw();
  });
  // Un mur ou un meuble a bougé : on reste où l'on est ; seules la pièce et les sorties se recalculent.
  $effect(() => {
    const now = tour;
    untrack(() => {
      if (!now) return;
      if (!now.spots.length) { menu = null; leave(); return; }
      near = nearSpot(now, camera.position.x / M, camera.position.z / M);
      draw();
    });
  });

  $effect(() => {
    void built; void within; void glowing;
    const id = selected, on = highlight, ends = linked;
    for (const g of objects.children) for (const c of g.children) {
      if (!(c instanceof Mesh)) continue;
      const item = c.userData.item as number;
      c.material = item === id ? picked : ends.has(item) ? joined : on?.has(item) ? followed : on ? faint : within && c.userData.lamp && c.userData.skin === 'glow' ? glow(item) : skins[c.userData.skin] ?? skins.body;
    }
    draw();
  });
</script>

<svelte:window onkeydown={keydown} onkeyup={keyup} onblur={() => { pressed.clear(); release(); }} onpointermove={drag} onpointerup={release} onpointercancel={release} />

{#snippet icon(d: string)}<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path {d} /></svg>{/snippet}

{#snippet command(r: Row & { tag?: string }, tagged: boolean)}
  {@const name = t(r.name) + (r.output ? ' · ' + t('trial.way.out' + r.output) : '') + (tagged && r.tag ? ' ' + r.tag : '')}
  <div class="command">
    <span class="what">{name}<small>{r.on ? t('trial.on') : t('trial.off')}</small></span>
    <button aria-pressed={r.push ? undefined : r.on} aria-label={`${t(r.push ? 'light.press' : r.on ? 'light.off' : 'light.on')} : ${name}`} disabled={busy} onclick={() => act(r.part)}>{t(r.push ? 'light.press' : r.on ? 'light.off' : 'light.on')}</button>
    {#if r.dimmer}{@const d = r.dimmer}
      <label class="dim"><input type="range" min="5" max="100" step="5" value={d.percent} aria-label={`${t('light.level')} : ${name}`} oninput={(e) => dim(d.point, e.currentTarget.valueAsNumber)} /><output>{d.percent} %</output></label>
    {/if}
  </div>
{/snippet}

<!-- Rien de ce qui se passe ici ne doit atteindre le plan, dessous : il y verrait un déplacement ou un zoom. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="house" class:within bind:clientWidth={w} bind:clientHeight={h} onpointerdown={(e) => e.stopPropagation()} onwheel={(e) => e.stopPropagation()}
  oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); }}>
  {#if failed}
    <div class="failed" role="alert"><p>{t('house.failed')}</p><button class="primary" onclick={onclose}>{t('house.back')}</button></div>
  {:else}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <canvas bind:this={canvas} aria-label={t('house.label')} class:pointed={!!tip || !!aimed || !!ring} onpointermove={point} onpointerleave={unaim} onpointerdown={(e) => { if (within) strolled = true; else begun = true; downAt = { x: e.clientX, y: e.clientY }; if (within && (e.button === 0 || e.button === 2)) held = downAt; }}
      onwheel={(e) => { unaim(); if (within) strolled = true; else begun = true; if (within) { e.preventDefault(); lens(e.deltaY > 0 ? 1.08 : 0.93); } }} onclick={click}></canvas>
    <div class="veil" class:on={veiled} class:dark={night}></div>
    <!-- Un seul objet sur l'image, dedans comme dehors : le petit plan. Avant les repères : au clavier, on y arrive sans les
         parcourir tous. -->
    <div class="hud" bind:this={hud}>
      <div class="row">
        {#if within && wish.listed}
        <div class="pane glass lamps" role="group" aria-label={t('light.title')}>
          <b>{t('light.room', { name: roomName(standing?.room ?? 0) })}</b>
          {#each roomRows as r (r.key)}{@render command(r, true)}{:else}<p>{t(roomLamps.length ? 'light.always' : 'light.none')}</p>{/each}
          {#if roomRows.length > 1}<div class="both"><button disabled={busy} onclick={() => all(true)}>{t('light.allOn')}</button><button disabled={busy} onclick={() => all(false)}>{t('light.allOff')}</button></div>{/if}
          <p>{t('light.notice')}</p>
        </div>
        {/if}
        <p class="here" role="status">{standing ? t('house.here', { name: roomName(standing.room) }) : ''}</p>
        {#if within && said}<p class="notice pane glass pill told" role="status">{said}</p>
        {:else if !(within ? strolled : begun)}<p class="notice pane glass pill">{t(within ? 'house.beginInside' : 'house.begin')}</p>{/if}
      </div>
      <div class="row end">
        <div class="mini pane glass"><HousePlan {plan} floors={built.floors} turn={within ? 0 : facing} eye={within ? eye : null} {moves}
          current={within ? standing?.room ?? null : Number(room) || null} here={standing ? roomName(standing.room) : ''} onenter={(id) => { menu = null; unaim(); enterRoom(id); }} /></div>
      </div>
    </div>
    <!-- Un repère est posé sur l'image : la molette le traverse. -->
    <div class="over" onwheel={(e) => { e.preventDefault(); e.stopPropagation(); canvas?.dispatchEvent(new WheelEvent('wheel', e)); }}>
      <svg class="arcs" width={w} height={h} aria-hidden="true">{#each links as l, i (l.from + '-' + l.to)}<path bind:this={arcs[i]} />{/each}</svg>
      {#each plan.rooms as r, i (r.id)}<button class="room" bind:this={names[i]} title={t('house.room', { name: r.name })} onclick={() => frameRoom(String(r.id))}>{r.name}</button>{/each}
      {#each built.things as x, i (x.id)}
        <button class="tag" class:on={x.id === selected} class:linked={linked.has(x.id)} class:hl={!!highlight?.has(x.id)} class:warn={x.alert} bind:this={tags[i]} title={x.alert ? t(x.name) + ' : ' + t('hidden.mark') : t(x.name)} aria-label={[t(x.name), x.label, x.alert ? '(' + t('hidden.mark') + ')' : ''].filter(Boolean).join(' ')} onclick={() => touch(x.id)}>{#if x.alert}<b class="bang" aria-hidden="true">!</b>{/if}{x.label || '•'}</button>
      {/each}
      {#each ways as way, i (way.to + ':' + (way.door ?? ''))}
        <button class="way" class:aimed={aimed === way} class:further={!way.door && tour?.spots[way.to].room === standing?.room} bind:this={steps[i]} title={wayName(way)} aria-label={wayName(way)} onclick={() => go(way)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V6M6 11l6-6 6 6" /></svg>{#if way.door || tour?.spots[way.to].room !== standing?.room}<span>{tour ? roomName(tour.spots[way.to].room) : ''}</span>{/if}</button>
      {/each}
      {#each stairs as c, i (c.link.stair + c.link.dir)}
        <button class="way" class:aimed={aimed === c || c.link.hidden} bind:this={stairTags[i]} title={stairName(c)} aria-label={stairName(c)} onclick={() => take(c)}><svg class="stair" viewBox="0 0 24 24" aria-hidden="true"><path d={c.link.dir === 'up' ? 'M4 20h4v-5h5v-5h5V5h3' : 'M4 5h4v5h5v5h5v5h3'} /></svg><span>{stairName(c)}</span></button>
      {/each}
    </div>
    {#if ring}<div class="ring" aria-hidden="true" style="width: {ring.w}px; height: {ring.h}px; transform: translate(-50%, -50%) translate({ring.x}px, {ring.y}px)"></div>{/if}
    {#if tip}<div class="tip" aria-hidden="true" style="transform: translate(-50%, -100%) translate({tip.x}px, {tip.y - 12}px)">{#if tip.label}<b>{tip.label}</b>{/if}{tip.name}</div>{/if}
    {#if menuItem}
      <div class="menu pane glass" role="group" aria-label={[t(menuItem.name), menuItem.label].filter(Boolean).join(' ')} bind:this={menuEl}>
        <div class="head"><b>{t(menuItem.name)}{menuItem.label ? ' ' + menuItem.label : ''}</b><button class="close" aria-label={t('light.close')} title={t('light.close')} onclick={closeMenu}>{@render icon('M6 6l12 12M18 6L6 18')}</button></div>
        {#if isLamp(menuItem.name)}<p role="status">{t(glowing.has(menuItem.id) ? 'trial.on' : 'trial.off')}{#if !menuRows.length} · {t('light.always')}{/if}<br />{t('light.notice')}</p>{/if}
        {#each menuRows as r (r.key)}{@render command(r, false)}{/each}
        {#if menuPoint}<LampChoice point={menuPoint} {onrun} />{/if}
        <button class="card" onclick={() => { const id = menuItem!.id; menu = null; onselect(id); }}>{t('light.card')}</button>
      </div>
    {/if}
  {/if}
</div>

<style>
  .house { container-type: size; position: relative; min-width: 0; min-height: 0; overflow: hidden; background: var(--paper); }
  canvas { position: absolute; inset: 0; display: block; width: 100%; height: 100%; cursor: grab; touch-action: none; }
  canvas.pointed { cursor: pointer; }
  canvas:active { cursor: grabbing; }
  .veil { position: absolute; inset: 0; background: #d9d8d3; opacity: 0; pointer-events: none; transition: opacity .16s linear; }
  .veil.on { opacity: 1; }
  .veil.dark { background: #14171d; }
  @media (prefers-reduced-motion: reduce) { .veil { transition: none; } }
  .way:global([data-side]) svg.stair { transform: none; }
  .over { position: absolute; inset: 0; overflow: hidden; pointer-events: none; }
  .tag, .room { position: absolute; top: 0; left: 0; visibility: hidden; white-space: nowrap; }
  .tag { min-height: 0; min-width: 24px; padding: 1px 6px; border: 1px solid var(--line-strong); border-radius: 999px; background: #fff; color: var(--text); font-size: var(--label); font-weight: 650; pointer-events: auto; }
  .tag.on { background: #2563eb; border-color: #2563eb; color: #fff; z-index: 1; }
  .bang { margin-right: 4px; }
  .tag.warn:not(.on) { background: #fff4e5; border-color: #b45309; color: #7c3a06; }
  .tag.linked:not(.on) { background: #fff3cd; border-color: #b27d00; }
  .tag.hl:not(.on) { border-color: #3769be; color: #1f4f9e; }
  .room { min-height: 24px; padding: 2px 6px; border: 0; background: transparent; color: var(--text-2); font-size: 14px; font-weight: 600; pointer-events: auto; }
  .room:hover { background: #fff; text-decoration: underline; }
  .way { position: absolute; top: 0; left: 0; visibility: hidden; display: inline-flex; align-items: center; gap: 6px; min-width: 40px; min-height: 40px; padding: 4px 14px 4px 10px; border: 1px solid var(--line-strong); border-radius: 999px; background: rgba(255, 255, 255, .92); color: var(--text); font-size: 14px; font-weight: 620; white-space: nowrap; pointer-events: auto; box-shadow: 0 2px 8px rgba(20, 28, 40, .18); }
  /* Rien dans la pièce tant qu'on ne montre pas une sortie ; le clavier les trouve toutes, un écran tactile garde celles en vue. */
  .way:not(.aimed, :focus-visible) { opacity: 0; pointer-events: none; }
  @media (hover: none) { .way:global([data-side='']):not(.further) { opacity: 1; pointer-events: auto; } }
  .ring { position: absolute; top: 0; left: 0; border: 3px solid #fff; border-radius: 50%; background: rgba(255, 255, 255, .28); box-shadow: 0 0 0 1px rgba(12, 13, 16, .45); pointer-events: none; }
  .here { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .way:hover { background: #fff; border-color: var(--text); }
  .way svg { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .way:global([data-side='left']) svg { transform: rotate(-90deg); }
  .way:global([data-side='right']) svg { transform: rotate(90deg); }
  .way.further { justify-content: center; min-width: 56px; padding: 4px; border-radius: 50%; }
  .menu { position: absolute; top: 0; left: 0; z-index: 3; width: max-content; min-width: 240px; max-width: min(320px, calc(100% - 24px)); }
  .menu p { margin: 0 0 6px; font-size: 14px; color: var(--text-2); }
  .menu .head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .menu .close { display: grid; place-items: center; min-width: 40px; padding: 0; border-color: transparent; background: transparent; }
  .menu .card { width: 100%; margin-top: 8px; }
  .command { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 4px 12px; padding: 6px 0; font-size: 14px; }
  .command .what { flex: 1; min-width: 120px; }
  .command small { display: block; color: var(--text-2); font-size: 14px; }
  .dim { display: flex; align-items: center; gap: 8px; width: 100%; }
  .dim input { flex: 1; min-width: 0; min-height: 32px; height: 32px; padding: 0; border: 0; background: none; accent-color: var(--accent); }
  .dim output { min-width: 44px; text-align: right; font-variant-numeric: tabular-nums; }
  .pane.glass.menu:not(.notice) { display: block; padding: 8px 12px 12px; }
  .pane.glass.lamps:not(.notice) { display: block; width: 300px; max-height: min(420px, calc(100cqh - 24px)); overflow-y: auto; padding: 10px 14px; }
  .lamps p { margin: 6px 0; font-size: 14px; }
  .lamps .both { display: flex; flex-wrap: wrap; gap: 6px; margin: 4px 0 8px; }
  .arcs { position: absolute; inset: 0; }
  .arcs path { fill: none; stroke: #b27d00; stroke-width: 2px; stroke-dasharray: 5 4; stroke-linecap: round; }
  .hud { position: absolute; inset: 0; z-index: 2; display: flex; flex-direction: column; justify-content: space-between; gap: 8px; padding: 12px; pointer-events: none; }
  .row { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: flex-start; gap: 8px; }
  /* À part : une longue liste de lampes ne pousse pas le petit plan hors de l'image. */
  .row.end { position: absolute; right: 12px; bottom: 12px; align-items: flex-end; }
  .pane { max-width: 100%; pointer-events: auto; }
  .pane.glass:not(.notice) { display: flex; flex-wrap: wrap; gap: 4px; padding: 4px; }
  .notice { margin: 0; padding: 6px 12px; font-size: 14px; }
  .hud .notice.pill { margin: 0 auto; pointer-events: none; border-radius: 999px; padding: 7px 16px; }
  .pane.glass.mini:not(.notice) { display: grid; grid-template: 'name' 'map' 168px 'turns' / 200px; gap: 4px; margin-left: auto; padding: 8px; }
  .tip { position: absolute; top: 0; left: 0; z-index: 3; display: flex; gap: 6px; padding: 4px 12px; border-radius: 999px; background: var(--panel); box-shadow: 0 0 0 1px var(--line-strong), 0 1px 5px rgba(12, 13, 16, .35); font-size: 14px; white-space: nowrap; pointer-events: none; }
  /* Texte agrandi, petite fenêtre ou fiche ouverte : les commandes d'abord, le conseil ensuite. */
  @container (width < 300px) or (height < 400px) {
    p.notice:not(.told) { display: none; }
    .pane.glass.mini:not(.notice) { grid-template: 'name name' 'map turns' 112px / 112px 80px; }
    .hud { padding: 6px; }
    .row.end { right: 6px; bottom: 6px; }
  }
  @container (width < 540px) { .pane.glass.lamps:not(.notice) { max-height: max(96px, calc(100cqh - 300px)); } }
  @container (width < 540px) and (height < 400px) { .pane.glass.lamps:not(.notice) { max-height: max(96px, calc(100cqh - 190px)); } }
  .icon { flex: none; width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .failed { display: grid; place-content: center; justify-items: center; gap: 12px; height: 100%; padding: 24px; text-align: center; }
</style>
