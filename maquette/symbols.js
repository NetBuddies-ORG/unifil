// Bibliothèque de symboles, redessinés d'après le tableau 2.23 du RGIE (Livre 1, version 07).
// Chaque symbole tient dans une boîte de 40 x 40. `id` renvoie à docs/06-symboles-rgie.md ;
// `id: null` = symbole absent du tableau officiel, à définir dans la légende du dossier (3.1.2.1 a).
// Brouillons de maquette : proportions à valider sur les images de référence.

const BOX = '<rect x="7" y="7" width="26" height="26"/>';
const dot = (x, y, r = 2.6) => `<circle class="fill" cx="${x}" cy="${y}" r="${r}"/>`;
const txt = (t, x = 20, y = 24, size = 10) => `<text x="${x}" y="${y}" font-size="${size}" font-weight="700" text-anchor="middle">${t}</text>`;
const lab = (t) => BOX + txt(t, 20, 24, t.length > 2 ? 8.5 : 11);
const ast = (x, y, r) => `<path d="M${x} ${y - r} V${y + r} M${x - r * 0.87} ${y - r / 2} L${x + r * 0.87} ${y + r / 2} M${x + r * 0.87} ${y - r / 2} L${x - r * 0.87} ${y + r / 2}"/>`;
const PRISE = '<path d="M10 32 A10 10 0 0 1 30 32 M6 32 H10 M30 32 H34 M11 19 H29 M20 22 V6"/>';
// Une prise se dessine d'après ses options. Plusieurs prises sur le même socle (F2) : le symbole complet (barre de
// terre + arc) est répété, accolé au précédent, le long de la tige ; le dessin s'allonge donc de PITCH par prise.
// Contact de terre (F4) : la barre, toujours présente. Sécurité enfant (F5/F6) : petits traits au bout de chaque arc.
// Interrupteur intégré (F7) : le levier.
// Géométrie relevée sur le tableau 2.23 (p. 54, « avec contact de protection et protection enfant ») :
// la tige arrive sur la barre de terre ; la barre est tangente au sommet de l'arc et plus large que lui ;
// les traits de la sécurité enfant prolongent les extrémités de l'arc vers l'extérieur, jusqu'à l'aplomb de la barre.
// Axe du symbole : x = 20. La tige part de y = 6 (c'est là que le fil d'alimentation se raccorde).
const PR = { stem: 6, bar: 21, half: 9, rx: 7.5, ry: 7, tick: 2.5, pitch: 10 }; // pitch : avance d'une prise à la suivante sur un même socle
const PITCH = PR.pitch;
const priseN = (p) => Math.max(1, Math.min(4, p.mult || 1));
const priseSvg = (p) => {
  const { stem, bar, half, rx, ry, tick, pitch } = PR;
  let d = `M20 ${stem} V${bar}`;
  for (let k = 0; k < priseN(p); k++) {
    const b = bar + pitch * k, e = b + ry; // b : barre et sommet de l'arc ; e : extrémités de l'arc
    if (p.pe !== false) d += ` M${20 - half} ${b} H${20 + half}`; // contact de terre, masquable
    d += ` M${20 - rx} ${e} A${rx} ${ry} 0 0 1 ${20 + rx} ${e}`;
    if (p.kid !== false) d += ` M${20 - rx - tick} ${e} H${20 - rx} M${20 + rx} ${e} H${20 + rx + tick}`;
  }
  if (p.int) d += ` M20 ${bar} L30 6 M30 6 l3.7 2.5 M28.3 8.5 l3.7 2.5`; // levier d'interrupteur bipolaire (F7)
  return `<path d="${d}" style="stroke-linecap:butt"/>`;
};
// Version centrée (et réduite si besoin) pour tenir dans la case de 40 : bibliothèque, plan de position.
const priseFit = (p) => {
  const h = PR.bar + PR.ry + PR.pitch * (priseN(p) - 1) - PR.stem, f = Math.min(1, 30 / h);
  return `<g transform="translate(${(20 * (1 - f)).toFixed(2)} ${((40 - h * f) / 2 - PR.stem * f).toFixed(2)}) scale(${f.toFixed(3)})">${priseSvg(p)}</g>`;
};
const INTER = '<circle cx="14" cy="28" r="4"/><path d="M17 25 L29 8"/>';
const CROIX = '<path d="M10 10 L30 30 M30 10 L10 30"/>';
const LONG = '<rect x="3" y="12" width="34" height="16"/>';
const vlines = (x0, x1, y0, y1, step = 4) => { let d = ''; for (let x = x0; x <= x1; x += step) d += `M${x} ${y0} V${y1} `; return `<path d="${d}"/>`; };
function hatchCircle(cx, cy, r) {
  let d = '';
  for (let x = cx - r + 4; x < cx + r; x += 4) {
    const h = Math.sqrt(r * r - (x - cx) * (x - cx));
    d += `M${x} ${(cy - h).toFixed(1)} V${(cy + h).toFixed(1)} `;
  }
  return `<circle cx="${cx}" cy="${cy}" r="${r}"/><path d="${d}"/>`;
}

