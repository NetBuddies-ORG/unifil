// Bande son du teaser, entièrement synthétisée : aucune musique ni aucun son téléchargé, donc aucune licence à suivre.
// Musique à 100 BPM (la mineur → fa → do → sol), qui se construit par couches ; bruitages calés sur les gestes filmés.
import { writeFileSync } from 'node:fs';

const SR = 48000;
const BPM = 100;
const BEAT = 60 / BPM;
const BAR = BEAT * 4;
const midi = (n) => 440 * Math.pow(2, (n - 69) / 12);
// Accords (notes MIDI) : Am, F, C, G.
const CHORDS = [[57, 60, 64], [53, 57, 60], [48, 52, 55], [55, 59, 62]];
const ROOTS = [45, 41, 48, 43];

function add(buf, start, samples, gain = 1, pan = 0) {
  const i0 = Math.round(start * SR);
  const l = gain * Math.min(1, 1 - pan), r = gain * Math.min(1, 1 + pan);
  for (let i = 0; i < samples.length; i++) {
    const k = i0 + i; if (k < 0 || k >= buf.L.length) continue;
    buf.L[k] += samples[i] * l; buf.R[k] += samples[i] * r;
  }
}
const env = (t, a, d) => (t < a ? t / a : Math.exp(-(t - a) / d));
let seed = 7;
const noise = () => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return seed / 0x3fffffff - 1; };

// Instruments : chaque fonction rend un Float32Array mono.
function pluck(freq, dur = 1.4, bright = 1) {
  const n = Math.round(dur * SR), out = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    const t = i / SR, e = env(t, 0.004, 0.35);
    const w = 2 * Math.PI * freq * t;
    out[i] = e * (Math.sin(w) + 0.35 * bright * Math.sin(2 * w) * Math.exp(-t * 6) + 0.12 * bright * Math.sin(3 * w) * Math.exp(-t * 9));
  }
  return out;
}
function pad(freqs, dur) {
  const n = Math.round(dur * SR), out = new Float32Array(n);
  let lp = 0;
  for (let i = 0; i < n; i++) {
    const t = i / SR;
    const e = Math.min(1, t / 0.35) * Math.min(1, (dur - t) / 0.35);
    let s = 0;
    for (const f of freqs) for (const det of [-0.12, 0.12]) {
      const ph = (f * Math.pow(2, det / 12) * t) % 1;
      s += 2 * ph - 1; // dent de scie
    }
    lp += 0.035 * (s - lp); // passe-bas doux
    out[i] = e * lp * 0.18;
  }
  return out;
}
function bass(freq, dur) {
  const n = Math.round(dur * SR), out = new Float32Array(n);
  for (let i = 0; i < n; i++) { const t = i / SR; out[i] = Math.min(1, t / 0.02) * Math.min(1, (dur - t) / 0.1) * (Math.sin(2 * Math.PI * freq * t) + 0.2 * Math.sin(4 * Math.PI * freq * t)); }
  return out;
}
function kick() {
  const n = Math.round(0.4 * SR), out = new Float32Array(n); let ph = 0;
  for (let i = 0; i < n; i++) { const t = i / SR; const f = 45 + 90 * Math.exp(-t * 30); ph += f / SR; out[i] = Math.exp(-t * 9) * Math.sin(2 * Math.PI * ph); }
  return out;
}
function hat() {
  const n = Math.round(0.08 * SR), out = new Float32Array(n); let prev = 0;
  for (let i = 0; i < n; i++) { const t = i / SR; const x = noise(); out[i] = Math.exp(-t * 60) * (x - prev) * 0.5; prev = x; }
  return out;
}
function blip(freq, dur, decay, harm = 0) {
  const n = Math.round(dur * SR), out = new Float32Array(n);
  for (let i = 0; i < n; i++) { const t = i / SR; const w = 2 * Math.PI * freq * t; out[i] = env(t, 0.002, decay) * (Math.sin(w) + harm * Math.sin(2 * w)); }
  return out;
}
function thock() {
  const n = Math.round(0.18 * SR), out = new Float32Array(n); let ph = 0, lp = 0;
  for (let i = 0; i < n; i++) { const t = i / SR; const f = 170 + 260 * Math.exp(-t * 40); ph += f / SR; lp += 0.3 * (noise() - lp); out[i] = Math.exp(-t * 28) * (Math.sin(2 * Math.PI * ph) + 0.25 * lp * Math.exp(-t * 80)); }
  return out;
}
function whoosh(dur = 0.45) {
  const n = Math.round(dur * SR), out = new Float32Array(n); let lp = 0, bp = 0;
  for (let i = 0; i < n; i++) { const t = i / SR, k = t / dur; const c = 0.02 + 0.12 * Math.sin(Math.PI * k); lp += c * (noise() - lp); bp += c * (lp - bp); out[i] = Math.sin(Math.PI * k) ** 2 * (lp - bp) * 2.2; }
  return out;
}

