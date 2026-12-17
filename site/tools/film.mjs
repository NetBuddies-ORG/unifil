// Le teaser pour le site (docs/adr/0050-teaser-sur-le-site.md) : une version allégée de chaque format, tirée des films
// rendus par video/tools/v2/render.mjs, et l'image fixe montrée avant la lecture. Usage : node site/tools/film.mjs
// ffmpeg doit être installé ; ce n'est pas une dépendance de la construction du site, qui copie seulement ces fichiers.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, '..', '..');
const out = join(here, '..', 'assets', 'film');
mkdirSync(out, { recursive: true });
// Image fixe : le hook en quatre vues (4,3 s), le même instant dans les deux formats.
const POSTER_AT = '4.3';
const formats = [
  { from: 'unifil-teaser-v2.mp4', to: 'teaser', scale: '1280:720' },
  { from: 'unifil-teaser-v2-vertical.mp4', to: 'teaser-v', scale: '720:1280' },
];
const ff = (args) => execFileSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-y', ...args], { stdio: 'inherit' });
for (const f of formats) {
  const src = join(repo, 'video', 'out', f.from);
  if (!existsSync(src)) throw new Error(`film absent : video/out/${f.from} (node --experimental-websocket video/tools/v2/render.mjs)`);
  const mp4 = join(out, f.to + '.mp4');
  // H.264 et AAC lus partout ; `faststart` met l'index en tête pour que la lecture commence avant la fin du téléchargement.
  ff(['-i', src, '-vf', `scale=${f.scale}:flags=lanczos`, '-c:v', 'libx264', '-preset', 'slow', '-crf', '27', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '128k', '-movflags', '+faststart', mp4]);
  ff(['-ss', POSTER_AT, '-i', src, '-frames:v', '1', '-vf', `scale=${f.scale}:flags=lanczos`, '-q:v', '4', join(out, f.to + '.jpg')]);
  console.log(`${f.to}.mp4 : ${Math.round(statSync(mp4).size / 1024)} Ko`);
}