const CATS = [
  ['protection', 'Tableau : protections'],
  ['prets', 'Circuits tout faits'],
  ['prises', 'Prises'],
  ['eclairage', 'Éclairage'],
  ['commande', 'Interrupteurs et commandes'],
  ['cuisine', 'Cuisine et buanderie'],
  ['chauffage', 'Chauffage et eau chaude'],
  ['energie', 'Solaire, batterie, recharge'],
  ['alarme', 'Alarme et détection'],
  ['parlo', 'Sonnette et parlophonie'],
  ['domo', 'Domotique'],
  ['tableau', 'Tableau : commandes et modulaire'],
  ['divers', 'Autres appareils'],
];

// k: clé · n: nom affiché · cat: catégorie · id: repère officiel · f: propriétés pour les règles
const CATALOG = [
  // --- Protections (famille D) : structure du tableau (struct) ; s'ajoutent après le compteur ou un différentiel
  { k: 'differentiel', n: 'Différentiel', cat: 'protection', id: 'D5', struct: 'd', svg: '<path d="M16 4 V10 M16 36 V30 L7 10"/>' + dot(7, 10) + txt('ΔI', 29, 24, 11) },
  { k: 'circuit', n: 'Circuit (disjoncteur)', cat: 'protection', id: 'D6', struct: 'c', svg: '<path d="M16 4 V10 M16 36 V30 L7 10"/>' + dot(7, 10) + txt('C', 29, 24, 11) },
  // --- Prises (famille F)
  { k: 'prise', n: 'Prise', cat: 'prises', id: 'F6', f: { socle: 1 }, svg: priseFit({}) },
  { k: 'prise_double', n: 'Prise double', cat: 'prises', id: 'F2', alias: { type: 'prise', mult: 2 }, svg: priseFit({ mult: 2 }) },
  { k: 'prise_triple', n: 'Prise triple', cat: 'prises', id: 'F2', alias: { type: 'prise', mult: 3 }, svg: priseFit({ mult: 3 }) },
  { k: 'prise_h', n: 'Prise étanche', cat: 'prises', id: 'F3', alias: { type: 'prise', h: true }, svg: priseFit({}) + txt('h', 33, 16, 10) },
  { k: 'prise_inter', n: 'Prise avec interrupteur', cat: 'prises', id: 'F7', alias: { type: 'prise', int: true }, svg: priseFit({ int: true }) },
  { k: 'prise_rasoir', n: 'Prise rasoir', cat: 'prises', id: 'F9', f: { socle: 1 }, svg: '<path d="M8 6 H20 V12"/><circle cx="20" cy="17" r="5"/><circle cx="20" cy="25" r="5"/>' },
  { k: 'data', n: 'Prise réseau (data)', cat: 'prises', id: 'F10', f: {}, svg: '<path d="M6 20 H18 M27 10 H18 V30 H27"/>' },
  { k: 'prise_tv', n: 'Prise TV', cat: 'prises', id: null, f: {}, svg: '<path d="M4 20 H12 M19 10 H12 V30 H19"/>' + txt('TV', 28, 24, 9) },
  // --- Éclairage (famille G)
  { k: 'lumiere', n: 'Point lumineux', cat: 'eclairage', id: 'G1', f: { light: 1 }, svg: CROIX },
  { k: 'applique', n: 'Applique murale', cat: 'eclairage', id: 'G2', f: { light: 1 }, svg: '<path d="M8 12 L24 28 M24 12 L8 28 M32 6 V34"/>' },
  { k: 'fluo', n: 'Tube fluorescent', cat: 'eclairage', id: 'G3', f: { light: 1 }, svg: '<path d="M6 20 H34 M6 13 V27 M34 13 V27"/>' },
  { k: 'projecteur', n: 'Projecteur', cat: 'eclairage', id: 'G5', f: { light: 1 }, svg: '<circle cx="23" cy="20" r="8"/><path d="M17.3 14.3 L28.7 25.7 M28.7 14.3 L17.3 25.7 M15 8 A14 14 0 0 0 15 32"/>' },
  { k: 'lum_inter', n: 'Luminaire avec interrupteur', cat: 'eclairage', id: 'G8', f: { light: 1, selfsw: 1 }, svg: '<path d="M10 30 L30 10 L35 13 M10 10 L30 30"/>' },
  { k: 'secours', n: 'Éclairage de sécurité', cat: 'eclairage', id: 'G9', f: { light: 1 }, svg: CROIX + dot(20, 20, 3.5) },
  { k: 'bloc_secours', n: 'Bloc de secours autonome', cat: 'eclairage', id: 'G10', f: { light: 1 }, svg: '<rect x="5" y="5" width="30" height="30"/><path d="M11 11 L29 29 M29 11 L11 29"/>' + dot(20, 20, 3.5) },
  // --- Commandes (famille E) : se rattachent à un point lumineux, ce ne sont pas des points
  { k: 'interrupteur', n: 'Interrupteur', cat: 'commande', id: 'E1', cmd: ['interrupteur'], svg: INTER },
  { k: 'bipolaire', n: 'Interrupteur bipolaire', cat: 'commande', id: 'E4', cmd: ['bipolaire'], svg: INTER + '<path d="M29 8 L34 11 M27 11 L32 14"/>' },
  { k: 'double_allumage', n: 'Double allumage', cat: 'commande', id: 'E6', cmd: ['double_allumage'], svg: '<circle cx="20" cy="30" r="4"/><path d="M18 26.5 L11 10 L6 12 M22 26.5 L29 10 L34 12"/>' },
  { k: 'va_et_vient', n: 'Deux interrupteurs (va-et-vient)', cat: 'commande', id: 'E7', cmd: ['va_et_vient', 'va_et_vient'], svg: '<circle cx="20" cy="20" r="4"/><path d="M22.5 17 L30 7 L35 10 M17.5 23 L10 33 L5 30"/>' },
  { k: 'intermediaire', n: 'Trois interrupteurs', cat: 'commande', id: 'E9', cmd: ['va_et_vient', 'va_et_vient', 'intermediaire'], svg: '<circle cx="20" cy="20" r="4"/><path d="M22.5 17 L30 7 L35 10 M17.5 23 L10 33 L5 30 M17.5 17 L10 7 L5 10 M22.5 23 L30 33 L35 30"/>' },
  { k: 'gradateur', n: 'Variateur', cat: 'commande', id: 'E10', cmd: ['gradateur'], svg: '<circle cx="14" cy="28" r="4"/><path d="M17 25 L26 12 M26 12 L35 7 V16 Z"/>' },
  { k: 'poussoir', n: 'Bouton-poussoir', cat: 'commande', id: 'E13', cmd: ['poussoir'], svg: '<circle cx="20" cy="20" r="12"/><circle cx="20" cy="20" r="4"/>' },
  { k: 'detecteur', n: 'Détecteur de mouvement', cat: 'commande', id: 'E21', cmd: ['detecteur'], svg: '<rect x="10" y="4" width="20" height="32"/><path d="M10 26 H30 M16 10 A6 6 0 0 1 16 20 M21 8 A8.5 8.5 0 0 1 21 22"/>' + txt('IR', 20, 34, 7) },
  // --- Appareils de tableau : se rattachent au point qu'ils commandent (dev) ou au tableau entier (board)
  { k: 'telerupteur', n: 'Télérupteur', cat: 'tableau', id: 'E18', dev: { light: 1 }, svg: LONG + '<path d="M9 23 H14 V18 M26 18 V23 H31"/>' },
  { k: 'minuterie', n: 'Minuterie', cat: 'tableau', id: 'E16', dev: { light: 1 }, svg: LONG + txt('t', 20, 24, 11) },
  { k: 'horaire', n: 'Interrupteur horaire', cat: 'tableau', id: 'E17', dev: {}, svg: LONG + '<circle cx="11" cy="20" r="4.5"/><path d="M11 17 V20 H13.5 M18 21 H23 L29 17.5 M30 21 H34"/>' },
  { k: 'contacteur', n: 'Contacteur (jour/nuit)', cat: 'tableau', id: null, dev: {}, svg: LONG + txt('CT', 20, 24, 9) },
  { k: 'relais', n: 'Relais', cat: 'tableau', id: null, dev: {}, svg: LONG + txt('R', 20, 24, 10) },
  { k: 'crepusc', n: 'Interrupteur crépusculaire', cat: 'tableau', id: null, dev: {}, svg: LONG + txt('LUX', 20, 24, 8.5) },
  { k: 'delesteur', n: 'Délesteur', cat: 'tableau', id: null, dev: {}, svg: LONG + txt('DL', 20, 24, 9) },
  { k: 'parafoudre', n: 'Parafoudre', cat: 'protection', id: null, dev: { board: 1 }, svg: '<rect x="11" y="6" width="18" height="28"/><path d="M20 11 V27 M15.5 22 L20 28 L24.5 22"/>' },
  // --- Cuisine et buanderie (famille G)
  { k: 'cuisiniere', n: 'Cuisinière, taque', cat: 'cuisine', id: 'G26', f: { dedie: 1, fixe: 1 }, svg: BOX + dot(14, 14) + dot(26, 14) + dot(26, 26) },
  { k: 'four', n: 'Four', cat: 'cuisine', id: 'G28', f: { dedie: 1, fixe: 1 }, svg: BOX + '<path d="M7 12 H33"/>' + dot(20, 24, 3) },
  { k: 'micro_ondes', n: 'Four à micro-ondes', cat: 'cuisine', id: 'G27', f: { fixe: 1 }, svg: BOX + '<path d="M12 14 q4 -4 8 0 t8 0 M12 20 q4 -4 8 0 t8 0 M12 26 q4 -4 8 0 t8 0"/>' },
  { k: 'hotte', n: 'Hotte', cat: 'cuisine', id: null, f: { fixe: 1 }, svg: lab('HO') },
  { k: 'lave_vaisselle', n: 'Lave-vaisselle', cat: 'cuisine', id: 'G31', f: { dedie: 1, eau: 1 }, svg: BOX + '<path d="M7 7 L33 33 M33 7 L7 33"/><circle cx="20" cy="20" r="5" fill="#fff"/>' },
  { k: 'frigo', n: 'Frigo', cat: 'cuisine', id: 'G32', f: { fixe: 1 }, svg: BOX + ast(20, 20, 9) },
  { k: 'congelateur', n: 'Congélateur', cat: 'cuisine', id: 'G33', f: { fixe: 1 }, svg: '<rect x="3" y="9" width="34" height="22"/>' + ast(10, 20, 4) + ast(20, 20, 4) + ast(30, 20, 4) },
  { k: 'lave_linge', n: 'Lave-linge', cat: 'cuisine', id: 'G29', f: { dedie: 1, eau: 1 }, svg: BOX + '<circle cx="20" cy="20" r="9"/>' + dot(20, 20, 3) },
  { k: 'seche_linge', n: 'Sèche-linge', cat: 'cuisine', id: 'G30', f: { dedie: 1, eau: 1 }, svg: BOX + '<circle cx="16" cy="15" r="3.6"/><circle cx="24" cy="15" r="3.6"/>' + dot(20, 26, 3) },
  // --- Chauffage et eau chaude
  { k: 'chauffage', n: 'Radiateur électrique', cat: 'chauffage', id: 'G20', f: { fixe: 1 }, svg: '<rect x="8" y="8" width="24" height="24"/>' + vlines(12, 28, 8, 32) },
  { k: 'accumulateur', n: 'Chauffage à accumulation', cat: 'chauffage', id: 'G21', f: { fixe: 1 }, svg: '<rect x="4" y="6" width="32" height="28"/><rect x="9" y="11" width="22" height="18"/>' + vlines(13, 27, 11, 29) },
  { k: 'chauffe_eau', n: 'Chauffe-eau', cat: 'chauffage', id: 'G23', f: { fixe: 1 }, svg: hatchCircle(20, 20, 13) },
  { k: 'boiler', n: 'Boiler (à accumulation)', cat: 'chauffage', id: 'G24', f: { fixe: 1 }, svg: '<circle cx="20" cy="20" r="15"/>' + hatchCircle(20, 20, 10) },
  { k: 'pac', n: 'Pompe à chaleur', cat: 'chauffage', id: null, f: { fixe: 1 }, svg: lab('PAC') },
  { k: 'thermostat', n: 'Thermostat', cat: 'chauffage', id: 'E19', f: {}, svg: '<rect x="5" y="12" width="30" height="16"/><circle cx="20" cy="20" r="5"/><path d="M15 20 H25"/>' },
  // --- Solaire, batterie, recharge (famille H)
  { k: 'borne', n: 'Borne de recharge', cat: 'energie', id: 'G35', f: { dedie: 1, borne: 1 }, svg: '<rect x="9" y="5" width="17" height="27"/><rect x="12" y="8" width="11" height="7"/><path d="M6 35 H29 V32 M6 35 V32 H9 M26 14 H31 V30"/><text x="12.5" y="26" font-size="7">VE</text>' },
  { k: 'panneaux', n: 'Panneaux solaires', cat: 'energie', id: 'H2', f: { source: 1 }, svg: '<path d="M9 6 H31 V34 H9 Z M9 6 L20 19 L31 6"/>' },
  { k: 'onduleur', n: 'Onduleur', cat: 'energie', id: 'H4', f: { source: 1 }, svg: BOX + '<path d="M7 33 L33 7 M10 12 H19 M10 15.5 h2 m1.5 0 h2 m1.5 0 h2 M20 28 q2.5 -5 5 0 t5 0"/>' },
  { k: 'batterie', n: 'Batterie', cat: 'energie', id: null, f: { source: 1 }, svg: '<path d="M4 20 H14 M14 9 V31 M18 15 V25 M23 9 V31 M27 15 V25 M27 20 H36"/>' },
  { k: 'transfo', n: 'Transformateur', cat: 'energie', id: 'H1', f: { source: 1 }, svg: '<circle cx="15" cy="20" r="8"/><circle cx="25" cy="20" r="8"/><path d="M2 20 H7 M33 20 H38"/>' },
  // --- Alarme et détection : seuls sirène et trompe sont au tableau officiel ; le reste s'explique en légende
  { k: 'al_centrale', n: 'Centrale d\'alarme', cat: 'alarme', id: null, f: {}, svg: lab('CA') },
  { k: 'al_detect', n: 'Détecteur d\'intrusion', cat: 'alarme', id: null, f: {}, svg: lab('DI') },
  { k: 'al_contact', n: 'Contact d\'ouverture (porte, fenêtre)', cat: 'alarme', id: null, f: {}, svg: lab('CM') },
  { k: 'al_clavier', n: 'Clavier d\'alarme', cat: 'alarme', id: null, f: {}, svg: lab('CL') },
  { k: 'det_gaz', n: 'Détecteur de CO ou de gaz', cat: 'alarme', id: null, f: {}, svg: lab('GAZ') },
  { k: 'trompe', n: 'Trompe, corne', cat: 'alarme', id: 'G14', f: {}, svg: '<path d="M4 20 H12 M22 17 L34 10 V30 L22 23"/><rect x="12" y="14" width="10" height="12"/>' },
  // --- Sonnette et parlophonie
  { k: 'sonnette', n: 'Bouton de sonnette', cat: 'parlo', id: 'E13', f: {}, svg: '<circle cx="20" cy="20" r="12"/><circle cx="20" cy="20" r="4"/>' },
  { k: 'transfo_sonn', n: 'Transformateur de sonnerie', cat: 'parlo', id: 'H1', f: {}, svg: '<circle cx="15" cy="20" r="8"/><circle cx="25" cy="20" r="8"/><path d="M2 20 H7 M33 20 H38"/>' },
  { k: 'vibreur', n: 'Vibreur, trembleur', cat: 'parlo', id: 'G13', f: {}, svg: '<path d="M6 20 H12 M22 10 V30 M22 10 A10 10 0 0 0 22 30"/>' },
  { k: 'parlo_int', n: 'Parlophone : poste intérieur', cat: 'parlo', id: null, f: {}, svg: lab('PI') },
  { k: 'parlo_rue', n: 'Parlophone : platine de rue', cat: 'parlo', id: null, f: {}, svg: lab('PR') },
  { k: 'video', n: 'Vidéophone', cat: 'parlo', id: null, f: {}, svg: lab('VP') },
  { k: 'hp', n: 'Haut-parleur', cat: 'parlo', id: null, f: {}, svg: lab('HP') },
  // --- Domotique : aucun symbole officiel, tout s'explique en légende
  { k: 'dom_centrale', n: 'Centrale domotique', cat: 'domo', id: null, f: {}, svg: lab('CD') },
  { k: 'dom_sortie', n: 'Module de sorties', cat: 'domo', id: null, f: {}, svg: lab('MS') },
  { k: 'dom_entree', n: 'Module d\'entrées', cat: 'domo', id: null, f: {}, svg: lab('ME') },
  { k: 'dom_var', n: 'Module variateur', cat: 'domo', id: null, f: {}, svg: lab('MV') },
  { k: 'dom_bouton', n: 'Bouton domotique', cat: 'domo', id: null, f: {}, svg: lab('BD') },
  { k: 'dom_ecran', n: 'Écran de commande', cat: 'domo', id: null, f: {}, svg: lab('EC') },
  // --- Autres appareils
  { k: 'ventilateur', n: 'Ventilateur', cat: 'divers', id: 'G19', f: { fixe: 1 }, svg: BOX + '<circle cx="15" cy="20" r="5"/><circle cx="25" cy="20" r="5"/>' },
  { k: 'moteur', n: 'Moteur', cat: 'divers', id: 'G34', f: { fixe: 1 }, svg: '<circle cx="20" cy="20" r="13"/>' + txt('M', 20, 25, 14) },
  { k: 'volet', n: 'Volet roulant', cat: 'divers', id: null, f: { fixe: 1 }, svg: lab('VR') },
  { k: 'sonnerie', n: 'Sonnerie', cat: 'parlo', id: 'G12', f: {}, svg: '<path d="M6 20 H22 M22 10 V30 M22 10 A10 10 0 0 1 22 30"/>' },
  { k: 'sirene', n: 'Sirène', cat: 'alarme', id: 'G15', f: {}, svg: '<path d="M6 20 H20 M20 11 L34 20 L20 29 Z"/>' },
  { k: 'gache', n: 'Gâche électrique', cat: 'parlo', id: 'G18', f: {}, svg: '<rect x="5" y="12" width="21" height="16"/><path d="M8 21 q2 -6 4 0 q2 -6 4 0 q2 -6 4 0 M26 12 L35 28 H26"/>' },
  { k: 'fumee', n: 'Détecteur de fumée', cat: 'alarme', id: null, f: {}, svg: lab('DF') },
  { k: 'boite', n: 'Boîte de dérivation', cat: 'divers', id: 'B4', f: {}, svg: '<circle cx="20" cy="20" r="12"/>' + dot(20, 20, 3.5) },
  { k: 'appareil', n: 'Autre appareil fixe', cat: 'divers', id: 'G25', f: { fixe: 1 }, svg: BOX },
];

