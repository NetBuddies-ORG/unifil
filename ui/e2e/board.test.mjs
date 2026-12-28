// Les cotes et le chemin du courant de la vue « Tableau » (`src/lib/boardDraw.ts`). Lancé par `node --test ui/e2e/board.test.mjs`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chain, combs, conductors, M, PX, route, slotX, terminals } from '../src/lib/boardDraw.ts';

const slot = (kind, id, row, start, holder, modules = 2, poles = 2) => ({ kind, target: { t: kind === 'differential' ? 'differential' : kind === 'device' ? 'branch' : 'circuit', id }, row, start, holder, modules, poles });
const face = {
  board: 1, rows: 2, row_modules: 13,
  slots: [slot('differential', 2, 0, 0, 1, 4, 4), slot('breaker', 10, 0, 4, 2), slot('device', 90, 0, 6, 2, 1), slot('breaker', 11, 0, 7, 2),
    slot('differential', 3, 1, 0, 2, 4, 4), slot('breaker', 12, 1, 4, 3)],
};

test('the terminals spread over the width of the device, one per pole', () => {
  assert.deepEqual(terminals({ poles: 2, modules: 2 }), [M / 2, M * 1.5]);
  assert.equal(terminals({ poles: 3, modules: 4 }).length, 3);
});

test('a phase is only named when the device carries them all', () => {
  assert.deepEqual(conductors(2, true), ['n', 'l1']);
  assert.deepEqual(conductors(2, false), ['l1', 'l2']);
  assert.deepEqual(conductors(3, true), ['l1', 'l2', 'l3']);
  assert.deepEqual(conductors(4, true), ['n', 'l1', 'l2', 'l3']);
});

test('one comb per differential and row, over the board devices in between', () => {
  const all = combs(face);
  assert.equal(all.length, 2);
  assert.equal(all[0].x1, slotX({ start: 4 }));
  assert.equal(all[0].x2, PX + 9 * M);
  assert.equal(all[0].teeth.length, 4);
});

test('the current goes through every differential above the circuit, the head first', () => {
  const ids = (t, c) => chain(face, t, c).map((s) => s.target.id);
  assert.deepEqual(ids({ t: 'circuit', id: 12 }, 12), [2, 3, 12]);
  assert.deepEqual(ids({ t: 'point', id: 500 }, 10), [2, 10]);
  assert.deepEqual(ids({ t: 'differential', id: 3 }, null), [2, 3]);
  assert.deepEqual(ids({ t: 'meter', id: 0 }, null), []);
  assert.deepEqual(chain(face, null, null), []);
});

test('a circuit leaves by the right duct, a differential does not', () => {
  assert.match(route(face, chain(face, { t: 'circuit', id: 12 }, 12)), /V28$/);
  assert.doesNotMatch(route(face, chain(face, { t: 'differential', id: 3 }, null)), /V28$/);
  assert.equal(route(face, []), '');
});

test('devices of a loop in a damaged document do not hang the drawing', () => {
  const loop = { slots: [slot('differential', 2, 0, 0, 3), slot('differential', 3, 0, 2, 2)] };
  assert.equal(chain(loop, { t: 'differential', id: 2 }, null).length, 2);
});
