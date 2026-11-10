// Maquette Unifil : un seul modèle (P), deux vues (unifilaire, plan), des commandes annulables.
// Les règles citées viennent de docs/01-domaine-rgie.md (RGIE Livre 1, version 07).

// TYPES, CMDS, DEVS, CATS et CATALOG viennent de symbols.js.
const MAX_DISJ = { 1.5: 16, 2.5: 20, 4: 25, 6: 40, 10: 63 }; // tableau 4.11
const RESEAUX = { // p : nombre de pôles des appareils ; tri : nombre de conducteurs d'un câble triphasé (avec la terre)
  mono: { n: 'Monophasé 230 V', t: '1 x 230 V', p: 2, tri: 0 },
  tri230: { n: 'Triphasé 3 x 230 V (sans neutre)', t: '3 x 230 V', p: 3, tri: 4 },
  tri400: { n: 'Triphasé 3 x 400 V + N', t: '3 x 400 V + N', p: 4, tri: 5 },
};
const STEPS = [['projet', 'Projet'], ['installation', 'Installation'], ['plan', 'Plan'], ['verification', 'Vérification'], ['dossier', 'Dossier']];
const ROOMS = [
  [1, 'Salon', 20, 20, 400, 300], [2, 'Chambre', 20, 320, 400, 220], [3, 'Hall', 420, 20, 160, 300],
  [4, 'Cuisine', 580, 20, 300, 300], [5, 'Garage', 420, 320, 230, 220], [6, 'Buanderie', 650, 320, 110, 220], [7, 'Salle de bain', 760, 320, 120, 220],
];

let P, view = 'installation', sel = null, arm = null, undoStack = [], seq = 1;
let libQuery = '', recents = [], pop = null, popQ = '';
const cam = {}; // vue -> { x, y, k } : position et zoom du schéma
let openCat = 'prets', libHidden = false, libMode = 'list'; // une seule catégorie ouverte à la fois
try { libMode = localStorage.getItem('unifil-lib') === 'grid' ? 'grid' : 'list'; } catch (e) { /* stockage indisponible */ }
const STORE = 'unifil-maquette-7';
const $ = (s) => document.querySelector(s);
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const uid = (p) => p + (seq++) + Math.random().toString(36).slice(2, 6);
const fr = (n) => String(n).replace('.', ',');

function example() {
  const pt = (type, o = {}) => ({ id: uid('p'), type, qty: 1, sw: '', pl: [], ...o });
  const many = (type, n) => Array.from({ length: n }, () => pt(type));
  const c = (name, diff, cal, sect, cond, pts, pose = 'encastre') => ({ id: uid('c'), name, diff, cal, sect, cond, pose, pts });
  const d1 = { id: 'd1', sens: 300, type: 'A', In: 40, parent: null };
  const d2 = { id: 'd2', sens: 30, type: 'A', In: 40, parent: 'd1' };
  const d3 = { id: 'd3', sens: 30, type: 'B', In: 40, parent: null };
  const salon = many('prise', 8);
  [[40, 60], [40, 200], [200, 300], [400, 150]].forEach(([x, y], i) => salon[i].pl.push({ k: 'p', x, y }));
  const ecl = [pt('lumiere', { qty: 2, sw: 'va_et_vient' }), pt('lumiere', { sw: 'interrupteur' }), pt('lumiere', { qty: 3, sw: 'gradateur' }), pt('applique', { sw: 'interrupteur' })];
  ecl[0].pl.push({ k: 'p', x: 150, y: 110 }, { k: 'p', x: 290, y: 110 }, { k: 's', x: 400, y: 250 });
  return {
    meta: { adresse: 'Rue de l\'Exemple 12, 5000 Namur', client: 'M. et Mme Dupont', reseau: 'tri400', amp: 40, nature: 'Alternatif 50 Hz',
      numero: 'DOS-2026-014', version: '1', date: new Date().toISOString().slice(0, 10),
      respNom: 'Électricité Martin SRL', respQualite: 'Installateur électricien', respTva: '', organisme: '' },
    surge: true,
    diffs: [d1, d2, d3],
    circuits: [
      c('Cuisinière', 'd1', 25, 4, 5, [pt('cuisiniere')]),
      c('Prises salon et chambre', 'd2', 20, 2.5, 3, salon),
      c('Prises cuisine', 'd2', 20, 2.5, 3, [pt('prise', { qty: 3 }), pt('prise', { mult: 2 }), pt('micro_ondes'), pt('hotte')], 'conduit'),
      c('Éclairage', 'd2', 16, 1.5, 3, ecl),
      c('Lave-vaisselle', 'd2', 20, 2.5, 3, [pt('lave_vaisselle')]),
      c('Lave-linge', 'd2', 20, 2.5, 3, [pt('lave_linge')]),
      c('Sèche-linge', 'd2', 20, 2.5, 3, [pt('seche_linge')]),
      c('Garage et hall', 'd2', 25, 2.5, 3, [pt('fluo', { sw: 'interrupteur' }), pt('lumiere', { sw: 'poussoir', nb: 3, dev: 'telerupteur' }), pt('prise', { h: true }), pt('prise', { mult: 2 })]),
      c('Four', 'd1', 20, 2.5, 3, [pt('four')]),
      c('Borne de recharge', 'd3', 16, 2.5, 3, [pt('borne')], 'conduit'),
    ],
  };
}

// ---------- état, annulation, sauvegarde ----------
function save() { try { localStorage.setItem(STORE, JSON.stringify(P)); } catch (e) { /* stockage indisponible */ } }
function load() { try { const s = localStorage.getItem(STORE); if (s) return JSON.parse(s); } catch (e) { /* ignore */ } return null; }
function mut(fn, msg) {
  undoStack.push(JSON.stringify(P));
  if (undoStack.length > 100) undoStack.shift();
  fn(); P.meta.stamp = new Date().toISOString(); save(); render();
  if (msg) toast(msg);
}
function undo() {
  if (!undoStack.length) return;
  P = JSON.parse(undoStack.pop()); sel = null; arm = null; pop = null; save(); render();
}
let toastTimer;
function toast(msg) {
  const t = $('#toast');
  t.innerHTML = `<span>${esc(msg)}</span><button data-act="undo">Annuler</button>`;
  t.hidden = false; clearTimeout(toastTimer); toastTimer = setTimeout(() => { t.hidden = true; }, 6000);
}

// ---------- accès au modèle ----------
// Version du document : saisie à la main, ou automatique (date et heure de la dernière modification).
function verText() {
  const m = P.meta; if (!m.autoVer) return m.version;
  const d = new Date(m.stamp || Date.now()), z = (n) => String(n).padStart(2, '0');
  return `${z(d.getDate())}/${z(d.getMonth() + 1)}/${d.getFullYear()} ${z(d.getHours())}:${z(d.getMinutes())}`;
}
function drawSig() { // réaffiche la signature enregistrée dans la zone de signature
  if (!$('#sigpad') || !P.meta.respSign) return;
  const im = new Image(); im.onload = () => { const cv = $('#sigpad'); if (cv) cv.getContext('2d').drawImage(im, 0, 0); }; im.src = P.meta.respSign;
}
const diff = (id) => P.diffs.find((d) => d.id === id);
const circ = (id) => P.circuits.find((c) => c.id === id);
function findPoint(id) { for (const c of P.circuits) { const p = c.pts.find((x) => x.id === id); if (p) return { c, p }; } return null; }
const selCircuit = () => (sel?.t === 'c' ? circ(sel.id) : sel?.t === 'p' ? findPoint(sel.id)?.c : null);
const net = () => RESEAUX[P.meta.reseau] || RESEAUX.tri400;
const isTri = (c) => c.cond === 5; // cond : 3 = circuit monophasé, 5 = circuit triphasé
const CABLES = { XVB: 'XVB · câble courant', EXVB: 'EXVB · extérieur ou enterré', XGB: 'XGB · sans halogène', VOB: 'VOB · fils sous tube', VVB: 'VVB · ancien câble' };
const cable = (c) => `${c.cab || 'XVB'} ${isTri(c) ? net().tri || 5 : 3}G${fr(c.sect)}`;
const diffName = (d) => `Différentiel ${d.sens} mA type ${d.type}`;

// Ordre d'affichage : pour chaque différentiel de tête, ses circuits puis ceux des différentiels en aval.
function layout() {
  const cols = [];
  const groups = [];
  for (const root of P.diffs.filter((d) => !d.parent)) {
    const g = { d: root, x0: cols.length, kids: [] };
    P.circuits.filter((c) => c.diff === root.id).forEach((c) => cols.push({ c }));
    for (const kid of P.diffs.filter((d) => d.parent === root.id)) {
      const k = { d: kid, x0: cols.length };
      const cs = P.circuits.filter((c) => c.diff === kid.id);
      if (cs.length) cs.forEach((c) => cols.push({ c })); else cols.push({ empty: kid.id });
      k.x1 = cols.length - 1; g.kids.push(k);
    }
    if (cols.length === g.x0) cols.push({ empty: root.id });
    g.x1 = cols.length - 1; groups.push(g);
  }
  return { cols, groups };
}
// Repérage RGIE 3.1.2.1 a : lettre par circuit, numéro d'ordre par point ; lettre seule si un seul appareil.
function labels() {
  const L = { c: {}, p: {} };
  layout().cols.filter((x) => x.c).forEach((col, i) => {
    const letter = i < 26 ? String.fromCharCode(65 + i) : 'A' + String.fromCharCode(65 + i - 26);
    L.c[col.c.id] = letter;
    col.c.pts.forEach((p, j) => { L.p[p.id] = col.c.pts.length === 1 ? letter : letter + (j + 1); });
  });
  return L;
}
// Éléments encore à poser sur le plan.
function todo() {
  const out = [];
  for (const c of P.circuits) for (const p of c.pts) {
    const missP = p.qty - p.pl.filter((x) => x.k === 'p').length;
    const missS = swSyms(p).length - p.pl.filter((x) => x.k === 's').length;
    if (missP > 0) out.push({ pid: p.id, k: 'p', n: missP });
    if (missS > 0) out.push({ pid: p.id, k: 's', n: missS });
  }
  return out;
}
const pname = (p) => TYPES[p.type].n + (p.type !== 'prise' ? '' : (p.mult > 1 ? ' ' + MULT[p.mult - 1].toLowerCase() : '') + (p.h ? ' étanche' : '') + (p.int ? ' avec interrupteur' : ''));
const rowsOf = () => 1; // un point occupe toujours une ligne de l'unifilaire
const spanOf = (p) => (p.show === 'each' ? Math.max(1, p.qty) : 1); // symboles dessinés côte à côte sur cette ligne
const SYM_W = 36;
const multW = (p) => (p.type === 'prise' ? Math.round((priseN(p) - 1) * PITCH * 0.85) : 0); // allongement d'un socle multiple sur l'unifilaire
const swSyms = (p) => (!TYPES[p.type].light || !CMDS[p.sw] ? [] : p.sw === 'poussoir' ? Array(p.nb || 1).fill('poussoir') : CMDS[p.sw].syms);
const devKeys = (t) => Object.keys(DEVS).filter((k) => !DEVS[k].board && (!DEVS[k].light || (t.light && !t.selfsw)));
const swSymbol = (p, i = 0) => swSyms(p)[Math.min(i, swSyms(p).length - 1)] || 'interrupteur';

