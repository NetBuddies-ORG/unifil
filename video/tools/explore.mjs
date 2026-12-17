// Outil d'exploration : exécute une suite d'étapes et photographie chacune, pour écrire le scénario de prise.
// Usage : node --experimental-websocket video/tools/explore.mjs <étapes.mjs> <dossier de sortie>
// Le fichier d'étapes exporte `default async (page, shot) => {}`.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { launch } from './browser.mjs';

const [stepsFile, outDir] = process.argv.slice(2);
mkdirSync(outDir, { recursive: true });
const profile = mkdtempSync(join(tmpdir(), 'unifil-video-'));
const page = await launch({ profile });
let n = 0;
const shot = async (name) => { writeFileSync(join(outDir, `${String(++n).padStart(2, '0')}-${name}.png`), await page.shot()); };
try {
  const steps = (await import(pathToFileURL(resolve(stepsFile)).href)).default;
  await steps(page, shot);
} catch (e) {
  console.error('ERREUR', e.message);
  await shot('error');
} finally {
  if (page.errors.length) console.error('erreurs de la page', page.errors.slice(0, 5));
  await page.close();
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 }); } catch { /* laissé */ }
}
