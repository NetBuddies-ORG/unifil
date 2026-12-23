import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const read = (path) => readFileSync(fileURLToPath(new URL(path, import.meta.url)), 'utf8');
const { outputText } = ts.transpileModule(read('../src/lib/house.ts'), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
const { between, CEILING, flooring, floors, house, roomBox, SIZES } = await import('data:text/javascript;base64,' + Buffer.from(outputText).toString('base64'));

const wall = (id, x1, y1, x2, y2, thickness_cm = 20) => ({ id, x1, y1, x2, y2, thickness_cm, length_cm: Math.hypot(x2 - x1, y2 - y1), kind: thickness_cm === 20 ? 'exterior' : 'partition' });
const item = (x, y, extra = {}) => ({ id: 1, what: { t: 'point', point: 1 }, x, y, drawing: 'socket', label: 'A1', name: 'kind.socket', angle: 0, mount: { turn: 0, offset_cm: 17 }, stand: 'wall', height: { cm: 30, usual: 30, set: false }, ...extra });
const level = (extra = {}) => ({ walls: [], openings: [], stairs: [], furniture: [], items: [], rooms: [], ...extra });
const width = (p) => Math.max(...p.poly.map((c) => c[0])) - Math.min(...p.poly.map((c) => c[0]));

test('an empty level, or a symbol far from any wall, still gives a house', () => {
  assert.deepEqual(house(level()), { prisms: [], things: [], pieces: [], floors: [], box: { x0: 0, y0: 0, x1: 0, y1: 0 } });
  const { things } = house(level({ walls: [wall(1, 0, 0, 400, 0)], items: [item(200, 2000)] }));
  assert.equal(things[0].x, 200);
  assert.equal(things[0].y, 2000);
});

test('a window leaves a hole of its width, with wall under and over it; a door goes down to the floor', () => {
  const opening = (kind) => ({ id: 2, wall: 1, kind, at: 100, width_cm: 120, lines: [], dashed: [] });
  const middle = (kind) => house(level({ walls: [wall(1, 0, 0, 400, 0)], openings: [opening(kind)] })).prisms
    .filter((p) => p.matter === 'wall' && p.poly.some((c) => c[0] === 100) && p.poly.some((c) => c[0] === 220));
  const window = middle('window');
  assert.deepEqual(window.map((p) => [p.y0, p.y1]), [[210, CEILING], [0, 90]]);
  assert.ok(window.every((p) => width(p) === 120));
  assert.deepEqual(middle('door').map((p) => [p.y0, p.y1]), [[210, CEILING]]);
});

test('a symbol sits where the core found its wall, and says when it is hidden', () => {
  const one = (extra) => house(level({ items: [item(200, 27, extra)] })).things[0];
  const face = { x: 200, y: 10, nx: 0, ny: 1 };
  assert.deepEqual([one({ face }).y, one({ face }).ny, one({ face }).alert], [10, 1, false]);
  assert.equal(one({ face, hidden: { by: 'wardrobe', accepted: false } }).alert, true);
  assert.equal(one({ face, hidden: { by: 'wardrobe', accepted: true } }).alert, false);
});

test('sockets side by side are one object with that many outlets', () => {
  const count = (drawing) => house(level({ items: [item(0, 0, { drawing })] })).things[0].count;
  assert.deepEqual(['socket', 'socket/2', 'socket/1x4', 'socket/2x3:w'].map(count), [1, 2, 4, 6]);
});

test('stairs climb to the ceiling, whatever their shape', () => {
  for (const shape of ['straight', 'quarter', 'winder', 'spiral']) {
    const { prisms } = house(level({ stairs: [{ id: 1, x: 500, y: 500, width_cm: 90, length_cm: 200, length2_cm: 100, angle: 90, mirror: true, shape, outline: [], lines: [] }] }));
    assert.equal(Math.max(...prisms.map((p) => p.y1)), CEILING);
    assert.ok(prisms.every((p) => p.poly.flat().every(Number.isFinite)));
  }
});

test('every kind of the plan has a model that Blender exported', () => {
  const models = JSON.parse(read('../src/lib/models3d.gen.json'));
  const kinds = [...read('../src/lib/i18n.ts').matchAll(/'(kind\.[a-z_]+)'/g)].map((m) => m[1]);
  const { things } = house(level({ items: kinds.map((name, id) => item(0, 0, { id, name })) }));
  assert.deepEqual(things.filter((x) => !models[x.model]).map((x) => x.model), []);
});

test('a wall fades only when it stands between the eye and what is looked at', () => {
  const w = wall(1, 0, 0, 400, 0);
  assert.equal(between(w, [200, 900], [200, -100]), true);
  assert.equal(between(w, [200, 900], [200, 100]), false);
  assert.equal(between(w, [200, 10], [200, -100]), false);
});

test('a symbol hangs at the height the core gives; a light hangs from the ceiling', () => {
  const at = (extra) => house(level({ items: [item(0, 0, extra)] })).things[0].height;
  assert.equal(at({ height: { cm: 110, usual: 30, set: true } }), 110);
  assert.equal(at({ stand: 'ceiling', height: null, name: 'kind.light' }), CEILING);
});

test('a room reaches its walls, and stops where an open space goes on', () => {
  const round = (b) => Object.fromEntries(Object.entries(b).map(([k, v]) => [k, Math.round(v) + 0]));
  const closed = [wall(1, 0, 0, 400, 0), wall(2, 400, 0, 400, 300), wall(3, 400, 300, 0, 300), wall(4, 0, 300, 0, 0)];
  assert.deepEqual(round(roomBox({ x: 150, y: 100 }, closed)), { x0: 0, y0: 0, x1: 400, y1: 300 });
  const open = [wall(1, 0, 0, 2000, 0), wall(3, 2000, 300, 0, 300), wall(4, 0, 300, 0, 0)];
  assert.equal(Math.round(roomBox({ x: 100, y: 100 }, open).x1), 380);
});

const area = (f) => f.rects.reduce((n, [x0, y0, x1, y1]) => n + (x1 - x0) * (y1 - y0), 0) / 10000;
const shell = [wall(1, 0, 0, 800, 0), wall(2, 800, 0, 800, 400), wall(3, 800, 400, 0, 400), wall(4, 0, 400, 0, 0)];

test('each room has the floor between its walls', () => {
  const rooms = [{ id: 7, name: 'Cuisine', x: 100, y: 200 }, { id: 8, name: 'Salon', x: 700, y: 200 }];
  const [kitchen, living] = floors(rooms, [...shell, wall(5, 300, 0, 300, 400, 10)]);
  assert.deepEqual([kitchen.room, kitchen.flooring, living.room, living.flooring], [7, 'tile', 8, 'wood']);
  assert.ok(area(kitchen) > 10 && area(kitchen) < 12.5, String(area(kitchen)));
  assert.ok(area(living) > 17 && area(living) < 21, String(area(living)));
  assert.ok(kitchen.box.x1 <= 306 && living.box.x0 >= 294);
});

test('two rooms that open on each other share the floor; without closed walls there is none', () => {
  const rooms = [{ id: 7, name: 'Cuisine', x: 200, y: 200 }, { id: 8, name: 'Salon', x: 600, y: 200 }];
  const [a, b] = floors(rooms, shell);
  assert.ok(Math.abs(area(a) - area(b)) < 1);
  assert.deepEqual([a.flooring, b.flooring], ['wood', 'wood']);
  assert.deepEqual(floors(rooms, shell.slice(0, 3)), []);
  assert.deepEqual(floors([{ id: 9, name: 'Jardin', x: 2000, y: 200 }], shell), []);
});

test('a floor follows the name of the room, in French or in Dutch', () => {
  assert.deepEqual(['Salle de bain 2', 'Badkamer', 'Garage', 'Kelder', 'Chambre', ''].map(flooring), ['tile', 'tile', 'concrete', 'concrete', 'wood', 'wood']);
});

test('furniture models have the size the plan stretches them from', () => {
  const models = JSON.parse(read('../src/lib/models3d.gen.json'));
  for (const [name, [w, d]] of Object.entries(SIZES)) {
    const at = Object.values(models[name]).flatMap((m) => m.p), axis = (i) => at.filter((_, k) => k % 3 === i), size = (i) => (Math.max(...axis(i)) - Math.min(...axis(i))) / 100;
    assert.ok(Math.abs(size(0) - w) < 4 && Math.abs(size(2) - d) < 4, `${name}: ${size(0)} x ${size(2)}`);
    assert.ok(Math.min(...axis(1)) >= 0, name);
  }
});

test('a kitchen is a row of 60 cm units, a table has chairs on both sides', () => {
  const f = (kind, width_cm, depth_cm) => house(level({ furniture: [{ id: 1, kind, x: 0, y: 0, width_cm, depth_cm, angle: 0, outline: [], lines: [] }] })).pieces;
  assert.deepEqual(f('kitchen_unit', 240, 60).map((p) => [p.model, p.x, p.sx]), [-90, -30, 30, 90].map((x) => ['kitchen_unit', x, 1]));
  assert.deepEqual(f('sink', 120, 60).map((p) => p.model), ['kitchen_unit', 'kitchen_sink']);
  const table = f('table', 160, 150);
  assert.equal(table.filter((p) => p.model === 'chair').length, 4);
  assert.deepEqual([...new Set(table.filter((p) => p.model === 'chair').map((p) => p.angle))], [0, 180]);
});
