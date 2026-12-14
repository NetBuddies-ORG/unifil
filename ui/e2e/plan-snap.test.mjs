import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const source = readFileSync(fileURLToPath(new URL('../src/lib/plan-snap.ts', import.meta.url)), 'utf8');
const { outputText } = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });
const {
  angleFromCenter,
  clampOverlay,
  clampPlanCamera,
  controlArcPath,
  estimatePrintScale,
  openingPreviewLines,
  planMinZoom,
  quarterStairHandles,
  rectCorners,
  resizeOpeningEnd,
  resizeQuarterStair,
  resizeRectCorner,
  resizeSpiralStair,
  rotateHandlePos,
  snapWall,
  stairPreview,
  straightStairPreview,
  wallEndAtLength,
} = await import(`data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`);

const wall = (id, x1, y1, x2, y2, thickness_cm = 30) => ({ id, x1, y1, x2, y2, thickness_cm });

test('snapWall prioritises existing corners', () => {
  const walls = [wall(1, 100, 100, 500, 100)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }];
  const s = snapWall({ x: 104, y: 103 }, corners, walls, 1, { x: 100, y: 400 }, false);
  assert.equal(s.corner, true);
  assert.equal(s.onWall, false);
  assert.deepEqual(s.p, { x: 100, y: 100 });
});

test('snapWall snaps a partition onto an existing wall axis (T-junction)', () => {
  const walls = [wall(1, 100, 100, 500, 100)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }];
  // Coming vertically from (283, 350) toward the horizontal wall at y = 100.
  const s = snapWall({ x: 285, y: 106 }, corners, walls, 1, { x: 283, y: 350 }, false);
  assert.equal(s.corner, false);
  assert.equal(s.onWall, true);
  assert.deepEqual(s.p, { x: 283, y: 100 });
});

test('snapWall snaps T-junction orthogonally when starting a wall on an existing wall', () => {
  const walls = [wall(1, 100, 100, 500, 100)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }];
  const s = snapWall({ x: 302, y: 105 }, corners, walls, 1, null, false);
  assert.equal(s.onWall, true);
  assert.deepEqual(s.p, { x: 302, y: 100 });
});

test('snapWall projects alignment guides from existing corners', () => {
  // L-shaped start: (100, 100) -> (500, 100) -> (500, 400).
  // Drawing the 3rd wall leftwards from (500, 400) near x = 100 should lock y = 400 and guide x = 100.
  const walls = [wall(1, 100, 100, 500, 100), wall(2, 500, 100, 500, 400)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }, { x: 500, y: 400 }];
  const s = snapWall({ x: 104, y: 403 }, corners, walls, 1, { x: 500, y: 400 }, false);
  assert.equal(s.corner, false);
  assert.equal(s.onWall, false);
  assert.deepEqual(s.p, { x: 100, y: 400 });
  assert.equal(s.guides.length, 1);
  assert.deepEqual(s.guides[0], { x1: 100, y1: 100, x2: 100, y2: 400 });
});

test('snapWall disables T-junction and alignment guides in free mode (Shift)', () => {
  const walls = [wall(1, 100, 100, 500, 100)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }];
  const s = snapWall({ x: 284, y: 104 }, corners, walls, 1, { x: 283, y: 350 }, true);
  assert.equal(s.onWall, false);
  assert.equal(s.guides.length, 0);
  assert.deepEqual(s.p, { x: 280, y: 100 });
});

test('snapWall ignores walls attached to the skipped corner when dragging a corner', () => {
  const walls = [wall(1, 100, 100, 500, 100)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }];
  const s = snapWall({ x: 123, y: 104 }, corners, walls, 1, null, false, { x: 100, y: 100 });
  assert.equal(s.corner, false);
  assert.equal(s.onWall, false);
});

test('openingPreviewLines draws door leaf + arc, window triple line and garage dashed ceiling area', () => {
  const slot = { wall: 1, at: 100, width: 80, thick: 30, ux: 1, uy: 0, x1: 100, y1: 100, x2: 180, y2: 100 };
  const door = openingPreviewLines(slot, 'door');
  assert.equal(door.solid.length, 4); // 2 jambs + leaf + 13-point quarter-circle arc
  assert.equal(door.solid[3].length, 13);
  assert.equal(door.dashed.length, 0);

  const win = openingPreviewLines(slot, 'window');
  assert.equal(win.solid.length, 5); // 2 jambs + 3 parallel lines
  assert.equal(win.dashed.length, 0);

  const garage = openingPreviewLines({ ...slot, width: 240, x2: 340 }, 'garage');
  assert.equal(garage.solid.length, 3); // 2 jambs + closed door line
  assert.equal(garage.dashed.length, 1);
  assert.equal(garage.dashed[0].length, 4);
});

