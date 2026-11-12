// Times the core compiled to WebAssembly (the web target's module, built by `pnpm wasm`) on the reference project,
// in Node (V8, the engine of Chromium). Same requests as `perf/src/bin/bench_core.rs`.
//
//   pnpm wasm && node perf/web/bench-wasm.mjs [fixture] [repetitions] [screen]
//
// No dependency: the module generated in ui/src/lib/core-wasm is loaded with `initSync`.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { performance } from 'node:perf_hooks';
import { stats } from './stats.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const fixture = process.argv[2] ?? join(here, '..', 'fixtures', 'reference.unifil');
const n = Number(process.argv[3] ?? 30);
// The screen shown (`op: 'show'`): the view carries the dossier on `dossier`, one level's plan on `plan`.
const screen = process.argv[4] ?? 'home';
const WARMUP = 3;

const { initSync, WasmEngine } = await import(join(root, 'ui/src/lib/core-wasm/core.js'));
const t0 = performance.now();
initSync({ module: readFileSync(join(root, 'ui/src/lib/core-wasm/core_bg.wasm')) });
const initMs = performance.now() - t0;

const fmt = (s) => `n=${s.n} médiane ${s.median.toFixed(3)} ms, min ${s.min.toFixed(3)}, max ${s.max.toFixed(3)}, Q1 ${s.q1.toFixed(3)}, Q3 ${s.q3.toFixed(3)}`;

function time(label, f) {
  for (let i = 0; i < WARMUP; i++) f();
  const ms = [];
  for (let i = 0; i < n; i++) {
    const t = performance.now();
    f();
    ms.push(performance.now() - t);
  }
  console.log(label.padEnd(44), fmt(stats(ms)));
}

const text = readFileSync(fixture, 'utf8');
const free = JSON.stringify({ watermark: true, holder: null });
console.log(`node ${process.version}, module WebAssembly initialisé en ${initMs.toFixed(1)} ms ; ${n} répétitions après ${WARMUP}`);

const e = new WasmEngine(free);
if (!e.dispatch(JSON.stringify({ op: 'show', screen })).includes('"ok":true')) throw new Error(`unknown screen ${screen}`);
console.log(`écran ${screen}`);
const openReq = JSON.stringify({ op: 'open', file: text });
const ok = (r) => r.includes('"ok":true');
time('dispatch open (chaîne JSON)', () => { const r = e.dispatch(openReq); if (!ok(r)) throw new Error(r.slice(0, 200)); });
time('dispatch open + JSON.parse (comme bridge.ts)', () => JSON.parse(e.dispatch(openReq)));
const view = JSON.parse(e.dispatch(openReq)).view;
const lighting = view.document.circuits.find((c) => c.points.some((p) => p.kind === 'light')).id;
let amps = 10;
time('apply SetBreaker + JSON.parse', () => {
  amps = amps === 10 ? 16 : 10;
  const r = JSON.parse(e.dispatch(JSON.stringify({ op: 'apply', command: { type: 'set_breaker', circuit: lighting, amps } })));
  if (!r.ok) throw new Error(JSON.stringify(r.error));
});
const placement = view.document.floors[1].placements[5].id;
let x = 1500;
time('apply MovePlacement + JSON.parse', () => {
  x = x === 1500 ? 1510 : 1500;
  const r = JSON.parse(e.dispatch(JSON.stringify({ op: 'apply', command: { type: 'move_placement', placement, x, y: 1500 } })));
  if (!r.ok) throw new Error(JSON.stringify(r.error));
});
time('get + JSON.parse', () => JSON.parse(e.dispatch('{"op":"get"}')));
time('pdf + JSON.parse', () => JSON.parse(e.dispatch('{"op":"pdf"}')));
const pdf = JSON.parse(e.dispatch('{"op":"pdf"}')).file;
console.log(`PDF : ${pdf.length} octets ; réponse get : ${e.dispatch('{"op":"get"}').length} octets`);