// ---------- règles ----------
function findings() {
  const F = [], L = labels();
  const add = (sev, msg, ref, s, v) => F.push({ sev, msg, ref, sel: s, view: v });
  for (const c of P.circuits) {
    const d = diff(c.diff), name = `Circuit ${L.c[c.id]} (${c.name})`, s = { t: 'c', id: c.id };
    const socles = c.pts.filter((p) => TYPES[p.type].socle || (c.pts.length > 1 && (TYPES[p.type].fixe || TYPES[p.type].eau))).reduce((a, p) => a + (p.qty || 1), 0);
    if (socles > 8) add('err', `${name} : ${socles} prises, le maximum est 8 par circuit. Déplacez-en sur un autre circuit.`, '5.3.5.2 b', s, 'installation');
    if (c.cal > MAX_DISJ[c.sect]) add('err', `${name} : disjoncteur ${c.cal} A trop fort pour du ${fr(c.sect)} mm². Maximum ${MAX_DISJ[c.sect]} A.`, '4.4.1.4, tableau 4.11', s, 'installation');
    if (c.pts.some((p) => TYPES[p.type].socle) && c.sect < 2.5) add('err', `${name} : un circuit avec des prises demande au moins du 2,5 mm².`, '5.2.1.2', s, 'installation');
    const need30 = c.pts.some((p) => { const t = TYPES[p.type]; return t.socle || t.light || t.eau; });
    if (need30 && d.sens > 30) add('err', `${name} : prises, éclairage et machines à eau doivent être sous un différentiel de 30 mA.`, '4.2.4.3 b', s, 'installation');
    const ded = c.pts.find((p) => TYPES[p.type].dedie);
    if (ded && c.pts.length > 1) add('err', `${name} : ${TYPES[ded.type].n.toLowerCase()} doit être seul(e) sur son circuit.`, '5.2.1.2', s, 'installation');
    if (c.pts.some((p) => TYPES[p.type].borne)) {
      if (d.sens > 30 || P.circuits.filter((x) => x.diff === d.id).length > 1) add('err', `${name} : la borne de recharge demande son propre différentiel de 30 mA.`, '7.22.4.1 b', s, 'installation');
      else if (d.type !== 'B') add('warn', `${name} : vérifiez que la borne ou son différentiel détecte les courants continus (type B, ou détection intégrée à la borne).`, '7.22.4.1 b', s, 'installation');
    }
    for (const p of c.pts) if (DEVS[p.dev]?.light && p.sw !== 'poussoir') add('warn', `${L.p[p.id]} (${DEVS[p.dev].n.toLowerCase()}) : cet appareil se commande par des boutons-poussoirs. Changez la commande de ce point.`, '', { t: 'p', id: p.id }, 'installation');
    if (isTri(c) && !net().tri) add('err', `${name} : circuit triphasé alors que le raccordement est monophasé. Changez l'alimentation du circuit ou le réglage du compteur.`, '', s, 'installation');
    if (c.cab === 'VOB' && !['conduit', 'tube'].includes(c.pose)) add('warn', `${name} : des fils VOB se posent dans un tube. Changez la pose du câble ou le type de câble.`, '', s, 'installation');
    for (const p of c.pts) if (p.type === 'prise' && p.pe === false) add('warn', `${L.p[p.id]} : prise dessinée sans contact de terre. Tous les socles doivent en avoir un, sauf en très basse tension de sécurité ou sur transformateur de séparation.`, '5.3.5.2 b', { t: 'p', id: p.id }, 'installation');
    if (!c.pts.length) add('warn', `${name} : ce circuit est vide.`, '', s, 'installation');
  }
  for (const d of P.diffs) {
    const n = P.circuits.filter((c) => c.diff === d.id).length;
    if (d.sens <= 30 && n > 8) add('err', `${diffName(d)} : ${n} circuits, le maximum est 8. Ajoutez un second différentiel 30 mA.`, '4.2.4.3 b', { t: 'd', id: d.id }, 'installation');
    if (!d.parent && d.sens > 300) add('err', 'Le différentiel de tête ne peut pas dépasser 300 mA.', '4.2.4.3 b', { t: 'd', id: d.id }, 'installation');
    if (!d.parent && d.In < 40) add('err', 'Le différentiel de tête doit faire au moins 40 A.', '5.3.5.3 a', { t: 'd', id: d.id }, 'installation');
  }
  if (P.circuits.filter((c) => c.pts.some((p) => TYPES[p.type].light)).length < 2) add('err', 'Il faut au moins deux circuits d\'éclairage distincts dans un logement de plus de deux pièces.', '5.3.5.2 b', null, 'installation');
  const m = P.meta;
  [['adresse', 'l\'adresse de l\'installation'], ['respNom', 'le nom du responsable des travaux'], ['respQualite', 'la qualité du responsable des travaux'],
    ['respTva', 'le numéro de TVA du responsable des travaux'], ['numero', 'le numéro du document'], ['version', 'la version du document'], ['date', 'la date du document']]
    .forEach(([k, t]) => { if (!String(m[k] || '').trim() && !(k === 'version' && m.autoVer)) add(k === 'respTva' ? 'warn' : 'err', `Il manque ${t}${k === 'respTva' ? ' (obligatoire si vous êtes assujetti)' : ''}.`, '3.1.2.1 a', null, 'projet'); });
  const miss = todo().reduce((a, t) => a + t.n, 0);
  if (miss) add('err', `${miss} élément${miss > 1 ? 's ne sont' : ' n\'est'} pas encore placé${miss > 1 ? 's' : ''} sur le plan.`, '3.1.2.3 a', null, 'plan');
  return F;
}

