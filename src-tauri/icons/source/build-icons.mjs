// Régénère les icônes de l'application à partir des trois dessins de ce dossier : `pnpm icons` depuis la racine.
//
// - icon.svg : le dessin, pleine surface (Windows, Linux, fenêtres).
// - icon-small.svg : le même dessin aux traits épaissis, pour 24 px et moins (16 et 24 px de icon.ico et du favicon).
// - icon-macos.svg : le dessin dans la grille d'Apple (824 px sur 1024, marge transparente), pour icon.icns.
//
// Le dessin de l'accueil (ui/src/lib/Home.svelte) reprend icon.svg : le modifier en même temps.
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const icons = dirname(here);
const root = join(icons, '..', '..');
const tmp = mkdtempSync(join(tmpdir(), 'unifil-icons-'));
const SMALL_MAX = 24;

const generate = (name) => {
  const out = join(tmp, name);
  execFileSync('pnpm', ['exec', 'tauri', 'icon', join(here, `${name}.svg`), '-o', out], { cwd: root, stdio: 'ignore' });
  return out;
};

// Fichier .ico : entrées PNG, chacune prise dans le jeu voulu selon sa taille.
const readIco = (file) => {
  const d = readFileSync(file);
  return Array.from({ length: d.readUInt16LE(4) }, (_, i) => {
    const e = 6 + 16 * i;
    const size = d[e] || 256;
    return { size, data: d.subarray(d.readUInt32LE(e + 12), d.readUInt32LE(e + 12) + d.readUInt32LE(e + 8)) };
  });
};
const writeIco = (file, entries) => {
  const head = Buffer.alloc(6 + 16 * entries.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(entries.length, 4);
  let offset = head.length;
  entries.forEach(({ size, data }, i) => {
    const e = 6 + 16 * i;
    head[e] = head[e + 1] = size >= 256 ? 0 : size;
    head.writeUInt16LE(1, e + 4);
    head.writeUInt16LE(32, e + 6);
    head.writeUInt32LE(data.length, e + 8);
    head.writeUInt32LE(offset, e + 12);
    offset += data.length;
  });
  writeFileSync(file, Buffer.concat([head, ...entries.map((e) => e.data)]));
};

try {
  const full = generate('icon');
  const small = generate('icon-small');
  const macos = generate('icon-macos');

  const PNG = [
    '32x32.png', '64x64.png', '128x128.png', '128x128@2x.png', 'icon.png', 'StoreLogo.png',
    'Square30x30Logo.png', 'Square44x44Logo.png', 'Square71x71Logo.png', 'Square89x89Logo.png',
    'Square107x107Logo.png', 'Square142x142Logo.png', 'Square150x150Logo.png', 'Square284x284Logo.png',
    'Square310x310Logo.png',
  ];
  for (const f of PNG) copyFileSync(join(full, f), join(icons, f));
  copyFileSync(join(macos, 'icon.icns'), join(icons, 'icon.icns'));

  // Traits épaissis jusqu'à 24 px seulement : à 32 px, le dessin d'origine se lit mieux.
  const smallIco = readIco(join(small, 'icon.ico'));
  const fullIco = readIco(join(full, 'icon.ico'));
  const pick = (e) => (e.size <= SMALL_MAX ? smallIco.find((s) => s.size === e.size) : e);
  writeIco(join(icons, 'icon.ico'), fullIco.map(pick));
  // Favicon de la version web : le navigateur choisit 16 ou 32 px selon l'écran.
  writeIco(join(root, 'ui', 'public', 'favicon.ico'), fullIco.filter((e) => [16, 32, 48].includes(e.size)).map(pick));
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
