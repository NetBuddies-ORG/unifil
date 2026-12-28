# Signaler une faille de sécurité

Merci de prendre le temps de signaler un problème. **N'ouvrez pas d'issue publique pour une faille** : elle serait lisible par tous avant d'être corrigée.

## Comment la signaler

- De préférence par le bouton **« Report a vulnerability »** de l'onglet **Security** du dépôt : le signalement reste privé entre vous et les mainteneurs.
- Ou par e-mail à alexian.moins@outlook.com, avec « Sécurité » dans l'objet.

Dites ce que vous avez trouvé, comment le reproduire, la version ou le commit concerné, et ce qu'un attaquant pourrait en faire. Un fichier `.unifil` de démonstration aide beaucoup ; n'envoyez jamais le projet d'un vrai client.

## Ce qui suit

- Une réponse sous 7 jours pour dire que le signalement est reçu.
- La correction, puis une publication qui vous cite si vous le souhaitez.
- Unifil est un projet gratuit, porté par des bénévoles : il n'y a pas de prime.

## Ce qui est concerné

- Le cœur Rust (`crates/`), y compris la lecture d'un fichier `.unifil` ou d'une copie de secours : un document chargé est une donnée non fiable.
- L'interface (`ui/`) : injection de HTML ou de SVG à partir d'un document.
- L'application desktop (`src-tauri/`) : permissions Tauri, accès aux fichiers, accès au réseau (l'application ne doit en avoir aucun, `docs/adr/0006-sans-reseau.md`).
- La version web en ligne et le site vitrine : en-têtes de sécurité, politique de contenu.
- La chaîne de construction : workflows, dépendances, installeurs.

Seule la dernière version publiée est corrigée.

## Ce qui n'est pas une faille

- Les avertissements de Windows (SmartScreen) et de macOS (Gatekeeper) à l'installation : les installeurs ne sont pas encore signés, c'est connu.
- Une règle RGIE fausse ou absente : c'est un problème de contenu, à signaler par une issue « Règle RGIE ».