// ---------- dessin de l'unifilaire ----------
const COLW = 96, X0 = 170, Y_SUP = 30, Y_BUS1 = 95, Y_BUS2 = 150, Y_BRK = 162, Y_PT = 318, DY = 54;
const DEV_W = 28; // largeur ajoutée à une colonne dont un point passe par un appareil de tableau
const contact = (x, y) => `<path class="wire" d="M${x} ${y} V${y + 6} M${x} ${y + 30} L${x - 9} ${y + 8}"/><circle cx="${x - 9}" cy="${y + 8}" r="2.6"/>`;
// Pagination de l'unifilaire : sous cette échelle le schéma imprimé n'est plus lisible, on passe à la feuille suivante.
// Le RGIE n'impose pas de forme pour les renvois entre feuilles : on écrit « Suite page n » en clair.
const PAGE_KMIN = 0.75, PAGE_AW = 1063;
const colW = (col) => COLW + (col.c ? Math.max(0, ...col.c.pts.map((p) => (DEVS[p.dev] ? DEV_W : 0) + (spanOf(p) - 1) * (SYM_W + multW(p)) + multW(p))) : 0);
function uniPages() {
  const { cols, groups } = layout(), w = cols.map(colW), maxW = PAGE_AW / (PAGE_KMIN / (P.meta.fmt === 'A3' ? 1.414 : 1)) - X0 - 40; // en A3 la feuille est 1,41 fois plus grande : plus de circuits par feuille
  const width = (a, b) => { let t = 0; for (let i = a; i <= b; i++) t += w[i]; return t; };
  const units = [];
  const push = (a, b) => { // une unité trop large pour une feuille est coupée entre deux circuits
    let s0 = a;
    for (let i = a; i <= b; i++) if (i > s0 && width(s0, i) > maxW) { units.push([s0, i - 1]); s0 = i; }
    units.push([s0, b]);
  };
  for (const g of groups) { // on garde un différentiel de tête entier si possible, sinon on coupe entre ses différentiels
    if (width(g.x0, g.x1) <= maxW) { units.push([g.x0, g.x1]); continue; }
    const k0 = g.kids.length ? g.kids[0].x0 : g.x1 + 1;
    if (k0 > g.x0) push(g.x0, k0 - 1);
    for (const k of g.kids) push(k.x0, k.x1);
  }
  // sauts de page manuels : un circuit marqué « nouvelle feuille » commence toujours une feuille
  const forced = new Set(); cols.forEach((col, i) => { if (i > 0 && col.c && col.c.brk) forced.add(i); });
  const parts = [];
  for (const [a, b] of units) { let s0 = a; for (let i = a + 1; i <= b; i++) if (forced.has(i)) { parts.push([s0, i - 1]); s0 = i; } parts.push([s0, b]); }
  const pages = [];
  for (const [a, b] of parts) {
    const last = pages[pages.length - 1];
    if (last && !forced.has(a) && width(last.a, b) <= maxW) last.b = b; else pages.push({ a, b });
  }
  return pages;
}
// pg : { a, b, i, pages } pour ne dessiner que les colonnes a..b (feuille i) ; sans pg, tout le schéma.
function drawUni(interactive, pg) {
  const { cols, groups } = layout(), L = labels(), pages = pg ? pg.pages : interactive ? uniPages() : [];
  const a = pg ? pg.a : 0, b = pg ? pg.b : cols.length - 1, first = !pg || pg.i === 0;
  const inR = (i) => i >= a && i <= b, pageOf = (i) => pages.findIndex((p) => i >= p.a && i <= p.b);
  const xs = []; let acc = X0;
  for (let i = 0; i <= cols.length; i++) { xs.push(acc); if (i < cols.length && inR(i)) acc += colW(cols[i]); }
  const colX = (i) => xs[i], xR = xs[cols.length];
  const maxPts = Math.max(1, ...cols.filter((col, i) => col.c && inR(i)).map((col) => col.c.pts.reduce((n, p) => n + rowsOf(p), 0)));
  const W = xR + 20, H = Y_PT + maxPts * DY + (interactive ? 40 : 0);
  let s = '';
  const hit = (x, y, w, h, t, id) => (interactive ? `<rect class="hit" x="${x}" y="${y}" width="${w}" height="${h}" rx="6" data-act="sel" data-t="${t}" data-id="${id}"/>` : '');
  const plus = (x, y, t, id, r = 12, cls = '') => (interactive ? `<g class="plus${cls}" data-act="plus" data-t="${t}" data-id="${id}"><title>Ajouter ici</title><circle cx="${x}" cy="${y}" r="${r}"/><text x="${x}" y="${y + 6}" text-anchor="middle">+</text></g>` : '');
  let late = '';
  const selBox = (x, y, w, h, t, id) => (interactive && sel?.t === t && sel.id === id ? `<rect class="selbox" x="${x}" y="${y}" width="${w}" height="${h}" rx="6"/>` : '');
  const ref = (x, y, t, anchor = 'start') => `<text class="small" x="${x}" y="${y}" text-anchor="${anchor}" font-style="italic">${t}</text>`;
  // arrivée : compteur, terre, ligne d'alimentation (ou renvoi vers la feuille précédente)
  const heads = groups.filter((g) => inR(g.x0)), more = groups.some((g) => g.x0 > b);
  if (first) {
    s += selBox(4, Y_SUP - 24, 64, 76, 'm', 'meter') + sym('compteur', 16, Y_SUP - 20)
      + `<text class="small" x="36" y="${Y_SUP + 32}" text-anchor="middle">${net().t}</text><text class="small" x="36" y="${Y_SUP + 45}" text-anchor="middle">${P.meta.amp || 40} A</text>` + hit(4, Y_SUP - 24, 64, 76, 'm', 'meter');
    s += sym('terre', 76, Y_SUP + 36) + `<text class="small" x="112" y="${Y_SUP + 62}">Terre</text>`;
    if (P.surge) s += selBox(112, Y_SUP + 6, 32, 46, 's', 'surge') + `<path class="wire" d="M128 ${Y_SUP} V${Y_SUP + 13.6} M128 ${Y_SUP + 30.4} V${Y_SUP + 46} H96"/>` + sym('parafoudre', 116, Y_SUP + 10, 0.6) + hit(112, Y_SUP + 6, 32, 46, 's', 'surge');
  } else if (heads.length) s += ref(20, Y_SUP - 8, `Suite de la page ${pg.i} · arrivée du compteur`);
  if (heads.length) s += `<path class="wire" d="M${first ? 49 : 20} ${Y_SUP} H${more ? xR + 10 : colX(heads[heads.length - 1].x0)}"/>` + (more ? ref(xR + 10, Y_SUP - 8, `Suite page ${pg.i + 2}`, 'end') : '');
  if (interactive) s += `<path class="ghostwire" d="M${colX(groups[groups.length - 1].x0)} ${Y_SUP} H${colX(cols.length) - 26}"/>` + plus(colX(cols.length) - 14, Y_SUP, 'm', 'meter');
  const drawDiff = (d, yTop, yBus, x0, x1) => {
    if (Math.min(x1, b) < Math.max(x0, a)) return; // ce différentiel n'a rien sur cette feuille
    const here = inR(x0), x = colX(x0);
    if (here) {
      s += selBox(x - 26, yTop - 2, 150, yBus - yTop + 2, 'd', d.id);
      s += `<path class="wire" d="M${x} ${yTop} V${yTop + 8}"/>` + contact(x, yTop + 8) + `<path class="wire" d="M${x} ${yTop + 38} V${yBus}"/>`;
      s += `<text class="small" x="${x + 8}" y="${yTop + 20}">${d.In}/${fr(d.sens / 1000)}A</text><text class="small" x="${x + 8}" y="${yTop + 33}">Type ${d.type} · ${net().p}P</text>`;
    }
    const xl = here ? x - 8 : X0 - 60, xr = x1 > b ? xR + 10 : colX(x1) + 8;
    s += `<path class="bus" d="M${xl} ${yBus} H${xr}"/>`;
    if (here) s += hit(x - 26, yTop - 2, 150, yBus - yTop + 2, 'd', d.id);
    else s += ref(xl, yBus - 6, `Suite de la page ${pageOf(x0) + 1} · différentiel ${d.In}/${fr(d.sens / 1000)}A`);
    if (x1 > b) s += ref(xr, yBus - 6, `Suite page ${pg.i + 2}`, 'end');
    else late += plus(colX(x1) + 24, yBus, 'd', d.id, 11);
  };
  for (const g of groups) {
    drawDiff(g.d, Y_SUP, Y_BUS1, g.x0, g.x1);
    for (const k of g.kids) drawDiff(k.d, Y_BUS1, Y_BUS2, k.x0, k.x1);
  }
  cols.forEach((col, i) => {
    if (!inR(i)) return;
    const x = colX(i), cw = xs[i + 1] - x;
    if (col.empty) {
      if (interactive) s += `<path class="ghostwire" d="M${x} ${diff(col.empty).parent ? Y_BUS2 : Y_BUS1} V${Y_BRK + 16}"/>` + plus(x, Y_BRK + 30, 'd', col.empty, 14) + `<text class="small" x="${x}" y="${Y_BRK + 60}" text-anchor="middle">circuit</text>`;
      return;
    }
    const c = col.c, d = diff(c.diff), yBus = d.parent ? Y_BUS2 : Y_BUS1;
    const nRows = c.pts.reduce((a, p) => a + rowsOf(p), 0);
    const yEnd = nRows ? Y_PT + (nRows - 1) * DY : Y_BRK + 60;
    const ps = POSE[c.pose] || POSE.encastre, nCond = isTri(c) ? net().tri || 5 : 3;
    s += selBox(x - 30, Y_BRK - 6, cw - 8, Y_PT - Y_BRK - 22, 'c', c.id);
    s += `<path class="wire" d="M${x} ${yBus} V${Y_BRK}"/>` + contact(x, Y_BRK) + `<path class="wire" d="M${x} ${Y_BRK + 30} V${yEnd}"/>`;
    s += `<text class="lbl" x="${x - 14}" y="${Y_BRK + 44}" text-anchor="end">${L.c[c.id]}</text><text class="small" x="${x + 6}" y="${Y_BRK + 14}">C${c.cal}</text><text class="small" x="${x + 6}" y="${Y_BRK + 26}">${isTri(c) ? net().p : 2}P</text>`;
    // câble : nombre de conducteurs (C12), marques de pose (famille C) d'un côté du trait, nom du câble de l'autre
    s += `<path class="wire" stroke-width="1.2" d="M${x - 5} ${Y_BRK + 62} L${x + 5} ${Y_BRK + 54}"/><text class="small" x="${x + 8}" y="${Y_BRK + 57}">${nCond}</text>`;
    s += `<g class="sy" transform="translate(${x} ${Y_PT - 62}) rotate(-90) translate(-20 -26)">${ps.svg}</g>`;
    s += `<text class="small" transform="translate(${ps.below ? x - 6 : x + 14} ${Y_PT - 34}) rotate(-90)">${esc(cable(c))}</text>`;
    s += hit(x - 30, Y_BRK - 6, cw - 8, Y_PT - Y_BRK - 22, 'c', c.id);
    let row = 0;
    c.pts.forEach((p, j) => {
      const n = spanOf(p), y0 = Y_PT + row * DY, off = DEVS[p.dev] ? DEV_W : 0, adv = SYM_W + multW(p), wide = (n - 1) * adv;
      s += selBox(x - 30, y0 - 25, cw - 8, 50, 'p', p.id);
      const feed = ROT[p.type] ? wide + 5.1 : 0; // le trait rejoint la tige de la prise et traverse les prises d'une même ligne
      s += `<path class="wire" d="M${x} ${y0} H${x + 12 + off + feed}"/>`;
      for (let r = 0; r < n; r++) s += symUni(p, x + 12 + off + r * adv, y0 - 17, 0.85); // identiques : un seul repère, symboles côte à côte
      if (off) s += `<rect x="${x + 2.25}" y="${y0 - 6}" width="25.5" height="12" fill="#fff"/>` + sym(p.dev, x, y0 - 15, 0.75);
      if (c.pts.length > 1) s += `<text class="small" x="${x - 6}" y="${y0 + 4}" text-anchor="end">${j + 1}</text>`;
      if (p.qty > 1 && n === 1) s += `<text class="small" x="${x + 42 + off + multW(p)}" y="${y0 - 12}">x${p.qty}</text>`;
      if (swSyms(p).length) s += sym(p.sw, x + 40 + off + wide, y0 - 6, 0.5) + (swSyms(p).length > 1 && p.sw === 'poussoir' ? `<text class="small" x="${x + 50 + off + wide}" y="${y0 + 24}" text-anchor="middle">x${p.nb}</text>` : '');
      if (p.txt) s += `<text class="small" x="${x + 14 + off}" y="${y0 + 26}" font-style="italic">${esc(String(p.txt).slice(0, 22))}</text>`;
      s += hit(x - 30, y0 - 25, cw - 8, 50, 'p', p.id);
      if (sel?.t === 'p' && sel.id === p.id) late += plus(x + cw - 34, y0 + 14, 'p', p.id, 9);
      row += 1;
    });
    if (interactive) s += `<path class="ghostwire" d="M${x} ${yEnd} V${yEnd + 22}"/>` + plus(x, yEnd + 34, 'c', c.id);
  });
  // aperçu des sauts de page pendant qu'on dessine
  if (interactive && pages.length > 1) pages.slice(0, -1).forEach((p, j) => {
    const xb = colX(p.b + 1) - 40;
    late += `<path class="pagebreak" d="M${xb} 4 V${H - 4}"/><text class="small pagelbl" x="${xb - 6}" y="14" text-anchor="end">Page ${j + 1}</text><text class="small pagelbl" x="${xb + 6}" y="14">Page ${j + 2}</text>`;
  });
  return { w: W, h: H, html: s + late };
}

// ---------- dessin du plan ----------
const PLAN_W = 900, PLAN_H = 600;
function drawPlan(interactive) {
  const L = labels();
  let s = ROOMS.map(([n, , x, y, w, h]) => `<rect class="room" x="${x}" y="${y}" width="${w}" height="${h}"/><circle cx="${x + w / 2}" cy="${y + h / 2}" r="11" fill="none" stroke="#5d6878"/><text class="roomn" x="${x + w / 2}" y="${y + h / 2 + 5}" text-anchor="middle">${n}</text>`).join('');
  s += `<text class="roomn" x="20" y="575">${ROOMS.map(([n, name]) => `${n} ${name}`).join('   ·   ')}</text>`;
  s += sym('tableau', 428, 326, 0.9) + sym('compteur', 468, 324, 0.7) + '<text class="small" x="430" y="366">Tableau</text>';
  for (const c of P.circuits) for (const p of c.pts) { let ns = 0; p.pl.forEach((pl, i) => {
    const on = sel?.t === 'p' && sel.id === p.id, si = pl.k === 's' ? ns++ : 0;
    s += `<g class="placed${on ? ' sel' : ''}" ${interactive ? `data-pl="${p.id}:${i}"` : ''} transform="translate(${pl.x} ${pl.y})">`
      + (interactive ? '<rect class="hit" x="-20" y="-20" width="40" height="46" rx="6"/>' : '')
      + (pl.k === 's' ? sym(swSymbol(p, si), -14, -14, 0.7) : symOf(p, -14, -14, 0.7)) + `<text class="small" y="25" text-anchor="middle" font-weight="700">${L.p[p.id]}</text></g>`;
  }); }
  return { w: PLAN_W, h: PLAN_H, html: s };
}

