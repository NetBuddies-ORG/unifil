// Teaser v2, rendu : la scène video/stage/ est photographiée image par image (30 i/s), puis assemblée avec la bande son.
// Usage : node --experimental-websocket video/tools/v2/render.mjs [début-fin en secondes, pour une relecture]
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { launch } from '../browser.mjs';
import { renderV3 } from '../audio.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = resolve(here, '..', '..', 'out', 'v2');
const MEDIA = join(OUT, 'media');
const FRAMES = join(OUT, process.argv.includes('--vertical') ? 'frames-v' : 'frames');
const FPS = 30;

// Manifeste des médias : chaque clip donne ses images avec leur heure depuis le début de la prise.
const clips = {};
for (const name of readdirSync(MEDIA)) {
  let take; try { take = JSON.parse(readFileSync(join(MEDIA, name, 'take.json'), 'utf8')); } catch { continue; }
  const t0 = take.frames[0].t;
  clips[name] = { frames: take.frames.map((f) => ({ t: f.t - t0, file: f.file })), events: take.events.map((e) => ({ ...e, t: e.t - t0 })), end: take.end - t0 };
}
const boxes = JSON.parse(readFileSync(join(MEDIA, 'boxes.json'), 'utf8'));
const manifest = { dir: pathToFileURL(MEDIA).href, clips, boxes };

const VERT = process.argv.includes('--vertical');
const range = process.argv.slice(2).find((x) => /^\d/.test(x))?.split('-').map(Number);
const profile = mkdtempSync(join(tmpdir(), 'unifil-stage-'));
const page = await launch({ profile, width: VERT ? 1080 : 1920, height: VERT ? 1920 : 1080, scale: 1 });
try {
  await page.goto(pathToFileURL(resolve(here, '..', '..', 'stage', 'index.html')).href + (VERT ? '?f=v' : ''));
  await page.eval(`window.MEDIA = ${JSON.stringify(manifest)}; document.fonts.ready.then(() => true)`);
  const END = await page.eval('STAGE.END');
  const [a, b] = range ?? [0, END];
  const n0 = Math.round(a * FPS), n1 = Math.min(Math.round(b * FPS), Math.round(END * FPS));
  rmSync(FRAMES, { recursive: true, force: true }); mkdirSync(FRAMES, { recursive: true });
  const started = Date.now();
  for (let n = n0; n < n1; n++) {
    await page.eval(`STAGE.render(${n / FPS})`);
    const shot = await page.send('Page.captureScreenshot', { format: 'jpeg', quality: 94 });
    writeFileSync(join(FRAMES, `f${String(n - n0).padStart(5, '0')}.jpg`), Buffer.from(shot.data, 'base64'));
    if ((n - n0) % 150 === 0) console.log(`image ${n - n0} / ${n1 - n0}`);
  }
  console.log(`${n1 - n0} images en ${((Date.now() - started) / 1000).toFixed(0)} s`);
  const sfx = await page.eval('STAGE.sfxList()');
  const sections = await page.eval('STAGE.sections');
  if (page.errors.length) console.error('erreurs de la scène', page.errors.slice(0, 5));
  const wav = join(OUT, 'sound.wav');
  const bpm = await page.eval('STAGE.BPM');
  renderV3(wav, END, sfx, sections, bpm);
  const out = range ? join(OUT, `preview-${VERT ? 'v-' : ''}${a}-${b}.mp4`) : join(OUT, '..', VERT ? 'unifil-teaser-v2-vertical.mp4' : 'unifil-teaser-v2.mp4');
  execFileSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-y', '-framerate', String(FPS), '-i', join(FRAMES, 'f%05d.jpg'),
    '-ss', String(a), '-t', String((n1 - n0) / FPS), '-i', wav,
    '-c:v', 'libx264', '-preset', 'slow', '-crf', '17', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', '-shortest', out], { stdio: 'inherit' });
  writeFileSync(join(OUT, 'sfx.json'), JSON.stringify(sfx, null, 1));
  console.log('→', out);
} finally {
  await page.close();
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 }); } catch { /* laissé */ }
}