const SFX = {
  click: (b, t) => { add(b, t, blip(2400, 0.04, 0.008), 0.10); add(b, t, thock(), 0.10); },
  drop: (b, t) => { add(b, t, thock(), 0.42); add(b, t + 0.01, blip(1320, 0.12, 0.03), 0.07); },
  tick: (b, t) => add(b, t, blip(1760, 0.08, 0.018, 0.2), 0.12),
  alert: (b, t) => { add(b, t, pluck(midi(76), 0.5, 0.4), 0.13, -0.2); add(b, t + 0.16, pluck(midi(72), 0.6, 0.4), 0.13, 0.2); },
  success: (b, t) => { [72, 76, 79, 84].forEach((n, i) => add(b, t + i * 0.09, pluck(midi(n), 1.2, 0.7), 0.13, (i - 1.5) * 0.2)); },
  final: (b, t) => { [57, 64, 69, 72, 76].forEach((n, i) => add(b, t + i * 0.03, pluck(midi(n), 3.5, 0.5), 0.12, (i - 2) * 0.25)); },
};

/** Réverbération simple (peignes de Schroeder) appliquée à la musique. */
function reverb(buf, mix = 0.22) {
  const combs = [1557, 1617, 1491, 1422].map((d) => ({ d, b: new Float32Array(d), i: 0 }));
  for (const ch of ['L', 'R']) {
    const x = buf[ch], y = new Float32Array(x.length);
    for (const c of combs) { c.b.fill(0); c.i = 0; c.d += ch === 'R' ? 23 : 0; c.b = new Float32Array(c.d); }
    for (let i = 0; i < x.length; i++) {
      let s = 0;
      for (const c of combs) { const o = c.b[c.i]; c.b[c.i] = x[i] + o * 0.8; c.i = (c.i + 1) % c.d; s += o; }
      y[i] = s / 4;
    }
    for (let i = 0; i < x.length; i++) x[i] = x[i] * (1 - mix * 0.5) + y[i] * mix;
  }
}