test('straightStairPreview creates default 90x300 flight with steps and up arrow', () => {
  const sp = straightStairPreview(500, 600);
  assert.equal(sp.outline.length, 4);
  assert.deepEqual(sp.outline[0], [455, 450]);
  assert.deepEqual(sp.outline[2], [545, 750]);
  // outline + 11 internal steps + arrow shaft + arrow head = 14 strokes
  assert.equal(sp.lines.length, 14);
});

test('clampOverlay keeps floating popovers inside the visible area', () => {
  assert.deepEqual(clampOverlay(-20, 5, 260, 120, 800, 600, 12), { x: 12, y: 12 });
  assert.deepEqual(clampOverlay(750, 550, 260, 120, 800, 600, 12), { x: 528, y: 468 });
  assert.deepEqual(clampOverlay(200, 200, 260, 120, 800, 600, 12), { x: 200, y: 200 });
});

test('angleFromCenter snaps to 15° steps by default and 1° with Shift', () => {
  assert.equal(angleFromCenter(100, 100, { x: 100, y: 50 }, false), 0);
  assert.equal(angleFromCenter(100, 100, { x: 150, y: 100 }, false), 90);
  assert.equal(angleFromCenter(100, 100, { x: 100, y: 150 }, false), 180);
  assert.equal(angleFromCenter(100, 100, { x: 50, y: 100 }, false), 270);
  // 42° rounds to 45° snapped, 42° free.
  const rad = (42 * Math.PI) / 180;
  const pt = { x: 100 + Math.sin(rad) * 100, y: 100 - Math.cos(rad) * 100 };
  assert.equal(angleFromCenter(100, 100, pt, false), 45);
  assert.equal(angleFromCenter(100, 100, pt, true), 42);
});

test('resizeRectCorner keeps opposite corner fixed (axis-aligned and rotated) and respects aspect ratio', () => {
  const orig = { x: 500, y: 500, w: 200, h: 100, angle: 0 };
  // Drag BR corner (2) from (600, 550) to (700, 600) -> TL stays at (400, 450), size 300x150, centre (550, 525)
  const r = resizeRectCorner(orig, 2, { x: 700, y: 600 }, { minW: 20, maxW: 1000, minH: 20, maxH: 1000 }, false, false);
  assert.deepEqual(r, { x: 550, y: 525, w: 300, h: 150 });
  const c = rectCorners(r.x, r.y, r.w, r.h, 0);
  assert.deepEqual(c[0], [400, 450]);

  // Rotated 90°: local X points down (+Y), local Y points left (-X).
  const rot = { x: 500, y: 500, w: 200, h: 100, angle: 90 };
  const before = rectCorners(rot.x, rot.y, rot.w, rot.h, rot.angle);
  // Drag BR (2); opposite is TL (0)
  const r2 = resizeRectCorner(rot, 2, { x: before[2][0] - 50, y: before[2][1] + 60 }, { minW: 20, maxW: 1000, minH: 20, maxH: 1000 }, false, false);
  const after = rectCorners(r2.x, r2.y, r2.w, r2.h, rot.angle);
  assert.ok(Math.abs(after[0][0] - before[0][0]) <= 1);
  assert.ok(Math.abs(after[0][1] - before[0][1]) <= 1);

  // Aspect ratio locked (image 200x100 -> aspect 0.5)
  const img = resizeRectCorner(orig, 2, { x: 800, y: 560 }, { minW: 20, maxW: 3000, minH: 20, maxH: 3000 }, true, false);
  assert.equal(img.w, 400);
  assert.equal(img.h, 200);
});

