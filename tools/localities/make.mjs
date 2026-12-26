// Écrit `ui/src/lib/localities.gen.json` : les codes postaux et localités de Belgique proposés à la frappe
// (docs/adr/0056-localites-belges.md). Relancé à la main, jamais par la construction ni par l'application :
//
//   1. télécharger https://download.geonames.org/export/zip/BE.zip (GeoNames, CC BY 4.0) et en extraire BE.txt ;
//   2. node tools/localities/make.mjs <chemin de BE.txt>
//
// GeoNames ne donne qu'un nom par lieu, parfois pas celui de sa région linguistique. `NAMES` le corrige et ajoute le nom
// dans l'autre langue, pour la recherche. Chaque ligne doit trouver son lieu dans le fichier, sinon rien n'est écrit.
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const OUT = fileURLToPath(new URL('../../ui/src/lib/localities.gen.json', import.meta.url));

/** « nom dans GeoNames = nom à écrire ~ autre nom ». Sans « = », le nom de GeoNames est gardé. */
const NAMES = `
Antwerpen ~ Anvers
Gent ~ Gand
Brugge ~ Bruges
Leuven ~ Louvain
Mechelen ~ Malines
Kortrijk ~ Courtrai
Aalst ~ Alost
Oostende ~ Ostende
Ieper ~ Ypres
Tongeren ~ Tongres
Sint-Truiden ~ Saint-Trond
Dendermonde ~ Termonde
Oudenaarde ~ Audenarde
Roeselare ~ Roulers
Veurne ~ Furnes
Diksmuide ~ Dixmude
Tienen ~ Tirlemont
Vilvoorde ~ Vilvorde
Halle ~ Hal
Lier ~ Lierre
Geraardsbergen ~ Grammont
Nieuwpoort ~ Nieuport
De Panne ~ La Panne
Menen ~ Menin
Sint-Niklaas ~ Saint-Nicolas
Koksijde ~ Coxyde
Wervik ~ Wervicq
Renaix = Ronse ~ Renaix
Rhode-Saint-Genèse = Sint-Genesius-Rode ~ Rhode-Saint-Genèse
Biévène = Bever ~ Biévène
Messines = Mesen ~ Messines
Fourons = Voeren ~ Fourons
Fouron-Saint-Martin = Sint-Martens-Voeren ~ Fouron-Saint-Martin
Fouron-Saint-Pierre = Sint-Pieters-Voeren ~ Fouron-Saint-Pierre
Fouron-Le-Comte = 's-Gravenvoeren ~ Fouron-le-Comte
Mouland = Moelingen ~ Mouland
Helchin = Helkijn ~ Helchin
Espierres = Spiere ~ Espierres
Espierres-Helchin = Spiere-Helkijn ~ Espierres-Helchin
Liège ~ Luik
Namur ~ Namen
Mons ~ Bergen
Tournai ~ Doornik
Nivelles ~ Nijvel
Wavre ~ Waver
Ath ~ Aat
Soignies ~ Zinnik
Braine-l'Alleud ~ Eigenbrakel
Braine-le-Comte ~ 's-Gravenbrakel
Braine-le-Château ~ Kasteelbrakel
Tubize ~ Tubeke
Jodoigne ~ Geldenaken
Huy ~ Hoei
Waremme ~ Borgworm
Visé ~ Wezet
Arlon ~ Aarlen
Bastogne ~ Bastenaken
Lessines ~ Lessen
Enghien ~ Edingen
Petit-Enghien ~ Lettelingen
La Hulpe ~ Terhulpen
Beauvechain ~ Bevekom
Silly ~ Opzullik
Limbourg ~ Limburg
Grez-Doiceau ~ Graven
Ittre ~ Itter
Hannut ~ Hannuit
Genappe ~ Genepiën
Flobecq ~ Vloesberg
Ellezelles ~ Elzele
Mouscron ~ Moeskroen
Comines ~ Komen
Comines-Warneton ~ Komen-Waasten
Warneton ~ Waasten
La Calamine = Kelmis ~ La Calamine
Butgenbach = Bütgenbach ~ Butgenbach
Bullange = Büllingen ~ Bullange
Amblève = Amel ~ Amblève
Saint-Vith = Sankt Vith ~ Saint-Vith
Schoenberg = Schönberg ~ Schoenberg
Bruxelles ~ Brussel
Laeken ~ Laken
Schaerbeek ~ Schaarbeek
Ixelles ~ Elsene
Saint-Gilles ~ Sint-Gillis
Molenbeek-Saint-Jean ~ Sint-Jans-Molenbeek
Berchem-Sainte-Agathe ~ Sint-Agatha-Berchem
Woluwe-Saint-Pierre ~ Sint-Pieters-Woluwe
Auderghem ~ Oudergem
Watermael-Boitsfort ~ Watermaal-Bosvoorde
Uccle ~ Ukkel
Forest ~ Vorst
Woluwe-Saint-Lambert ~ Sint-Lambrechts-Woluwe
Saint-Josse-Ten-Noode = Saint-Josse-ten-Noode ~ Sint-Joost-ten-Node
Neder-Over-Heembeek ~ Neder-Over-Heembeek`;