export function renderAudio(file, length, events, timeline) {
  const n = Math.round((length + 0.5) * SR);
  const music = { L: new Float32Array(n), R: new Float32Array(n) };
  const sfx = { L: new Float32Array(n), R: new Float32Array(n) };
  const startOf = (name) => timeline.find((c) => c.name === name)?.start ?? 0;
  const tBuild = startOf('board');      // la rythmique entre avec le schéma
  const tFull = startOf('list');        // pleine énergie à partir du projet complet
  const tEnd = startOf('end');          // la musique se pose sur le carton final
  const bars = Math.ceil(tEnd / BAR);
  for (let b = 0; b < bars; b++) {
    const t = b * BAR, ch = CHORDS[b % 4], root = ROOTS[b % 4];
    if (t >= tEnd) break;
    // Les accords se chevauchent de 0,35 s : pas de creux entre deux mesures.
    add(music, t - 0.175, pad(ch.map((x) => midi(x)), BAR + 0.35), 0.5);
    if (t >= tBuild - 0.01) add(music, t, bass(midi(root), BAR * 0.95), 0.22);
    // Arpège en croches, plus dense quand le film s'emballe.
    const arp = [ch[0] + 12, ch[1] + 12, ch[2] + 12, ch[1] + 12, ch[0] + 24, ch[2] + 12, ch[1] + 12, ch[2] + 12];
    for (let k = 0; k < 8; k++) {
      const tt = t + k * BEAT / 2; if (tt >= tEnd) break;
      if (t < tBuild && k % 2) continue;
      add(music, tt, pluck(midi(arp[k]), 1.2, t >= tFull ? 1 : 0.6), k % 2 ? 0.07 : 0.1, k % 2 ? 0.35 : -0.35);
    }
    for (let k = 0; k < 4; k++) {
      const tt = t + k * BEAT; if (tt >= tEnd) break;
      if (t >= tBuild && (k === 0 || k === 2 || t >= tFull)) add(music, tt, kick(), t >= tFull ? 0.42 : 0.3);
      if (t >= tFull) add(music, tt + BEAT / 2, hat(), 0.18, 0.25);
    }
  }
  // Accord final, long, sur le carton.
  const last = [45, 57, 60, 64, 69];
  add(music, tEnd, pad(last.map(midi).slice(1), length - tEnd + 0.3), 0.55);
  add(music, tEnd, bass(midi(last[0]), Math.min(3, length - tEnd)), 0.2);
  reverb(music);
  for (const e of events) if (e.kind === 'sfx' && SFX[e.sound]) SFX[e.sound](sfx, e.t);
  // Un souffle léger à chaque changement de plan, sauf entre deux plans qui se suivent sur le même écran.
  const same = new Set(['board', 'drag', 'rgie', 'din', 'place', 'pdf']);
  for (const c of timeline.slice(1)) if (!same.has(c.name)) add(sfx, c.start - 0.25, whoosh(), 0.2);
  // Mélange, fondu de sortie, limiteur doux.
  const out = Buffer.alloc(n * 4);
  let peak = 0;
  const mixL = new Float32Array(n), mixR = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    const t = i / SR;
    const fade = Math.min(1, t / 0.4) * Math.min(1, Math.max(0, (length - t) / 1.6));
    mixL[i] = (music.L[i] * 0.9 + sfx.L[i]) * fade; mixR[i] = (music.R[i] * 0.9 + sfx.R[i]) * fade;
    peak = Math.max(peak, Math.abs(mixL[i]), Math.abs(mixR[i]));
  }
  const g = 0.89 / Math.max(peak, 1e-6);
  for (let i = 0; i < n; i++) {
    out.writeInt16LE(Math.round(Math.tanh(mixL[i] * g * 1.1) * 32000), i * 4);
    out.writeInt16LE(Math.round(Math.tanh(mixR[i] * g * 1.1) * 32000), i * 4 + 2);
  }
  const head = Buffer.alloc(44);
  head.write('RIFF', 0); head.writeUInt32LE(36 + out.length, 4); head.write('WAVE', 8); head.write('fmt ', 12);
  head.writeUInt32LE(16, 16); head.writeUInt16LE(1, 20); head.writeUInt16LE(2, 22); head.writeUInt32LE(SR, 24);
  head.writeUInt32LE(SR * 4, 28); head.writeUInt16LE(4, 32); head.writeUInt16LE(16, 34); head.write('data', 36); head.writeUInt32LE(out.length, 40);
  writeFileSync(file, Buffer.concat([head, out]));
}

