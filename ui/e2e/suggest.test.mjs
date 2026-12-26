import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const file = (p) => readFileSync(fileURLToPath(new URL(p, import.meta.url)), 'utf8');
const js = ts.transpileModule(file('../src/lib/suggest.ts'), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
const { offerPlace, offerKnown, streetOf, nextNumber, MOST } = await import('data:text/javascript;base64,' + Buffer.from(js).toString('base64'));
const all = JSON.parse(file('../src/lib/localities.gen.json'));
const place = (line, lang = 'fr', country = '') => offerPlace(all, line, lang, country);
const first = (...a) => place(...a).list[0]?.text;

test('a locality is found by its code or by its name in French or Dutch, and written in its own language', () => {
  assert.equal(first('5000'), '5000 Namur');
  assert.equal(first('5000 na'), '5000 Namur');
  assert.equal(first('Anvers'), '2000 Antwerpen');
  assert.equal(first('luik'), '4000 Liège');
  assert.equal(first('Renaix'), '9600 Ronse');
  assert.equal(first('la louviere'), '7100 La Louvière');
  assert.equal(first('mons'), '7000 Mons');
  assert.deepEqual(place('Ixelles').list[0], { text: '1050 Ixelles', also: 'Elsene' });
  assert.deepEqual(place('Ixelles', 'nl').list[0], { text: '1050 Elsene', also: 'Ixelles' });
});

test('Enter takes the first locality only when there is no doubt about what is being written', () => {
  assert.equal(place('Namur').sure, true);
  assert.equal(place('7000').sure, true);
  assert.equal(place('5000').sure, false, 'two localities share this code');
  assert.equal(place('50').sure, false);
  assert.ok(place('Saint').list.length <= MOST);
});

test('a foreign address, or a locality already written, offers nothing', () => {
  for (const args of [['59000 Lille'], ['L-1234 Luxembourg'], ['5000 Ailleurs'], ['Lille', 'fr', 'France'], ['7000 Mons'], [''], ['5']]) assert.equal(place(...args).list.length, 0, args.join());
  assert.equal(first('Lille', 'fr', 'Belgique'), '2275 Lille');
});

test('known values are offered once, never the one already written', () => {
  const streets = ['Rue Haute', 'rue haute', 'Avenue de la Gare', 'Rue Basse'];
  assert.deepEqual(offerKnown(streets, 'rue').list.map((s) => s.text), ['Rue Haute', 'Rue Basse']);
  assert.deepEqual(offerKnown(streets, 'gare').list.map((s) => s.text), ['Avenue de la Gare']);
  assert.equal(offerKnown(streets, 'Rue Basse').list.length, 0);
  assert.equal(offerKnown(streets, '').list.length, 0);
  assert.equal(offerKnown(streets, '', true).list.length, 3);
  assert.equal(offerKnown(streets, 'rue').sure, false);
});

test('the street of an address, and the number that follows', () => {
  for (const [address, street] of [['Rue Fictive 12 bte 3, 5000 Namur', 'Rue Fictive'], ['Rue du 11 Novembre 5, 5000 Namur', 'Rue du 11 Novembre'], ['Rue Haute 12A', 'Rue Haute'], ['Kerkstraat 4 bus 2, 9000 Gent', 'Kerkstraat'], ['5000 Namur', ''], ['', '']]) assert.equal(streetOf(address), street, address);
  for (const [last, next] of [['2026-009', '2026-010'], ['12', '13'], ['A-99', 'A-100'], ['dossier', ''], ['', '']]) assert.equal(nextNumber(last), next, last);
});
