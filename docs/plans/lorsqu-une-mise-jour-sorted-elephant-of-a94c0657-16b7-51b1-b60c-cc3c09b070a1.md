# Lien de téléchargement de la nouvelle version

## Contexte
Quand une mise à jour est trouvée, `UpdatePanel` n'affiche que « Notes de version ». Adrien veut un lien direct vers l'installeur (le paquet). Le gestionnaire lit déjà les fichiers de la release (`ReleaseInfo.assets`, liens filtrés sur `https://github.com/Bergamof/hubergamof/releases/download/`, `update/source.rs`) mais ne les transmet pas à l'interface. Utile surtout quand l'installation automatique n'est pas possible (`installSupport: unpackaged`), mais proposé dans tous les cas.

## Choix
- **Contrat** (`crates/protocol/src/update.rs`) : `UpdateStatus::Available` gagne `downloads: Vec<PackageDownload>` ; `PackageDownload { format: PackageKind, fileName, url, recommended: bool }`, `PackageKind` = `deb | pacman` (types fermés, pas de chaîne libre). Liste vide si la release n'a pas de paquet reconnu → l'UI garde seulement les notes.
- **Recommandé** : le format du paquet installé (`Installed.installed_format()`, déjà utilisé par `system_installer` dans `main.rs`), qu'il y ait le socket de l'assistant ou non. Inconnu (installé depuis les sources) → aucun recommandé, les deux liens sont proposés avec leur cible (« Ubuntu/Debian (.deb) », « Manjaro/Arch (.pkg.tar.zst) »).
- **Gestionnaire** :
  - `update/package.rs` : `PackageFormat::ALL` et réutilisation de `file_name(version)` pour retrouver, parmi `release.assets`, le paquet exact de chaque format (nom attendu, jamais un nom libre → pas de lien vers autre chose qu'un paquet de cette version).
  - `UpdateParts` gagne `package_format: Option<PackageFormat>` ; `checker.rs` construit `downloads` au moment de publier `Available` (fonction pure `downloads_for(&ReleaseInfo, Option<PackageFormat>)`, recommandé en premier).
  - `main.rs` : `system_update_parts` passe `Installed.installed_format()` (appel bloquant déjà fait au démarrage, à faire une fois et partager avec `system_installer`) ; `--demo` : `Some(Deb)` et `SimulatedReleases::announcing` fournit des assets simulés (liens `…/releases/download/vX.Y.Z/…`) pour que l'UI e2e les affiche.
- **UI** (`UpdatePanel.svelte`) : sous « Version X disponible », bouton-lien principal « Télécharger l'installeur (.deb) » vers le paquet recommandé (`download` + `rel="noopener noreferrer"`, https vérifié côté page comme pour les notes) ; s'il n'y a pas de recommandé, un lien par format avec sa distribution ; libellés dans `deck/update-labels.ts`. Le lien reste visible quand l'installation automatique existe (secondaire à côté de « Mettre à jour maintenant ») et après `installFailed` (repli manuel : `InstallFailed` ne porte pas les liens → les garder via le dernier `Available` dans `DeckState`, ou plus simple : ajouter `downloads` aussi à `InstallFailed`). Retenu : `downloads` aussi dans `InstallFailed`.
- Sécurité : aucun nouvel accès réseau du gestionnaire ; liens déjà restreints au préfixe des releases du projet ; rien d'exécuté. Pas de passage de `cerbere` nécessaire au-delà d'un contrôle rapide ; `gardien-du-phare` pour le panneau.

## Étapes
1. Contrat + `make gen-types` + tests de sérialisation (`crates/protocol/tests/messages.rs`).
2. `package.rs` / `checker.rs` / `source.rs` (simulé) / `main.rs` + tests unitaires : paquet trouvé, absent, nom piégé (`../`, autre version) ignoré, recommandé en premier, `InstallFailed` garde les liens.
3. UI : `UpdatePanel`, `update-labels.ts`, specs navigateur (recommandé seul, deux liens sans format, liste vide, lien non https écarté), e2e démo (`ui/e2e/`) : le lien pointe vers le `.deb`.
4. Docs : `docs/release.md` (§ mises à jour), `CHANGELOG.md`, `CLAUDE.md` si besoin ; revue `gardien-du-phare`.
5. Branche `claude/feat/update-download-link`, PR avec note de version « Lien direct vers l'installeur de la nouvelle version », suivi de la CI jusqu'au vert.

## Vérification
- `make check` (lint, tests, couverture, contrat TS à jour), `make test-e2e`.
- `make dev` : la page `/application/mises-a-jour` en démo affiche « Télécharger l'installeur (.deb) » vers `…/releases/download/v…/hubergamof_…_amd64.deb`.
- CI verte sur le dernier commit poussé.
