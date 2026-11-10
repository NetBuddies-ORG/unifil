// Dessins des symboles, portés de la maquette (`maquette/symbols.js`), d'après le tableau 2.23 du RGIE.
// Chaque symbole tient dans une case de 40 x 40. Le texte n'est jamais tourné.

const BOX = '<rect x="7" y="7" width="26" height="26"/>';
const dot = (x: number, y: number, r = 2.6) => `<circle class="fill" cx="${x}" cy="${y}" r="${r}"/>`;
const txt = (t: string, x = 20, y = 24, size = 10) => `<text x="${x}" y="${y}" font-size="${size}" font-weight="700" text-anchor="middle">${t}</text>`;
const lab = (t: string) => BOX + txt(t, 20, 24, t.length > 2 ? 8.5 : 11);
const ast = (x: number, y: number, r: number) => `<path d="M${x} ${y - r} V${y + r} M${x - r * 0.87} ${y - r / 2} L${x + r * 0.87} ${y + r / 2} M${x + r * 0.87} ${y - r / 2} L${x - r * 0.87} ${y + r / 2}"/>`;
const vlines = (x0: number, x1: number, y0: number, y1: number) => { let d = ''; for (let x = x0; x <= x1; x += 4) d += `M${x} ${y0} V${y1} `; return `<path d="${d}"/>`; };
function hatchCircle(cx: number, cy: number, r: number) {
  let d = '';
  for (let x = cx - r + 4; x < cx + r; x += 4) {
    const h = Math.sqrt(r * r - (x - cx) * (x - cx));
    d += `M${x} ${(cy - h).toFixed(1)} V${(cy + h).toFixed(1)} `;
  }
  return `<circle cx="${cx}" cy="${cy}" r="${r}"/><path d="${d}"/>`;
}

// Prise : géométrie relevée sur le tableau officiel (p. 54). La tige arrive sur la barre de terre, tangente au
// sommet de l'arc ; les traits de la sécurité enfant prolongent l'arc. Plusieurs prises sur un socle : motif répété.
const PR = { stem: 6, bar: 21, half: 9, rx: 7.5, ry: 7, tick: 2.5, pitch: 10 };
export function socketPath(perBox = 1): string {
  const { stem, bar, half, rx, ry, tick, pitch } = PR;
  let d = `M20 ${stem} V${bar}`;
  for (let k = 0; k < Math.max(1, Math.min(4, perBox)); k++) {
    const b = bar + pitch * k, e = b + ry;
    d += ` M${20 - half} ${b} H${20 + half} M${20 - rx} ${e} A${rx} ${ry} 0 0 1 ${20 + rx} ${e} M${20 - rx - tick} ${e} H${20 - rx} M${20 + rx} ${e} H${20 + rx + tick}`;
  }
  return `<path d="${d}" style="stroke-linecap:butt"/>`;
}

const STATIC: Record<string, string> = {
  meter: BOX + '<path d="M7 12 H33"/><text x="20" y="27" font-size="9" text-anchor="middle">kWh</text>',
  earth: '<path d="M20 4 V20 M8 20 H32 M12 25 H28 M16 30 H24"/>',
  differential: '<path d="M16 4 V10 M16 36 V30 L7 10"/>' + dot(7, 10) + txt('ΔI', 29, 24, 11),
  circuit: '<path d="M16 4 V10 M16 36 V30 L7 10"/>' + dot(7, 10) + txt('C', 29, 24, 11),
  data_socket: '<path d="M6 20 H18 M27 10 H18 V30 H27"/>',
  light: '<path d="M10 10 L30 30 M30 10 L10 30"/>',
  wall_light: '<path d="M8 12 L24 28 M24 12 L8 28 M32 6 V34"/>',
  fluorescent: '<path d="M6 20 H34 M6 13 V27 M34 13 V27"/>',
  cooker: BOX + dot(14, 14) + dot(26, 14) + dot(26, 26),
  oven: BOX + '<path d="M7 12 H33"/>' + dot(20, 24, 3),
  microwave: BOX + '<path d="M12 14 q4 -4 8 0 t8 0 M12 20 q4 -4 8 0 t8 0 M12 26 q4 -4 8 0 t8 0"/>',
  hood: lab('HO'),
  dishwasher: BOX + '<path d="M7 7 L33 33 M33 7 L7 33"/><circle cx="20" cy="20" r="5" fill="#fff"/>',
  fridge: BOX + ast(20, 20, 9),
  washing_machine: BOX + '<circle cx="20" cy="20" r="9"/>' + dot(20, 20, 3),
  dryer: BOX + '<circle cx="16" cy="15" r="3.6"/><circle cx="24" cy="15" r="3.6"/>' + dot(20, 26, 3),
  heater: '<rect x="8" y="8" width="24" height="24"/>' + vlines(12, 28, 8, 32),
  water_heater: hatchCircle(20, 20, 13),
  boiler: '<circle cx="20" cy="20" r="15"/>' + hatchCircle(20, 20, 10),
  heat_pump: lab('PAC'),
  charger: '<rect x="9" y="5" width="17" height="27"/><rect x="12" y="8" width="11" height="7"/><path d="M6 35 H29 V32 M6 35 V32 H9 M26 14 H31 V30"/><text x="12.5" y="26" font-size="7">VE</text>',
  solar_panels: '<path d="M9 6 H31 V34 H9 Z M9 6 L20 19 L31 6"/>',
  inverter: BOX + '<path d="M7 33 L33 7 M10 12 H19 M10 15.5 h2 m1.5 0 h2 m1.5 0 h2 M20 28 q2.5 -5 5 0 t5 0"/>',
  fan: BOX + '<circle cx="15" cy="20" r="5"/><circle cx="25" cy="20" r="5"/>',
  motor: '<circle cx="20" cy="20" r="13"/>' + txt('M', 20, 25, 14),
  junction_box: '<circle cx="20" cy="20" r="12"/>' + dot(20, 20, 3.5),
  appliance: BOX,
};

