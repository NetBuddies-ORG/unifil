// Les nombres de l'essai (`src/lib/trialText.ts`). Lancé par `node --test ui/e2e/trial.test.mjs`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { amps, kohms, most, openedBy, share, strained, watts } from '../src/lib/trialText.ts';

const flow = (id, strain, rating_a, ...x10) => ({ id, strain, rating_a, lines: x10.map((amps_x10, i) => ({ phase: i + 1, amps_x10 })) });
const plain = (s) => s.replace(/[\u00a0\u202f]/g, ' ');

test('currents and powers are written as in the language of the screen', () => {
  assert.equal(amps(96, 'fr'), '9,6');
  assert.equal(amps(160, 'nl'), '16');
  assert.equal(plain(watts(2200, 'fr')), '2 200 W');
  assert.equal(watts(2200, 'nl'), '2.200 W');
  assert.equal(watts(12340, 'fr'), '12,3 kW');
});

test('an insulation is rounded, and an open protection says what opened it', () => {
  assert.equal(plain(kohms(6571, 'fr')), '6,6 kΩ');
  const t = { tripped: [{ id: 4, by: { t: 'leak', ma: 35 } }, { id: 5, by: { t: 'short' } }] };
  assert.deepEqual(openedBy(t, 4), { key: 'trial.by.leak', n: 35 });
  assert.deepEqual(openedBy(t, 5), { key: 'trial.by.short', n: 0 });
  assert.deepEqual(openedBy(t, 6), { key: 'trial.by.hand', n: 0 });
});

test('a bar follows the most loaded phase, stays within its track, and is empty without a rating', () => {
  const f = flow(3, 'fine', 40, 100, 200, 0);
  assert.equal(most(f), 200);
  assert.equal(share(f), 0.5);
  assert.equal(share(f, 100), 0.25);
  assert.equal(share(flow(3, 'over', 40, 900)), 1);
  assert.equal(share(flow(0, 'fine', 0, 900)), 0);
});

test('what is above its rating starts with the supply', () => {
  const t = { supply: flow(0, 'over', 40, 410), flows: [flow(2, 'fine', 40, 10), flow(9, 'trips', 16, 300), flow(5, 'slight', 16, 170)] };
  assert.deepEqual(strained(t).map((f) => f.id), [0, 9, 5]);
  assert.deepEqual(strained({ supply: null, flows: [] }), []);
});