test('resizeOpeningEnd stretches start or end while clamping within wall and 30..600 cm', () => {
  const w = wall(1, 100, 100, 500, 100, 30); // length 400
  const endRes = resizeOpeningEnd(w, { at: 100, width_cm: 80 }, 'end', { x: 320, y: 105 }, false);
  assert.equal(endRes.at, 100);
  assert.equal(endRes.width, 120);
  const startRes = resizeOpeningEnd(w, { at: 100, width_cm: 80 }, 'start', { x: 160, y: 100 }, false);
  assert.equal(startRes.at, 60);
  assert.equal(startRes.width, 120);
  // Cannot shrink below 30 cm
  const minRes = resizeOpeningEnd(w, { at: 100, width_cm: 80 }, 'end', { x: 205, y: 100 }, false);
  assert.equal(minRes.width, 30);
});

test('stairPreview, quarterStairHandles, resizeQuarterStair and resizeSpiralStair stay within core bounds', () => {
  const q = { x: 500, y: 500, width_cm: 90, length_cm: 200, length2_cm: 150, angle: 0, shape: 'quarter', mirror: false };
  const qv = stairPreview(q);
  assert.equal(qv.outline.length, 6);
  const hs = quarterStairHandles(q);
  const rq1 = resizeQuarterStair(q, 'flight1', { x: hs.flight1.x, y: hs.flight1.y + 40 }, false);
  assert.equal(rq1.length_cm, 240);
  assert.equal(rq1.y, 520);
  const rq2 = resizeQuarterStair(q, 'flight2', { x: hs.flight2.x + 50, y: hs.flight2.y }, false);
  assert.equal(rq2.length2_cm, 200);
  assert.equal(rq2.x, 525);

  const sp = stairPreview({ x: 500, y: 500, width_cm: 140, length_cm: 300, length2_cm: 0, angle: 0, shape: 'spiral', mirror: false });
  assert.equal(sp.outline.length, 32);
  assert.equal(resizeSpiralStair({ x: 500, y: 500 }, { x: 600, y: 500 }, false), 200);
  assert.equal(resizeSpiralStair({ x: 500, y: 500 }, { x: 510, y: 500 }, false), 100);
});

test('rotateHandlePos places handle above top edge and rotates clockwise', () => {
  const r0 = rotateHandlePos(500, 500, 50, 0, 20);
  assert.deepEqual(r0.stem, { x: 500, y: 450 });
  assert.deepEqual(r0.handle, { x: 500, y: 430 });
  const r90 = rotateHandlePos(500, 500, 50, 90, 20);
  assert.ok(Math.abs(r90.handle.x - 570) < 1e-6);
  assert.ok(Math.abs(r90.handle.y - 500) < 1e-6);
});

test('wallEndAtLength projects exact wall length along pointer direction', () => {
  assert.deepEqual(wallEndAtLength({ x: 100, y: 100 }, { x: 200, y: 100 }, 380), { x: 480, y: 100 });
  assert.equal(wallEndAtLength({ x: 100, y: 100 }, { x: 200, y: 100 }, 5), null);
  assert.equal(wallEndAtLength({ x: 100, y: 100 }, { x: 100, y: 100 }, 200), null);
});

test('clampPlanCamera prevents losing the plan while keeping room to expand', () => {
  const bounds = { x: 4500, y: 4500, w: 1000, h: 800 };
  const minK = planMinZoom(bounds, 1000, 700);
  assert.ok(minK >= 0.04 && minK <= 0.4);
  const farAway = clampPlanCamera({ x: 0, y: 0, k: 1 }, bounds, 1000, 700);
  assert.ok(farAway.x >= 3000 && farAway.y >= 3000);
  const inside = clampPlanCamera({ x: 4500, y: 4500, k: 1 }, bounds, 1000, 700);
  assert.deepEqual(inside, { x: 4500, y: 4500, k: 1 });
});

test('estimatePrintScale matches dossier.rs round scale selection for A4 and A3', () => {
  const scene = {
    walls: [wall(1, 4500, 4500, 5500, 4500), wall(2, 5500, 4500, 5500, 5200)],
    rooms: [],
    items: [],
    openings: [],
    stairs: [],
    furniture: [],
    images: [],
    zones: [],
    symbol_cm: 60,
  };
  // Drawing is 1000x700 cm + 80 cm margin = 1080x780 cm.
  // On A4 landscape (usable ~28.1 x 15.1 cm): 1:50 fits 1405x755 -> 780 > 755, so 1:75!
  // On A3 landscape (usable ~39.7 x 21.3 cm): 1:50 fits 1988x1066 -> 1:50!
  const a4 = estimatePrintScale(scene, false, 0);
  const a3 = estimatePrintScale(scene, true, 0);
  assert.equal(a4.scale, 75);
  assert.equal(a4.paper, 'A4');
  assert.equal(a3.scale, 50);
  assert.equal(a3.paper, 'A3');
  assert.ok(a4.sheetBox.w >= a4.drawingBox.w && a4.sheetBox.h >= a4.drawingBox.h);
});