/** Un lieu écrit deux fois sous le même code : la seconde écriture part. */
const DROP = new Set(['7780 Komen', '7780 Komen-Waasten', '5621 Thy-Le-Baudouin']);
/** Un nom porté aussi par un village d'ailleurs : la ligne de `NAMES` ne vaut que pour ce code. */
const ONLY = { Halle: '1500', Aalst: '9300', 'Saint-Gilles': '1060', Forest: '1190', Bruxelles: '1000', Mons: '7000', Limbourg: '4830' };

const tidy = (name) => name.replace(/^'s /, "'s-").replace(/-(Au|De|La|Le|Lez|Sur)(?=-)/g, (m) => m.toLowerCase()).replace(/-([DL])'/g, (m) => m.toLowerCase());
const names = new Map(NAMES.trim().split('\n').map((l) => {
  const [head, other] = l.split(' ~ ');
  const [from, to = from] = head.split(' = ');
  return [from, { to, other, used: false }];
}));

const file = process.argv[2];
if (!file) throw new Error('Usage : node tools/localities/make.mjs <BE.txt>');
const byCode = {};
const dropped = new Set();
for (const row of readFileSync(file, 'utf8').split(/\r?\n/).filter(Boolean)) {
  const [country, code, name, , , , , area] = row.split('\t');
  if (country !== 'BE' || !/^\d{4}$/.test(code) || !/^[\p{L}'’() .-]{2,60}$/u.test(name)) throw new Error(`Ligne inattendue : ${row}`);
  if (DROP.has(`${code} ${name}`)) { dropped.add(`${code} ${name}`); continue; }
  const known = names.get(name);
  const mine = known && (!ONLY[name] || ONLY[name] === code) ? known : null;
  if (mine) mine.used = true;
  const to = mine ? mine.to : tidy(name);
  // Le chef-lieu d'arrondissement d'abord, puis l'ordre alphabétique.
  const chief = area.replace(/^Arrondissement (de |d')?/, '').split('-').includes(name);
  (byCode[code] ??= []).push({ text: mine && mine.other !== to ? `${to}~${mine.other}` : to, chief });
}
const lost = [...[...names].filter(([, v]) => !v.used).map(([k]) => k), ...[...DROP].filter((d) => !dropped.has(d))];
if (lost.length) throw new Error(`Introuvable dans le fichier : ${lost.join(', ')}`);

const order = new Intl.Collator('fr').compare;
const lines = Object.entries(byCode).sort(([a], [b]) => (a < b ? -1 : 1))
  .map(([code, list]) => `${JSON.stringify(code)}:${JSON.stringify(list.sort((a, b) => b.chief - a.chief || order(a.text, b.text)).map((l) => l.text))}`);
writeFileSync(OUT, `{\n${lines.join(',\n')}\n}\n`);
console.log(`${OUT} : ${lines.length} codes, ${Object.values(byCode).flat().length} localités.`);
