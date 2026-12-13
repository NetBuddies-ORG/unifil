# Journal des changements

Les changements notables du projet sont consignés ici. Le format suit l'esprit de [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) ; les versions ne sont considérées comme publiées qu'après une publication explicite.

## [0.1.0] — non publiée

Première entrée du journal : état courant du prototype, sans tag ni publication.

### Ajouté

- Application desktop Tauri et version web, avec un cœur Rust commun compilé aussi en WebAssembly.
- Modèle unique pour l'unifilaire et le plan de position, commandes annulables, règles RGIE référencées et export PDF.
- Import et export Trikker, fichiers `.unifil` versionnés, modèles de départ et projet de démonstration.
- Génération du contrat TypeScript depuis les types Rust ; vérification Svelte/TypeScript, parcours navigateur automatisé et budgets de performance du cœur dans la CI.
- Licence du code source original MIT ou Apache-2.0, avec notice OFL séparée pour la police Inter.

### Modifié

- La CI vérifie aussi le formatage et les avertissements Clippy ; `App.svelte` délègue désormais caméra, menu contextuel et rappel web à des modules/composants dédiés.
- Le zoom du schéma accélère progressivement quand on est loin, reste borné, et une mini-carte permet de retrouver une zone hors écran.