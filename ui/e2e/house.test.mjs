import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const read = (path) => readFileSync(fileURLToPath(new URL(path, import.meta.url)), 'utf8');
const { outputText } = ts.transpileModule(read('../src/lib/house.ts'), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
const module = (js) => 'data:text/javascript;base64,' + Buffer.from(js).toString('base64');
const houseUrl = module(outputText);
const { between, CEILING, cut, flooring, floors, fromBelow, heightOn, house, links, onRamp, ramp, roomBox, SIZES, washroom } = await import(houseUrl);
const visitJs = ts.transpileModule(read('../src/lib/visit.ts'), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
const { climb, CROSS, entering, stride, visit } = await import(module(visitJs.replace("'./house'", `'${houseUrl}'`)));

const { unpack } = await import(module(ts.transpileModule(read('../src/lib/models3d.ts'), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText));

const wall = (id, x1, y1, x2, y2, thickness_cm = 20) => ({ id, x1, y1, x2, y2, thickness_cm, length_cm: Math.hypot(x2 - x1, y2 - y1), kind: thickness_cm === 20 ? 'exterior' : 'partition' });
const item = (x, y, extra = {}) => ({ id: 1, what: { t: 'point', point: 1 }, x, y, drawing: 'socket', label: 'A1', name: 'kind.socket', angle: 0, mount: { turn: 0, offset_cm: 17 }, stand: 'wall', height: { cm: 30, usual: 30, set: false }, ...extra });
const level = (extra = {}) => ({ walls: [], openings: [], stairs: [], furniture: [], items: [], rooms: [], ...extra });
const width = (p) => Math.max(...p.poly.map((c) => c[0])) - Math.min(...p.poly.map((c) => c[0]));

test('an empty level, or a symbol far from any wall, still gives a house', () => {
  assert.deepEqual(house(level()), { wells: [], shafts: [], prisms: [], things: [], pieces: [], floors: [], box: { x0: 0, y0: 0, x1: 0, y1: 0 } });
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
    assert.ok(prisms.every((p) => p.poly.flat().every(Number.isFinite) && p.y1 > p.y0 && (!p.slope || p.slope.length === p.poly.length)));
  }
});

test('a staircase has a rail on its open sides only, and room to pass under its top', () => {
  const stair = { id: 1, x: 500, y: 500, width_cm: 90, length_cm: 300, length2_cm: 0, angle: 0, mirror: false, shape: 'straight', outline: [], lines: [] };
  const left = wall(1, 445, 300, 445, 700, 20), right = wall(2, 555, 300, 555, 700, 20);
  const rails = (walls) => house(level({ stairs: [stair], walls })).prisms.filter((p) => p.matter === 'rail');
  const sides = (walls) => new Set(rails(walls).map((p) => Math.sign(p.poly[0][0] - 500)));
  assert.deepEqual([...sides([])].sort(), [-1, 1]);
  assert.deepEqual([...sides([left])], [1]);
  assert.equal(rails([left, right]).length, 0);
  assert.ok(rails([]).every((p) => p.y1 + Math.max(0, ...(p.slope ?? [])) <= CEILING + 0.01), 'stops at the ceiling');
  const solid = house(level({ stairs: [stair] })).prisms.filter((p) => p.matter === 'stair');
  assert.ok(solid.some((p) => p.y0 === 0) && Math.max(...solid.map((p) => p.y0)) > 180);
});

test('a staircase seen from the level it leads to comes up through the floor', () => {
  const stair = { id: 1, x: 500, y: 500, width_cm: 90, length_cm: 300, length2_cm: 0, angle: 0, mirror: false, shape: 'straight', outline: [], lines: [] };
  const flight = (id, extra = {}) => ({ ...stair, id, ...extra }), levels = (...stairs) => stairs.map((list, id) => ({ id, stairs: list }));
  const at = (list, level) => [...fromBelow(list, level)];
  assert.deepEqual(at(levels([flight(1)], [flight(2)]), 0), [], 'the lowest level goes up');
  assert.deepEqual(at(levels([flight(1)], [flight(2)]), 1), [2], 'the top level has nothing above');
  assert.deepEqual(at(levels([flight(1)], [flight(2), flight(3, { x: 900 })], [flight(4, { x: 900 })]), 1), [2], 'in between, only the one that continues from below');
  assert.deepEqual(at(levels([flight(1)], [flight(2)], [flight(3)]), 1), [], 'stairs above each other go on up');
  assert.deepEqual(at(JSON.parse(read('../src/lib/demo/demo.unifil')).document.floors, JSON.parse(read('../src/lib/demo/demo.unifil')).document.floors[1].id).length, 1, 'the demonstration house');

  for (const shape of ['straight', 'quarter', 'winder', 'spiral']) for (const angle of [0, 30]) {
    const built = house(level({ stairs: [flight(1, { shape, angle, length2_cm: 100 })] }), false, new Set([1])), of = (m) => built.prisms.filter((p) => p.matter === m);
    assert.ok(Math.abs(Math.max(...of('tread').map((p) => p.y1))) < 0.01, 'the last step is level with the floor');
    assert.ok([...of('tread'), ...of('stair'), ...of('wall')].every((p) => p.y1 < 0.01), 'nothing climbs above it');
    assert.ok(built.prisms.every((p) => p.poly.flat().every(Number.isFinite) && p.y1 > p.y0));
    assert.ok(of('rail').some((p) => p.y1 === 90), 'a rail around the opening');
    const whole = 1000 * 1000, left = cut([[0, 0, 1000, 1000]], built.wells).reduce((sum, [a, b, c, d]) => sum + (c - a) * (d - b), 0);
    const hole = built.wells.reduce((sum, p) => sum + Math.abs(p.reduce((t, [x, y], i) => { const [u, v] = p[(i + 1) % p.length]; return t + (x * v - u * y) / 2; }, 0)), 0);
    assert.ok(Math.abs(whole - left - hole) < hole * 0.03, shape + ' cuts its own footprint');
  }
  // The side you arrive on is open: at angle 0, the far end (towards the top of the sheet).
  const built = house(level({ stairs: [stair] }), false, new Set([1])), rails = built.prisms.filter((p) => p.matter === 'rail').map((p) => p.poly);
  assert.ok(rails.some((p) => p.every(([, y]) => y > 650)) && !rails.some((p) => p.every(([, y]) => y < 350)));
});

const flightOf = (id, extra = {}) => ({ id, x: 500, y: 500, width_cm: 90, length_cm: 300, length2_cm: 0, angle: 0, mirror: false, shape: 'straight', outline: [], lines: [], ...extra });
test('a staircase leads to the one drawn at the same place, or to the only one left', () => {
  const levels = (...stairs) => stairs.map((list, id) => ({ id, stairs: list })), far = { x: 1500 };
  const of = (list, level) => links(list, level).map((l) => [l.stair, l.dir, l.to, l.mate, l.hidden]);
  const two = levels([flightOf(1)], [flightOf(2)]);
  assert.deepEqual([of(two, 0), of(two, 1)], [[[1, 'up', 1, 2, false]], [[2, 'down', 0, 1, false]]]);
  const apart = levels([flightOf(1)], [flightOf(2, far)]);
  assert.deepEqual([of(apart, 0), of(apart, 1)], [[[1, 'up', 1, 2, false]], [[2, 'down', 0, 1, false]]], 'the only one of each level');
  assert.deepEqual(of(levels([flightOf(1), flightOf(3, { y: 1500 })], [flightOf(2, far)]), 1), [[2, 'down', 0, null, false]], 'no guess between two');
  assert.deepEqual(of(levels([], [flightOf(2)]), 1), [[2, 'down', 0, null, false]]);
  const three = levels([flightOf(1)], [flightOf(2)], [flightOf(3)]);
  assert.deepEqual(of(three, 1), [[2, 'up', 2, 3, false], [2, 'down', 0, 1, true]], 'the flight below is not drawn, but it leads there');
  assert.deepEqual([of(three, 0), of(three, 2)], [[[1, 'up', 1, 2, false]], [[3, 'down', 1, 2, false]]]);
  assert.deepEqual(of(levels([flightOf(1)]), 0), []);
});

test('walking along a staircase climbs one level without a jump, whatever its shape', () => {
  for (const shape of ['straight', 'quarter', 'winder', 'spiral']) for (const mirror of [false, true]) for (const angle of [0, 30]) {
    const r = ramp(flightOf(1, { shape, mirror, angle, length_cm: 200, length2_cm: 100, width_cm: shape === 'spiral' ? 180 : 90 }));
    let last = 0;
    for (let h = 1; h < 250; h += 1) {
      const at = heightOn(r, onRamp(r, h).at);
      assert.ok(at !== null && at >= last - 0.5 && at - last < 12, `${shape} ${angle} at ${h}: ${last} then ${at}`);
      last = at;
    }
    assert.ok(last > 240);
  }
});

test('a walker takes the stairs by their end, never by their side', () => {
  const box = [wall(1, 0, 0, 1000, 0), wall(2, 1000, 0, 1000, 1000), wall(3, 1000, 1000, 0, 1000), wall(4, 0, 1000, 0, 0)], room = { id: 9, name: 'Hall', x: 200, y: 200 };
  const level2 = [{ id: 0, stairs: [flightOf(1)] }, { id: 1, stairs: [flightOf(2)] }];
  const at = (n) => { const plan = level({ walls: box, rooms: [room], stairs: level2[n].stairs }), built = house(plan, true, fromBelow(level2, n), new Set(n ? [] : [1])), tour = visit(built, plan); return { tour, built, c: climb(links(level2, n)[0], plan.stairs[0], tour) }; };
  // Walk as the view does: on the stairs once in front of them, else around what is in the way.
  const go = ({ tour, c }, x, y, dx, dy) => {
    let on = false, h = null;
    for (let i = 0; i < 400; i++) {
      h = heightOn(c.ramp, [x, y]);
      on = (on && h !== null) || entering(c, x, y, dx, dy);
      [x, y] = on ? stride(c.blocks, [x, y], dx, dy, c.wide) : stride(tour.blocks, [x, y], dx, dy);
      if (on && h !== null && (c.link.dir === 'up' ? h >= CROSS.up : h <= CROSS.down)) return 'crossed';
    }
    return h === null ? 'outside' : 'inside';
  };
  const ground = at(0), above = at(1);
  assert.equal(go(ground, 500, 800, 0, -3), 'crossed');
  assert.equal(go(above, 500, 200, 0, 3), 'crossed');
  assert.equal(go(above, 520, 200, 0.4, 3), 'crossed', 'at an angle');
  for (const side of [ground, above]) { assert.equal(go(side, 200, 500, 3, 0), 'outside'); assert.equal(go(side, 800, 500, -3, 0), 'outside'); }
  assert.equal(go(above, 500, 850, 0, -3), 'outside', 'the foot is closed upstairs');
  for (const { tour, c } of [ground, above]) assert.deepEqual(stride(tour.blocks, c.start, 0, 0), c.start, 'stands in a free place');
  assert.ok(CROSS.down < CROSS.up, 'no way back at the same height');
  assert.ok(ground.built.shafts.length && !above.built.shafts.length);
  assert.ok(ground.built.prisms.some((p) => p.y0 === CEILING), 'the ceiling is open, under a closed shaft');
});

test('every kind of the plan has a model that Blender exported', () => {
  const models = unpack(JSON.parse(read('../src/lib/models3d.gen.json')));
  const kinds = [...read('../src/lib/i18n.ts').matchAll(/'(kind\.[a-z_]+)'/g)].map((m) => m[1]);
  const { things } = house(level({ items: kinds.map((name, id) => item(0, 0, { id, name })) }));
  assert.deepEqual(things.filter((x) => !models[x.model]).map((x) => x.model), []);
});

test('the compact models read back as whole triangles', () => {
  // Two places, the second used by two corners; two triangles, the second the first one turned over.
  const { box } = unpack({ box: { body: [' d% Q#  ', '  #', 'e%d%  e%x*   ', '   #%('] } });
  assert.deepEqual(box.body, { p: [0, 0, 0, -100, 46, 0, -100, 46, 0], n: [100, 0, 0, 0, 100, 0, 0, -100, 0], i: [0, 1, 2, 2, 1, 0] });
  for (const [name, parts] of Object.entries(unpack(JSON.parse(read('../src/lib/models3d.gen.json'))))) {
    for (const [skin, { p, n, i }] of Object.entries(parts)) {
      assert.ok(p.length > 0 && p.length === n.length && p.length % 3 === 0 && i.length % 3 === 0, `${name} ${skin}`);
      assert.ok([...p, ...n].every(Number.isInteger) && i.every((k) => k >= 0 && k < p.length / 3), `${name} ${skin}`);
      // A triangle without a surface has no normal.
      for (let k = 0; k < n.length; k += 3) { const size = Math.hypot(n[k], n[k + 1], n[k + 2]); assert.ok(size === 0 || Math.abs(size - 100) < 2, `${name} ${skin}`); }
    }
  }
});

test('junction boxes and transformers stay out of the house', () => {
  const names = ['junction_box', 'transformer', 'bell_transformer', 'socket'].map((k) => 'kind.' + k);
  assert.deepEqual(house(level({ items: names.map((name, id) => item(0, 0, { id, name })) })).things.map((x) => x.name), ['kind.socket']);
});

test('the motor of a whirlpool goes under its bath, any other keeps its own model', () => {
  const bath = { id: 1, kind: 'bathtub', x: 500, y: 500, width_cm: 170, depth_cm: 75, angle: 90, outline: [], lines: [] };
  const model = (kind, x, y) => house(level({ furniture: [bath], items: [item(x, y, { name: 'kind.' + kind, stand: 'floor', height: null })] })).things[0].model;
  for (const kind of ['whirlpool', 'motor', 'pump']) assert.equal(model(kind, 500, 570), 'device');
  assert.equal(model('motor', 570, 500), 'motor');
});

test('each appliance has a model of its own', () => {
  const kinds = ['oven', 'cooker', 'hob', 'microwave', 'hood', 'dishwasher', 'washing_machine', 'dryer', 'fridge', 'heat_pump', 'battery', 'pump', 'motor', 'charger'];
  const { things } = house(level({ items: kinds.map((kind, id) => item(0, 0, { id, name: 'kind.' + kind })) }));
  assert.equal(new Set(things.map((x) => x.model)).size, kinds.length);
  assert.ok(things.every((x) => x.model !== 'device'));
});

test('a hood drawn near a hob or a cooker hangs over it, on the same wall', () => {
  const face = { x: 200, y: 10, nx: 0, ny: 1 };
  const hood = (x, y, kind = 'hob', extra = {}) => house(level({ items: [
    item(200, 58, { id: 1, name: 'kind.' + kind, stand: 'floor', height: null, face, ...extra }),
    item(x, y, { id: 2, name: 'kind.hood', height: { cm: 175, usual: 175, set: false } }),
  ] })).things[1];
  for (const kind of ['hob', 'cooker']) assert.deepEqual([hood(210, 110, kind)].map((t) => [t.x, t.y, t.height, t.nx, t.ny])[0], [200, 10, 175, 0, 1]);
  assert.deepEqual([hood(210, 110, 'oven').x, hood(210, 110, 'oven').y], [210, 110]);
  assert.deepEqual([hood(500, 110).x, hood(500, 110).y], [500, 110]);
  // On an island, without a wall: over the middle of the hob, front to back.
  const island = hood(210, 100, 'hob', { face: null });
  assert.deepEqual([island.x, island.y, island.ny], [200, 27, 1]);
});

test('the demonstration has its hood over its hob', () => {
  const { document } = JSON.parse(read('../src/lib/demo/demo.unifil'));
  const ids = (kind) => document.circuits.flatMap((c) => c.branches.flatMap((b) => b.items)).filter((p) => p.kind === kind).map((p) => p.id);
  const at = (kind) => document.floors.flatMap((f) => f.placements.map((p) => ({ ...p, floor: f.id }))).find((p) => ids(kind).includes(p.what.point));
  const hood = at('hood'), hob = at('hob');
  assert.equal(hood.floor, hob.floor);
  assert.ok(Math.hypot(hood.x - hob.x, hood.y - hob.y) <= 90);
});

test('a washbasin against a wall has one mirror, in a bathroom or a toilet only', () => {
  const box = (thick) => [wall(1, 0, 0, 400, 0, thick), wall(2, 400, 0, 400, 300, thick), wall(3, 400, 300, 0, 300, thick), wall(4, 0, 300, 0, 0, thick)];
  const basin = (x, y, angle, extra = {}) => ({ id: 1, kind: 'washbasin', x, y, width_cm: 60, depth_cm: 45, angle, outline: [], lines: [], ...extra });
  const seen = ({ name = 'Salle de bain', thick = 20, ...extra }) => house(level({ walls: box(thick), rooms: [{ id: 5, name, x: 200, y: 150 }], ...extra })).prisms.filter((p) => p.matter === 'mirror');
  const middle = (p) => [0, 1].map((i) => Math.round(p.poly.reduce((n, c) => n + c[i], 0) / 4));
  for (const thick of [10, 20]) {
    const d = thick / 2 + 22.5, face = thick / 2 + 1;
    for (const [x, y, angle, on, at] of [[200, d, 0, 1, [200, face]], [400 - d, 150, 90, 2, [400 - face, 150]], [200, 300 - d, 180, 3, [200, 300 - face]], [d, 150, 270, 4, [face, 150]]]) {
      const found = seen({ thick, furniture: [basin(x, y, angle)] });
      assert.deepEqual(found.map((p) => [p.wall, ...middle(p)]), [[on, ...at]], `${thick} ${angle}`);
      assert.ok(found[0].y0 > 100 && found[0].y1 < 171);
    }
  }
  const furniture = [basin(200, 32.5, 0)], count = (extra) => seen({ furniture, ...extra }).length;
  assert.deepEqual(['WC', 'Toilettes', 'Badkamer', 'Cuisine', 'Buanderie', ''].map((name) => count({ name })), [1, 1, 1, 0, 0, 0]);
  assert.equal(count({ furniture: [basin(200, 32.5, 0, { kind: 'sink' })] }), 0);
  // Away from the wall, or with its back to the room.
  assert.equal(count({ furniture: [basin(200, 60, 0)] }), 0);
  assert.equal(count({ furniture: [basin(200, 32.5, 180)] }), 0);
  // A window or a door behind it, even in part; further along, it changes nothing.
  const opening = (kind, at) => [{ id: 9, wall: 1, kind, at, width_cm: 80, lines: [], dashed: [] }];
  assert.deepEqual([opening('window', 160), opening('door', 225), opening('window', 280)].map((openings) => count({ openings })), [0, 0, 1]);
  // What hangs there comes first.
  const hung = (name, cm, x = 200) => [item(x, 27, { name, face: { x, y: 10, nx: 0, ny: 1 }, height: { cm, usual: cm, set: false } })];
  assert.deepEqual([hung('kind.wall_light', 180), hung('kind.wall_light', 140), hung('kind.socket', 120), hung('kind.socket', 30), hung('kind.socket', 120, 260)].map((items) => count({ items })), [1, 0, 0, 1, 1]);
  // A wall drawn in two pieces is still one wall.
  assert.equal(count({ walls: [wall(1, 0, 0, 200, 0), wall(6, 200, 0, 400, 0), ...box(20).slice(1)] }), 1);
});

test('a room is a bathroom or a toilet by its name', () => {
  for (const name of ['Salle de bains 2', "Salle d'eau", 'SDB', 'Douche', 'W.C.', 'Toilet', 'Badezimmer', 'Gäste-WC']) assert.ok(washroom(name), name);
  for (const name of ['Cuisine', 'Chambre 1', 'Buanderie', 'Hall', 'Salle de jeu', '']) assert.ok(!washroom(name), name);
});

test('the demonstration has a mirror over each washbasin', () => {
  const { document } = JSON.parse(read('../src/lib/demo/demo.unifil'));
  const views = (f) => ({ ...level(), walls: f.walls.map((w) => ({ ...w, kind: w.kind ?? 'partition', thickness_cm: w.thickness_cm ?? (w.kind === 'exterior' ? 20 : 10) })), openings: f.openings.map((o) => ({ ...o, lines: [], dashed: [] })), rooms: f.rooms, furniture: f.furniture });
  assert.deepEqual(document.floors.map((f) => house(views(f)).prisms.filter((p) => p.matter === 'mirror').length), [1, 2]);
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
  const models = unpack(JSON.parse(read('../src/lib/models3d.gen.json')));
  for (const [name, [w, d]] of Object.entries(SIZES)) {
    const at = Object.values(models[name]).flatMap((m) => m.p), axis = (i) => at.filter((_, k) => k % 3 === i), size = (i) => (Math.max(...axis(i)) - Math.min(...axis(i))) / 100;
    assert.ok(Math.abs(size(0) - w) < 4 && Math.abs(size(2) - d) < 4, `${name}: ${size(0)} x ${size(2)}`);
    assert.ok(Math.min(...axis(1)) >= 0, name);
  }
});

test('a television hangs at its height, its back on the wall, and grows with its width', () => {
  const tv = (width_cm, cm) => house(level({ furniture: [{ id: 1, kind: 'tv', x: 0, y: 0, width_cm, depth_cm: 10, angle: 0, height: { cm, usual: 110, set: false }, outline: [], lines: [] }] }));
  const span = (h) => [h.prisms[0].y0, h.prisms[0].y1].map(Math.round);
  assert.deepEqual(span(tv(125, 110)), [75, 145]);
  assert.deepEqual([tv(125, 110).pieces[0].sy, tv(250, 110).pieces[0].sy], [1, 2]);
  assert.equal(Math.round(tv(125, 110).pieces[0].up), 75);
  // Set very low or very high, it stays between the floor and the ceiling.
  assert.equal(span(tv(125, 0))[0], 0);
  assert.equal(span(tv(125, 250))[1], CEILING);
});

test('a kitchen is a row of 60 cm units, a table has chairs on both sides', () => {
  const f = (kind, width_cm, depth_cm) => house(level({ furniture: [{ id: 1, kind, x: 0, y: 0, width_cm, depth_cm, angle: 0, outline: [], lines: [] }] })).pieces;
  assert.deepEqual(f('kitchen_unit', 240, 60).map((p) => [p.model, p.x, p.sx]), [-90, -30, 30, 90].map((x) => ['kitchen_unit', x, 1]));
  assert.deepEqual(f('sink', 120, 60).map((p) => p.model), ['kitchen_unit', 'kitchen_sink']);
  const table = f('table', 160, 150);
  assert.equal(table.filter((p) => p.model === 'chair').length, 4);
  assert.deepEqual([...new Set(table.filter((p) => p.model === 'chair').map((p) => p.angle))], [0, 180]);
});

const box = (x0, y0, x1, y1, from = 1) => [wall(from, x0, y0, x1, y0), wall(from + 1, x1, y0, x1, y1), wall(from + 2, x1, y1, x0, y1), wall(from + 3, x0, y1, x0, y0)];
const tour = (extra) => { const plan = level(extra); return visit(house(plan), plan); };
const door = (id, on, at) => ({ id, wall: on, kind: 'door', at, width_cm: 80, lines: [], dashed: [] });

test('a visitor stands on the floor of the room, clear of walls and furniture', () => {
  const ell = [[0, 0], [600, 0], [600, 250], [250, 250], [250, 600], [0, 600]].map(([x, y], i, all) => { const [nx, ny] = all[(i + 1) % 6]; return wall(i + 1, x, y, nx, ny); });
  const bed = { id: 50, kind: 'bed_double', x: 120, y: 120, width_cm: 160, depth_cm: 200, angle: 0 };
  const { spots } = tour({ walls: ell, rooms: [{ id: 9, name: 'Salon', x: 120, y: 400 }], furniture: [bed] });
  assert.ok(spots.length >= 1);
  for (const s of spots) {
    assert.ok(s.x > 40 && s.y > 40 && s.x < 560 && s.y < 560 && (s.x < 210 || s.y < 210), JSON.stringify(s));
    assert.ok(s.x > 230 || s.y > 250, 'not on the bed ' + JSON.stringify(s));
  }
});

test('a very small room, open walls or a name on a wall still give a place', () => {
  const closet = tour({ walls: box(0, 0, 100, 110), rooms: [{ id: 9, name: 'WC', x: 50, y: 50 }] }).spots;
  assert.ok(closet.every((s) => s.x > 15 && s.x < 85 && s.y > 15 && s.y < 95));
  for (const rooms of [[{ id: 9, name: 'A', x: 200, y: 150 }], [{ id: 9, name: 'A', x: 200, y: 0 }]]) {
    const { spots } = tour({ walls: [wall(1, 0, 0, 400, 0), wall(2, 400, 0, 400, 300)], rooms });
    assert.ok(spots.length && spots.every((s) => Number.isFinite(s.x + s.y + s.look)));
  }
  assert.deepEqual(tour({ walls: box(0, 0, 400, 300) }).spots, []);
});

test('rooms are joined by their doors, through a hallway without a name if need be', () => {
  const walls = [...box(0, 0, 900, 300), wall(10, 300, 0, 300, 300, 10), wall(11, 600, 0, 600, 300, 10)];
  const { spots, ways } = tour({ walls, rooms: [{ id: 1, name: 'A', x: 150, y: 150 }, { id: 2, name: 'B', x: 750, y: 150 }], openings: [door(20, 10, 110), door(21, 11, 110)] });
  const a = spots.findIndex((s) => s.room === 1), hall = spots.findIndex((s) => s.room < 0);
  assert.deepEqual(ways[a].map((w) => [spots[w.to].room, w.door]), [[-1, [300, 150]]]);
  assert.deepEqual(ways[hall].map((w) => spots[w.to].room).sort(), [1, 2]);
});

test('two names in one open space lead straight to each other', () => {
  const { spots, ways } = tour({ walls: box(0, 0, 600, 300), rooms: [{ id: 1, name: 'A', x: 150, y: 150 }, { id: 2, name: 'B', x: 450, y: 150 }] });
  assert.ok(ways[0].some((w) => spots[w.to].room === 2 && !w.door));
});

test('a walker slides along walls, passes inner doors and never leaves the house', () => {
  const walls = [...box(0, 0, 900, 300), wall(10, 300, 0, 300, 300, 10)];
  const { blocks } = tour({ walls, rooms: [{ id: 1, name: 'A', x: 150, y: 150 }, { id: 2, name: 'B', x: 600, y: 150 }], openings: [door(20, 10, 110), door(21, 4, 110)] });
  const walk = (at, dx, dy, n) => { for (let i = 0; i < n; i++) at = stride(blocks, at, dx, dy); return at; };
  const [x, y] = walk([150, 60], 0, -3, 60);
  assert.ok(Math.abs(y - 30) < 1 && Math.abs(x - 150) < 1, 'stops an arm away from the wall');
  assert.ok(walk([60, 60], 3, -3, 40)[0] > 150, 'slides along it');
  assert.ok(walk([150, 150], 3, 0, 100)[0] > 400, 'goes through the inner door');
  assert.ok(walk([150, 150], -3, 0, 100)[0] > 20, 'the front door stays shut');
  const slow = walk([150, 150], 30, 0, 6), fast = walk([150, 150], 3, 0, 60);
  assert.ok(Math.hypot(slow[0] - fast[0], slow[1] - fast[1]) < 2, 'the same path on a slow computer');
  assert.ok(Math.hypot(walk([12, 150], 3, 0, 40)[0] - 12) > 50, 'gets out of a tight place');
});

const compile = (path) => ts.transpileModule(read(path), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
const { adapt, bounce, candela, flux, ground, isLamp, lamp, owners, pick, roomAt, tint, toward, usualTint } = await import(module(compile('../src/lib/lighting.ts').replace("'./house'", `'${houseUrl}'`)));
const { daylight, panes } = await import(module(compile('../src/lib/daylight.ts').replace("'./lighting'", `'${module(compile('../src/lib/lighting.ts').replace("'./house'", `'${houseUrl}'`))}'`)));
const { once, rows } = await import(module(compile('../src/lib/switches.ts')));
/** A door with its leaf as the core draws it, 80 cm wide, on a vertical wall at `x`. */
const drawn = (id, on, x, at, kind = 'door') => {
  const box = (y0, y1, x0 = x - 2, x1 = x + 2) => [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]];
  const turned = [[0, -2], [72, -2], [72, 2], [0, 2], [0, -2]].map(([l, s]) => [x + l * 0.5 - s * 0.87, at + 4 + l * 0.87 + s * 0.5]);
  return { id, wall: on, kind, at, width_cm: 80, lines: [[[x - 10, at], [x + 10, at]], [[x - 10, at + 80], [x + 10, at + 80]], box(at, at + 4), box(at + 76, at + 80), kind === 'sliding_door' ? box(at + 4, at + 48) : turned], dashed: [] };
};
const panels = (h) => h.prisms.filter((p) => (p.matter === 'leaf' || p.matter === 'front') && p.y1 > 200);

test('a door on an outside wall has its own leaf and a sill, whatever its kind; a partition and a garage do not', () => {
  for (const kind of ['door', 'double_door', 'sliding_door']) for (const visiting of [false, true]) {
    const on = (thickness) => house(level({ walls: [wall(1, 0, 0, 0, 300, thickness)], openings: [drawn(9, 1, 0, 100, kind)] }), visiting);
    const outer = on(20), inner = on(10), sill = (h) => h.prisms.some((p) => p.matter === 'metal' && p.y0 === 0);
    assert.deepEqual([panels(outer)[0].matter, sill(outer)], ['front', true], kind);
    assert.deepEqual([panels(inner)[0].matter, sill(inner)], ['leaf', false], kind);
  }
  const garage = house(level({ walls: [wall(1, 0, 0, 0, 300)], openings: [{ ...drawn(9, 1, 0, 30, 'garage'), lines: [] }] }));
  assert.ok(garage.prisms.some((p) => p.matter === 'leaf') && !garage.prisms.some((p) => p.matter === 'front' || p.matter === 'metal'));
});

test('during the visit a door is drawn shut exactly where the visitor cannot pass', () => {
  const across = (p) => Math.max(...p.poly.map((c) => c[0])) - Math.min(...p.poly.map((c) => c[0]));
  for (const thickness of [10, 20]) for (const kind of ['door', 'sliding_door']) {
    // The middle wall is the one of a house and its garage; the first one leads outside.
    const walls = [wall(1, 0, 0, 900, 0), wall(2, 900, 0, 900, 300), wall(3, 900, 300, 0, 300), wall(4, 0, 0, 0, 300, thickness), wall(10, 300, 0, 300, 300, thickness)];
    const plan = level({ walls, rooms: [{ id: 1, name: 'A', x: 150, y: 150 }, { id: 2, name: 'Garage', x: 600, y: 150 }], openings: [drawn(20, 10, 300, 110, kind), drawn(21, 4, 0, 110, kind)] });
    const built = house(plan, true), { blocks } = visit(built, plan), leaf = (id) => panels(built).find((p) => p.wall === id);
    const walk = (dx) => { let at = [150, 150]; for (let i = 0; i < 100; i++) at = stride(blocks, at, dx, 0); return at[0]; };
    assert.ok(walk(3) > 400, 'passes between two rooms');
    assert.ok(walk(-3) > 20, 'stays inside');
    assert.ok(across(leaf(4)) < 10, 'the door to the outside is shut');
    assert.equal(panels(built).length, 2, 'a jamb is not a leaf');
    const ends = leaf(4).poly.map((c) => c[1]);
    assert.ok(Math.min(...ends) <= 114 && Math.max(...ends) >= 186, 'the shut leaf reaches both jambs');
    assert.equal(built.prisms.filter((p) => p.matter === 'frame' && p.wall === 4 && p.y0 === 0 && p.y1 === 210).length, 2, 'its jambs leave no gap beside the leaf');
    if (kind === 'door') assert.ok(across(leaf(10)) > 60, 'the door between two rooms is open');
    else assert.ok(Math.max(...leaf(4).poly.map((c) => c[1])) - Math.min(...leaf(4).poly.map((c) => c[1])) >= 80, 'a sliding door closes its whole width');
  }
});

/** Two rooms of 4 m by 3 m, side by side, with or without a door between them. */
const twoRooms = (openings = []) => {
  const plan = level({ walls: [wall(1, 0, 0, 800, 0), wall(2, 800, 0, 800, 300), wall(3, 800, 300, 0, 300), wall(4, 0, 300, 0, 0), wall(5, 400, 0, 400, 300, 10)], openings, rooms: [{ id: 1, name: 'A', x: 200, y: 150 }, { id: 2, name: 'B', x: 600, y: 150 }] });
  const { floors: areas, prisms } = house(plan);
  return ground(areas, prisms);
};
const bulb = (id, x, extra = {}) => ({ id, x, y: 150, height: 220, aim: { x: 0, y: 0, down: 1 }, lumens: 1000, kelvin: 2700, beam: 0, ...extra });
const lux = (g, map, x, y) => map[(Math.floor((y - g.y0) / g.cell) * g.cols + Math.floor((x - g.x0) / g.cell)) * 3 + 1];

test('daylight only comes in through outside windows, fades away from them and passes open doors', () => {
  const rooms = (openings) => {
    const plan = level({ walls: [wall(1, 0, 0, 800, 0), wall(2, 800, 0, 800, 300), wall(3, 800, 300, 0, 300), wall(4, 0, 300, 0, 0), wall(5, 400, 0, 400, 300, 10)], openings, rooms: [{ id: 1, name: 'A', x: 200, y: 150 }, { id: 2, name: 'B', x: 600, y: 150 }] });
    const { floors: areas, prisms } = house(plan), g = ground(areas, prisms), map = daylight(g, prisms);
    return { g, map, panes: panes(g, prisms), at: (x, y) => { const i = (Math.floor((y - g.y0) / g.cell) * g.cols + Math.floor((x - g.x0) / g.cell)) * 3; return [...map.slice(i, i + 3)]; } };
  };
  const window = { id: 7, wall: 4, kind: 'window', at: 90, width_cm: 120, lines: [] }, door = { id: 9, wall: 5, kind: 'door', at: 100, width_cm: 90, lines: [] };
  assert.ok(rooms([]).map.every((v) => v === 0), 'no window, no daylight');
  const shut = rooms([window]);
  assert.equal(shut.panes.length, 1);
  assert.ok(shut.panes[0].inward[0] > 0.99, 'looks into the room');
  assert.ok(shut.at(60, 150)[0] > shut.at(340, 150)[0] && shut.at(340, 150)[0] > 0);
  assert.ok(shut.at(200, 150)[1] < 0, 'comes from the window');
  assert.equal(shut.at(600, 150)[0], 0);
  assert.equal(shut.at(420, 150)[0], 0, 'nothing leaks at the foot of the wall');
  const open = rooms([window, door]);
  assert.ok(open.at(440, 150)[0] > 0 && open.at(440, 150)[0] < open.at(340, 150)[0]);
  // A glazed partition gives no daylight of its own.
  assert.equal(rooms([{ ...window, wall: 5 }]).panes.length, 0);
});

test('a lamp lights its own room, and the next one only through an open door', () => {
  const lit = [{ lamp: bulb(1, 200), level: 100, direct: true }];
  const shut = twoRooms(), closed = bounce(shut, lit);
  assert.ok(lux(shut, closed, 200, 150) > 5);
  assert.equal(lux(shut, closed, 600, 150), 0);
  assert.equal(lux(shut, closed, 420, 150), 0, 'nothing leaks at the foot of the wall');
  const open = twoRooms([{ id: 9, wall: 5, kind: 'door', at: 100, width_cm: 90, lines: [] }]), through = bounce(open, lit);
  assert.ok(lux(open, through, 420, 150) > 0);
  assert.ok(lux(open, through, 420, 150) < lux(open, through, 200, 150));
  assert.ok(bounce(shut, []).every((v) => v === 0));
});

test('a lamp away from the visitor keeps its light, spread on the floor, and a dimmer lowers it', () => {
  const g = twoRooms(), at = (level, direct) => lux(g, bounce(g, [{ lamp: bulb(1, 200), level, direct }]), 200, 150);
  assert.ok(at(100, false) > at(100, true));
  assert.ok(at(50, true) < at(100, true) / 2 && at(50, true) > 0);
  assert.equal(flux(100), 1);
  // The eye gets used to a bright room, but one more lamp always shows.
  const many = (n) => { const lit = Array.from({ length: n }, () => ({ lamp: bulb(1, 200), level: 100, direct: true })); return [adapt(g, lit), lux(g, bounce(g, lit), 200, 150)]; };
  assert.ok(many(2)[1] > many(1)[1] && many(2)[1] < 2 * many(1)[1]);
  assert.deepEqual([many(2)[0][1], many(2)[0][0] < many(1)[0][0]], [1, true]);
});

test('the lamps drawn as real sources are those of the room, then the nearest', () => {
  const g = twoRooms();
  assert.deepEqual([roomAt(g, 200, 150), roomAt(g, 600, 150), roomAt(g, 5000, 0)], [0, 1, -1]);
  // The second lamp is nearer, but behind the wall.
  const lit = [bulb(1, 420), bulb(2, 60), bulb(3, 700), bulb(4, 100, { beam: 60 })];
  assert.deepEqual(pick(lit, g, { x: 380, y: 150 }, { round: 2, beam: 1 }).map((l) => l.id), [4, 2, 1]);
});

test('a narrow beam is stronger in its axis, and a warm lamp redder than a cold one at the same brightness', () => {
  assert.ok(candela({ lumens: 450, beam: 36 }) > candela({ lumens: 450, beam: 60 }));
  assert.ok(Math.abs(candela({ lumens: 4 * Math.PI, beam: 0 }) - 1) < 1e-9);
  const warm = tint(2700), cold = tint(6500), light = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
  assert.ok(warm[0] > cold[0] && warm[2] < cold[2]);
  assert.ok(Math.abs(light(warm) - 1) < 1e-9 && Math.abs(light(cold) - 1) < 1e-9);
});

test('light leaves from the bulb that is drawn, and only where the lamp is open', () => {
  const drawn = unpack(JSON.parse(read('../src/lib/models3d.gen.json')));
  for (const [kind, model] of [['light', 'light'], ['wall_light', 'wall_light'], ['spot', 'spot'], ['fluorescent', 'tube'], ['led_strip', 'tube']]) {
    const top = kind !== 'wall_light', height = top ? CEILING : 180, l = lamp({ id: 1, name: 'kind.' + kind, x: 0, y: 0, height, nx: 0, ny: 1 }), p = drawn[model].glow.p;
    // The model in centimetres: across, up, out of the wall.
    const span = (axis) => { const v = p.filter((_, i) => i % 3 === axis).map((x) => x / 100); return [Math.min(...v), Math.max(...v)]; };
    for (const [axis, at] of [[0, l.x], [1, l.height - height], [2, l.y]]) { const [low, high] = span(axis); assert.ok(at > low - 0.7 && at < high + 0.7, `${kind} ${axis}: ${at} in ${low}..${high}`); }
    if (l.line) assert.ok(Math.abs(Math.hypot(l.line.x, l.line.y) - span(0)[1]) < 1);
  }
  const of = (kind, height) => lamp({ id: 1, name: 'kind.' + kind, x: 0, y: 0, height, nx: 0, ny: 1 }), dome = of('light', CEILING), side = of('wall_light', 180);
  assert.deepEqual([toward(dome, 0, 0, 1), toward(dome, 1, 0, 0), toward(dome, 0, 0, -1)], [1, 0, 0]);
  assert.deepEqual([toward(side, 0, 0, 1), toward(side, 0, 1, 0), toward(side, 0, 0, -1)], [1, 0, 1]);
  // Whatever the shape, all the light of the lamp leaves it.
  for (const l of [dome, side, of('spot', CEILING), of('fluorescent', CEILING)]) {
    let sum = 0;
    for (let i = 0; i < 4000; i++) { const c = -1 + (i + 0.5) / 2000, s = Math.sqrt(1 - c * c); sum += toward(l, s, 0, c) * candela(l) * (2 * Math.PI) / 2000; }
    assert.ok(Math.abs(sum / l.lumens - 1) < 0.01, l.lumens + ' ' + sum);
  }
});

test('the light the walls send back is stronger around the lamp, for the same total', () => {
  const g = twoRooms(), map = bounce(g, [{ lamp: bulb(1, 80), level: 100, direct: true }]);
  assert.ok(lux(g, map, 80, 150) > 1.3 * lux(g, map, 360, 150) && lux(g, map, 360, 150) > 0);
});

test('every place under a wall belongs to a room beside it, so that a lamp without a shadow stops there', () => {
  const g = twoRooms(), of = owners(g), at = (x) => of[Math.floor((150 - g.y0) / g.cell) * g.cols + Math.floor((x - g.x0) / g.cell)];
  assert.deepEqual([at(200), at(388), at(412), at(600)], [1, 1, 2, 2]);
  assert.ok([1, 2].includes(at(400)));
});

test('Three.js still has the line that the lamps replace', () => {
  assert.ok(read('../node_modules/three/src/renderers/shaders/ShaderChunk/lights_fragment_begin.glsl.js').includes('getPointLightInfo( pointLight, geometryPosition, directLight )'));
});

test('every light of the catalogue shines, except the block that waits for a power cut', () => {
  const catalog = read('../../crates/core-model/src/catalog.rs');
  const kinds = [...catalog.matchAll(/light: true,\s*\.\.k\("(\w+)"/g)].map((m) => m[1]);
  assert.ok(kinds.length >= 10);
  assert.deepEqual(kinds.filter((k) => !isLamp('kind.' + k)), ['emergency_block']);
  const ceiling = lamp({ id: 1, name: 'kind.light', x: 10, y: 20, height: CEILING, nx: 0, ny: 1 }), side = lamp({ id: 2, name: 'kind.wall_light', x: 10, y: 20, height: 180, nx: 0, ny: 1 });
  assert.deepEqual([ceiling.x, ceiling.y, ceiling.aim.down], [10, 20, 1]);
  assert.ok(ceiling.height < CEILING && side.y > 20 && side.aim.y > 0);
});

test('a lamp follows the colour and the strength chosen in the project, else those of its kind', () => {
  const at = { id: 1, name: 'kind.spot', x: 0, y: 0, height: CEILING, nx: 0, ny: 1 }, usual = lamp(at);
  assert.deepEqual(lamp(at, { tint: null, strength: null }), usual);
  assert.deepEqual(['warm', 'neutral', 'cold'].map((v) => lamp(at, { tint: v }).kelvin), [2700, 4000, 6500]);
  assert.ok(lamp(at, { strength: 'weak' }).lumens < usual.lumens && usual.lumens < lamp(at, { strength: 'strong' }).lumens);
  assert.equal(lamp(at, { strength: 'strong' }).kelvin, usual.kelvin);
  assert.deepEqual(['light', 'fluorescent'].map(usualTint), ['warm', 'neutral']);
});

test('each symbol works its own contact, and a lamp shows what controls it', () => {
  const point = (id, kind) => ({ id, kind });
  const doc = {
    circuits: [{ branches: [{ id: 50, device: null, items: [point(1, 'control_two_way'), point(2, 'light')] }, { id: 51, device: null, items: [point(3, 'control_double'), point(4, 'light')] }, { id: 52, device: 'timer', items: [point(5, 'light')] }, { id: 53, device: null, items: [point(6, 'control_dimmer'), point(7, 'light')] }, { id: 54, device: null, items: [point(8, 'light'), point(9, 'socket')] }] }],
    // The second two-way switch of the chain is upstairs.
    floors: [{ placements: [{ id: 101, what: { t: 'point', point: 1 } }, { id: 103, what: { t: 'intermediate', point: 1 } }] }, { placements: [{ id: 102, what: { t: 'point', point: 1 } }] }],
  };
  const trial = { controls: [{ point: 1, flipped: [true, false, false] }, { point: 3, flipped: [true, false] }, { point: 6, flipped: [false] }], devices: [{ branch: 52, on: true }], dimmers: [{ point: 6, percent: 40 }] };
  const of = (id, what, isLight = false) => rows({ id, what }, doc, trial, isLight);
  const ends = [of(101, { t: 'point', point: 1 }), of(103, { t: 'intermediate', point: 1 }), of(102, { t: 'point', point: 1 })];
  assert.deepEqual(ends.map(([r]) => r.part.way), [0, 1, 2]);
  assert.ok(ends.every(([r]) => r.on));
  assert.equal(once(ends.flat()).length, 1);
  assert.deepEqual(of(1, { t: 'point', point: 3 }).map((r) => [r.part.way, r.on, r.output]), [[0, true, 1], [1, false, 2]]);
  assert.deepEqual(of(1, { t: 'button', branch: 52 }), of(1, { t: 'point', point: 5 }, true));
  assert.equal(of(1, { t: 'button', branch: 52 })[0].push, true);
  assert.deepEqual(of(1, { t: 'point', point: 7 }, true)[0].dimmer, { point: 6, percent: 40 });
  assert.deepEqual([of(1, { t: 'point', point: 8 }, true), of(1, { t: 'point', point: 9 }), of(1, { t: 'board', board: 1 })], [[], [], []]);
});

const { photo, photoSteps } = await import(module(compile('../src/lib/photo.ts').replace("'./house'", `'${houseUrl}'`)));
test('a photo of a room is taken from inside it, clear of the walls, towards what there is to see', () => {
  const plan = level({ walls: [wall(1, 0, 0, 600, 0), wall(2, 600, 0, 600, 400), wall(3, 600, 400, 0, 400), wall(4, 0, 400, 0, 0)], openings: [{ id: 7, wall: 2, kind: 'window', at: 130, width_cm: 140, lines: [] }], rooms: [{ id: 1, name: 'A', x: 300, y: 200 }] });
  const built = house(plan), at = photo(built, built.floors[0], 1.6, () => false);
  assert.ok(at && at.x > 20 && at.x < 580 && at.y > 20 && at.y < 380, JSON.stringify(at));
  assert.ok(Math.cos(at.look) > 0.5, 'looks at the window');
  assert.ok(at.eye > 100 && at.eye < 200 && at.fov >= 50 && at.fov <= 80 && at.seen > 0);
  assert.deepEqual(photo(built, built.floors[0], 1.6, () => false), at, 'the same photo every time');
  // Cut in many short steps, so that the screen stays free meanwhile.
  const work = photoSteps(built, built.floors[0], 1.6, () => false);
  let steps = 0, last = work.next();
  while (!last.done) { steps++; last = work.next(); }
  assert.ok(steps > 10);
  assert.deepEqual(last.value, at);
});

const { onGround, outdoors } = await import(module(compile('../src/lib/outdoors.ts').replace("'./house'", `'${houseUrl}'`)));
const opening = (id, wall, kind, at, width_cm) => ({ id, wall, kind, at, width_cm, lines: [], dashed: [] });
/** A hall on the left, a garage on the right; the street is at the bottom of the sheet. */
const plot = (extra = {}) => level({
  walls: [wall(1, 0, 0, 900, 0), wall(2, 900, 0, 900, 600), wall(3, 900, 600, 0, 600), wall(4, 0, 600, 0, 0), wall(5, 500, 0, 500, 600, 10)],
  openings: [opening(10, 3, 'garage', 80, 240), opening(11, 3, 'door', 600, 90), opening(12, 5, 'door', 250, 80), opening(13, 1, 'window', 100, 160)],
  rooms: [{ id: 1, name: 'Hall', x: 250, y: 300 }, { id: 2, name: 'Garage', x: 700, y: 300 }], ...extra,
});
const yard = (plan, visiting = false) => outdoors(plan, house(plan, visiting));
const covers = (poly, [x, y]) => { const s = poly.map(([ax, ay], i) => { const [bx, by] = poly[(i + 1) % poly.length]; return Math.sign((bx - ax) * (y - ay) - (by - ay) * (x - ax)); }); return !(s.includes(1) && s.includes(-1)); };

test('the surroundings are the same every time, from above and during the visit', () => {
  const plan = plot(), first = yard(plan);
  assert.ok(first.plants.some((p) => p.kind === 'tree') && first.plants.some((p) => p.kind === 'bush') && first.hedges.length);
  assert.deepEqual(yard(plan), first);
  assert.deepEqual(yard(plan, true), first);
});

test('a way leaves from each door that gives outside, never from a door between two rooms', () => {
  const { paving, hedges } = yard(plot());
  assert.ok(paving.every((p) => p.poly.every((c) => c[1] >= 600)), 'only on the side of the doors');
  assert.ok(paving.some((p) => covers(p.poly, [700, 700]) && p.fade), 'the drive of the garage');
  assert.ok(paving.some((p) => covers(p.poly, [255, 680]) && !p.fade), 'the slab of the front door');
  assert.ok(paving.some((p) => covers(p.poly, [255, 1000]) && p.fade), 'its path');
  assert.ok(hedges.every((h) => h.y < 1000), 'no hedge across the way in');
});

test('no plant stands on an appliance, on a way or before an opening', () => {
  const outer = [[300, -42], [-42, 300], [942, 300], [-265, -265], [450, -420]].map(([x, y], i) => item(x, y, { id: 20 + i, name: 'kind.heat_pump', stand: 'floor' }));
  const plan = plot({ items: outer }), { plants, hedges, paving } = yard(plan);
  assert.ok(plants.length);
  for (const p of plants) {
    assert.ok(outer.every((o) => Math.hypot(o.x - p.x, o.y - p.y) > 60), JSON.stringify(p));
    assert.ok(!paving.some((s) => covers(s.poly, [p.x, p.y])));
    assert.ok(!(p.y < 0 && p.y > -150 && p.x > 100 && p.x < 260), 'the window stays clear');
    assert.ok(p.x < 0 || p.x > 900 || p.y < 0 || p.y > 600, 'outside');
  }
  assert.ok(!hedges.some((h) => outer.some((o) => (h.flat ? Math.abs(o.y - h.y) < 30 && Math.abs(o.x - h.x) < h.length / 2 : Math.abs(o.x - h.x) < 30 && Math.abs(o.y - h.y) < h.length / 2))));
});

test('a terrace is furnished beside the way out, on its slabs and clear of what stands there', () => {
  const bay = { openings: [...plot().openings.slice(0, 3), opening(13, 1, 'bay_window', 250, 200)] };
  const o = yard(plot(bay)), count = (d, model) => d.filter((x) => x.model === model).length;
  assert.deepEqual([count(o.decor, 'garden_table'), count(o.decor, 'garden_chair'), count(o.decor, 'planter'), count(o.decor, 'mailbox')], [1, 4, 2, 1]);
  const seats = o.decor.filter((d) => d.model !== 'mailbox');
  for (const d of seats) {
    assert.ok(o.paving.some((s) => covers(s.poly, [d.x, d.y])), 'on the slabs');
    assert.ok(Math.abs(d.x - 350) > 120, 'the way out stays free');
    assert.ok(o.plants.every((p) => Math.hypot(p.x - d.x, p.y - d.y) > 60));
  }
  const pump = item(500, -165, { id: 30, name: 'kind.heat_pump', stand: 'floor' }), moved = yard(plot({ ...bay, items: [pump] }));
  assert.ok(moved.decor.every((d) => Math.hypot(d.x - pump.x, d.y - pump.y) > 60));
});

test('a flower bed lies under a window, never under a door or on an appliance', () => {
  const { beds, paving } = yard(plot()), mid = (b) => [0, 1].map((i) => b.reduce((t, c) => t + c[i], 0) / b.length);
  assert.ok(beds.length === 1 && mid(beds[0])[1] < 0 && Math.abs(mid(beds[0])[0] - 180) < 60, JSON.stringify(beds));
  assert.ok(!paving.some((s) => covers(s.poly, mid(beds[0]))));
  const pump = item(100, -42, { id: 30, name: 'kind.heat_pump', stand: 'floor' });
  assert.ok(!yard(plot({ items: [pump] })).beds.some((b) => covers(b, [pump.x, pump.y])));
});

test('the garden holds furniture only, all of it modelled', () => {
  const { document } = JSON.parse(read('../src/lib/demo/demo.unifil')), models = JSON.parse(read('../src/lib/models3d.gen.json'));
  const f = document.floors[0], o = yard({ ...level(), walls: f.walls.map((w) => ({ ...w, kind: w.kind ?? 'partition', thickness_cm: w.thickness_cm ?? 20 })), openings: f.openings.map((x) => ({ ...x, lines: [], dashed: [] })), rooms: f.rooms });
  assert.ok(o.decor.length && o.beds.length);
  for (const d of o.decor) assert.ok(['garden_table', 'garden_chair', 'planter', 'mailbox'].includes(d.model) && models[d.model], d.model);
});

test('without closed walls nothing is drawn around, and a terrace may lie outside', () => {
  assert.equal(yard(level()), null);
  assert.equal(yard(plot({ walls: plot().walls.slice(0, 3) })), null);
  assert.equal(yard(plot({ rooms: [{ id: 1, name: 'Bureau', x: 250, y: -300 }] })), null);
  assert.ok(yard(plot({ rooms: [{ id: 1, name: 'Terrasse', x: 250, y: -300 }] })));
});

test('only the ground floor has a garden', () => {
  for (const name of ['', 'Rez-de-chaussée', 'RDC', 'Rez 1', 'Gelijkvloers', 'Erdgeschoss', 'Garage']) assert.equal(onGround(name, 3), true, name);
  for (const name of ['Étage', '1er étage', 'Verdieping', 'Cave', 'Kelder', 'Grenier', 'Zolder', 'Niveau B']) assert.equal(onGround(name, 3), false, name);
  assert.equal(onGround('Maison', 1), true);
  assert.equal(onGround('Appartement', 1), false);
  assert.equal(onGround('Étage', 1), false);
});

test('the demonstration has a garden on its ground floor', () => {
  const { document } = JSON.parse(read('../src/lib/demo/demo.unifil'));
  const views = (f) => ({ ...level(), walls: f.walls.map((w) => ({ ...w, kind: w.kind ?? 'partition', thickness_cm: w.thickness_cm ?? 20 })), openings: f.openings.map((o) => ({ ...o, lines: [], dashed: [] })), rooms: f.rooms });
  const [ground, upstairs] = document.floors, o = yard(views(ground));
  assert.deepEqual([onGround(ground.name, 2), onGround(upstairs.name, 2)], [true, false]);
  assert.ok(o && o.paving.length >= 3 && o.plants.length);
});

const waitingJs = ts.transpileModule(read('../src/lib/waiting.ts'), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
const { FOV, waiting, WHOLE } = await import(module(waitingJs.replace("'./house'", `'${houseUrl}'`)));

test('while the 3D view loads, the level is drawn exactly where its camera will show it', async () => {
  const { PerspectiveCamera, Spherical, Vector3 } = await import(module(read('../node_modules/three/build/three.core.js')));
  const walls = [wall(1, 0, 0, 1000, 0), wall(2, 1000, 0, 1000, 600), wall(3, 1000, 600, 0, 600), wall(4, 0, 600, 0, 0)];
  const plan = level({ floor: 1, walls, rooms: [{ id: 9, name: 'Salon', x: 500, y: 300 }] });
  const { box, floors: [{ rects: [[x0, y0, x1, y1]] }] } = house(plan);
  for (const [w, h] of [[1200, 700], [500, 900]]) {
    // Les gestes de `frameBox` (House3d.svelte), en mètres.
    const camera = new PerspectiveCamera(FOV, w / h), half = (FOV * Math.PI) / 360, target = new Vector3((box.x0 + box.x1) / 200, 1, (box.y0 + box.y1) / 200);
    const radius = Math.hypot(box.x1 - box.x0, box.y1 - box.y0, CEILING) / 200, wide = Math.atan(Math.tan(half) * camera.aspect);
    camera.position.copy(target).add(new Vector3().setFromSpherical(new Spherical((radius / Math.sin(Math.min(half, wide))) * WHOLE.near, WHOLE.phi, WHOLE.theta)));
    camera.lookAt(target);
    camera.updateMatrixWorld();
    const { ground, volumes } = waiting(plan, [], w, h), drawn = ground[0].points.split(' ').map((p) => p.split(',').map(Number));
    [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].forEach(([x, y], i) => {
      const p = new Vector3(x / 100, 0, y / 100).project(camera);
      assert.ok(Math.hypot(drawn[i][0] - ((p.x + 1) / 2) * w, drawn[i][1] - ((1 - p.y) / 2) * h) < 0.2, `corner ${i} in ${w} x ${h}`);
    });
    assert.ok(volumes.some((f) => f.matter === 'top'));
  }
});

test('an empty level, or a screen without a size yet, draws nothing while loading', () => {
  assert.deepEqual(waiting(level({ floor: 1 }), [], 800, 600), { ground: [], volumes: [] });
  assert.deepEqual(waiting(level({ floor: 1, walls: [wall(1, 0, 0, 400, 0)] }), [], 0, 0), { ground: [], volumes: [] });
});