// ---------- vues ----------
const field = (k, label, req, type = 'text') => `<label class="f"><span class="${req ? 'req' : ''}">${label}</span><input type="${type}" data-meta="${k}" value="${esc(P.meta[k])}"></label>`;
function viewProjet() {
  return `<div class="scroll"><div class="form">
    <h1>Le projet</h1><p class="sub">Ces informations apparaissent dans le cadre en bas de chaque page du dossier.</p>
    <h2>L'installation</h2>${field('adresse', 'Adresse de l\'installation', 1)}
    <div class="grid2">
      <label class="f">Type de raccordement<select data-meta="reseau">${opt(Object.keys(RESEAUX), P.meta.reseau, (v) => RESEAUX[v].n)}</select></label>
      ${field('client', 'Client (facultatif)')}
    </div>
    <h2>Le responsable des travaux</h2>
    <div class="grid2">${field('respNom', 'Nom ou entreprise', 1)}${field('respQualite', 'Qualité', 1)}${field('respTva', 'Numéro de TVA')}</div>
    <div class="fgroup">Signature du responsable (facultatif)
      <div class="sigwrap"><canvas id="sigpad" width="480" height="140" aria-label="Zone de signature"></canvas></div>
      <div class="row"><button data-act="sigclear" ${P.meta.respSign ? '' : 'disabled'}>Effacer la signature</button></div>
      <p class="hint">Signez à la souris ou au doigt : la signature sera imprimée dans le cadre de chaque page. La case de l'organisme agréé reste vide, pour sa signature manuscrite.</p></div>
    <h2>Le document</h2>
    <div class="grid2">${field('numero', 'Numéro du dossier', 1)}${field('version', 'Version', 1)}${field('date', 'Date', 1, 'date')}${field('organisme', 'Organisme de contrôle (facultatif)')}</div>
    <label class="chk"><input type="checkbox" data-meta="autoVer" ${P.meta.autoVer ? 'checked' : ''}> Version automatique : date et heure de la dernière modification${P.meta.autoVer ? ` (actuellement ${verText()})` : ''}</label>
    <div class="row"><button class="primary" data-act="go" data-v="installation">Continuer vers l'installation →</button></div>
  </div></div>`;
}
function opt(vals, cur, fmt = (v) => v) { return vals.map((v) => `<option value="${v}"${String(v) === String(cur) ? ' selected' : ''}>${fmt(v)}</option>`).join(''); }
function panel() {
  const L = labels();
  if (sel?.t === 'c' && circ(sel.id)) {
    const c = circ(sel.id);
    return `<p class="big">Circuit ${L.c[c.id]}</p><p class="sub">${c.pts.length} élément${c.pts.length > 1 ? 's' : ''}</p>
      <label class="f">Nom<input data-c="name" value="${esc(c.name)}"></label>
      <label class="f">Disjoncteur<select data-c="cal">${opt([10, 16, 20, 25, 32, 40], c.cal, (v) => v + ' A')}</select></label>
      <label class="f">Type de câble<select data-c="cab">${opt(Object.keys(CABLES), c.cab || 'XVB', (v) => CABLES[v])}</select></label>
      <label class="f">Section du câble<select data-c="sect">${opt([1.5, 2.5, 4, 6, 10], c.sect, (v) => fr(v) + ' mm²')}</select></label>
      <label class="f">Alimentation du circuit<select data-c="cond">${opt(net().tri || isTri(c) ? [3, 5] : [3], c.cond, (v) => (v === 5 ? 'Triphasé' : 'Monophasé'))}</select></label>
      <div class="fgroup">Pose du câble<div class="poses">${Object.keys(POSE).map((k) => `<button class="${c.pose === k ? 'on' : ''}" data-act="setpose" data-v="${k}" title="${POSE[k].n} · symbole officiel ${POSE[k].id}">${poseIcon(k)}<span>${POSE[k].n}</span></button>`).join('')}</div></div>
      <label class="f">Protégé par<select data-c="diff">${opt(P.diffs.map((d) => d.id), c.diff, (v) => diffName(diff(v)))}</select></label>
      <div class="fgroup">Impression<label class="chk"><input type="checkbox" data-c="brk" ${c.brk ? 'checked' : ''}> Commencer une nouvelle feuille à ce circuit</label></div>
      <p class="hint">Pour ajouter ici : bouton + du schéma, ou glissez un symbole depuis la bibliothèque.</p>
      <div class="row"><button class="danger" data-act="delc">Supprimer ce circuit</button></div>`;
  }
  if (sel?.t === 'p' && findPoint(sel.id)) {
    const { c, p } = findPoint(sel.id), t = TYPES[p.type], i = c.pts.indexOf(p);
    return `<p class="big">${L.p[p.id]} · ${pname(p)}</p><p class="sub">Circuit ${L.c[c.id]}, ${esc(c.name)}</p>
      ${p.type === 'prise' ? `<label class="f">Prises sur le même socle<select data-p="mult">${opt([1, 2, 3, 4], p.mult || 1, (v) => MULT[v - 1])}</select></label>` : ''}
      ${p.type === 'prise' ? `<div class="fgroup">Options de la prise
        <label class="chk"><input type="checkbox" data-p="pe" ${p.pe !== false ? 'checked' : ''}> Contact de terre (conducteur de protection)</label>
        <label class="chk"><input type="checkbox" data-p="kid" ${p.kid !== false ? 'checked' : ''}> Sécurité enfant</label>
        <label class="chk"><input type="checkbox" data-p="h" ${p.h ? 'checked' : ''}> Étanche (extérieur, pièce humide)</label>
        <label class="chk"><input type="checkbox" data-p="int" ${p.int ? 'checked' : ''}> Interrupteur intégré</label></div>` : ''}
      ${t.dedie ? '' : `<label class="f">${t.light ? 'Nombre de luminaires allumés ensemble' : p.type === 'prise' ? 'Nombre de socles identiques' : 'Nombre d\'éléments identiques'}<select data-p="qty">${opt([1, 2, 3, 4, 5, 6, 7, 8], p.qty)}</select></label>
      ${p.qty > 1 ? `<label class="f">Affichage sur le schéma<select data-p="show">${opt(['count', 'each'], p.show || 'count', (v) => (v === 'each' ? `${p.qty} symboles côte à côte` : `Un seul symbole avec « x${p.qty} »`))}</select></label>` : ''}`}
      ${t.light ? `      ${t.selfsw ? '' : `<label class="f">Commandé par<select data-p="sw">${opt(['', ...Object.keys(CMDS)], p.sw, (v) => (v ? CMDS[v].n : 'Aucune commande'))}</select></label>`}` : ''}
      ${t.light && !t.selfsw && p.sw === 'poussoir' ? `<label class="f">Nombre de boutons-poussoirs<select data-p="nb">${opt([1, 2, 3, 4, 5, 6], p.nb || 1)}</select></label>` : ''}
      <label class="f">Passe par un appareil du tableau<select data-p="dev">${opt(['', ...devKeys(t)], p.dev || '', (v) => (v ? DEVS[v].n : 'Aucun'))}</select></label>
      ${t.hors || DEVS[p.dev]?.hors ? '<p class="hint">Un symbole de cet élément n\'est pas dans le tableau officiel : il sera expliqué dans la légende du dossier.</p>' : ''}
      <label class="f">Texte à côté du symbole (facultatif)<input data-p="txt" maxlength="22" value="${esc(p.txt || '')}" placeholder="ex. plan de travail"></label>
      <label class="f">Déplacer vers le circuit<select data-p="move">${opt(P.circuits.map((x) => x.id), c.id, (v) => `${L.c[v]} · ${esc(circ(v).name)}`)}</select></label>
      <div class="row"><button data-act="up" ${i === 0 ? 'disabled' : ''}>↑ Monter</button><button data-act="down" ${i === c.pts.length - 1 ? 'disabled' : ''}>↓ Descendre</button></div>
      ${p.pl.length ? `<p class="hint">Placé ${p.pl.length} fois sur le plan.</p><div class="row"><button data-act="unplace">Retirer du plan</button></div>` : '<p class="hint">Pas encore placé sur le plan.</p>'}
      <div class="row"><button class="danger" data-act="delp">Supprimer cet élément</button></div>`;
  }
  if (sel?.t === 'd' && diff(sel.id)) {
    const d = diff(sel.id), n = P.circuits.filter((c) => c.diff === d.id).length, kids = P.diffs.some((x) => x.parent === d.id);
    return `<p class="big">Différentiel</p><p class="sub">${n} circuit${n > 1 ? 's' : ''}${d.parent ? '' : ' · en tête d\'installation'}</p>
      <label class="f">Sensibilité<select data-d="sens">${opt([30, 100, 300], d.sens, (v) => v + ' mA')}</select></label>
      <label class="f">Type<select data-d="type">${opt(['A', 'B'], d.type, (v) => 'Type ' + v)}</select></label>
      <label class="f">Intensité<select data-d="In">${opt([25, 40, 63], d.In, (v) => v + ' A')}</select></label>
      <p class="hint">Pour ajouter ici : bouton + du schéma, ou glissez un symbole depuis la bibliothèque.</p>
      <div class="row"><button class="danger" data-act="deld" ${n || kids || P.diffs.length < 2 ? 'disabled' : ''}>Supprimer ce différentiel</button></div>
      ${n || kids ? '<p class="hint">Videz-le d\'abord pour pouvoir le supprimer.</p>' : ''}`;
  }
  if (sel?.t === 'm') return `<p class="big">Compteur</p><p class="sub">Arrivée du réseau</p>
      <label class="f">Type de raccordement<select data-meta="reseau">${opt(Object.keys(RESEAUX), P.meta.reseau, (v) => RESEAUX[v].n)}</select></label>
      <label class="f">Intensité du raccordement<select data-meta="amp">${opt([25, 32, 40, 50, 63], P.meta.amp, (v) => v + ' A')}</select></label>
      <p class="hint">Le nombre de pôles des différentiels et des disjoncteurs suit ce réglage.</p>
      <p class="hint">Pour ajouter ici : bouton + du schéma, ou glissez un symbole depuis la bibliothèque.</p>`;
  if (sel?.t === 's' && P.surge) return `<p class="big">Parafoudre</p><p class="sub">En tête du tableau, relié à la terre</p>
      <p class="hint">Ce symbole n'est pas dans le tableau officiel : il sera expliqué dans la légende du dossier.</p>
      <div class="row"><button class="danger" data-act="delsurge">Retirer le parafoudre</button></div>`;
  return '<p class="big">Rien de sélectionné</p><p class="hint">Cliquez sur un circuit, un élément ou un différentiel du schéma pour le modifier.</p>';
}
// Ajout : trois gestes, une seule logique. Bouton + du schéma (bibliothèque réduite à ce qui s'y branche),
// glisser-déposer depuis la bibliothèque, ou clic dans la bibliothèque quand un endroit est sélectionné.
// accepts : le symbole k se branche-t-il directement sur la cible tg ?
function accepts(tg, k) {
  if (!tg) return false;
  if (PRE[k]) return PRE[k].head ? tg.t === 'm' : tg.t === 'd' && !!diff(tg.id);
  const S = STRUCTS[k], cmd = CMDS[k], dev = DEVS[k], f = tg.t === 'p' ? findPoint(tg.id) : null;
  if (dev?.board) return tg.t === 'm';
  if (S?.struct === 'd') return tg.t === 'm' || (tg.t === 'd' && !!diff(tg.id) && !diff(tg.id).parent);
  if (S?.struct === 'c') return tg.t === 'd' && !!diff(tg.id);
  if (cmd) return !!f && !!TYPES[f.p.type].light && !TYPES[f.p.type].selfsw;
  if (dev) return !!f && devKeys(TYPES[f.p.type]).includes(k);
  return tg.t === 'c' && !!circ(tg.id);
}
// resolve : remonte de la cible visée vers son circuit puis son différentiel (lâcher une prise sur une prise l'ajoute à son circuit).
function resolve(tg, k) {
  if (DEVS[k]?.board || PRE[k]?.head) return { t: 'm', id: 'meter' };
  if (!tg) return null;
  const chain = [tg], f = tg.t === 'p' ? findPoint(tg.id) : null;
  if (f) chain.push({ t: 'c', id: f.c.id });
  const c = chain.find((x) => x.t === 'c');
  if (c && circ(c.id)) chain.push({ t: 'd', id: circ(c.id).diff });
  return chain.find((x) => accepts(x, k)) || null;
}
function where(k) {
  const S = STRUCTS[k], end = ' Glissez-le dessus, ou utilisez le bouton + du schéma.';
  if (PRE[k]) return 'Un circuit tout fait se place sous un différentiel.' + end;
  if (S?.struct === 'd') return 'Un différentiel se place après le compteur ou sous un différentiel de tête.' + end;
  if (S?.struct === 'c') return 'Un circuit se place sous un différentiel.' + end;
  if (CMDS[k]) return 'Un interrupteur se rattache au point lumineux qu\'il commande.' + end;
  if (DEVS[k]) return DEVS[k].light ? `${DEVS[k].n} : se rattache à un point lumineux.` + end : 'Cet appareil se rattache à l\'élément qu\'il commande.' + end;
  return 'Cet élément se place dans un circuit.' + end;
}
function addSym(tg, k) {
  const S = STRUCTS[k], cmd = CMDS[k], dev = DEVS[k];
  recents = [k, ...recents.filter((x) => x !== k)].slice(0, 6);
  if (PRE[k]) { // circuit tout fait : disjoncteur, câble et points d'un coup, avec son différentiel si besoin
    const v = { ...PRE[k], ...(net().tri ? PRE[k].tri : null) };
    const mk = (did) => ({ id: uid('c'), name: v.name, diff: did, cal: v.cal, sect: v.sect, cond: v.cond || 3, pose: v.pose || 'encastre',
      pts: v.pts.map(([type, o]) => ({ id: uid('p'), type, qty: 1, sw: '', pl: [], ...o })) });
    if (v.head) { const d = { id: uid('d'), ...v.diff, parent: null }, c = mk(d.id); return mut(() => { P.diffs.push(d); P.circuits.push(c); sel = { t: 'c', id: c.id }; }); }
    const c = mk(tg.id); return mut(() => { P.circuits.push(c); sel = { t: 'c', id: c.id }; });
  }
  if (dev?.board) {
    if (P.surge) { sel = { t: 's', id: 'surge' }; return render(); }
    return mut(() => { P.surge = true; sel = { t: 's', id: 'surge' }; }, 'Parafoudre ajouté en tête du tableau');
  }
  if (S?.struct === 'd') {
    const parent = tg.t === 'd' ? tg.id : null; // sur le compteur : nouveau différentiel de tête
    const d = { id: uid('d'), sens: parent || P.diffs.some((x) => !x.parent && x.sens > 30) ? 30 : 300, type: 'A', In: 40, parent };
    return mut(() => { P.diffs.push(d); sel = { t: 'd', id: d.id }; });
  }
  if (S?.struct === 'c') {
    const c = { id: uid('c'), name: 'Nouveau circuit', diff: tg.id, cal: 20, sect: 2.5, cond: 3, pose: 'encastre', pts: [] };
    return mut(() => { P.circuits.push(c); sel = { t: 'c', id: c.id }; });
  }
  const f = tg.t === 'p' ? findPoint(tg.id) : null;
  if (cmd) return mut(() => { f.p.sw = k; trimPlacements(f.p); sel = { t: 'p', id: f.p.id }; });
  if (dev) return mut(() => { f.p.dev = k; if (dev.light && f.p.sw !== 'poussoir') { f.p.sw = 'poussoir'; f.p.nb = f.p.nb || 2; trimPlacements(f.p); } sel = { t: 'p', id: f.p.id }; });
  const al = ALIAS[k], type = al ? al.type : k, t = TYPES[type], c = circ(tg.id);
  const p = { id: uid('p'), type, qty: 1, sw: t.light && !t.selfsw ? 'interrupteur' : '', pl: [], ...(al ? Object.fromEntries(Object.entries(al).filter(([key]) => !['n', 'id', 'type'].includes(key))) : null) };
  mut(() => { c.pts.push(p); sel = { t: 'c', id: c.id }; });
}
// Bibliothèque contextuelle ouverte par un bouton + : seulement ce qui se branche à cet endroit.
const popItems = () => CATALOG.filter((x) => accepts(pop, x.k) && !(x.k === 'parafoudre' && P.surge));
function popBody() {
  const q = norm(popQ.trim()), items = popItems().filter((x) => !q || norm(x.n).includes(q));
  if (!items.length) return '<p class="hint">Aucun symbole ne correspond.</p>';
  const cats = CATS.filter(([k]) => items.some((x) => x.cat === k));
  return cats.map(([k, n]) => `${cats.length > 1 ? `<h3>${n}</h3>` : ''}<div class="tiles">${items.filter((x) => x.cat === k).map((x) => tile(x.k, 'popadd', true)).join('')}</div>`).join('');
}
// Réglages rapides (clic droit sur un élément du schéma) : les valeurs principales, à faire défiler d'un clic.
function quickRows(tg) {
  const A = (v) => v + ' A';
  if (tg.t === 'c' && circ(tg.id)) return { title: `Circuit ${labels().c[tg.id]}`, o: circ(tg.id), rows: [
    ['cal', 'Disjoncteur', [10, 16, 20, 25, 32, 40], A], ['sect', 'Section', [1.5, 2.5, 4, 6, 10], (v) => fr(v) + ' mm²'],
    ['cab', 'Câble', Object.keys(CABLES), (v) => v],
    ...(net().tri ? [['cond', 'Alimentation', [3, 5], (v) => (v === 5 ? 'Triphasé' : 'Monophasé')]] : [])] };
  if (tg.t === 'd' && diff(tg.id)) return { title: 'Différentiel', o: diff(tg.id), rows: [
    ['sens', 'Sensibilité', [30, 100, 300], (v) => v + ' mA'], ['type', 'Type', ['A', 'B'], (v) => 'Type ' + v], ['In', 'Intensité', [25, 40, 63], A]] };
  if (tg.t === 'm') return { title: 'Compteur', o: P.meta, rows: [
    ['reseau', 'Raccordement', Object.keys(RESEAUX), (v) => RESEAUX[v].t], ['amp', 'Intensité', [25, 32, 40, 50, 63], A]] };
  const f = tg.t === 'p' ? findPoint(tg.id) : null;
  if (f && !TYPES[f.p.type].dedie) return { title: `${labels().p[tg.id]} · ${pname(f.p)}`, o: f.p, point: true, rows: [
    ...(f.p.type === 'prise' ? [['mult', 'Prises par socle', [1, 2, 3, 4], (v) => MULT[v - 1]]] : []),
    ['qty', f.p.type === 'prise' ? 'Nombre de socles' : 'Nombre', [1, 2, 3, 4, 5, 6, 7, 8], (v) => 'x' + v],
    ...(f.p.qty > 1 ? [['show', 'Affichage', ['count', 'each'], (v) => (v === 'each' ? 'Côte à côte' : 'Groupé')]] : [])] };
  return null;
}
const quickIdx = (q, row) => { const cur = q.o[row[0]] ?? (row[0] === 'show' ? 'count' : row[0] === 'amp' ? 40 : row[0] === 'reseau' ? 'tri400' : row[0] === 'cab' ? 'XVB' : row[0] === 'mult' ? 1 : undefined); return row[2].findIndex((v) => String(v) === String(cur)); };
function quickHtml(q) {
  return `<div class="pophead"><b>${esc(q.title)}</b><button class="ghost" data-act="popclose" aria-label="Fermer">✕</button></div>` + q.rows.map((row) => {
    const i = quickIdx(q, row), fmt = row[3], val = i < 0 ? q.o[row[0]] : row[2][i];
    return `<div class="qrow"><span>${row[1]}</span><button data-act="qstep" data-k="${row[0]}" data-d="-1" aria-label="${row[1]} : valeur précédente" ${i <= 0 ? 'disabled' : ''}>◀</button><b>${esc(fmt(val))}</b><button data-act="qstep" data-k="${row[0]}" data-d="1" aria-label="${row[1]} : valeur suivante" ${i >= row[2].length - 1 ? 'disabled' : ''}>▶</button></div>`;
  }).join('');
}
function renderPop() {
  const el = $('#pop');
  const q = pop && pop.kind === 'quick' ? quickRows(pop) : null;
  if (!pop || view !== 'installation' || (pop.kind === 'quick' ? !q || !q.rows.length : !popItems().length)) { pop = null; el.hidden = true; return; }
  if (q) {
    el.innerHTML = quickHtml(q); el.hidden = false;
    el.style.left = Math.max(8, Math.min(pop.x + 12, innerWidth - el.offsetWidth - 8)) + 'px';
    el.style.top = Math.max(8, Math.min(pop.y - 16, innerHeight - el.offsetHeight - 8)) + 'px';
    return;
  }
  const L = labels();
  const title = pop.t === 'm' ? 'Ajouter après le compteur' : pop.t === 'd' ? 'Ajouter sous ce différentiel' : pop.t === 'c' ? `Ajouter au circuit ${L.c[pop.id]}` : `Ajouter à l'élément ${L.p[pop.id]}`;
  el.innerHTML = `<div class="pophead"><b>${esc(title)}</b><button class="ghost" data-act="popclose" aria-label="Fermer">✕</button></div>`
    + (popItems().length > 9 ? `<input id="popq" type="search" placeholder="Chercher…" value="${esc(popQ)}" aria-label="Chercher un symbole">` : '') + `<div id="popbody">${popBody()}</div>`;
  el.hidden = false;
  el.style.left = Math.max(8, Math.min(pop.x + 16, innerWidth - el.offsetWidth - 8)) + 'px';
  el.style.top = Math.max(8, Math.min(pop.y - 24, innerHeight - el.offsetHeight - 8)) + 'px';
  const qi = $('#popq'); if (qi) qi.focus();
}
// Vue du schéma : déplacement et zoom, comme dans les outils de dessin (Figma, Miro).
const VPUI = `<div class="zoom"><button data-act="zout" title="Dézoomer">−</button><button id="zoomv" data-act="z100" title="Revenir à 100 %">100 %</button><button data-act="zin" title="Zoomer">+</button><button data-act="zfit" title="Voir tout (Maj + 1)">Ajuster</button></div>
      <p class="vphint">Molette : se déplacer · Ctrl + molette : zoomer · Glisser le fond, ou Ctrl / Espace + glisser : déplacer la vue</p>`;
