# ADR 0031 — Le plan accepte des images et des zones de couleur, imprimées sous les symboles

- Date : 13 décembre 2026.
- Statut : réalisé et vérifié en local.
- Remplace : rien.
- Complète : [ADR 0018](0018-fond-de-plan.md) (fond de plan, jamais imprimé), [ADR 0017](0017-meubles-escaliers-et-sens-des-portes.md) (meubles), [ADR 0029](0029-export-trikker.md) (export vers Trikker), [ADR 0004](0004-pdf-vectoriel.md) (PDF).

## Contexte

Le 13 décembre 2026, le porteur a comparé Unifil à un dossier professionnel fait avec Trikker 2.0.2.0. Le plan de ce dossier porte 9 images (`Figuur`, toutes en PNG) et 11 zones colorées à demi transparentes (`Vlak`, `Transparantie="50"`). Unifil n'avait qu'un fond de plan, qui sert à décalquer et n'est jamais imprimé. Le porteur a demandé que les images et les zones soient imprimées (« Oui, imprimées »).

## Décision

- **Deux nouveaux éléments du niveau** (format 20) : `Floor.images` (`PlanImage` : clé de l'image, taille en pixels, centre, largeur en cm, angle, retournement) et `Floor.zones` (`Zone` : centre, largeur, profondeur, angle, couleur). Ils sont absents du fichier quand ils sont vides. Un fichier de format 19 qui en contiendrait est refusé (`migrate::to_20`).
- **L'image suit la règle du fond de plan** : elle n'entre jamais dans le document ni dans la vue. Le niveau la nomme par sa clé, le moteur la garde (`Engine.pictures`), le fichier l'écrit dans `pictures`, et elle est vérifiée par `picture::check`. Seul le moteur pose une image (`Request::Image` → `Command::AddImage`, jamais lu d'une requête).
- **JPEG seulement** pour une image du plan : le PDF l'écrit telle quelle (`/DCTDecode`, en hexadécimal pour rester en ASCII), sans la décoder. L'interface convertit toute image en JPEG sur fond blanc et la réduit à 1 600 px sur son grand côté (`picture.ts`).
- **La hauteur suit l'image** : seule la largeur se règle (20 cm à 30 m), et la hauteur calculée doit rester dans les mêmes bornes.
- **Une liste fixe de cinq couleurs** (`plan::ZONE_COLORS` : jaune, bleu, vert, rouge, gris), assez claires pour que les symboles restent lisibles. Une zone est imprimée avec une opacité de 50 % (`/ca 0.5`). Images puis zones passent sous les murs et les symboles.
- **Imprimées et comptées dans le cadrage** de la feuille (`plan::bounds_with`), contrairement au fond. Une feuille de plan ne s'imprime que si un symbole est posé sur le niveau, comme avant.
- **Aucune valeur électrique** : une image ou une zone n'a ni repère ni légende, et ne compte dans aucune règle RGIE.
- **Export vers Trikker** : `Figuur` (avec `Gespiegeld="Ja"` si l'image est retournée) et `Vlak` (`Transparantie="50"`, `KleurAsInt` en ARGB signé). Une image JPEG est signalée (`image_jpeg`) : toutes les images vues dans un fichier de Trikker étaient en PNG.

## Alternatives écartées

- Imprimer le fond de plan : un plan scanné porte souvent le cartouche d'un autre dossier (ADR 0018).
- Accepter le PNG dans le PDF : il faudrait le décoder et le recompresser (une dépendance ou un décodeur à écrire) ; un JPEG s'écrit tel quel.
- Une couleur libre : une couleur foncée cacherait les symboles, et une liste courte suffit aux usages vus (volumes, terrasses).

## Vérification

- `cargo test -p core-model` : 220 tests, dont `a_picture_and_a_zone_laid_on_the_plan_are_printed_and_kept_in_the_file` (pose, réglages, refus, PDF, fichier, annulation, refus d'une pose venue d'une requête) et `a_format_19_file_opens_as_it_was_and_cannot_hold_what_only_format_20_writes`.
- PDF imprimé depuis un vrai JPEG et ouvert avec PDFKit (macOS) : image tournée de 90° et zone bleue à demi transparente, sous les murs.
- `pnpm build:web` réussi. L'écran du plan n'a pas été vérifié à la main (glisser, retourner, couleurs).

## Conséquences

- `crates/AGENTS.md` : la règle du fond de plan vaut aussi pour les images du plan, et seul le fond n'est jamais imprimé.
- Le web garde les images posées dans IndexedDB comme les fonds (`bridge.ts`, `shownPictures`).
- Reste ouvert : l'import de ces éléments depuis Trikker ([ADR 0030](0030-import-trikker.md)) ; la conversion PNG → JPEG à l'export Trikker, si Trikker refuse le JPEG.