test('controlArcPath builds a quadratic Bezier arc between two points', () => {
  const p = controlArcPath({ x: 100, y: 200 }, { x: 400, y: 200 });
  assert.match(p, /^M100\.0 200\.0 Q250\.0 \d+\.\d+ 400\.0 200\.0$/);
  assert.equal(controlArcPath({ x: 100, y: 100 }, { x: 100, y: 100 }), '');
});

test('snapWall aligns a partition face with the face of a thicker parallel wall', () => {
  // Exterior wall (30 cm) on y = 100: its faces are at y = 85 and y = 115.
  // A 10 cm partition starting near y = 110 snaps its axis to y = 110, so its face lies at y = 115.
  const walls = [wall(1, 100, 100, 500, 100, 30)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }];
  const s = snapWall({ x: 703, y: 108 }, corners, walls, 1, null, false, undefined, 10);
  assert.deepEqual(s.p, { x: 700, y: 110 });
  assert.ok(s.guides.some((g) => g.y1 === 115 && g.y2 === 115 && g.x1 === 500 && g.x2 === 700));
});

test('snapWall shows an axis guide for a collinear parallel wall', () => {
  // Drawing a horizontal wall on y = 100, away from an existing wall on the same line.
  const walls = [wall(1, 100, 100, 300, 100)];
  const corners = [{ x: 100, y: 100 }, { x: 300, y: 100 }];
  const s = snapWall({ x: 802, y: 103 }, corners, walls, 1, { x: 600, y: 100 }, false);
  assert.equal(s.p.y, 100);
  assert.ok(s.guides.some((g) => g.x1 === 300 && g.y1 === 100 && g.y2 === 100));
});

test('snapWall proposes an equal spacing between parallel walls', () => {
  // Horizontal walls at y = 100 and y = 300: the next one at y = 500 keeps the same 2 m gap.
  const walls = [wall(1, 100, 100, 500, 100), wall(2, 100, 300, 500, 300)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }, { x: 100, y: 300 }, { x: 500, y: 300 }];
  const s = snapWall({ x: 253, y: 507 }, corners, walls, 1, null, false);
  assert.deepEqual(s.p, { x: 250, y: 500 });
  assert.equal(s.spacing.length, 2);
  assert.ok(s.spacing.every((m) => m.len === 200));
});

test('snapWall snaps a straight wall to the length of an existing wall', () => {
  const walls = [wall(1, 100, 100, 450, 100)];
  const corners = [{ x: 100, y: 100 }, { x: 450, y: 100 }];
  const s = snapWall({ x: 1000, y: 853 }, corners, walls, 1, { x: 1000, y: 500 }, false);
  assert.deepEqual(s.p, { x: 1000, y: 850 });
  assert.equal(s.same.length, 2);
  assert.deepEqual(s.same[0], { x1: 100, y1: 100, x2: 450, y2: 100 });
});

test('snapWall catches a wall end from further away than other cues (anchor point)', () => {
  const walls = [wall(1, 100, 100, 500, 100)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }];
  const s = snapWall({ x: 512, y: 110 }, corners, walls, 1, null, false);
  assert.equal(s.corner, true);
  assert.deepEqual(s.p, { x: 500, y: 100 });
});

test('snapWall shows no cue in free mode (Shift)', () => {
  const walls = [wall(1, 100, 100, 500, 100), wall(2, 100, 300, 500, 300)];
  const corners = [{ x: 100, y: 100 }, { x: 500, y: 100 }, { x: 100, y: 300 }, { x: 500, y: 300 }];
  const s = snapWall({ x: 253, y: 507 }, corners, walls, 1, null, true);
  assert.deepEqual(s, { p: { x: 250, y: 510 }, corner: false, onWall: false, guides: [], spacing: [], same: [] });
});
