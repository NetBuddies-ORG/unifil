import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const source = readFileSync(fileURLToPath(new URL('../src/lib/plan-marks.ts', import.meta.url)), 'utf8');
const { outputText } = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
const { marks, scales, textWidth } = await import('data:text/javascript;base64,' + Buffer.from(outputText).toString('base64'));

const item = (id, x, y, more = {}) => ({ id, drawing: 'socket', label: 'P3', x, y, wide: 1, angle: 0, at: [0, 50], moved: false, ...more });
const far = { zoom: 1, k: 0.5, symbol: 50, label: 20 }, close = { ...far, zoom: 2.5, k: 1.25 };
const texts = (list) => list.map((m) => m.text).sort();
const box = (m, size) => { const w = textWidth(m.text, size) / 2, h = size * 0.475; return [m.x - w, m.y - h, m.x + w, m.y + h]; };
const touch = (a, b) => Math.min(a[2], b[2]) - Math.max(a[0], b[0]) > 0.5 && Math.min(a[3], b[3]) - Math.max(a[1], b[1]) > 0.5;

test('neighbours that are the same share one label from afar, and get their own close up', () => {
  const row = [0, 1, 2, 3, 4].map((n) => item(n + 1, n * 70, 0));
  const one = marks(row, [], [], far);
  assert.deepEqual(texts(one), ['P3 ×5']);
  assert.deepEqual([...one[0].ids].sort(), [1, 2, 3, 4, 5]);
  assert.deepEqual(texts(marks(row, [], [], close)), ['P3', 'P3', 'P3', 'P3', 'P3']);
});

test('another label, another symbol, a wall between, a label moved by hand or real distance keep symbols apart', () => {
  const last = (more, walls = [], at = far) => texts(marks([item(1, 0, 0), item(2, 90, 0), item(3, 180, 0, more)], walls, [], at));
  const all = ['P3', 'P3', 'P3'];
  assert.deepEqual(last({}), ['P3 ×3']);
  assert.deepEqual(last({ label: 'P4' }), ['P3', 'P3', 'P4']);
  assert.deepEqual(last({ drawing: 'lamp' }), all);
  assert.deepEqual(last({ moved: true }), all);
  assert.deepEqual(last({}, [{ x1: 135, y1: -200, x2: 135, y2: 200, thickness_cm: 10 }]), all);
  assert.deepEqual(last({ x: 500 }), all);
  // An appliance and its own socket, one against the other, are one place: one label, without a number.
  assert.deepEqual(texts(marks([item(1, 0, 0), item(2, 0, 45, { drawing: 'oven' })], [], [], far)), ['P3']);
  assert.deepEqual(texts(marks([item(1, 0, 0), item(2, 0, 45, { drawing: 'oven' })], [], [], close)), ['P3', 'P3']);
  // A small flat fills the screen from the start: 90 cm is already 180 pixels there.
  assert.deepEqual(last({}, [], { ...far, k: 2 }), all);
});

test('a label keeps the place given by the core when it is free, and steps aside otherwise', () => {
  const [alone] = marks([item(1, 0, 0)], [], [], far);
  assert.deepEqual([alone.x, alone.y, alone.lead], [0, 50, null]);
  const [moved] = marks([item(1, 0, 0, { moved: true }), item(2, 0, 50, { label: 'A1' })], [], [], far);
  assert.deepEqual([moved.x, moved.y], [0, 50]);
  const two = marks([item(1, 0, 0, { label: 'A1' }), item(2, 0, 50, { label: 'B1' })], [{ x1: -200, y1: 100, x2: 200, y2: 100, thickness_cm: 20 }], [[-60, -40, 60, -28]], far);
  assert.equal(two.length, 2);
  assert.ok(!touch(box(two[0], 20), box(two[1], 20)));
  for (const m of two) {
    assert.ok(!touch(box(m, 20), [-25, -25, 25, 25]) && !touch(box(m, 20), [-25, 25, 25, 75]) && !touch(box(m, 20), [-200, 90, 200, 110]));
  }
});

test('a label stays on its side of a wall, even when the core put it across', () => {
  const wall = { x1: -300, y1: 32, x2: 300, y2: 32, thickness_cm: 10 };
  const [m] = marks([item(1, 0, 0)], [wall], [], far);
  assert.ok(m.y < 27);
});

test('every symbol keeps its label where there is no room, and the same data give the same places', () => {
  const crowd = [];
  for (let x = -6; x <= 6; x += 1) for (let y = -6; y <= 6; y += 1) crowd.push(item(crowd.length + 1, x * 45, y * 45, { label: 'A' + crowd.length }));
  const list = marks(crowd, [], [], close);
  assert.equal(list.length, crowd.length);
  assert.deepEqual(marks(crowd, [], [], close), list);
});

test('symbols keep growing when one zooms in, but less than the plan', () => {
  let last = 0;
  for (const z of [0.6, 1, 1.5, 2, 3, 4, 6, 8]) {
    const s = scales(z);
    assert.ok(s.symbol * z > last && s.symbol <= 0.86 && s.label <= 1 && s.room <= 1);
    last = s.symbol * z;
  }
});
