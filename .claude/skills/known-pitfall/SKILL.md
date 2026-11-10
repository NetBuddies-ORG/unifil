---
name: known-pitfall
description: Ajoute un piège connu (symptôme, cause, règle) au AGENTS.md de la zone concernée après la correction d'un bug. À utiliser après avoir corrigé un bug qui a coûté du temps, ou quand l'utilisateur dit « note ce piège », « ne refaisons pas cette erreur ».
argument-hint: "[description du bug]"
---

Bug : $ARGUMENTS (sinon le dernier bug corrigé dans cette session ; demander si ce n'est pas clair).

1. Trouver le `AGENTS.md` le plus proche des fichiers concernés (`crates/`, `ui/`, `src-tauri/`, sinon la racine) et sa section « Pièges connus ».
2. Vérifier qu'aucune entrée ne couvre déjà ce piège ; si c'est le cas, la compléter au lieu d'en ajouter une.
3. Écrire une entrée, trois lignes au plus :

   ```markdown
   - **<Titre court>** : <règle à l'impératif>. Sinon <conséquence observée> (vu sur <écran, test ou fichier>, <date absolue>).
   ```

4. La règle doit pouvoir se vérifier en lisant le code ; citer les noms exacts (fonction, fichier, option).
5. Si un test pouvait empêcher la récidive et n'existe pas, le proposer.

L'entrée part dans le même commit que la correction. Ne pas commiter soi-même.