// ——— Teaser rapide : 128 BPM, montée tendue puis « drop » sur le logo, beat qui pompe jusqu'au carton final. ———
const RB = 60 / 128;
function saw(freq, dur, cutoff = 0.08, a = 0.005, r = 0.06) {
  const n = Math.round(dur * SR), out = new Float32Array(n); let lp = 0, lp2 = 0;
  for (let i = 0; i < n; i++) {
    const t = i / SR; let s = 0;
    for (const det of [-0.1, 0, 0.1]) s += 2 * ((freq * Math.pow(2, det / 12) * t) % 1) - 1;
    lp += cutoff * (s - lp); lp2 += cutoff * (lp - lp2);
    out[i] = lp2 * Math.min(1, t / a) * Math.min(1, Math.max(0, (dur - t) / r)) * 0.33;
  }
  return out;
}
function clap() {
  const n = Math.round(0.25 * SR), out = new Float32Array(n); let bp = 0, lp = 0;
  for (let i = 0; i < n; i++) {
    const t = i / SR; const x = noise(); lp += 0.35 * (x - lp); bp = x - lp;
    const e = (t < 0.03 ? (Math.floor(t / 0.01) % 2 ? 0.6 : 1) : 1) * Math.exp(-t * 18);
    out[i] = bp * e;
  }
  return out;
}
function riser(dur) {
  const n = Math.round(dur * SR), out = new Float32Array(n); let lp = 0;
  for (let i = 0; i < n; i++) { const t = i / SR, k = t / dur; lp += (0.01 + 0.4 * k * k) * (noise() - lp); out[i] = (noise() - lp) * k * k * 0.6 + Math.sin(2 * Math.PI * (200 + 1400 * k * k) * t) * k * 0.08; }
  return out;
}
function boom(dur = 2.2) {
  const n = Math.round(dur * SR), out = new Float32Array(n); let ph = 0, lp = 0;
  for (let i = 0; i < n; i++) { const t = i / SR; const f = 38 + 120 * Math.exp(-t * 12); ph += f / SR; lp += 0.08 * (noise() - lp); out[i] = Math.exp(-t * 2.2) * Math.sin(2 * Math.PI * ph) + lp * Math.exp(-t * 7) * 0.9; }
  return out;
}
function snap() {
  const n = Math.round(0.16 * SR), out = new Float32Array(n); let ph = 0, lp = 0;
  for (let i = 0; i < n; i++) { const t = i / SR; const f = 60 + 160 * Math.exp(-t * 35); ph += f / SR; lp += 0.5 * (noise() - lp); out[i] = Math.exp(-t * 22) * Math.sin(2 * Math.PI * ph) + (noise() - lp) * Math.exp(-t * 45) * 0.7; }
  return out;
}
function sweep() {
  const n = Math.round(0.12 * SR), out = new Float32Array(n); let lp = 0;
  for (let i = 0; i < n; i++) { const t = i / SR, k = t / 0.12; lp += (0.05 + 0.5 * k) * (noise() - lp); out[i] = lp * Math.sin(Math.PI * k); }
  return out;
}
const RUSH_SFX = {
  ...SFX,
  hit: (b, t) => { add(b, t, snap(), 0.55); },
  impact: (b, t) => { add(b, t, boom(), 0.9); add(b, t, clap(), 0.3); },
  scratch: (b, t) => add(b, t, sweep(), 0.35, (noise() * 0.6)),
  drop: (b, t) => { add(b, t, thock(), 0.5); add(b, t, blip(1568, 0.1, 0.025), 0.08); },
};

