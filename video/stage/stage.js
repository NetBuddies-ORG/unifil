// Teaser v2 : la partition et le rendu d'une image. Plan : docs/propositions/2026-12-16-teaser-v2.md.
// window.MEDIA (posé par video/tools/v2/render.mjs) : dossier des médias, clips { nom: { frames, events, end } }, boxes.
// window.FORMAT : 'h' (1920 × 1080) ou 'v' (1080 × 1920, réseaux). Tout est donné en temps de musique ; chaque geste
// filmé est recalé sur un temps (le dépôt, le clic, l'annulation tombent pile), comme les changements de couche.
'use strict';

const BPM = 124, B = 60 / BPM, T = (b) => b * B;
const V = (window.FORMAT ?? new URLSearchParams(location.search).get('f')) === 'v';
const W = V ? 1080 : 1920, H = V ? 1920 : 1080;
const CW = 1920, CH = 1080; // taille des captures
const P = (h, v) => (V ? v : h);
// Vertical : zone utile entre la barre du haut et le texte du bas des applications, marge à droite pour leurs boutons.
const APPV = { x: 60, y: 430, w: 900, h: 1050 };

// ——— Courbe unique de la charte : cubic-bezier(.2, .8, .2, 1) ———
function bezier(x1, y1, x2, y2) {
  const cx = 3 * x1, bx = 3 * (x2 - x1) - cx, ax = 1 - cx - bx, cy = 3 * y1, by = 3 * (y2 - y1) - cy, ay = 1 - cy - by;
  const X = (t) => ((ax * t + bx) * t + cx) * t, Y = (t) => ((ay * t + by) * t + cy) * t, dX = (t) => (3 * ax * t + 2 * bx) * t + cx;
  return (x) => { if (x <= 0) return 0; if (x >= 1) return 1; let t = x; for (let i = 0; i < 8; i++) { const d = dX(t); if (Math.abs(d) < 1e-6) break; t -= (X(t) - x) / d; } return Y(Math.min(1, Math.max(0, t))); };
}
const ease = bezier(0.2, 0.8, 0.2, 1);
const ramp = (t, t0, dur) => ease((t - t0) / dur);
const mix = (a, b, k) => a + (b - a) * k;

// ——— Médias ———
const M = () => window.MEDIA;
const src = (name) => `${M().dir}/${name}`;
function clipAt(name, ct) {
  const fr = M().clips[name].frames;
  if (ct <= fr[0].t) return src(`${name}/${fr[0].file}`);
  let lo = 0, hi = fr.length - 1;
  while (lo < hi) { const mid = (lo + hi + 1) >> 1; if (fr[mid].t <= ct) lo = mid; else hi = mid - 1; }
  return src(`${name}/${fr[lo].file}`);
}
const events = (name, pred) => M().clips[name].events.filter(pred).map((e) => e.t);
const drops = (name) => events(name, (e) => e.sound === 'drop');
/** Recalage : des paires [heure du film, heure du clip] ; entre deux paires le clip avance d'un pas régulier, au-delà à vitesse normale. */
function warp(anchors) {
  return (t) => {
    if (t <= anchors[0][0]) return anchors[0][1] - (anchors[0][0] - t);
    for (let i = 1; i < anchors.length; i++) {
      const [f0, c0] = anchors[i - 1], [f1, c1] = anchors[i];
      if (t <= f1) return c0 + ((t - f0) / (f1 - f0)) * (c1 - c0);
    }
    const [f, c] = anchors.at(-1); return c + (t - f);
  };
}

// ——— Éléments ———
const film = () => document.getElementById('film');
function el(tag, cls, parent, html) { const e = document.createElement(tag); if (cls) e.className = cls; if (html != null) e.innerHTML = html; (parent || film()).appendChild(e); return e; }
function style(e, s) { for (const k in s) e.style[k] = s[k]; return e; }
function setImg(img, url) { if (img.dataset.src !== url) { img.dataset.src = url; img.src = url; } }

/** Cadre qui montre une capture, avec une caméra : zoom z centré sur (cx, cy) de la capture, borné aux bords.
 *  En horizontal, z = 1 montre toute la capture dans le cadre ; en vertical, z = 1 la montre à sa taille réelle. */
