// Taille du texte jusqu'à 200 % et contraste élevé (docs/adr/0051-contraste-eleve-et-texte-a-200.md). `node --test ui/e2e/prefs.test.mjs`.
import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const source = readFileSync(fileURLToPath(new URL('../src/lib/prefs.ts', import.meta.url)), 'utf8');
const { outputText } = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } });

// Un stockage en mémoire, comme celui du navigateur.
const store = new Map();
globalThis.localStorage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, String(v)) };
const prefs = await import(`data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`);

test('text sizes go up to 200 %', () => {
  assert.deepEqual([...prefs.TEXT_SIZES], [100, 125, 150, 175, 200]);
});

test('an older text size takes the nearest step, an unreadable one 100 %', () => {
  assert.equal(prefs.nearestTextSize(115), 125);
  assert.equal(prefs.nearestTextSize(130), 125);
  assert.equal(prefs.nearestTextSize(150), 150);
  assert.equal(prefs.nearestTextSize(200), 200);
  assert.equal(prefs.nearestTextSize(400), 200);
  assert.equal(prefs.nearestTextSize(0), 100);
  assert.equal(prefs.nearestTextSize(Number.NaN), 100);
});

test('the text size is kept on the device', () => {
  store.clear();
  assert.equal(prefs.textSize(), 100);
  prefs.setTextSize(175);
  assert.equal(prefs.textSize(), 175);
  store.set('unifil-text-size', '130');
  assert.equal(prefs.textSize(), 125);
});

test('high contrast follows the system unless the setting forces it', () => {
  assert.equal(prefs.highContrast('auto', true), true);
  assert.equal(prefs.highContrast('auto', false), false);
  assert.equal(prefs.highContrast('more', false), true);
  assert.equal(prefs.highContrast('normal', true), false);
});

test('the contrast setting is kept on the device and defaults to the system', () => {
  store.clear();
  assert.equal(prefs.contrastPref(), 'auto');
  prefs.setContrastPref('more');
  assert.equal(prefs.contrastPref(), 'more');
  prefs.setContrastPref('normal');
  assert.equal(prefs.contrastPref(), 'normal');
  store.set('unifil-contrast', 'whatever');
  assert.equal(prefs.contrastPref(), 'auto');
});