// Circuits tout faits : un disjoncteur, son câble et ses points en un seul geste. Ce sont des valeurs de départ
// usuelles, modifiables ensuite, pas des règles. `tri` remplace des valeurs quand le raccordement est triphasé ;
// `head` + `diff` créent aussi un différentiel de tête (borne de recharge, 7.22.4.1 b).
const PRESET_DEFS = [
  { k: 'c_prises', n: 'Circuit prises', icon: 'prise', desc: 'Disjoncteur 20 A + câble 3G2,5 + une prise', name: 'Prises', cal: 20, sect: 2.5, pts: [['prise']] },
  { k: 'c_eclairage', n: 'Circuit éclairage', icon: 'lumiere', desc: 'Disjoncteur 16 A + câble 3G1,5 + un point lumineux et son interrupteur', name: 'Éclairage', cal: 16, sect: 1.5, pts: [['lumiere', { sw: 'interrupteur' }]] },
  { k: 'c_lave_linge', n: 'Circuit lave-linge', icon: 'lave_linge', desc: 'Disjoncteur 20 A + câble 3G2,5 + lave-linge', name: 'Lave-linge', cal: 20, sect: 2.5, pts: [['lave_linge']] },
  { k: 'c_seche_linge', n: 'Circuit sèche-linge', icon: 'seche_linge', desc: 'Disjoncteur 20 A + câble 3G2,5 + sèche-linge', name: 'Sèche-linge', cal: 20, sect: 2.5, pts: [['seche_linge']] },
  { k: 'c_lave_vaisselle', n: 'Circuit lave-vaisselle', icon: 'lave_vaisselle', desc: 'Disjoncteur 20 A + câble 3G2,5 + lave-vaisselle', name: 'Lave-vaisselle', cal: 20, sect: 2.5, pts: [['lave_vaisselle']] },
  { k: 'c_four', n: 'Circuit four', icon: 'four', desc: 'Disjoncteur 20 A + câble 3G2,5 + four', name: 'Four', cal: 20, sect: 2.5, pts: [['four']] },
  { k: 'c_cuisiniere', n: 'Circuit cuisinière', icon: 'cuisiniere', desc: 'Cuisinière ou taque : 32 A + 6 mm² en monophasé, 20 A + 2,5 mm² en triphasé', name: 'Cuisinière', cal: 32, sect: 6, tri: { cal: 20, sect: 2.5, cond: 5 }, pts: [['cuisiniere']] },
  { k: 'c_boiler', n: 'Circuit boiler', icon: 'boiler', desc: 'Disjoncteur 20 A + câble 3G2,5 + boiler', name: 'Boiler', cal: 20, sect: 2.5, pts: [['boiler']] },
  { k: 'c_borne', n: 'Borne + différentiel', icon: 'borne', desc: 'Différentiel 30 mA type B + disjoncteur 16 A + câble 3G2,5 en tube + borne de recharge', name: 'Borne de recharge', cal: 16, sect: 2.5, pose: 'conduit', head: 1, diff: { sens: 30, type: 'B', In: 40 }, pts: [['borne']] },
];
for (const d of PRESET_DEFS) {
  CATALOG.push({ k: d.k, n: d.n, cat: 'prets', id: null, preset: d,
    // icône : le symbole de l'élément, avec une pastille « + » (le disjoncteur et le câble viennent avec)
    svg: CATALOG.find((x) => x.k === d.icon).svg + '<circle class="fill" cx="33" cy="33" r="6.5" style="stroke:#fff;stroke-width:2"/><path d="M33 30 V36 M30 33 H36" style="stroke:#fff"/>' });
}