// Interrupteurs et commandes (famille E), appareils de tableau, parafoudre.
const INTER = '<circle cx="14" cy="28" r="4"/><path d="M17 25 L29 8"/>';
const LONG = '<rect x="3" y="12" width="34" height="16"/>';
Object.assign(STATIC, {
  control_switch: INTER,
  control_bipolar: INTER + '<path d="M29 8 L34 11 M27 11 L32 14"/>',
  control_double: '<circle cx="20" cy="30" r="4"/><path d="M18 26.5 L11 10 L6 12 M22 26.5 L29 10 L34 12"/>',
  control_two_way: '<circle cx="20" cy="20" r="4"/><path d="M22.5 17 L30 7 L35 10 M17.5 23 L10 33 L5 30"/>',
  control_intermediate: '<circle cx="20" cy="20" r="4"/><path d="M22.5 17 L30 7 L35 10 M17.5 23 L10 33 L5 30 M17.5 17 L10 7 L5 10 M22.5 23 L30 33 L35 30"/>',
  control_dimmer: '<circle cx="14" cy="28" r="4"/><path d="M17 25 L26 12 M26 12 L35 7 V16 Z"/>',
  control_pushbutton: '<circle cx="20" cy="20" r="12"/><circle cx="20" cy="20" r="4"/>',
  control_detector: '<rect x="10" y="4" width="20" height="32"/><path d="M10 26 H30 M16 10 A6 6 0 0 1 16 20 M21 8 A8.5 8.5 0 0 1 21 22"/>' + txt('IR', 20, 34, 7),
  device_teleswitch: LONG + '<path d="M9 23 H14 V18 M26 18 V23 H31"/>',
  device_timer: LONG + txt('t', 20, 24, 11),
  device_time_switch: LONG + '<circle cx="11" cy="20" r="4.5"/><path d="M11 17 V20 H13.5 M18 21 H23 L29 17.5 M30 21 H34"/>',
  device_contactor: LONG + txt('CT', 20, 24, 9),
  device_relay: LONG + txt('R', 20, 24, 10),
  device_twilight_switch: LONG + txt('LUX', 20, 24, 8.5),
  device_load_shedder: LONG + txt('DL', 20, 24, 9),
  surge_arrester: '<rect x="11" y="6" width="18" height="28"/><path d="M20 11 V27 M15.5 22 L20 28 L24.5 22"/>',
});

// Modes de pose (famille C) : marques ajoutées au trait du câble, dessinées pour un trait horizontal à y = 26.
const COMB = (x: number, y: number) => `<path d="M${x} ${y + 7} V${y} H${x + 10} V${y + 7} M${x + 5} ${y} V${y + 7}"/>`;
Object.assign(STATIC, {
  laying_embedded: COMB(5, 15) + COMB(25, 15),
  laying_conduit_embedded: COMB(5, 15) + '<circle cx="29" cy="18" r="3.2"/>',
  laying_surface: COMB(5, 30) + COMB(25, 30),
  laying_conduit: '<circle cx="20" cy="18" r="3.2"/>',
  laying_overhead: '<circle cx="20" cy="26" r="4"/>',
  laying_buried: '<path d="M13 14 H27 M16 17.5 H24 M18.5 21 H21.5"/>',
});
/** Icône d'un mode de pose : les marques sur un trait horizontal. */
export const layingIcon = (key: string) => '<path d="M4 26 H36"/>' + (STATIC['laying_' + key] ?? '');

/** Contenu SVG d'un symbole droit, centré dans sa case (bibliothèque, plan de position). */
export function symbolSvg(kind: string, perBox = 1): string {
  if (kind !== 'socket') return STATIC[kind] ?? STATIC.appliance;
  const h = PR.bar + PR.ry + PR.pitch * (Math.max(1, Math.min(4, perBox)) - 1) - PR.stem, f = Math.min(1, 30 / h);
  return `<g transform="translate(${(20 * (1 - f)).toFixed(2)} ${((40 - h * f) / 2 - PR.stem * f).toFixed(2)}) scale(${f.toFixed(3)})">${socketPath(perBox)}</g>`;
}

/** Contenu SVG d'un symbole sur l'unifilaire : une prise suit le fil, tournée d'un quart de tour. */
export function sceneSymbolSvg(kind: string, inline: boolean, perBox: number): string {
  return inline ? `<g transform="rotate(-90 20 20)">${socketPath(perBox)}</g>` : symbolSvg(kind, perBox);
}