export function renderRush(file, length, events, timeline) {
  const n = Math.round((length + 2.5) * SR);
  const drums = { L: new Float32Array(n), R: new Float32Array(n) };
  const synth = { L: new Float32Array(n), R: new Float32Array(n) };
  const fx = { L: new Float32Array(n), R: new Float32Array(n) };
  const startOf = (name) => timeline.find((c) => c.name === name)?.start ?? 0;
  const tDrop = startOf('slam');
  const tLead = startOf('layers');
  const tEnd = startOf('end');
  const tFinal = tEnd + 6 * RB;          // « Passez à Unifil »
  const beats = Math.ceil(length / RB);
  for (let k = 0; k < beats; k++) {
    const t = k * RB;
    const bar = Math.floor(t / (4 * RB) - 1e-6);
    const ch = CHORDS[((bar % 4) + 4) % 4], root = ROOTS[((bar % 4) + 4) % 4];
    if (t < tDrop - 0.01) {
      // Montée : basse pulsée en croches, tic-tac, la tension grimpe ; un demi-temps de silence avant le drop.
      if (t > tDrop - RB * 0.6) continue;
      const k0 = t / tDrop;
      add(synth, t, saw(midi(ROOTS[0]), RB * 0.4, 0.02 + 0.08 * k0), 0.45);
      add(synth, t + RB / 2, saw(midi(ROOTS[0]), RB * 0.4, 0.02 + 0.08 * k0), 0.35);
      add(drums, t + RB / 2, hat(), 0.25);
      if (t >= tDrop - 4 * RB) add(drums, t, clap(), 0.12 + 0.2 * (1 - (tDrop - t) / (4 * RB)));
      continue;
    }
    if (t >= tFinal - 0.01) break;
    // Plein régime : grosse caisse à chaque temps, clap sur 2 et 4, charleston.
    add(drums, t, kick(), 0.85);
    if (k % 2 === 1) add(drums, t, clap(), 0.4, 0.05);
    add(drums, t + RB / 2, hat(), 0.32, 0.2);
    add(drums, t + RB / 4, hat(), 0.12, -0.2); add(drums, t + 3 * RB / 4, hat(), 0.12, -0.2);
    // Basse en croches décalées, accords en stabs sur le 1 et le « et » du 2.
    add(synth, t + RB / 2, saw(midi(root), RB * 0.45, 0.06), 0.55);
    const inBar = k % 4;
    if (inBar === 0 || inBar === 1) {
      const at0 = inBar === 0 ? t : t + RB / 2;
      for (const x of ch) add(synth, at0, saw(midi(x + 12), RB * 0.7, 0.12, 0.003, 0.12), 0.18, (x % 3 - 1) * 0.35);
    }
    // Arpège en doubles croches à partir du plan de position : le film s'emballe.
    if (t >= tLead - 0.01) {
      const arp = [ch[0] + 24, ch[2] + 12, ch[1] + 24, ch[2] + 24];
      for (let j = 0; j < 4; j++) add(synth, t + j * RB / 4, pluck(midi(arp[j]), 0.3, 1), 0.06, j % 2 ? 0.4 : -0.4);
    }
  }
  // Montée de bruit avant le drop, puis l'impact du logo et l'accord final.
  add(fx, tDrop - 4 * RB, riser(4 * RB - RB * 0.55), 0.5);
  add(fx, tFinal - 2 * RB, riser(2 * RB - 0.05), 0.35);
  add(synth, tFinal, pad([57, 60, 64, 69].map(midi), length - tFinal + 2), 0.9);
  add(synth, tFinal, bass(midi(33), Math.min(3.5, length - tFinal + 1)), 0.4);
  for (const e of events) if (e.kind === 'sfx' && RUSH_SFX[e.sound]) RUSH_SFX[e.sound](fx, e.t);
  // Pompe (sidechain) : les synthés s'effacent à chaque grosse caisse, de tDrop à tFinal.
  for (let i = 0; i < n; i++) {
    const t = i / SR;
    if (t < tDrop || t >= tFinal) continue;
    const ph = ((t - tDrop) % RB) / RB;
    const g = 0.35 + 0.65 * Math.min(1, ph / 0.45);
    synth.L[i] *= g; synth.R[i] *= g;
  }
  reverb(synth, 0.18);
  const out = Buffer.alloc(n * 4);
  const mL = new Float32Array(n), mR = new Float32Array(n); let peak = 0;
  for (let i = 0; i < n; i++) {
    const t = i / SR; const fade = Math.min(1, t / 0.05) * Math.min(1, Math.max(0, (length - t) / 1.2));
    mL[i] = (drums.L[i] * 0.8 + synth.L[i] + fx.L[i]) * fade; mR[i] = (drums.R[i] * 0.8 + synth.R[i] + fx.R[i]) * fade;
    peak = Math.max(peak, Math.abs(mL[i]), Math.abs(mR[i]));
  }
  const g = 1.25 / Math.max(peak, 1e-6); // un peu de saturation douce : plus de densité
  for (let i = 0; i < n; i++) {
    out.writeInt16LE(Math.round(Math.tanh(mL[i] * g) * 31000), i * 4);
    out.writeInt16LE(Math.round(Math.tanh(mR[i] * g) * 31000), i * 4 + 2);
  }
  const head = Buffer.alloc(44);
  head.write('RIFF', 0); head.writeUInt32LE(36 + out.length, 4); head.write('WAVE', 8); head.write('fmt ', 12);
  head.writeUInt32LE(16, 16); head.writeUInt16LE(1, 20); head.writeUInt16LE(2, 22); head.writeUInt32LE(SR, 24);
  head.writeUInt32LE(SR * 4, 28); head.writeUInt16LE(4, 32); head.writeUInt16LE(16, 34); head.write('data', 36); head.writeUInt32LE(out.length, 40);
  writeFileSync(file, Buffer.concat([head, out]));
}

