// La vue de départ du schéma et « Tout voir » (ui/src/lib/camera.ts).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import ts from 'typescript';

const source = readFileSync(new URL('../src/lib/camera.ts', import.meta.url), 'utf8');
const code = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
const { fitCamera, minZoom, openCamera, scenePoint, ZOOM_READ } = await import(`data:text/javascript;base64,${Buffer.from(code).toString('base64')}`);

const room = { width: 1000, height: 650 }, pad = 40, large = { width: 6956, height: 848 }, meter = { x: 60, y: 60 };
const on = (c, p) => ({ x: c.x + p.x * c.k, y: c.y + p.y * c.k });

test('"Tout voir" shows the whole of a very wide diagram', () => {
  const c = fitCamera(large, room, 1.6, pad), end = on(c, { x: large.width, y: large.height });
  assert.ok(c.x >= 0 && c.y >= 0 && end.x <= room.width && end.y <= room.height, JSON.stringify({ c, end }));
  assert.ok(c.k >= minZoom(large, room, pad), 'the manual zoom reaches it too');
});

test('a diagram that stays readable opens whole, as "Tout voir" shows it', () => {
  const small = { width: 900, height: 500 };
  assert.deepEqual(openCamera(small, room, 1.6, pad, meter), fitCamera(small, room, 1.6, pad));
});

test('a large diagram opens at a readable size with the meter in view', () => {
  const c = openCamera(large, room, 1.6, pad, meter), at = on(c, meter);
  assert.equal(c.k, ZOOM_READ);
  assert.ok(at.x > 0 && at.x < room.width / 2 && at.y > 0 && at.y < room.height / 2, JSON.stringify(at));
});

test('the opening view leaves no empty band beside the diagram, wherever the meter is', () => {
  for (const focus of [{ x: 0, y: 0 }, { x: 3000, y: 400 }, { x: 6956, y: 2000 }]) {
    const tall = { width: 6956, height: 2000 }, c = openCamera(tall, room, 1.6, pad, focus), at = on(c, focus), end = on(c, { x: tall.width, y: tall.height });
    assert.ok(c.x <= pad && c.y <= pad && end.x >= room.width - pad && end.y >= room.height - pad, JSON.stringify(c));
    assert.ok(at.x >= 0 && at.x <= room.width && at.y >= 0 && at.y <= room.height, JSON.stringify(at));
  }
});

test('the pointer aims at the same point of the diagram whatever the text size', () => {
  const c = { x: 30, y: -20, k: 0.8 }, p = { x: 400, y: 250 }, seen = on(c, p);
  for (const ui of [1, 1.5, 2]) {
    const aimed = scenePoint(120 + seen.x * ui, 90 + seen.y * ui, { left: 120, top: 90 }, c, ui);
    assert.ok(Math.hypot(aimed.x - p.x, aimed.y - p.y) < 1e-6, JSON.stringify({ ui, aimed }));
  }
});
