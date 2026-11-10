---
name: new-adr
description: Rédige une décision d'architecture numérotée (ADR) dans docs/adr/ et la relie aux ADR et guides concernés. À utiliser quand une décision durable est prise (technologie, format de fichier, contrat du cœur, retrait d'un composant, règle de sécurité) ou quand l'utilisateur dit « documente cette décision ».
argument-hint: "<titre de la décision>"
---

Décision : $ARGUMENTS

1. Lister `docs/adr/` ; le numéro est le plus élevé + 1, sur quatre chiffres. Nom de fichier court, en minuscules avec des tirets (`0003-format-de-fichier.md`).
2. Lire les ADR sur le même sujet : le nouveau les **remplace** ou les **complète** ; mettre à jour leur statut (« remplacé par ADR NNNN ») si besoin.
3. Rédiger l'ADR en français à partir du gabarit [docs/adr/0000-template.md](../../../docs/adr/0000-template.md). Contexte chiffré, décision sous forme de règles applicables, alternatives écartées avec leur raison, vérification (distinguer vérifié en local et publié), conséquences pour les deux cibles.
4. Si la décision crée une règle pour les agents, l'ajouter au `AGENTS.md` concerné avec un lien vers l'ADR.
5. Écrire « réalisé » ou « publié » seulement si c'est vérifié ; sinon « décidé » ou « proposé ».

Montrer l'ADR à l'utilisateur. Ne pas commiter.