// ——— Teaser v2 (charte vidéo) : 118 BPM, instruments du teaser posé. Les sections sont données en temps. ———
// sections : { music, full, breakAt, end } en temps de 118 BPM ; sfx : [{ t, sound }] en secondes.
export function renderV2(file, length, sfx, sec) {
  const VB = 60 / 118, VBAR = VB * 4;
  const n = Math.round((length + 1) * SR);
  const drums = { L: new Float32Array(n), R: new Float32Array(n) };
  const synth = { L: new Float32Array(n), R: new Float32Array(n) };
  const fx = { L: new Float32Array(n), R: new Float32Array(n) };
  const T = (b) => b * VB;
  const total = Math.ceil(length / VB);
  for (let k = 0; k < total; k++) {
    const t = T(k);
    if (k < sec.music || k >= sec.end) continue;
    if (k >= sec.breakAt && k < sec.breakAt + 2) continue; // le film retient son souffle
    const bar = Math.floor((k - sec.music) / 4), inBar = (k - sec.music) % 4;
    const ch = CHORDS[bar % 4], root = ROOTS[bar % 4];
    if (inBar === 0) {
      add(synth, t - 0.15, pad(ch.map((x) => midi(x)), VBAR + 0.4), 0.55);
    }
    // Arpège pincé en croches dès les cartons, plus brillant au plein régime.
    const full = k >= sec.full;
    const arp = [ch[0] + 12, ch[1] + 12, ch[2] + 12, ch[1] + 24];
    for (let j = 0; j < 2; j++) add(synth, t + j * VB / 2, pluck(midi(arp[(inBar * 2 + j) % 4]), 0.9, full ? 0.9 : 0.5), full ? 0.075 : 0.06, j ? 0.35 : -0.35);
    if (!full) { if (k >= sec.full - 4) add(drums, t + VB / 2, hat(), 0.18, 0.2); continue; }
    add(drums, t, kick(), 0.62);
    if (inBar === 1 || inBar === 3) add(drums, t, clap(), 0.16, 0.05);
    add(drums, t + VB / 2, hat(), 0.26, 0.2);
    add(drums, t + VB / 4, hat(), 0.08, -0.2);
    add(synth, t, bass(midi(root), VB * 0.45), 0.3);
    add(synth, t + VB / 2, bass(midi(root + 12), VB * 0.4), 0.16);
  }
  // Montée de souffle avant le plein régime et avant la reprise.
  add(fx, T(sec.full) - 0.45, whoosh(0.5), 0.35);
  add(fx, T(sec.breakAt + 2) - 0.45, whoosh(0.5), 0.3);
  // Accord final, longue tenue.
  add(synth, T(sec.end), pad([57, 60, 64, 69].map(midi), length - T(sec.end) + 0.5), 0.7);
  add(synth, T(sec.end), bass(midi(33), Math.min(3, length - T(sec.end))), 0.35);
  const V2_SFX = { ...SFX, resolve: SFX.success, wire: (b, t) => add(b, t, whoosh(0.4), 0.22), swoosh: (b, t) => add(b, t, whoosh(0.35), 0.25) };
  for (const e of sfx) V2_SFX[e.sound]?.(fx, e.t);
  // Légère pompe sur les synthés pendant le plein régime.
  for (let i = 0; i < n; i++) {
    const t = i / SR, k = t / VB;
    if (k < sec.full || k >= sec.end) continue;
    const g = 0.6 + 0.4 * Math.min(1, (k % 1) / 0.35);
    synth.L[i] *= g; synth.R[i] *= g;
  }
  reverb(synth, 0.22);
  const mL = new Float32Array(n), mR = new Float32Array(n); let peak = 0;
  for (let i = 0; i < n; i++) {
    const t = i / SR; const fade = Math.min(1, t / 0.02) * Math.min(1, Math.max(0, (length - t) / 1.0));
    mL[i] = (drums.L[i] * 0.85 + synth.L[i] + fx.L[i]) * fade; mR[i] = (drums.R[i] * 0.85 + synth.R[i] + fx.R[i]) * fade;
    peak = Math.max(peak, Math.abs(mL[i]), Math.abs(mR[i]));
  }
  const g = 1.1 / Math.max(peak, 1e-6);
  const out = Buffer.alloc(n * 4);
  for (let i = 0; i < n; i++) {
    out.writeInt16LE(Math.round(Math.tanh(mL[i] * g) * 30000), i * 4);
    out.writeInt16LE(Math.round(Math.tanh(mR[i] * g) * 30000), i * 4 + 2);
  }
  const head = Buffer.alloc(44);
  head.write('RIFF', 0); head.writeUInt32LE(36 + out.length, 4); head.write('WAVE', 8); head.write('fmt ', 12);
  head.writeUInt32LE(16, 16); head.writeUInt16LE(1, 20); head.writeUInt16LE(2, 22); head.writeUInt32LE(SR, 24);
  head.writeUInt32LE(SR * 4, 28); head.writeUInt16LE(4, 32); head.writeUInt16LE(16, 34); head.write('data', 36); head.writeUInt32LE(out.length, 40);
  writeFileSync(file, Buffer.concat([head, out]));
}