// Symboles de structure, non proposés dans la bibliothèque.
const STRUCT = {
  compteur: BOX + '<path d="M7 12 H33"/><text x="20" y="27" font-size="9" text-anchor="middle">kWh</text>',
  tableau: '<rect x="2" y="12" width="36" height="16"/>',
  terre: '<path d="M20 4 V20 M8 20 H32 M12 25 H28 M16 30 H24"/>',
};

const SYMBOLS = { ...STRUCT }, TYPES = {}, CMDS = {}, DEVS = {}, STRUCTS = {}, PRE = {}, ALIAS = {};
for (const s of CATALOG) {
  SYMBOLS[s.k] = s.svg;
  if (s.preset) PRE[s.k] = s.preset;
  else if (s.cmd) CMDS[s.k] = { n: s.n, syms: s.cmd, id: s.id };
  else if (s.struct) STRUCTS[s.k] = { n: s.n, id: s.id, struct: s.struct };
  else if (s.alias) ALIAS[s.k] = { n: s.n, id: s.id, ...s.alias }; // raccourci de bibliothèque : une prise avec `mult` déjà réglé
  else if (s.dev) DEVS[s.k] = { n: s.n, id: s.id, hors: !s.id, ...s.dev };
  else TYPES[s.k] = { n: s.n, cat: s.cat, id: s.id, hors: !s.id, ...s.f };
}

