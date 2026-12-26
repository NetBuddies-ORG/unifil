import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const source = readFileSync(fileURLToPath(new URL('../src/lib/place.ts', import.meta.url)), 'utf8');
const js = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
const { readPlace, placeLine } = await import('data:text/javascript;base64,' + Buffer.from(js).toString('base64'));

test('one line gives the postcode and the locality, and loses no word', () => {
  for (const [line, postcode, city] of [
    ['5000 Namur', '5000', 'Namur'],
    ['  1348   Louvain-la-Neuve ', '1348', 'Louvain-la-Neuve'],
    ['6800 Libramont-Chevigny (Sainte-Marie)', '6800', 'Libramont-Chevigny (Sainte-Marie)'],
    ['L-1234 Luxembourg', 'L-1234', 'Luxembourg'],
    ['Namur', '', 'Namur'],
    ['La Louvière', '', 'La Louvière'],
    ['5000', '5000', ''],
    ['', '', ''],
  ]) {
    assert.deepEqual(readPlace(line), { postcode, city }, line);
    assert.equal(placeLine(readPlace(line)), line.trim().split(/\s+/).filter(Boolean).join(' '));
  }
});
