# Vidéos teaser

Deux films : le teaser posé (`unifil-teaser.mp4`, environ 90 s, qui explique) et le teaser rapide (`unifil-rush.mp4`, environ 35 s, 128 BPM, qui donne envie de changer de logiciel). Aucun concurrent n'est nommé : le rapide vise « les vieux logiciels » en général.

Le teaser posé, tourné et monté automatiquement à partir de la version web locale. Aucun plan réel, aucune musique ni aucun son téléchargé : la bande son est synthétisée. Scénario : `docs/propositions/2026-12-16-video-teaser.md`.

## Refaire la vidéo

Prérequis : Node 20 ou plus, Chrome, `ffmpeg`, `sips` (macOS, pour l'image du PDF). Il faut aussi que la version web tourne (`pnpm dev:web`).

```bash
node --experimental-websocket video/tools/film.mjs
```

```bash
node video/tools/edit.mjs
```

Teaser rapide :

```bash
node --experimental-websocket video/tools/rush.mjs
```

```bash
node video/tools/edit.mjs rush
```

Résultats : `video/out/unifil-rush.mp4` et `video/out/unifil-teaser.mp4` (1920 × 1080, 30 i/s, environ 90 s). `video/out/` est généré et ignoré par git.

## Teaser v2

Plan : `docs/propositions/2026-12-16-teaser-v2.md` ; charte : `docs/propositions/2026-12-16-charte-video.md`. Les captures sont sans texte ; tout ce qui est mis en forme (cartons, fil, écrans partagés, zooms, sous-titres) est joué par la scène `video/stage/` et rendu image par image, donc pile sur le temps (118 BPM).

```bash
node --experimental-websocket video/tools/v2/shoot.mjs
```

```bash
node --experimental-websocket video/tools/v2/render.mjs
```

```bash
node --experimental-websocket video/tools/v2/render.mjs --vertical
```

Résultats : `video/out/unifil-teaser-v2.mp4` (1920 × 1080) et `video/out/unifil-teaser-v2-vertical.mp4` (1080 × 1920), 46,5 s à 124 BPM. `render.mjs 20-30` rend seulement ce passage, pour relire.

Pièges de la capture sur la démo : la molette agit sous le curseur (le placer sur le schéma avant de faire défiler) ; un circuit se retrouve par sa lettre, pas par son rang ; les circuits A à L sont dédiés (chauffage, four…) et une prise y lève une remarque, on dépose donc sur R et U à X.

## Outils

| Fichier | Rôle |
| --- | --- |
| `tools/browser.mjs` | Pilote d'un Chrome sans fenêtre (repris de `site/tools/cdp.mjs`) : curseur dessiné dans la page, gestes lissés, sous-titres et cartons rendus avec la police de l'application, enregistrement des images du compositeur avec leur heure |
| `tools/app.mjs` | Aides communes : sélecteurs de l'interface, ouverture d'un projet, boucle de prise |
| `tools/film.mjs` | Les douze plans du teaser posé, chacun avec sa préparation hors caméra et sa prise |
| `tools/rush.mjs` | Les onze plans du teaser rapide, réglés sur une horloge à 128 BPM (marque `beat0`) |
| `tools/edit.mjs` | Prises vers vidéo à 30 i/s, coupes (en secondes, ou en temps de musique pour le rapide), assemblage, mixage et export |
| `tools/audio.mjs` | Musiques synthétisées (100 BPM posée, 128 BPM avec montée et drop) et bruitages calés sur les gestes |
| `tools/explore.mjs` | Photographie une suite d'étapes, pour écrire un nouveau plan |

Un plan seul : `film.mjs drag` rejoue tout mais n'enregistre que `drag`. Il suffit ensuite de relancer `edit.mjs`.

## Pièges connus

- **La page se fige après un dépôt quand la fiche de la prise reste ouverte** : une prise de 10 s en a duré 113 s. `film.mjs` referme la fiche avant chaque geste (vu le 16 décembre 2026).
- **L'accueil change dès qu'un projet existe** : « Ouvrir l'exemple » disparaît. `film.mjs` vide le stockage du navigateur avant d'ouvrir l'exemple.
- **La molette déplace le plan sans zoomer** : pour zoomer, il faut Ctrl + molette (`wheel(…, { zoom: true })`).