// Modes de pose (famille C) : marques ajoutées au trait du câble, dessinées pour un trait horizontal à y = 26.
// `below` : marques sous le trait (le nom du câble passe alors de l'autre côté).
const COMB = (x, y) => `<path d="M${x} ${y + 7} V${y} H${x + 10} V${y + 7} M${x + 5} ${y} V${y + 7}"/>`;
const POSE = {
  encastre: { n: 'Encastré', id: 'C6', svg: COMB(5, 15) + COMB(25, 15) },
  conduit: { n: 'Tube encastré', id: 'C8', svg: COMB(5, 15) + '<circle cx="29" cy="18" r="3.2"/>' },
  apparent: { n: 'Apparent', id: 'C7', below: 1, svg: COMB(5, 30) + COMB(25, 30) },
  tube: { n: 'Dans un tube', id: 'C4', svg: '<circle cx="20" cy="18" r="3.2"/>' },
  aerien: { n: 'Aérien', id: 'C3', svg: '<circle cx="20" cy="26" r="4"/>' },
  souterrain: { n: 'Enterré', id: 'C2', svg: '<path d="M13 14 H27 M16 17.5 H24 M18.5 21 H21.5"/>' },
};
const poseIcon = (k) => `<svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy"><path d="M4 26 H36"/>${POSE[k].svg}</g></svg>`;

