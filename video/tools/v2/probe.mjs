// Exploration du projet de démo : lettre, rang et position de chaque circuit sur le schéma.
import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { launch } from '../browser.mjs';
import { home, openExample } from '../app.mjs';
const page = await launch({ profile: mkdtempSync(join(tmpdir(), 'probe-')) });
try {
  await home(page); await openExample(page);
  console.log(await page.eval(`JSON.stringify([...document.querySelectorAll('svg.screen rect.hit[data-t="circuit"]')].map((h, i) => {
    const b = h.getBoundingClientRect();
    const t = [...document.querySelectorAll('svg.screen text')].filter((e) => /^[A-Z]{1,2}$/.test(e.textContent.trim())).map((e) => [e.textContent.trim(), e.getBoundingClientRect()]).filter(([, r]) => r.x >= b.x - 4 && r.x <= b.right && r.y >= b.y - 40 && r.y <= b.y + b.height * 0.5);
    return [i, t[0]?.[0], Math.round(b.x), Math.round(b.y)];
  }))`));
} finally { await page.close(); }
