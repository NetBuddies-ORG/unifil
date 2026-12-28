// Lit `notices.gen.txt` (tools/notices/notices.mjs) : la liste des logiciels, puis chaque texte de licence sous les noms de
// ceux qu'il couvre. Calcul pur, testé par `ui/e2e/licences.test.mjs` sur le fichier livré.

export interface Software {
  /** Le nom et la version, tels qu'écrits dans le fichier. */
  title: string;
  name: string;
  version: string;
  licence: string;
  source: string;
  texts: string[];
}

const RULE = '='.repeat(80);
const HEAD = new RegExp(`\\n\\n${RULE}\\n((?:.+\\n)+?)${RULE}\\n\\n`);

export function readNotices(file: string): Software[] {
  // Un `split` sur un motif à groupe : la liste, puis les noms et le texte en alternance.
  const [list, ...rest] = file.replace(/\r\n/g, '\n').split(HEAD);
  const all: Software[] = [...list.matchAll(/^(\S.*) — (.+)\n {2}(.+)$/gm)].map(([, title, licence, source]) => {
    const [, name, version = ''] = /^(.+?)(?: (\d\S*))?$/.exec(title)!;
    return { title, name, version, licence, source, texts: [] };
  });
  const byTitle = new Map(all.map((s) => [s.title, s]));
  for (let i = 0; i < rest.length; i += 2) {
    for (const title of rest[i].trimEnd().split('\n')) byTitle.get(title)?.texts.push(rest[i + 1].trimEnd());
  }
  return all;
}
