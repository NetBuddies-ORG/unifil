# Charte vidéo d'Unifil

Proposition du 16 décembre 2026, à valider. Elle fige la direction artistique de toutes les vidéos à venir. Elle reprend ce qui a plu dans le teaser posé (`video/out/unifil-teaser.mp4`) et le système visuel du site (`site/src/style.css`, lui-même tiré de `ui/src/app.css`). Le teaser rapide du même jour (jaune, capitales, graisse 900, mots qui tournent) en sort : il est hors charte.

## 1. Principe

**L'application est la star, la mise en scène reste discrète.** Le dynamisme vient du montage (coupes sur le temps, zooms caméra, vitesse), pas de la couleur ni d'effets de texte. Un mouvement n'est là que s'il montre quelque chose : un dépôt, une mise à jour, un lien entre deux vues.

## 2. Couleurs

Ce sont les couleurs du site, rien d'autre.

| Rôle | Valeur | Usage |
| --- | --- | --- |
| Fond des cartons | `#0b1220` | Le fond sombre du site. Remplace le `#0f172a` du premier teaser, trop proche pour justifier deux couleurs |
| Encre sur fond sombre | `#e8edf7` | Titres des cartons |
| Texte second sur fond sombre | `#a3aec3` | Sous-titres des cartons |
| Bleu | `#2f62e6` sur fond sombre, `#1f55d6` sur fond clair | Le fil, les mots mis en avant, l'anneau de clic. Un seul bleu par image |
| Bleu clair | `#9db8ff` | Un mot accentué dans un titre sur fond sombre |
| Quadrillage | `rgba(157, 184, 255, .07)` sur sombre, `rgba(17, 24, 39, .055)` sur clair | Papier quadrillé derrière les cartons et les compositions, comme sous les illustrations du site |
| Pastille de sous-titre | `rgba(11, 18, 32, .88)` | Fond des sous-titres posés sur l'application |
| Alerte | `#f0b14a` sur sombre, `#b26a00` sur clair | Seulement pour une remarque RGIE, jamais en décor |

Interdits : le jaune, le rouge en décor, les dégradés, le néon.

## 3. Typographie

- **Une seule police : Inter** (Inter Variable sur le site, Inter dans l'application, licence OFL).
- **Titre de carton :** graisse 750, 84 à 120 px sur une image de 1080 px de haut, interlignage 1,05, approche `-0.035em`. Phrase normale, jamais en capitales.
- **Sous-titre de carton :** graisse 500, 30 à 36 px, couleur texte second.
- **Sous-titre sur l'application :** graisse 700, 34 px, blanc dans la pastille sombre, coins de 14 px, en bas à gauche à 56 px des bords. Une ligne, deux au plus ; seconde ligne en 500, 20 px, opacité 0,75. C'est le style du premier teaser, gardé tel quel.
- **Mot accentué :** même graisse, couleur bleu clair (sur sombre) ou bleu (sur clair). Jamais de surlignage plein.
- Ponctuation française : espaces fines insécables avant `? ! : ;`, apostrophe typographique `’`.

## 4. Le fil

Le motif propre à Unifil, repris du site : un trait bleu de 6 px (à 1080 px de haut), extrémités arrondies, qui se trace comme un câble.

- Il ouvre le film : il se trace et dessine le logo.
- Il relie les plans : une transition sur deux, le fil traverse l'image et la caméra le suit jusqu'au plan suivant.
- Il souligne : sous le mot accentué d'un carton, il se trace en 400 ms.
- Il se termine toujours sur un point (le « contact »), un disque bleu de 14 px qui pulse une fois.

## 5. Mouvement

- **Une seule courbe :** `cubic-bezier(.2, .8, .2, 1)` (sortie rapide, arrivée douce). Durées : 250 ms pour un mot, 400 à 600 ms pour une entrée ou un zoom, 900 ms au plus.
- **Zoom caméra (punch-in) :** de 1 à 1,6 au plus, centré sur l'action, en 500 ms. Jamais pendant un geste.
- **Accélération :** une action réelle peut passer à 2 ou 3 fois sa vitesse, jamais l'interface au repos. Le curseur reste lisible.
- **Coupe :** franche, sur le temps de la musique. Le fondu est réservé à l'entrée et à la sortie du film.
- **Écran partagé :** deux ou quatre vues de l'application dans des cadres à coins de 10 px, filet de 1 px `#223049`, espacés de 24 px sur le fond quadrillé.
- **Interdits :** rotation, rebond, tremblement, flash blanc, texte qui grossit en claquant.

## 6. Curseur et gestes

- Curseur flèche noire, contour blanc, ombre légère (celui du premier teaser).
- Anneau bleu au clic, 44 px, qui s'efface en 450 ms.
- Gestes courbes et lissés ; un dépôt se termine par une courte pause avant le relâché.

## 7. Son

- **Musique synthétisée** par `video/tools/audio.mjs` : aucune banque, aucune licence. Le même instrumentarium que le premier teaser (pad, pincé, basse ronde), à un tempo qui dépend du film. 100 BPM pour expliquer, 124 BPM en majeur pour donner envie. Les gestes filmés sont recalés pour tomber sur les temps.
- **Une famille de bruitages :** « clic » feutré pour un dépôt (le même sur le schéma et sur le plan), « tic » pour une case ou un mot, note de résolution quand une remarque RGIE disparaît, accord final sur le logo. Les bruitages restent 12 à 18 dB sous la musique.
- Pas de voix off. Le film se comprend sans le son.
- Volume final autour de −14 LUFS, crête sous −1 dB.

## 8. Cadre technique

1920 × 1080, 30 images par seconde, H.264 avec audio AAC à 192 kb/s. Version 1080 × 1920 tirée des mêmes plans quand un film est prévu pour les réseaux : l'application y est une vignette de 900 × 1050 px (à sa taille réelle, jamais agrandie au-delà), le sous-titre est au-dessus d'elle en 46 px, et rien d'important ne se trouve dans les 400 px du bas, les 200 du haut ni les 120 de droite, couverts par l'interface d'Instagram et de TikTok. Aucun plan réel : captures de l'application, du PDF qu'elle produit, et cartons.

## 9. Ton des textes

- On parle à l'électricien ou au rénovateur, au vous, en phrases courtes. **Il est l'auteur, Unifil fait le travail fastidieux.** Exemple : « Vous êtes électricien. Pas dessinateur. »
- Rien au présent qui n'existe pas dans l'application, rien qui promette la conformité ou l'acceptation par un organisme, aucun concurrent nommé (mêmes règles que le site, `site/AGENTS.md`).
- Un fait vérifiable vaut mieux qu'un adjectif : « 31 circuits », « 16 feuilles », « article 5.3.5.2 b », plutôt que « puissant » ou « révolutionnaire ».