function fitCam() {
  const vp = $('#vp'), sv = $('#sheet svg'); if (!vp || !sv) return;
  const w = +sv.getAttribute('width'), h = +sv.getAttribute('height');
  const k = Math.max(0.25, Math.min(1.5, (vp.clientWidth - 48) / w, (vp.clientHeight - 96) / h));
  cam[view] = { k, x: Math.max(24, (vp.clientWidth - w * k) / 2), y: Math.max(24, (vp.clientHeight - 48 - h * k) / 2) };
}
function applyCam() {
  const sh = $('#sheet'); if (!sh) return;
  if (!cam[view]) { fitCam(); if (!cam[view]) return; if (cam[view].k < 0.7) cam[view] = { k: 0.7, x: 24, y: 24 }; if (cam[view].k > 1) { cam[view].k = 1; cam[view].x = 24; cam[view].y = 24; } }
  const c = cam[view];
  sh.style.transform = `translate(${c.x}px, ${c.y}px) scale(${c.k})`;
  const z = $('#zoomv'); if (z) z.textContent = Math.round(c.k * 100) + ' %';
}
function zoomAt(f, cx, cy) {
  const c = cam[view], r = $('#vp').getBoundingClientRect();
  if (cx === undefined) { cx = r.left + r.width / 2; cy = r.top + r.height / 2; }
  const px = cx - r.left, py = cy - r.top, k = Math.max(0.25, Math.min(3, c.k * f));
  c.x = px - (px - c.x) * k / c.k; c.y = py - (py - c.y) * k / c.k; c.k = k; applyCam();
}
const norm = (t) => t.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
function tile(k, act = 'lib', short = false) { // short : nom court quand le titre de la catégorie dit déjà « circuit »
  const t = PRE[k] || STRUCTS[k] || CMDS[k] || DEVS[k] || ALIAS[k] || TYPES[k], label = short && PRE[k] ? PRE[k].name : t.n;
  return `<button class="tile" data-act="${act}" data-type="${k}" title="${esc(t.n)}${PRE[k] ? ` · ${esc(t.desc)}` : t.id ? ` · symbole officiel ${t.id}` : ' · hors tableau officiel, expliqué dans la légende'}">${symIcon(k)}<span>${esc(label)}</span></button>`;
}
// Ordre d'affichage dans chaque catégorie : du plus courant au plus rare (estimation, à ajuster après les tests utilisateurs).
const LIB_ORDER = {
  prises: ['prise', 'prise_double', 'prise_triple', 'prise_h', 'prise_inter', 'data', 'prise_tv', 'prise_rasoir'],
  eclairage: ['lumiere', 'applique', 'fluo', 'projecteur', 'lum_inter', 'secours', 'bloc_secours'],
  commande: ['interrupteur', 'va_et_vient', 'intermediaire', 'double_allumage', 'gradateur', 'poussoir', 'detecteur', 'bipolaire'],
  cuisine: ['lave_linge', 'seche_linge', 'lave_vaisselle', 'four', 'cuisiniere', 'hotte', 'frigo', 'congelateur', 'micro_ondes'],
  chauffage: ['boiler', 'chauffe_eau', 'chauffage', 'pac', 'accumulateur', 'thermostat'],
  energie: ['borne', 'panneaux', 'onduleur', 'batterie', 'transfo'],
  tableau: ['telerupteur', 'minuterie', 'contacteur', 'horaire', 'relais', 'crepusc', 'delesteur'],
  alarme: ['fumee', 'al_centrale', 'al_detect', 'al_contact', 'al_clavier', 'sirene', 'det_gaz', 'trompe'],
  parlo: ['sonnette', 'sonnerie', 'transfo_sonn', 'parlo_int', 'parlo_rue', 'video', 'gache', 'hp', 'vibreur'],
  domo: ['dom_centrale', 'dom_sortie', 'dom_entree', 'dom_var', 'dom_bouton', 'dom_ecran'],
  divers: ['ventilateur', 'volet', 'boite', 'moteur', 'appareil'],
};
function catItems(k) {
  const o = LIB_ORDER[k] || [], rank = (x) => { const i = o.indexOf(x.k); return i < 0 ? 99 : i; };
  return CATALOG.filter((x) => x.cat === k).sort((a, b) => rank(a) - rank(b));
}
function libBody() {
  const q = norm(libQuery.trim());
  if (q) {
    const byName = CATALOG.filter((s) => norm(s.n).includes(q));
    const hits = byName.length ? byName : CATALOG.filter((s) => norm(CATS.find((c) => c[0] === s.cat)[1]).includes(q));
    return hits.length ? `<div class="tiles">${hits.map((s) => tile(s.k)).join('')}</div>` : '<p class="hint">Aucun symbole ne correspond. Essayez un autre mot, ou « Autre appareil fixe ».</p>';
  }
  const rec = recents.length ? `<h2>Utilisés récemment</h2><div class="tiles">${recents.slice(0, 4).map((k) => tile(k)).join('')}</div>` : '';
  return rec + CATS.map(([k, n]) => {
    const items = catItems(k);
    const note = k === 'commande' ? '<p class="hint">Un interrupteur se rattache à la lampe qu\'il commande : glissez-le sur un point lumineux.</p>'
      : k === 'tableau' ? '<p class="hint">Ces appareils se trouvent dans le tableau : glissez-les sur l\'élément qu\'ils commandent.</p>' : '';
    return `<details data-cat="${k}"${openCat === k ? ' open' : ''}><summary>${n}<span class="count">${items.length}</span></summary>${note}<div class="tiles">${items.map((s) => tile(s.k, 'lib', true)).join('')}</div></details>`;
  }).join('');
}
function viewInstallation() {
  const u = drawUni(true);
  const seg = (v, t) => `<button class="${libMode === v ? 'on' : ''}" data-act="libmode" data-v="${v}" aria-pressed="${libMode === v}">${t}</button>`;
  const lib = libHidden ? '<button class="librail" data-act="libtoggle" title="Afficher la bibliothèque">»<span>Bibliothèque</span></button>'
    : `<div class="libhead">
        <div class="libtitle"><h2>Bibliothèque</h2><div class="seg" role="group" aria-label="Affichage de la bibliothèque">${seg('list', 'Liste')}${seg('grid', 'Grille')}</div>
          <button class="ghost mini" data-act="libtoggle" title="Replier la bibliothèque" aria-label="Replier la bibliothèque">«</button></div>
        <input id="libq" type="search" placeholder="Chercher : prise, four, borne…" value="${esc(libQuery)}" aria-label="Chercher un symbole">
        <p class="hint">Glissez un symbole sur le schéma, ou utilisez un bouton <b>+</b>.</p>
      </div>
      <div id="libbody" class="${libMode}">${libBody()}</div>`;
  return `<div class="work${libHidden ? ' nolib' : ''}">
    <aside class="side lib" id="lib">${lib}</aside>
    <section class="canvas" id="vp">
      <div class="sheet" id="sheet"><svg width="${u.w}" height="${u.h}" viewBox="0 0 ${u.w} ${u.h}">${u.html}</svg></div>
      ${VPUI.replace('</p>', ' · Clic droit sur un élément : réglages rapides</p>')}
    </section>
    <aside class="side right">${panel()}</aside></div>`;
}
function viewPlan() {
  const pl = drawPlan(true), L = labels(), T = todo();
  const items = T.map((t) => { const { p } = findPoint(t.pid); const on = arm && arm.pid === t.pid && arm.k === t.k;
    return `<button class="${on ? 'on' : ''}" data-act="arm" data-pid="${t.pid}" data-k="${t.k}">${t.k === 's' ? symIcon(swSymbol(p, p.pl.filter((x) => x.k === 's').length)) : symIconOf(p)}<span class="lab">${L.p[p.id]}</span><span>${t.k === 's' ? CMDS[p.sw].n : pname(p)}${t.n > 1 ? ` · reste ${t.n}` : ''}</span></button>`; }).join('');
  return `<div class="work">
    <aside class="side"><h2>À placer sur le plan</h2>
      <p class="hint">${arm ? 'Cliquez maintenant à l\'endroit voulu sur le plan.' : T.length ? 'Cliquez sur un élément, puis sur le plan. Vous pouvez aussi le faire glisser.' : ''}</p>
      <div class="todo">${items || '<div class="allgood">Tout est placé.</div>'}</div>
    </aside>
    <section class="canvas" id="vp">
      <div class="sheet" id="sheet"><svg id="plan" class="${arm ? 'planarmed' : ''}" width="${pl.w}" height="${pl.h}" viewBox="0 0 ${pl.w} ${pl.h}">${pl.html}</svg></div>
      ${VPUI}
    </section>
    <aside class="side right">${panel()}</aside></div>`;
}
function viewVerification() {
  const F = findings();
  const row = (f, i) => `<div class="finding ${f.sev}"><span class="tag">${f.sev === 'err' ? 'À corriger' : 'À vérifier'}</span>
    <div class="txt">${esc(f.msg)}${f.ref ? `<div class="ref">RGIE, Livre 1, ${f.ref}</div>` : ''}</div><button data-act="show" data-i="${i}">Voir</button></div>`;
  return `<div class="scroll"><div class="form"><h1>Prêt pour le contrôle ?</h1>
    <p class="sub">${F.length ? `${F.length} point${F.length > 1 ? 's' : ''} à regarder avant d'imprimer le dossier.` : ''}</p>
    ${F.length ? F.map(row).join('') : '<div class="allgood">Aucun problème détecté. Vous pouvez préparer le dossier.</div>'}
    <div class="row"><button class="primary" data-act="go" data-v="dossier">Voir le dossier →</button></div>
    <p class="note">Cet outil aide à préparer le dossier. Seul l'organisme agréé décide de la conformité de l'installation. Règles tirées du RGIE, Livre 1, version du 15.09.2026.</p>
  </div></div>`;
}
// Symboles absents du tableau 2.23 présents sur une page : ils doivent être expliqués en légende (3.1.2.1 a).
function legendKeys(plan, r, surge = true) { // r : colonnes a..b de la feuille, pour ne légender que ce qu'elle montre
  const ks = new Set();
  layout().cols.forEach((col, i) => {
    if (!col.c || (r && (i < r.a || i > r.b))) return;
    for (const p of col.c.pts) {
      if (TYPES[p.type].hors && (!plan || p.pl.some((x) => x.k === 'p'))) ks.add(p.type);
      if (!plan && DEVS[p.dev]?.hors) ks.add(p.dev);
    }
  });
  if (!plan && P.surge && surge) ks.add('parafoudre');
  return [...ks];
}
function legend(keys, yBottom, maxX) {
  if (!keys.length) return { h: 0, html: '' };
  const rows = [[]]; let x = 100;
  for (const k of keys) {
    const n = (TYPES[k] || DEVS[k]).n, w = 28 + n.length * 6.3 + 18;
    if (x + w > maxX && rows[rows.length - 1].length) { rows.push([]); x = 100; }
    rows[rows.length - 1].push({ k, n, x }); x += w;
  }
  const h = rows.length * 24 + 8, y0 = yBottom - h + 8;
  return { h, html: `<g class="legend"><text x="34" y="${y0 + 15}" font-size="11.5" font-weight="700">Légende</text>`
    + rows.map((r, i) => r.map((it) => sym(it.k, it.x, y0 + i * 24, 0.55) + `<text x="${it.x + 27}" y="${y0 + i * 24 + 15}" font-size="11.5">${esc(it.n)}</text>`).join('')).join('') + '</g>' };
}
function page(title, d, n, total, keys = []) {
  const m = P.meta, W = 1123, H = 794, cy = 650, lg = legend(keys, cy - 8, W - 34), areaW = W - 60, areaH = cy - 80 - lg.h;
  const k = Math.min(areaW / d.w, areaH / d.h, 1.25), ox = 30 + (areaW - d.w * k) / 2, oy = 62 + (areaH - d.h * k) / 2;
  const cell = (x, w, head, lines) => `<rect x="${x}" y="${cy}" width="${w}" height="114" fill="none" stroke="#1b2330"/><text x="${x + 8}" y="${cy + 16}" font-size="10" fill="#5d6878">${head}</text>`
    + lines.map((t, i) => `<text x="${x + 8}" y="${cy + 36 + i * 17}" font-size="${i === 0 ? 13 : 11.5}" ${i === 0 ? 'font-weight="700"' : ''}>${esc(t)}</text>`).join('');
  const sign = (x, w) => `<text x="${x + 8}" y="${cy + 106}" font-size="9.5" fill="#5d6878">Signature et date</text><path d="M${x + 90} ${cy + 106} H${x + w - 10}" stroke="#9aa3af"/>`;
  return `<svg viewBox="0 0 ${W} ${H}" xmlns="http://www.w3.org/2000/svg"><rect x="20" y="20" width="${W - 40}" height="${H - 40}" fill="none" stroke="#1b2330" stroke-width="1.5"/>
    <text x="34" y="46" font-size="17" font-weight="700">${title}</text>
    <g transform="translate(${ox} ${oy}) scale(${k})">${d.html}</g>${lg.html}
    ${cell(20, 290, 'INSTALLATION', [m.adresse, `Tension : ${net().t}`, `Nature du courant : ${m.nature}`, m.client ? `Client : ${m.client}` : ''])}
    ${cell(310, 290, 'LE RESPONSABLE DE L\'EXÉCUTION DU TRAVAIL', [m.respNom, m.respQualite, m.respTva ? `TVA : ${m.respTva}` : ''])}${sign(310, 290)}${m.respSign ? `<image href="${m.respSign}" x="405" y="${cy + 70}" width="185" height="38" preserveAspectRatio="xMidYMid meet"/>` : ''}
    ${cell(600, 290, 'LE DÉLÉGUÉ DE L\'ORGANISME AGRÉÉ', [m.organisme || ''])}${sign(600, 290)}
    ${cell(890, 213, 'DOCUMENT', [`N° ${m.numero}`, `Version ${verText()}`, `Date : ${m.date.split('-').reverse().join('/')}`, `Page ${n} / ${total}`])}</svg>`;
}
// Liste des circuits : une ligne par circuit, jointe au dossier entre l'unifilaire et le plan.
function listPages() {
  const L = labels(), cut = (t, n) => (t.length > n ? t.slice(0, n - 1) + '…' : t);
  const rows = layout().cols.filter((x) => x.c).map(({ c }) => {
    const d = diff(c.diff), n = {};
    c.pts.forEach((p) => { const k = pname(p); n[k] = (n[k] || 0) + (p.qty || 1); });
    const content = Object.entries(n).map(([k, v]) => (v > 1 ? `${v} × ${k}` : k)).join(', ') || '(vide)';
    return [L.c[c.id], cut(c.name, 32), `${d.sens} mA type ${d.type}`, `${c.cal} A · ${isTri(c) ? net().p : 2}P`, cable(c), POSE[c.pose] ? POSE[c.pose].n : '', cut(content, 60)];
  });
  const X = [0, 55, 270, 420, 510, 625, 730], W = 1063, RH = 22, PER = 22, head = ['Repère', 'Circuit', 'Différentiel', 'Disjoncteur', 'Câble', 'Pose', 'Contenu'];
  const out = [];
  for (let i = 0; i < rows.length || !out.length; i += PER) {
    const part = rows.slice(i, i + PER), h = RH * (part.length + 1);
    let s = `<rect x="0" y="0" width="${W}" height="${RH}" fill="#eef1f5"/>` + head.map((t, j) => `<text x="${X[j] + 6}" y="15" font-size="11" font-weight="700">${t}</text>`).join('');
    part.forEach((r, k) => {
      const y = RH * (k + 1);
      s += `<path d="M0 ${y} H${W}" stroke="#c9ced6"/>` + r.map((t, j) => `<text x="${X[j] + 6}" y="${y + 15}" font-size="11.5" ${j === 0 ? 'font-weight="700"' : ''}>${esc(t)}</text>`).join('');
    });
    s += `<rect x="0" y="0" width="${W}" height="${h}" fill="none" stroke="#1b2330"/>`;
    out.push({ w: W, h: 560, html: s }); // hauteur fixe : le tableau reste calé en haut de la feuille
  }
  return out;
}
function viewDossier() {
  const err = findings().filter((f) => f.sev === 'err').length, ups = uniPages(), lists = listPages(), total = ups.length + lists.length + 1;
  const uni = ups.map((r, i) => page(ups.length > 1 ? `Schéma unifilaire · feuille ${i + 1} / ${ups.length}` : 'Schéma unifilaire', drawUni(false, { ...r, i, pages: ups }), i + 1, total, legendKeys(false, r, i === 0))).join('');
  return `<div style="display:grid;grid-template-rows:auto 1fr;min-height:0">
    <div class="dossierbar">${err ? `<span>⚠ ${err} point${err > 1 ? 's' : ''} à corriger avant le contrôle.</span><button data-act="go" data-v="verification">Voir les points à corriger</button>` : '<span class="okc">✓ Dossier prêt.</span>'}
      <label class="fmt">Format du papier <select data-meta="fmt">${opt(['A4', 'A3'], P.meta.fmt || 'A4')}</select></label><button class="primary" data-act="print">Imprimer ou enregistrer en PDF</button></div>
    <div class="pages">${uni}${lists.map((d, i) => page(lists.length > 1 ? `Liste des circuits · feuille ${i + 1} / ${lists.length}` : 'Liste des circuits', d, ups.length + i + 1, total)).join('')}${page('Plan de position · Rez-de-chaussée', drawPlan(false), total, total, legendKeys(true))}</div></div>`;
}

function render() {
  const F = findings(), nErr = F.length, miss = todo().reduce((a, t) => a + t.n, 0);
  $('#steps').innerHTML = STEPS.map(([k, n], i) => `<button class="${view === k ? 'on' : ''}" data-act="go" data-v="${k}"><span class="n">${i + 1}</span>${n}${k === 'verification' && nErr ? `<span class="badge">${nErr}</span>` : ''}${k === 'plan' && miss ? `<span class="badge">${miss}</span>` : ''}</button>`).join('');
  $('#undo').disabled = !undoStack.length;
  $('#main').innerHTML = { projet: viewProjet, installation: viewInstallation, plan: viewPlan, verification: viewVerification, dossier: viewDossier }[view]();
  let st = $('#pagefmt'); if (!st) { st = document.createElement('style'); st.id = 'pagefmt'; document.head.appendChild(st); }
  st.textContent = `@media print { @page { size: ${P.meta.fmt === 'A3' ? 'A3' : 'A4'} landscape; margin: 0; } }`;
  if (view === 'projet') drawSig();
  applyCam(); renderPop();
}

// ---------- actions ----------
const ACT = {
  go: (e) => { view = e.dataset.v; arm = null; pop = null; render(); },
  undo, print: () => window.print(),
  reset: () => mut(() => { P = example(); sel = null; }, 'Projet d\'exemple rechargé'),
  sel: (e) => { sel = { t: e.dataset.t, id: e.dataset.id }; pop = null; render(); },
  plus: (e, ev) => { pop = { t: e.dataset.t, id: e.dataset.id, x: ev.clientX, y: ev.clientY }; popQ = ''; sel = { t: pop.t, id: pop.id }; render(); },
  qstep: (e) => {
    const q = pop && quickRows(pop), row = q && q.rows.find((r) => r[0] === e.dataset.k); if (!row) return;
    const v = row[2][quickIdx(q, row) + +e.dataset.d]; if (v === undefined) return;
    mut(() => { q.o[row[0]] = v; if (q.point) trimPlacements(q.o); });
  },
  libmode: (e) => { libMode = e.dataset.v; try { localStorage.setItem('unifil-lib', libMode); } catch (err) { /* stockage indisponible */ } render(); },
  libtoggle: () => { libHidden = !libHidden; render(); },
  popclose: () => { pop = null; renderPop(); },
  popadd: (e) => { const tg = { t: pop.t, id: pop.id }; pop = null; addSym(tg, e.dataset.type); },
  lib: (e) => { const k = e.dataset.type, tg = resolve(sel, k); if (!tg) return toastInfo(where(k)); addSym(tg, k); },
  zin: () => zoomAt(1.25), zout: () => zoomAt(0.8), z100: () => zoomAt(1 / cam[view].k),
  zfit: () => { fitCam(); applyCam(); },
  setpose: (e) => mut(() => { circ(sel.id).pose = e.dataset.v; }),
  sigclear: () => mut(() => { P.meta.respSign = ''; }, 'Signature effacée'),
  delsurge: () => mut(() => { P.surge = false; sel = null; }, 'Parafoudre retiré'),
  delc: () => { const c = circ(sel.id); mut(() => { P.circuits = P.circuits.filter((x) => x !== c); sel = null; }, `Circuit « ${c.name} » supprimé`); },
  delp: () => { const { c, p } = findPoint(sel.id); mut(() => { c.pts = c.pts.filter((x) => x !== p); sel = { t: 'c', id: c.id }; }, `${TYPES[p.type].n} supprimé du schéma et du plan`); },
  deld: () => { const d = diff(sel.id); mut(() => { P.diffs = P.diffs.filter((x) => x !== d); sel = null; }, 'Différentiel supprimé'); },
  up: () => movePt(-1), down: () => movePt(1),
  unplace: () => { const { p } = findPoint(sel.id); mut(() => { p.pl = []; }, 'Retiré du plan'); },
  arm: (e) => { const a = { pid: e.dataset.pid, k: e.dataset.k }; arm = arm && arm.pid === a.pid && arm.k === a.k ? null : a; sel = { t: 'p', id: a.pid }; render(); },
  show: (e) => { const f = findings()[+e.dataset.i]; view = f.view; sel = f.sel; render(); },
};
function trimPlacements(p) { const keep = (k, n) => { let seen = 0; p.pl = p.pl.filter((x) => x.k !== k || ++seen <= n); }; keep('p', p.qty); keep('s', swSyms(p).length); }
function movePt(dir) { const { c, p } = findPoint(sel.id); const i = c.pts.indexOf(p); mut(() => { c.pts.splice(i, 1); c.pts.splice(i + dir, 0, p); }); }
function toastInfo(msg) { const t = $('#toast'); t.innerHTML = `<span style="padding-right:10px">${esc(msg)}</span>`; t.hidden = false; clearTimeout(toastTimer); toastTimer = setTimeout(() => { t.hidden = true; }, 3500); }

let suppressClick = false;
const swallowClick = () => { suppressClick = true; setTimeout(() => { suppressClick = false; }, 0); };
document.addEventListener('click', (ev) => {
  if (suppressClick) return;
  const e = ev.target.closest('[data-act]');
  if (pop && !ev.target.closest('#pop') && !(e && e.dataset.act === 'plus')) { pop = null; renderPop(); }
  if (e && !e.disabled && ACT[e.dataset.act]) ACT[e.dataset.act](e, ev);
});
document.addEventListener('change', (ev) => {
  const e = ev.target, num = (v) => (isNaN(+v) ? v : +v);
  if (e.dataset.meta) return mut(() => { P.meta[e.dataset.meta] = e.type === 'checkbox' ? e.checked : e.value; });
  if (e.dataset.c) return mut(() => { const c = circ(sel.id); c[e.dataset.c] = e.type === 'checkbox' ? e.checked : ['name', 'pose', 'diff', 'cab'].includes(e.dataset.c) ? e.value : +e.value; });
  if (e.dataset.d) return mut(() => { diff(sel.id)[e.dataset.d] = num(e.value); });
  if (e.dataset.p === 'move') return mut(() => { const { c, p } = findPoint(sel.id); c.pts = c.pts.filter((x) => x !== p); circ(e.value).pts.push(p); });
  if (e.dataset.p) return mut(() => { const { p } = findPoint(sel.id); p[e.dataset.p] = e.type === 'checkbox' ? e.checked : ['sw', 'dev', 'show', 'txt'].includes(e.dataset.p) ? e.value : +e.value; trimPlacements(p); });
});

document.addEventListener('input', (ev) => {
  if (ev.target.id === 'libq') { libQuery = ev.target.value; $('#libbody').innerHTML = libBody(); }
  if (ev.target.id === 'popq') { popQ = ev.target.value; $('#popbody').innerHTML = popBody(); }
});
document.addEventListener('toggle', (ev) => { // une catégorie s'ouvre : les autres se referment
  const d = ev.target, k = d.dataset && d.dataset.cat; if (!k) return;
  if (d.open) { openCat = k; document.querySelectorAll('#libbody details[open]').forEach((x) => { if (x !== d) x.open = false; }); }
  else if (openCat === k) openCat = '';
}, true);

// Pointeur : déplacer la vue, glisser un symbole de la bibliothèque, poser et déplacer sur le plan.
let drag = null, dragArm = null, pan = null, libDrag = null, spaceHeld = false, sig = null;
function place(a, ev) {
  const q = svgPoint(ev);
  mut(() => { findPoint(a.pid).p.pl.push({ k: a.k, ...q }); const left = todo().find((t) => t.pid === a.pid && t.k === a.k); arm = left ? { pid: a.pid, k: a.k } : null; sel = { t: 'p', id: a.pid }; });
}
function svgPoint(ev) { const svg = $('#plan'); const pt = new DOMPoint(ev.clientX, ev.clientY).matrixTransform(svg.getScreenCTM().inverse()); return { x: Math.round(Math.max(15, Math.min(PLAN_W - 15, pt.x))), y: Math.round(Math.max(15, Math.min(PLAN_H - 60, pt.y))) }; }
const dropEl = (ev, k) => { const e = document.elementFromPoint(ev.clientX, ev.clientY)?.closest('#sheet [data-t]'); return e && resolve({ t: e.dataset.t, id: e.dataset.id }, k) ? e : null; };
const sigPoint = (cv, ev) => { const r = cv.getBoundingClientRect(); return [(ev.clientX - r.left) * cv.width / r.width, (ev.clientY - r.top) * cv.height / r.height]; };
document.addEventListener('pointerdown', (ev) => {
  const cv = ev.target.closest('#sigpad');
  if (cv) { // signature : on trace directement dans la zone, enregistrée au relâchement
    const ctx = cv.getContext('2d'); ctx.strokeStyle = '#111827'; ctx.lineWidth = 2.2; ctx.lineCap = 'round'; ctx.lineJoin = 'round';
    sig = { cv, ctx, p: sigPoint(cv, ev) }; ev.preventDefault(); return;
  }
  const vp = ev.target.closest('#vp');
  if (vp && !ev.target.closest('.zoom')) {
    const bg = !ev.target.closest('[data-act],[data-pl]');
    if (ev.button === 1 || (ev.button === 0 && (spaceHeld || ev.ctrlKey || (bg && !arm)))) {
      pan = { x: ev.clientX, y: ev.clientY, cx: cam[view].x, cy: cam[view].y, moved: false, bg: bg && ev.button === 0 && !spaceHeld && !ev.ctrlKey };
      ev.preventDefault(); return;
    }
  }
  const tl = ev.target.closest('#lib .tile');
  if (tl && ev.button === 0) { libDrag = { k: tl.dataset.type, x: ev.clientX, y: ev.clientY, ghost: null, over: null }; return; }
  const a = ev.target.closest('[data-act="arm"]');
  if (a) { dragArm = { pid: a.dataset.pid, k: a.dataset.k }; return; }
  const g = ev.target.closest('[data-pl]');
  if (g && !arm) { const [pid, i] = g.dataset.pl.split(':'); drag = { g, pid, i: +i, moved: false }; ev.preventDefault(); }
});
document.addEventListener('mousedown', (ev) => { if (ev.button === 1 && ev.target.closest('#vp')) ev.preventDefault(); });
document.addEventListener('pointermove', (ev) => {
  if (sig) { const q = sigPoint(sig.cv, ev); sig.ctx.beginPath(); sig.ctx.moveTo(sig.p[0], sig.p[1]); sig.ctx.lineTo(q[0], q[1]); sig.ctx.stroke(); sig.p = q; sig.moved = true; return; }
  if (pan) {
    const dx = ev.clientX - pan.x, dy = ev.clientY - pan.y;
    if (Math.abs(dx) + Math.abs(dy) > 3) pan.moved = true;
    if (pan.moved) { cam[view].x = pan.cx + dx; cam[view].y = pan.cy + dy; applyCam(); $('#vp').classList.add('panning'); }
    return;
  }
  if (libDrag) {
    const d = libDrag;
    if (!d.ghost) {
      if (Math.hypot(ev.clientX - d.x, ev.clientY - d.y) < 6) return;
      d.ghost = document.createElement('div'); d.ghost.className = 'dragghost'; d.ghost.innerHTML = symIcon(d.k);
      document.body.appendChild(d.ghost); document.body.classList.add('dragging');
      if (pop) { pop = null; renderPop(); }
      document.querySelectorAll('#sheet .hit').forEach((h) => { if (accepts({ t: h.dataset.t, id: h.dataset.id }, d.k)) h.classList.add('drop'); });
    }
    d.ghost.style.left = ev.clientX + 'px'; d.ghost.style.top = ev.clientY + 'px';
    const el = dropEl(ev, d.k);
    if (el !== d.over) { if (d.over) d.over.classList.remove('over'); d.over = el; if (el) el.classList.add('over'); }
    return;
  }
  if (!drag) return; const q = svgPoint(ev); drag.moved = true; drag.q = q; drag.g.setAttribute('transform', `translate(${q.x} ${q.y})`);
});
document.addEventListener('pointerup', (ev) => {
  if (sig) { const g = sig; sig = null; if (g.moved) { const url = g.cv.toDataURL('image/png'); mut(() => { P.meta.respSign = url; }); } return; }
  if (pan) {
    const p = pan; pan = null; const vp = $('#vp'); if (vp) vp.classList.remove('panning');
    if (p.moved) swallowClick(); else if (p.bg && (sel || pop)) { sel = null; pop = null; render(); }
    return;
  }
  if (libDrag) {
    const d = libDrag; libDrag = null;
    if (!d.ghost) return; // simple clic : géré par l'action « lib »
    d.ghost.remove(); document.body.classList.remove('dragging'); swallowClick();
    document.querySelectorAll('#sheet .drop, #sheet .over').forEach((x) => x.classList.remove('drop', 'over'));
    const e = d.over, inVp = document.elementFromPoint(ev.clientX, ev.clientY)?.closest('#vp');
    const tg = e ? resolve({ t: e.dataset.t, id: e.dataset.id }, d.k) : inVp ? resolve(null, d.k) : null;
    if (tg) addSym(tg, d.k); else if (inVp) toastInfo(where(d.k));
    return;
  }
  if (drag) {
    const d = drag; drag = null;
    if (d.moved) mut(() => { Object.assign(findPoint(d.pid).p.pl[d.i], d.q); sel = { t: 'p', id: d.pid }; });
    else { sel = { t: 'p', id: d.pid }; render(); }
    return;
  }
  const a = dragArm || arm; dragArm = null;
  if (a && view === 'plan' && ev.target.closest && ev.target.closest('#plan')) place(a, ev);
});
document.addEventListener('contextmenu', (ev) => {
  const e = ev.target.closest && ev.target.closest('#sheet [data-act="sel"]');
  if (!e || view !== 'installation') return;
  ev.preventDefault();
  sel = { t: e.dataset.t, id: e.dataset.id }; pop = { kind: 'quick', t: sel.t, id: sel.id, x: ev.clientX, y: ev.clientY }; render();
});
document.addEventListener('wheel', (ev) => {
  if (!ev.target.closest || !ev.target.closest('#vp') || !cam[view]) return;
  ev.preventDefault();
  if (ev.ctrlKey || ev.metaKey) zoomAt(Math.exp(-ev.deltaY * 0.002), ev.clientX, ev.clientY);
  else { cam[view].x -= ev.shiftKey ? ev.deltaY : ev.deltaX; cam[view].y -= ev.shiftKey ? 0 : ev.deltaY; applyCam(); }
  if (pop) { pop = null; renderPop(); }
}, { passive: false });
const typing = (ev) => /^(INPUT|SELECT|TEXTAREA)$/.test(ev.target.tagName);
document.addEventListener('keydown', (ev) => {
  if (ev.key === 'Escape') { if (pop) { pop = null; renderPop(); } else if (arm) { arm = null; render(); } return; }
  if (typing(ev) || !$('#vp')) return;
  if (ev.code === 'Space') { spaceHeld = true; document.body.classList.add('space'); ev.preventDefault(); }
  if (ev.shiftKey && ev.code === 'Digit1') { fitCam(); applyCam(); }
});
document.addEventListener('keyup', (ev) => { if (ev.code === 'Space') { spaceHeld = false; document.body.classList.remove('space'); } });

P = load() || example();
render();
