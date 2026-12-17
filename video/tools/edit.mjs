// Montage : chaque prise (images horodatées) devient une vidéo à 30 i/s, les prises sont mises bout à bout, la bande son
// (musique et bruitages, synthétisés par audio.mjs aux heures des gestes) est ajoutée, puis l'export final.
// Usage : node video/tools/edit.mjs [teaser|rush]
//   teaser (défaut) → video/out/unifil-teaser.mp4, environ 90 s
//   rush            → video/out/unifil-rush.mp4, environ 35 s, coupé sur le temps (128 BPM)
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { renderAudio, renderRush } from './audio.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, '..', 'out');
const FPS = 30;
const RUSH_BEAT = 60 / 128;

// teaser : [plan, coupe au début (s), coupe à la fin (s)]. rush : [plan, durée en temps], à partir de la marque `beat0`.
const FILMS = {
  teaser: {
    takes: 'takes', clips: 'clips', out: 'unifil-teaser.mp4',
    cut: [['open', 0.1, 0], ['home', 0.2, 0.1], ['board', 0, 0.1], ['drag', 0, 0.2], ['rgie', 0, 0.2], ['list', 0.1, 0.1],
      ['din', 0, 0.1], ['layers', 0, 0.1], ['place', 0, 0.2], ['dossier', 0, 0.1], ['pdf', 0, 0.1], ['end', 0, 0]],
  },
  rush: {
    takes: 'rush-takes', clips: 'rush-clips', out: 'unifil-rush.mp4', beats: true,
    cut: [['pain', 12], ['slam', 4], ['drag', 8], ['rgie', 6], ['list', 4], ['din', 4], ['layers', 6], ['place', 6],
      ['dossier', 6], ['pdf', 6], ['end', 12]],
  },
};
const film = FILMS[process.argv[2] ?? 'teaser'];
if (!film) throw new Error('film inconnu : ' + process.argv[2]);
const TAKES = join(OUT, film.takes);
const CLIPS = join(OUT, film.clips);
mkdirSync(CLIPS, { recursive: true });

const ff = (args) => execFileSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', '-y', ...args], { stdio: 'inherit' });

const timeline = [];
let at = 0;
let beat = 0;
for (const [name, a, b] of film.cut) {
  const dir = join(TAKES, name);
  const take = JSON.parse(readFileSync(join(dir, 'take.json'), 'utf8'));
  const t0 = take.frames[0].t;
  const end = take.end;
  // Liste ffconcat : chaque image dure jusqu'à la suivante ; le compositeur n'en envoie pas quand rien ne bouge.
  const lines = ['ffconcat version 1.0'];
  take.frames.forEach((f, i) => {
    const next = i + 1 < take.frames.length ? take.frames[i + 1].t : end;
    lines.push(`file '${join(dir, f.file)}'`, `duration ${Math.max(0.001, next - f.t).toFixed(4)}`);
  });
  lines.push(`file '${join(dir, take.frames.at(-1).file)}'`);
  const list = join(dir, 'frames.ffconcat');
  writeFileSync(list, lines.join('\n') + '\n');
  let head, frames;
  if (film.beats) {
    // Coupe sur la grille de la musique, arrondie à l'image : pas de dérive d'un plan à l'autre.
    const mark = take.events.find((e) => e.kind === 'beat0');
    head = mark ? Math.max(0, mark.t - t0) : 0;
    frames = Math.round((beat + a) * RUSH_BEAT * FPS) - Math.round(beat * RUSH_BEAT * FPS);
    beat += a;
    const have = end - t0 - head;
    if (have < frames / FPS - 0.05) console.warn(`  ${name} : prise trop courte (${have.toFixed(2)} s pour ${(frames / FPS).toFixed(2)} s)`);
  } else {
    head = a;
    frames = Math.round((end - t0 - a - b) * FPS);
  }
  const clip = join(CLIPS, `${name}.mp4`);
  ff(['-safe', '0', '-f', 'concat', '-i', list, '-ss', head.toFixed(3),
    '-vf', `fps=${FPS},scale=1920:1080:flags=lanczos,format=yuv420p,tpad=stop_mode=clone:stop_duration=2`, '-frames:v', String(frames),
    '-c:v', 'libx264', '-preset', 'slow', '-crf', '16', '-an', clip]);
  const real = frames / FPS;
  const events = take.events.map((e) => ({ ...e, t: at + (e.t - t0 - head) })).filter((e) => e.t >= at - 0.02 && e.t < at + real);
  timeline.push({ name, start: at, length: real, events });
  console.log(name.padEnd(8), at.toFixed(2).padStart(6), '+', real.toFixed(2));
  at += real;
}
writeFileSync(join(OUT, film.out.replace('.mp4', '.timeline.json')), JSON.stringify(timeline, null, 1));

const concat = join(CLIPS, 'all.txt');
writeFileSync(concat, timeline.map((c) => `file '${join(CLIPS, c.name + '.mp4')}'`).join('\n') + '\n');
const picture = join(CLIPS, 'picture.mp4');
ff(['-safe', '0', '-f', 'concat', '-i', concat, '-c', 'copy', picture]);

const wav = join(CLIPS, 'sound.wav');
(film.beats ? renderRush : renderAudio)(wav, at, timeline.flatMap((c) => c.events), timeline);

const final = join(OUT, film.out);
ff(['-i', picture, '-i', wav, '-map', '0:v', '-map', '1:a', '-c:v', 'copy', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', '-shortest', final]);
console.log('durée', at.toFixed(1), 's →', final, existsSync(final));
