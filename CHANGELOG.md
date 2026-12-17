# Journal des changements

Les changements notables du projet sont consignés ici. Le format suit l'esprit de [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) ; les versions ne sont considérées comme publiées qu'après une publication explicite.

## [0.1.0] — non publiée

Première entrée du journal : état courant du prototype, sans tag ni publication.

### Ajouté

- Application desktop Tauri et version web, avec un cœur Rust commun compilé aussi en WebAssembly.
- Modèle unique pour l'unifilaire et le plan de position, commandes annulables, règles RGIE référencées et export PDF.
- Import et export Trikker, fichiers `.unifil` versionnés, modèles de départ et projet de démonstration.
- Génération du contrat TypeScript depuis les types Rust ; vérification Svelte/TypeScript, parcours navigateur automatisé et budgets de performance du cœur dans la CI.
- Aide de calcul dans la fiche d'un circuit : longueur de câble que son disjoncteur protège encore (RGIE 5.3.5.5 h), estimée, hypothèses affichées, jamais imprimée (`docs/adr/0051-aide-longueur-maximale-protegee.md`).
- Licence du code source original MIT ou Apache-2.0, avec notice OFL séparée pour la police Inter.

- Essai de l'installation, facultatif (lot 1) : à l'étape Installation, « Essayer l'installation » permet d'armer et de couper les différentiels et les disjoncteurs, d'appuyer sur leur bouton test et d'actionner les interrupteurs (simples, double allumage, va-et-vient avec intermédiaires, télérupteur, minuterie), sur le schéma et la vue Tableau. Les lampes allumées et ce qui est sous tension s'affichent, et un clic sur un élément éteint dit pourquoi. Rien n'est enregistré ni annulable, et l'essai ne vérifie pas la conformité (`docs/adr/0052-essai-de-l-installation.md`).

### Modifié

- Un seul projet d'exemple : « Projet d'exemple » (section Modèles, planche de l'accueil, visite sur desktop) ouvre le projet de démonstration « Rue de la Démo », au lieu d'une maison à part au cadre « Rue de l'Exemple ».
- Escaliers : une quatrième forme « Marches tournantes » (trois marches dans le coin au lieu du palier) et des tailles libres : 20 cm de large, une volée droite dès 10 cm, et dès 0 cm pour les volées d'un escalier qui tourne, qui commence ou finit alors sur son virage (format 29). L'escalier de la démonstration est refait : des marches tournantes au rez, une volée dans le couloir de l'étage (`docs/adr/0049-marches-tournantes-et-escaliers-de-toute-taille.md`).
- Sur le schéma, Ctrl + clic (Cmd + clic sur Mac) choisit plusieurs éléments, qui se glissent ou se suppriment ensemble en une étape (`MoveItems`, `DetachItems`, `RemoveItems`) ; Ctrl + glisser ne déplace plus la vue (`docs/adr/0048-choix-multiple-sur-le-schema.md`).
- Un tableau porte trois niveaux de différentiels (format 28) : l'import Trikker garde un 10 mA sous un 30 mA sous la tête, et le schéma le dessine sur une barre de plus (`docs/adr/0045-trois-niveaux-de-differentiels.md`).
- La CI vérifie aussi le formatage et les avertissements Clippy ; `App.svelte` délègue désormais caméra, menu contextuel et rappel web à des modules/composants dédiés.
- Le zoom du schéma accélère progressivement quand on est loin, reste borné, et une mini-carte permet de retrouver une zone hors écran.