function frame(parent, { x = 0, y = 0, w = W, h = H, tile = false } = {}) {
  const f = el('div', 'frame' + (tile ? ' tile' : ''), parent);
  const cam = el('div', 'cam', f);
  const img = el('img', null, cam);
  const api = {
    f, img,
    place(x, y, w, h) { style(f, { left: x + 'px', top: y + 'px', width: w + 'px', height: h + 'px' }); api.x = x; api.y = y; api.w = w; api.h = h; },
    look(z, cx, cy) {
      const base = V ? 1 : api.w / CW;
      const s = Math.max(base * z, api.w / CW, api.h / CH);
      let tx = api.w / 2 - cx * s, ty = api.h / 2 - cy * s;
      tx = Math.min(0, Math.max(api.w - CW * s, tx)); ty = Math.min(0, Math.max(api.h - CH * s, ty));
      cam.style.transform = `translate(${tx}px, ${ty}px) scale(${s})`;
      api.s = s; api.tx = tx; api.ty = ty;
    },
    map(px, py) { return [api.x + api.tx + px * api.s, api.y + api.ty + py * api.s]; },
    show(url) { setImg(img, url); },
  };
  api.place(x, y, w, h);
  api.look(1, CW / 2, CH / 2);
  return api;
}
/** Plan d'application : plein cadre en horizontal ; en vertical, une vignette sur le papier quadrillé. */
function appFrame(root) {
  if (!V) return frame(root);
  el('div', 'paper', root);
  return frame(root, { tile: true, ...APPV });
}
function caption(parent, title, sub) {
  const c = el('div', 'caption', parent); el('b', null, c, title);
  const s = el('span', null, c, sub || ''); if (!sub) s.style.display = 'none';
  return { c, s };
}
function showIn(e, t, t0, dur = 0.35, dy = 14) { const k = ramp(t, t0, dur); e.style.opacity = k; e.style.transform = `translateY(${(1 - k) * dy}px)`; }
function ring(parent) { return el('div', 'ring', parent); }
function placeRing(r, fr, box, k, pad = 10) {
  let [x0, y0] = fr.map(box.x - pad, box.y - pad), [x1, y1] = fr.map(box.x + box.w + pad, box.y + box.h + pad);
  x0 = Math.max(x0, fr.x + 6); y0 = Math.max(y0, fr.y + 6); x1 = Math.min(x1, fr.x + fr.w - 6); y1 = Math.min(y1, fr.y + fr.h - 6);
  style(r, { left: x0 + 'px', top: y0 + 'px', width: Math.max(0, x1 - x0) + 'px', height: Math.max(0, y1 - y0) + 'px', opacity: k, transform: `scale(${mix(1.25, 1, k)})` });
}
/** Le fil : un tracé qui se dessine (k de 0 à 1), terminé par son point, qui pulse une fois. */
function wire(parent, d) {
  const box = el('div', null, parent, `<svg class="wire" viewBox="0 0 ${W} ${H}" style="width:${W}px;height:${H}px"><path d="${d}"/><circle r="9" cx="0" cy="0"/></svg>`);
  const svg = box.firstChild, p = svg.querySelector('path'), c = svg.querySelector('circle'), L = p.getTotalLength();
  p.style.strokeDasharray = L;
  return (k, pulse = 0) => {
    p.style.strokeDashoffset = L * (1 - k);
    const pt = p.getPointAtLength(L * k);
    c.setAttribute('cx', pt.x); c.setAttribute('cy', pt.y);
    c.setAttribute('r', k <= 0 ? 0 : 9 + 6 * Math.sin(Math.PI * Math.min(1, Math.max(0, pulse))));
  };
}
const LOGO = (size) => `<svg width="${size}" height="${size}" viewBox="0 0 32 32"><rect width="32" height="32" rx="7" fill="#fff"/><path d="M16 4.6V10.3M20.6 16H26.2M9.4 10.3L16 21.6V27.5" fill="none" stroke="#0b1220" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/><circle cx="9.4" cy="10.3" r="2.6" fill="#0b1220"/></svg>`;
const nb = (s) => s.replace(/ ([:;!?])/g, ' $1').replace(/'/g, '’');
const center = (b) => [b.x + b.w / 2, b.y + b.h / 2];

// ——— Plans : de b0 à b1 en temps ; build(root) rend { draw(t) }, t en secondes depuis le début du plan. ———
const SHOTS = [
  // 1-3 · Hook : une prise de plus sur un projet fini, et la voilà dans les quatre vues.
  { b0: 0, b1: 10, build(root) {
    const bx = M().boxes, wp = warp([[T(2), drops('hook')[0]]]);
    const tiles = [['schema', 'q-schema.png'], ['list', 'q-list.png'], ['plan', 'q-plan.png'], ['dossier', 'q-dossier.png']];
    const qb = { schema: bx.q_schema, list: { ...bx.q_list, w: 1160 }, plan: { x: bx.q_plan.x - 70, y: bx.q_plan.y - 4, w: 140, h: 30 }, dossier: { x: bx.q_dossier.x - 14, y: bx.q_dossier.y - 8, w: 40, h: 30 } };
    let pos, TW, TH;
    if (V) { TW = 900; TH = 230; pos = [0, 1, 2, 3].map((i) => [60, 430 + i * (TH + 44)]); }
    else { TW = 836; TH = 470; const X0 = (W - 2 * TW - 24) / 2, Y0 = (H - 2 * TH - 60) / 2 - 24; pos = [[X0, Y0], [X0 + TW + 24, Y0], [X0, Y0 + TH + 60], [X0 + TW + 24, Y0 + TH + 60]]; }
    const looks = {
      schema: [P(1.9, 1.2), ...center(bx.q_schema)],
      list: [P(1.45, 1.1), P(640, 420), center(bx.q_list)[1]],
      plan: [P(1.45, 1.3), P(520, 330), 300],
      dossier: [P(1.9, 1.6), ...center(bx.q_dossier)],
    };
    const paper = el('div', 'paper', root);
    const fr = tiles.map((_, i) => frame(root, { tile: true, x: pos[i][0], y: pos[i][1], w: TW, h: TH }));
    const labels = ['Schéma', 'Liste des circuits', 'Plan', 'Dossier'].map((s) => el('div', 'label', root, s));
    const rings = tiles.map(() => ring(root));
    const cap = caption(root, nb('Un geste. Tout le dossier suit.'));
    const start = V ? [APPV.x, APPV.y, APPV.w, APPV.h] : [0, 0, W, H];
    const circ = center(bx.circuit);
    return { draw(t) {
      const k = ramp(t, T(3), 0.55);
      paper.style.opacity = V ? 1 : k;
      const sch = fr[0];
      sch.show(t < T(3) ? clipAt('hook', wp(t)) : src('q-schema.png'));
      sch.place(mix(start[0], pos[0][0], k), mix(start[1], pos[0][1], k), mix(start[2], TW, k), mix(start[3], TH, k));
      sch.f.classList.toggle('tile', V || k > 0.02);
      const [lz, lx, ly] = looks.schema;
      sch.look(mix(P(1.6, 1.2), lz, k), mix(P(circ[0] - 160, 560), lx, k), mix(circ[1] + 160, ly, k));
      for (let i = 1; i < 4; i++) {
        const f = fr[i], kk = ramp(t, T(3) + 0.12 * i, 0.45);
        f.show(src(tiles[i][1])); f.look(...looks[tiles[i][0]]);
        f.f.style.opacity = kk; f.f.style.transform = `translateY(${(1 - kk) * 30}px)`;
      }
      labels.forEach((l, i) => style(l, { left: pos[i][0] + 'px', top: pos[i][1] + TH + 10 + 'px', opacity: ramp(t, T(3) + 0.3 + 0.1 * i, 0.4) }));
      tiles.forEach(([key], i) => placeRing(rings[i], fr[i], qb[key], ramp(t, T(i === 0 ? 3.6 : 3 + i), 0.3)));
      showIn(cap.c, t, T(7), 0.35);
    } };
  } },
  // 4 · Carton : l'utilisateur est l'auteur.
  { b0: 10, b1: 15, build(root) {
    el('div', 'paper', root);
    const a = el('div', 'title', root, nb('Vous êtes électricien.')); a.style.top = P(360, 560) + 'px';
    const b = el('div', 'title accent', root, nb('Pas dessinateur.')); b.style.top = P(490, 800) + 'px';
    const w = wire(root, P('M 700 650 L 1220 650', 'M 290 1060 L 790 1060'));
    return { draw(t) { showIn(a, t, 0, 0.45, 24); showIn(b, t, T(1.5), 0.45, 24); w(ramp(t, T(2.5), 0.4), (t - T(2.5) - 0.4) / 0.35); } };
  } },
  // 5 · Le fil apporte le logo.
  { b0: 15, b1: 20, build(root) {
    el('div', 'paper', root);
    const w = wire(root, P('M -20 470 L 700 470 Q 760 470 760 410 L 760 330 Q 760 300 790 300 L 850 300', 'M -20 900 L 280 900 Q 340 900 340 840 L 340 700 Q 340 660 380 660 L 430 660'));
    const logo = el('div', null, root, LOGO(200)); style(logo, { position: 'absolute', left: P(860, 440) + 'px', top: P(200, 560) + 'px' });
    const name = el('div', 'title', root, 'Unifil'); name.style.top = P(450, 820) + 'px';
    const sub = el('div', 'sub', root, nb('Le schéma, le plan et le dossier. D\'un seul modèle.')); sub.style.top = P(600, 980) + 'px';
    return { draw(t) {
      w(ramp(t, 0, 0.6), (t - 0.6) / 0.35);
      const kl = ramp(t, 0.45, 0.5); logo.style.opacity = kl; logo.style.transform = `scale(${mix(0.9, 1, kl)})`;
      showIn(name, t, T(1), 0.45, 20); showIn(sub, t, T(2), 0.45, 14);
    } };
  } },
  // 6-7 · Sur le projet de démo : une prise par circuit, un dépôt tous les deux temps.
  { b0: 20, b1: 30, build(root) {
    const f = appFrame(root); const cap = caption(root, nb('Glissez. Unifil range et numérote.'));
    const wp = warp(drops('drag').map((d, i) => [T(2 + 2 * i), d]));
    return { draw(t) { f.show(clipAt('drag', wp(t))); f.look(P(1.3, 1.0), P(1150, 1150), P(640, 640)); showIn(cap.c, t, 0.05); } };
  } },
  // 8-9 · La 9e prise : la remarque RGIE, puis Annuler la fait disparaître.
  { b0: 30, b1: 44, build(root) {
    const f = appFrame(root);
    const cap = caption(root, nb('Le RGIE relu pendant que vous dessinez.'), 'Chaque remarque cite son article.');
    const r = M().boxes.rgieRef, drop = drops('rgie')[0], alert = events('rgie', (e) => e.sound === 'alert')[0], resolve = events('rgie', (e) => e.sound === 'resolve')[0];
    const wp = warp([[T(2), drop], [T(10), resolve]]);
    const [rx, ry] = center(r);
    return { draw(t) {
      const ct = wp(t); f.show(clipAt('rgie', ct));
      const k = ramp(ct, alert + 0.75, 0.5), back = ramp(ct, resolve + 0.4, 0.55);
      f.look(mix(P(1.2, 1.0), P(1.55, 1.3), k * (1 - back * 0.45)), mix(P(1100, 900), rx + P(120, 0), k), mix(P(650, 600), ry + P(60, 0), k));
      showIn(cap.c, t, 0.05); cap.s.style.display = ct > alert + 1.1 ? 'block' : 'none';
    } };
  } },
  // 10 · Le fil traverse les neuf feuilles du schéma de la démonstration.
  { b0: 44, b1: 48, build(root) {
    el('div', 'paper', root);
    const strip = el('div', null, root); style(strip, { position: 'absolute', left: 0, top: P(150, 700) + 'px', height: '560px' });
    const SW = 792, G = 32;
    for (let i = 0; i < 9; i++) { const s = el('div', 'sheet', strip, `<img src="${src(`sheet-0${i + 1}.png`)}">`); style(s, { left: i * (SW + G) + 'px', top: 0, width: SW + 'px', height: '560px' }); }
    const y = P(790, 1340), w = wire(root, `M -20 ${y} L ${W + 20} ${y}`);
    const cap = caption(root, nb('31 circuits, tracés et numérotés par Unifil.'));
    return { draw(t) { strip.style.transform = `translateX(${mix(P(120, 60), -(9 * (SW + G)) + W - P(120, 60), t / T(4))}px)`; w(ramp(t, 0, 0.9)); showIn(cap.c, t, 0.3); } };
  } },
  // 11 · Liste des circuits et tableau, côte à côte (l'un sous l'autre en vertical).
  { b0: 48, b1: 56, build(root) {
    el('div', 'paper', root);
    const [ra, rb] = V ? [[60, 430, 900, 500], [60, 980, 900, 500]] : [[36, 150, 912, 600], [972, 150, 912, 600]];
    const a = frame(root, { tile: true, x: ra[0], y: ra[1], w: ra[2], h: ra[3] }), b = frame(root, { tile: true, x: rb[0], y: rb[1], w: rb[2], h: rb[3] });
    const la = el('div', 'label', root, 'Liste des circuits'), lb = el('div', 'label', root, 'Tableau');
    style(la, { left: ra[0] + 'px', top: ra[1] + ra[3] + 12 + 'px' }); style(lb, { left: rb[0] + 'px', top: rb[1] + rb[3] + 12 + 'px' });
    const cap = caption(root, nb('La liste des circuits et le tableau. Déjà faits.'));
    b.show(src('din.png'));
    return { draw(t) {
      a.show(clipAt('list', 0.2 + t * 0.85)); a.look(P(1.35, 1.05), 700, 600);
      const k = t / T(8); b.look(P(mix(1.9, 1.6, k), mix(1.15, 1.0, k)), mix(400, 560, k), mix(330, 560, k));
      for (const [e, d] of [[a.f, 0], [b.f, 0.1], [la, 0.2], [lb, 0.3]]) showIn(e, t, d, 0.4, 24);
      showIn(cap.c, t, 0.25);
    } };
  } },
  // 12 · Le plan, couche par couche : une couche par temps.
  { b0: 56, b1: 62, build(root) {
    const f = appFrame(root); const cap = caption(root, nb('Le plan de position, couche par couche.'));
    const seq = ['plan-tout', 'plan-eclairage', 'plan-prises', 'plan-appareils', 'plan-tout', 'plan-calque'];
    return { draw(t) { const i = Math.min(seq.length - 1, Math.floor(t / B)); f.show(src(seq[i] + '.png')); f.look(mix(P(1.3, 1.0), P(1.42, 1.1), t / T(6)), 1170, 580); showIn(cap.c, t, 0.05); } };
  } },
  // 13 · Un point, puis son repère, déplacés : chaque dépôt sur un temps.
  { b0: 62, b1: 68, build(root) {
    const f = appFrame(root); const cap = caption(root, nb('Chaque point, chaque repère : où vous le voulez.'));
    const d = drops('place'), wp = warp([[T(2), d[0]], [T(4), d[1] ?? d[0] + 1]]);
    return { draw(t) { f.show(clipAt('place', wp(t))); f.look(P(1.1, 1.0), P(1150, 1250), P(560, 640)); showIn(cap.c, t, 0.05); } };
  } },
  // 14 · Les seize feuilles en cascade, une par quart de temps.
  { b0: 68, b1: 74, build(root) {
    el('div', 'paper', root);
    const n = M().boxes.sheets, SW = P(330, 210), SH = Math.round(SW * 943 / 1333), G = P(18, 14);
    const X0 = (W - 4 * SW - 3 * G) / 2, Y0 = P(40, 560);
    const sheets = [];
    for (let i = 0; i < n; i++) { const s = el('div', 'sheet', root, `<img src="${src(`sheet-${String(i + 1).padStart(2, '0')}.png`)}">`); style(s, { left: X0 + (i % 4) * (SW + G) + 'px', top: Y0 + Math.floor(i / 4) * (SH + G) + 'px', width: SW + 'px', height: SH + 'px' }); sheets.push(s); }
    const cap = caption(root, nb('16 feuilles. Cartouche compris.'));
    return { draw(t) { sheets.forEach((s, i) => showIn(s, t, T(i * 0.25), 0.3, 40)); showIn(cap.c, t, T(1)); } };
  } },
  // 15 · Le vrai PDF, puis le cartouche.
  { b0: 74, b1: 80, build(root) {
    el('div', 'paper', root);
    const PW = P(1358, 900), PH = Math.round(PW * 1838 / 2600);
    const page = el('div', 'sheet', root, `<img src="${src('pdf-page1.png')}">`);
    const cap = caption(root, nb('Votre dossier, prêt pour le contrôle.'));
    return { draw(t) {
      const k = ramp(t, 0, 0.5), z = ramp(t, T(1.5), 1.6);
      const s = mix(0.92, 1, k) * mix(1, 1.5, z), fy = mix(0.5, 0.9, z);
      style(page, { width: PW * s + 'px', height: PH * s + 'px', left: W / 2 - PW * s * 0.5 + 'px', top: P(H / 2, 960) - PH * s * fy + mix(0, P(-170, 0), z) + 'px', opacity: k });
      showIn(cap.c, t, 0.2);
    } };
  } },
  // 16 · « Ouvrir l'exemple » : le clic sur le temps.
  { b0: 80, b1: 86, build(root) {
    const f = appFrame(root); const cap = caption(root, nb('Gratuit. Sans compte.'), 'Ouvrez l\'exemple : tout est déjà dessiné.');
    const click = events('home', (e) => e.sound === 'click')[0] ?? 1.2, wp = warp([[T(2), click]]);
    return { draw(t) { const ct = wp(t); f.show(clipAt('home', ct)); const k = ramp(ct, click + 0.25, 0.6); f.look(mix(P(1.35, 1.25), 1, k), mix(1300, P(CW / 2, 1300), k), mix(740, P(CH / 2, 640), k)); showIn(cap.c, t, 0.05); } };
  } },
  // 17 · Carton final.
  { b0: 86, b1: 96, build(root) {
    el('div', 'paper', root);
    const w = wire(root, P('M -20 420 L 760 420', 'M -20 720 L 420 720'));
    const logo = el('div', null, root, LOGO(P(150, 200))); style(logo, { position: 'absolute', left: P(785, 440) + 'px', top: P(345, 620) + 'px' });
    const name = el('div', V ? 'title' : null, root, 'Unifil');
    if (V) name.style.top = '870px'; else style(name, { position: 'absolute', left: '965px', top: '350px', font: '750 120px/1.05 "Inter Variable"', letterSpacing: '-0.035em' });
    const sub = el('div', 'sub', root, nb('Ouvrez l\'exemple. Tout est déjà dessiné.')); sub.style.top = P(560, 1030) + 'px';
    const os = el('div', 'small', root, 'Windows · macOS · Linux · Web'); os.style.top = P(640, 1190) + 'px';
    const veil = el('div', 'veil', root);
    return { draw(t) {
      w(ramp(t, 0, 0.55), (t - 0.55) / 0.35);
      const kl = ramp(t, 0.4, 0.5); logo.style.opacity = kl; logo.style.transform = `scale(${mix(0.9, 1, kl)})`;
      showIn(name, t, 0.55, 0.45, V ? 20 : 0); if (!V) name.style.transform = `translateX(${(1 - ramp(t, 0.55, 0.45)) * -20}px)`;
      showIn(sub, t, T(2), 0.45); showIn(os, t, T(3), 0.45);
      veil.style.opacity = Math.min(1, Math.max(0, (t - (T(10) - 1)) / 1));
    } };
  } },
];
const END = T(96);

// ——— Bruitages, aux temps de la partition ———
function sfxList() {
  const out = [], at = (b, sound) => out.push({ t: T(b), sound });
  at(2, 'drop');
  at(3.6, 'tick'); at(4, 'tick'); at(5, 'tick'); at(6, 'tick');
  at(12.5, 'wire'); at(15, 'wire');
  drops('drag').forEach((_, i) => at(22 + 2 * i, 'drop'));
  const r0 = drops('rgie')[0], alert = events('rgie', (e) => e.sound === 'alert')[0], resolve = events('rgie', (e) => e.sound === 'resolve')[0];
  at(32, 'drop'); out.push({ t: T(32) + (alert - r0) * (T(8) / (resolve - r0)), sound: 'alert' }); at(40, 'resolve');
  at(44, 'wire');
  for (let i = 0; i < 6; i++) at(56 + i, 'tick');
  at(64, 'drop'); at(66, 'drop');
  for (let i = 0; i < M().boxes.sheets; i++) at(68 + i * 0.25, 'tick');
  at(82, 'click');
  at(86, 'wire'); at(86.8, 'final');
  return out.sort((a, b) => a.t - b.t);
}

// ——— Rendu d'une image ———
let current = -1, shot = null;
async function render(t) {
  const i = SHOTS.findIndex((s) => t >= T(s.b0) && t < T(s.b1));
  const idx = i < 0 ? SHOTS.length - 1 : i;
  if (idx !== current) { film().innerHTML = ''; const root = el('div', null, film()); style(root, { position: 'absolute', inset: 0 }); shot = SHOTS[idx].build(root); current = idx; }
  shot.draw(t - T(SHOTS[idx].b0));
  film().style.opacity = Math.min(1, t / 0.15);
  await Promise.all([...document.images].map((im) => (im.complete && im.naturalWidth ? null : im.decode().catch(() => {}))));
}
document.documentElement.classList.toggle('v', V);
window.STAGE = { render, sfxList, END, BPM, sections: { music: 8, build: 16, full: 20, breakAt: 78, end: 86 } };