// Une prise est un seul type, dessiné d'après ses options : socles dans le boîtier (F2), étanche « h » (F3),
// contact de terre (F4, toujours présent), sécurité enfant (F5/F6 : petits traits aux extrémités de l'arc), interrupteur intégré (F7).
const MULT = ['Simple', 'Double', 'Triple', 'Quadruple'];
const priseTag = (p) => (p.h ? 'h' : '');
const pointSvg = (p) => (p.type === 'prise' ? priseFit(p) + (priseTag(p) ? txt(priseTag(p), 33, 16, 10) : '') : SYMBOLS[p.type] || SYMBOLS.appareil);
function symOf(p, x = 0, y = 0, scale = 1) { return `<g class="sy" transform="translate(${x} ${y}) scale(${scale})">${pointSvg(p)}</g>`; }
function symIconOf(p) { return `<svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">${pointSvg(p)}</g></svg>`; }

// Sur l'unifilaire, une prise se dessine dans le sens du fil : le symbole officiel est tourné d'un quart de tour,
// sa tige prolonge le trait d'alimentation et l'arc s'ouvre vers la suite. Le texte (h, nombre de socles) reste droit.
const ROT = { prise: 1 };
function symUni(p, x = 0, y = 0, scale = 1) {
  if (!ROT[p.type]) return symOf(p, x, y, scale);
  return `<g class="sy" transform="translate(${x} ${y}) scale(${scale})"><g transform="rotate(-90 20 20)">${priseSvg(p)}</g>${priseTag(p) ? txt(priseTag(p), 13, p.int ? 35 : 13, 10) : ''}</g>`; // sous la tige si le levier de l'interrupteur occupe le dessus
}

function sym(name, x = 0, y = 0, scale = 1) {
  return `<g class="sy" transform="translate(${x} ${y}) scale(${scale})">${SYMBOLS[name] || SYMBOLS.appareil}</g>`;
}
function symIcon(name) {
  return `<svg viewBox="0 0 40 40" aria-hidden="true"><g class="sy">${SYMBOLS[name] || SYMBOLS.appareil}</g></svg>`;
}
