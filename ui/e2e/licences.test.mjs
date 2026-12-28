import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const require = createRequire(new URL('../package.json', import.meta.url));
const ts = require('typescript');
const read = (path) => readFileSync(fileURLToPath(new URL(path, import.meta.url)), 'utf8');
const js = ts.transpileModule(read('../src/lib/licences.ts'), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
const { readNotices } = await import('data:text/javascript;base64,' + Buffer.from(js).toString('base64'));

test('every software of the shipped notices is listed with its licence texts, and no text is lost', () => {
  const file = read('../src/lib/notices.gen.txt').replace(/\r\n/g, '\n');
  const all = readNotices(file);
  assert.equal(all.length, file.split('\n').filter((l) => /^\S.* — /.test(l)).length);
  assert.deepEqual(all.filter((s) => !s.texts.length || !s.licence || !/^https:\/\//.test(s.source)).map((s) => s.title), []);
  // Chaque texte du fichier se retrouve, à l'octet près, sous au moins un logiciel.
  const rule = '='.repeat(80);
  const kept = new Set(all.flatMap((s) => s.texts));
  const lines = file.split('\n');
  const heads = lines.flatMap((l, i) => (l === rule ? [i] : []));
  assert.equal(heads.length, kept.size * 2);
  for (let k = 1; k < heads.length; k += 2) {
    assert.ok(kept.has(lines.slice(heads[k] + 2, heads[k + 1] ?? lines.length).join('\n').trimEnd()), `text at line ${heads[k]}`);
  }
});

test('a name keeps its spaces, and only a number is a version', () => {
  const [a, b] = readNotices(`Title\n\nRust standard library — MIT\n  https://a.example\nserde 1.0.2 — MIT AND ISC\n  https://b.example\n\n${'='.repeat(80)}\nRust standard library\nserde 1.0.2\n${'='.repeat(80)}\n\nThe text\n`);
  assert.deepEqual([a.name, a.version, b.name, b.version, b.licence], ['Rust standard library', '', 'serde', '1.0.2', 'MIT AND ISC']);
  assert.deepEqual([a.texts, b.texts], [['The text'], ['The text']]);
});
