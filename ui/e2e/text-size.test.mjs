// La taille des textes (docs/04-ux.md) : 14 px au moins, 12 px pour les petites étiquettes (`--label`). Les textes SVG
// des dessins sont libres : ils se zooment.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const src = fileURLToPath(new URL('../src', import.meta.url));
const files = readdirSync(src, { recursive: true }).map(String).filter((f) => /\.(svelte|css)$/.test(f));

/** Les tailles trop petites d'une feuille de style, avec leur sélecteur. */
function small(css) {
  const found = [];
  for (const [, before, body] of css.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]*)\{([^{}]*)\}/g)) {
    const selector = before.trim().replace(/\s+/g, ' ');
    if (selector.split(',').every((s) => /(^|\s)text([.:]\S+)?$/.test(s.trim()))) continue;
    for (const [declaration, size] of body.matchAll(/\bfont(?:-size)?:[^;]*?(\d*\.?\d+)px[^;]*/g)) if (Number(size) < 14) found.push(`${selector} { ${declaration.trim()} }`);
  }
  return found;
}

test('no text of the interface is set under 14 px, but for the small labels', () => {
  assert.ok(files.length > 20);
  const bad = files.flatMap((f) => {
    const source = readFileSync(join(src, f), 'utf8');
    const css = f.endsWith('.css') ? source : source.slice(source.lastIndexOf('<style>') < 0 ? source.length : source.lastIndexOf('<style>') + 7);
    const inline = f.endsWith('.css') ? [] : [...source.matchAll(/style(?::font-size)?="[^"]*?(?:font-size:\s*)?(\d*\.?\d+)px[^"]*"/g)].filter((m) => /font-size/.test(m[0]) && Number(m[1]) < 14).map((m) => m[0]);
    return [...small(css), ...inline].map((x) => `${f}: ${x}`);
  });
  assert.deepEqual(bad, []);
});

test('the small labels stay at 12 px or more', () => {
  const [, size] = readFileSync(join(src, 'app.css'), 'utf8').match(/--label:\s*([\d.]+)px/);
  assert.ok(Number(size) >= 12, `${size} px`);
});

test('the check sees a small size, and leaves the drawings alone', () => {
  assert.equal(small('.a { font-size: 13px; } .b { font: 600 12.5px/1.4 x; } @media print { .c { font-size: 9px } }').length, 3);
  assert.equal(small('text.tiny { font-size: 9px; } .mark text { font: 700 11px x; } .d { font-size: 14px; } .e { font-size: var(--label); }').length, 0);
});