// ——— Teaser v2, deuxième musique : plus conquérante. Tonalité majeure (do, sol, la mineur, fa), roulement de caisse claire
// et montée vers le plein régime, impact sur le premier temps, grosse caisse à chaque temps, accords syncopés qui pompent,
// une mélodie aux moments forts. sections en temps ; sfx en secondes ; bpm donné par la partition. ———
function crash(dur = 1.6) {
  const n = Math.round(dur * SR), out = new Float32Array(n); let prev = 0, lp = 0;
  for (let i = 0; i < n; i++) { const t = i / SR; const x = noise(); const hp = x - prev; prev = x; lp += 0.6 * (hp - lp); out[i] = lp * Math.exp(-t * 2.6) * 0.6; }
  return out;
}
function snare() {
  const n = Math.round(0.18 * SR), out = new Float32Array(n); let ph = 0, prev = 0;
  for (let i = 0; i < n; i++) { const t = i / SR; ph += (180 + 60 * Math.exp(-t * 40)) / SR; const x = noise(); out[i] = Math.exp(-t * 30) * (0.5 * Math.sin(2 * Math.PI * ph) + 0.8 * (x - prev)); prev = x; }
  return out;
}
export function renderV3(file, length, sfx, sec, bpm = 124) {
  const VB = 60 / bpm, VBAR = VB * 4;
  const n = Math.round((length + 1) * SR);
  const drums = { L: new Float32Array(n), R: new Float32Array(n) };
  const synth = { L: new Float32Array(n), R: new Float32Array(n) };
  const lead = { L: new Float32Array(n), R: new Float32Array(n) };
  const fx = { L: new Float32Array(n), R: new Float32Array(n) };
  const T = (b) => b * VB;
  const CH = [[60, 64, 67], [59, 62, 67], [57, 60, 64], [57, 60, 65]];
  const RT = [36, 43, 45, 41];
  const MEL = [[76, 79, 84, 79], [74, 79, 83, 79], [72, 76, 81, 76], [72, 77, 81, 79]];
  const leadOn = (k) => (k >= 28 && k < 44) || (k >= 60 && k < 76) || (k >= 80 && k < sec.end);
  const total = Math.ceil(length / VB);
  for (let k = 0; k < total; k++) {
    const t = T(k);
    if (k < sec.music || k >= sec.end) continue;
    if (k >= sec.breakAt && k < sec.breakAt + 2) continue; // le film retient son souffle
    const bar = Math.floor((k - sec.music) / 4), inBar = (k - sec.music) % 4;
    const ch = CH[bar % 4], root = RT[bar % 4];
    const full = k >= sec.full;
    if (inBar === 0) add(synth, t - 0.1, pad(ch.map((x) => midi(x)), VBAR + 0.3), full ? 0.4 : 0.6);
    if (!full) {
      // Cartons : arpège pincé, grosse caisse feutrée, puis roulement et montée.
      for (let j = 0; j < 2; j++) add(synth, t + j * VB / 2, pluck(midi([ch[0] + 12, ch[1] + 12, ch[2] + 12, ch[1] + 24][(inBar * 2 + j) % 4]), 0.8, 0.6), 0.07, j ? 0.35 : -0.35);
      if (k >= 12) add(drums, t, kick(), 0.4);
      if (k >= sec.build) {
        const kk = (k - sec.build) / (sec.full - sec.build), div = k >= sec.full - 2 ? 4 : 2;
        for (let j = 0; j < div; j++) add(drums, t + j * VB / div, snare(), 0.08 + 0.22 * kk, 0.1);
      }
      continue;
    }
    // Plein régime.
    add(drums, t, kick(), 0.95);
    if (inBar === 1 || inBar === 3) { add(drums, t, clap(), 0.32, 0.05); add(drums, t, snare(), 0.18, -0.05); }
    add(drums, t + VB / 2, hat(), 0.34, 0.2);
    add(drums, t + VB / 4, hat(), 0.1, -0.25); add(drums, t + 3 * VB / 4, hat(), 0.1, -0.25);
    add(synth, t + VB / 2, saw(midi(root + 12), VB * 0.42, 0.07), 0.42);
    add(synth, t + VB / 2, bass(midi(root), VB * 0.42), 0.35);
    // Accords syncopés sur les contretemps.
    for (const x of ch) add(synth, t + VB / 2, saw(midi(x + 12), VB * 0.38, 0.14, 0.003, 0.08), 0.12, ((x % 3) - 1) * 0.4);
    if (leadOn(k)) add(lead, t, pluck(midi(MEL[bar % 4][inBar]), 0.6, 1.2), 0.14, inBar % 2 ? 0.15 : -0.15);
    if (leadOn(k) && inBar === 3) add(lead, t + VB / 2, pluck(midi(MEL[(bar + 1) % 4][0] - 12), 0.4, 1), 0.08);
  }
  // Montées et impacts.
  add(fx, T(sec.build), riser(T(sec.full - sec.build) - 0.04), 0.4);
  for (const b of [sec.full, sec.breakAt + 2]) { add(fx, T(b), boom(1.6), 0.55); add(fx, T(b), crash(), 0.5); }
  add(fx, T(sec.breakAt) - T(2), riser(T(2) - 0.04), 0.3);
  for (const b of [44, 56, 68]) add(fx, T(b), crash(1.1), 0.25);
  // Accord final.
  add(synth, T(sec.end), pad([48, 60, 64, 67, 72].map(midi), length - T(sec.end) + 0.5), 0.75);
  for (const [i, x] of [60, 64, 67, 72].entries()) add(lead, T(sec.end) + i * 0.03, pluck(midi(x), 3, 0.8), 0.12, (i - 1.5) * 0.25);
  add(fx, T(sec.end), boom(2.2), 0.6); add(fx, T(sec.end), crash(2.2), 0.4);
  const V3 = { ...SFX, resolve: SFX.success, wire: (b, t) => add(b, t, whoosh(0.4), 0.2), final: () => {} };
  for (const e of sfx) V3[e.sound]?.(fx, e.t);
  // Pompe : synthés et mélodie s'effacent sous la grosse caisse.
  for (let i = 0; i < n; i++) {
    const t = i / SR, k = t / VB;
    if (k < sec.full || k >= sec.end) continue;
    const g = 0.45 + 0.55 * Math.min(1, (k % 1) / 0.4);
    synth.L[i] *= g; synth.R[i] *= g; lead.L[i] *= 0.6 + 0.4 * g; lead.R[i] *= 0.6 + 0.4 * g;
  }
  reverb(synth, 0.18); reverb(lead, 0.28);
  const mL = new Float32Array(n), mR = new Float32Array(n); let peak = 0;
  for (let i = 0; i < n; i++) {
    const t = i / SR; const fade = Math.min(1, t / 0.02) * Math.min(1, Math.max(0, (length - t) / 1.0));
    mL[i] = (drums.L[i] * 0.85 + synth.L[i] + lead.L[i] + fx.L[i]) * fade; mR[i] = (drums.R[i] * 0.85 + synth.R[i] + lead.R[i] + fx.R[i]) * fade;
    peak = Math.max(peak, Math.abs(mL[i]), Math.abs(mR[i]));
  }
  const g = 1.2 / Math.max(peak, 1e-6);
  const out = Buffer.alloc(n * 4);
  for (let i = 0; i < n; i++) {
    out.writeInt16LE(Math.round(Math.tanh(mL[i] * g) * 30000), i * 4);
    out.writeInt16LE(Math.round(Math.tanh(mR[i] * g) * 30000), i * 4 + 2);
  }
  const head = Buffer.alloc(44);
  head.write('RIFF', 0); head.writeUInt32LE(36 + out.length, 4); head.write('WAVE', 8); head.write('fmt ', 12);
  head.writeUInt32LE(16, 16); head.writeUInt16LE(1, 20); head.writeUInt16LE(2, 22); head.writeUInt32LE(SR, 24);
  head.writeUInt32LE(SR * 4, 28); head.writeUInt16LE(4, 32); head.writeUInt16LE(16, 34); head.write('data', 36); head.writeUInt32LE(out.length, 40);
  writeFileSync(file, Buffer.concat([head, out]));
}
