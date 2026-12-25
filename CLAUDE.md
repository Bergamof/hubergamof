# HuBergamof

Gestionnaire de Stream Deck (cible : Stream Deck+, toute la gamme par conception) et de périphériques (souris Logitech MX, casque Sony) pour Linux : modules, rubriques de réglage du poste, interface web locale synchronisée en temps réel.

## Stack
- Gestionnaire : Rust 1.99.1 (édition 2024), tokio, axum (HTTP + WebSocket), `elgato-streamdeck`/`hidapi`, `zbus` 6 (D-Bus, tray maison), `bollard`, `image` + `resvg`, `reqwest` + `ed25519-dalek` (mises à jour), `ts-rs`, `rust-embed`.
- Interface : SvelteKit 3 (`adapter-static`), Svelte 5, Vite 8, Tailwind 4, TypeScript 6 (TS 7 exclu par svelte-check et typescript-eslint), pnpm 12 (Corepack), Node 24 LTS ; ESLint 10 + Prettier 3, Vitest 5 (dont mode navigateur), Playwright.
- Persistance : fichiers JSON sous `config/`, pas de base de données. Déploiement : un seul binaire (UI embarquée), service utilisateur systemd + règle udev, paquets `.deb` et pacman.
- Versions épinglées dans `rust-toolchain.toml`, `.nvmrc`, `ui/package.json` (`packageManager` avec son empreinte sha512, `engines`), lues par la CI ; toute montée de version y est faite avec le `Dockerfile` (et le README si la démarche change), dans le même commit. pnpm : `corepack use pnpm@<version>` depuis `ui/`. Activation et prérequis système : voir le README.

## Commandes (`make help` liste tout)
- Tout vérifier : `make check` (branche, lint, scripts, tests et planchers de couverture, contrat TS, versions, cargo-deny)
- Lint/format : `make lint` / `make fmt`
- Tests : `make test` ; un seul : `cargo test -p <crate> <nom>` ou `pnpm -C ui test -- <fichier>` (composants : `*.browser.spec.ts`) ; e2e : `make test-e2e` ; vrai Docker : `make test-docker`
- Couverture : `make coverage` ; planchers en cliquet (mesure − 2 points) : Rust dans le `Makefile`, UI dans `ui/vite.config.ts`, jamais baissés
- Types TS du contrat : `make gen-types` (aucun diff en CI)
- Build : `make build` ; lancement : `make dev` (`--demo` + serveur de dev UI), `make run` (matériel réel)
- Autres : `make deny`, `make lighthouse`, `make lint-workflows`, `make package`/`package-smoke` (Docker), `make install`. Release : `docs/release.md` (manuelle sur `main`).

## Contexte et outils MCP
- Connecteurs claude.ai coupés (`disableClaudeAiConnectors` dans `.claude/settings.json`) : sans usage ici, ils alourdiraient chaque tour ; outils MCP différés (`ENABLE_TOOL_SEARCH`). Sessions cloud et app desktop : connecteurs fournis par l'hôte, réglés côté claude.ai.
- Serveurs MCP du projet : aucun (pas de `.mcp.json`). Un nouveau besoin s'y ajoute avec l'accord d'Adrien, sans secret en clair (`${VAR}`).

## CI
- `.github/workflows/ci.yml` : sur chaque PR, push sur `main` et chaque semaine → `lint`, `test`, `contract`, `e2e`, `build`, `package`, `docker`, `docker-it`, `security`, `codeql` (alertes hautes ou critiques bloquantes ; un faux positif s'écarte dans GitHub), `lighthouse` → job `report` qui commente la PR. Toute nouvelle vérification va aussi dans les `needs` de `report`.
- Actions composites : `.github/actions/setup-rust|setup-ui` ; les jobs appellent les cibles du `Makefile`. Outils hors Dependabot (variables `env` du workflow et `LHCI_VERSION` du `Makefile`) : montés à la main.
- Dépôt public `Bergamof/hubergamof` ; `release.yml` : release manuelle.

## Équipe d'agents (`.claude/agents/`)
| Agent | Rôle | Modèle |
|---|---|---|
| Chef Bouillon (session principale) | seul développeur : code, CI/CD, docs, arbitrage | celui de la session |
| `gardien-du-phare` | UX & accessibilité (Lighthouse ≥ 90 A11y & Bonnes pratiques) | `sonnet` |
| `turbo-escargot` | performances | `sonnet` |
| `cerbere-le-paranoiaque` | sécurité & CVE | `opus` |
| `maniaque-du-plumeau` | architecture & clean code | `sonnet` |
| `capitaine-assertion` | stratégie de tests | `sonnet` |

Les spécialistes ne modifient aucun fichier : ils rendent des rapports que le chef suit. Pas de sous-agent de développement (décision d'Adrien, 2026-11-01).

## Méthode de travail
- Choix structurant non tranché, ou remise en cause d'un choix validé (périmètre, architecture, dépendance) : demander à Adrien.
- Plan demandé ou validé par Adrien : enregistré dans `docs/plans/`, exécuté à la suite sans replanifier.
- Boucle : le chef développe → rapports des seuls spécialistes concernés → corrections → nouvelle passe, jusqu'à zéro bloquant ou majeur. Recommandation contestable : le chef tranche et justifie ; enjeu significatif → Adrien.
- Réutiliser les spécialistes existants, jamais de suppression sans accord d'Adrien ; piège appris → `.claude/rules/` de la techno ou définition du spécialiste. `model:` toujours explicite, changé d'un cran seulement sur preuve et consigné dans `docs/decisions.md`.
- Contexte léger : filtrer les sorties de build et de tests.

## Définition de « done » (sauf indication contraire d'Adrien)
- Terminé quand toutes les CI déclenchées sont vertes sur le dernier commit poussé ; des tests locaux verts ne suffisent pas.
- Après chaque push : suivre les runs ; échec → cause racine, correction, nouveau push.
- Interdit sans accord d'Adrien : skipper un test, assouplir le lint, `continue-on-error`, supprimer un job, baisser un seuil (couverture, Lighthouse, sévérité CVE).
- Échec externe (flaky, infra) : une relance, puis signalement avec diagnostic. ~3 échecs sur le même problème : s'arrêter et exposer les pistes.
- CI inaccessible : « terminé localement, CI non vérifiée », jamais « done ». CI verte : annoncer la fin avec le lien du run et cesser de surveiller.

## Architecture
Détail (à lire avant de toucher au domaine concerné) : `docs/architecture.md`, `docs/modules.md`, `docs/integrations-desktop.md` (KWin, zbus, lancement), `docs/mouse-hidpp.md`, `docs/headset-sony.md`.
- `crates/protocol/` — contrat WebSocket, configurations et validation ; source unique, exportée en TS vers `ui/src/lib/generated/`.
- `crates/module-api/` — traits des modules (MPL-2.0, aucune dépendance GPL) ; `crates/modules/` — modules intégrés (audio, pomodoro, docker, intellij, claude, notifications, teams, devices).
- `crates/mouse/` (HID++ Logitech), `crates/headset/` (casque Sony sur RFCOMM via BlueZ).
- `crates/manager/` — binaire `hubergamof` : appareils, rendu, moteur de pages, serveur web (`127.0.0.1`), tray, configuration, `module_host`, souris et menu circulaire (`radial/`), casque, rubriques du poste (`machine/`), mises à jour.
- `ui/` — SvelteKit statique + extension Teams (`ui/teams-extension/`) ; `packaging/` — systemd, udev, paquets.
- Flux : appareil → `DeckBackend` → moteur de pages → module → rendu → appareil ; toute modification d'état est diffusée aux clients WebSocket.

## Modèle de domaine
Détail : `docs/architecture.md` § Modèle de domaine.
- `Device`/`DeviceConfig` (par deck) — accueil (instances de modules), molettes, bande, thème, verrouillage.
- `ModuleInstance` — fournit touche, pages, fonctions de molette, widget ; vit dans l'application (`config/modules.json`) ou dans un deck.
- `Page` → `Key` (image, libellé, `Action` | `OpenPage`) ; `NavState` par deck.
- `MouseConfig` (par souris), `RadialMenuConfig` (globale) ; `MachineConfig`, `GitConfig`, `SshConfig` (alias, Git, hôtes SSH).

## Décisions techniques
Journal daté : `docs/decisions.md` (y ajouter toute décision) ; sécurité et risques acceptés : `docs/security.md`. Structurantes :
- Un seul binaire : UI statique + WebSocket sur `127.0.0.1:7878`, `Host`/`Origin` stricts sans jeton de session ; pas d'API REST publique (routes HTTP internes).
- Appuis simulés refusés hors `--demo` : sur matériel réel, les actions viennent de l'appareil ; `--demo` ne touche ni matériel, ni réseau, ni système.
- Les modules vivent dans l'application, les périphériques et l'interface sont des vues (Docker et Notifications restent à migrer) ; pas de `.so`, chargement externe (WASM ou sous-processus) plus tard.
- Ordinateur verrouillé : deck inerte et serveur en refus, sauf exceptions déclarées (`docs/security.md`).
- Une seule connexion sortante : `api.github.com` (mises à jour, `--no-update-check`) ; installation par un assistant root qui vérifie la signature Ed25519.
- Teams : extension de navigateur + hôte natif, aucune connexion tierce.
- Icônes de modules : logos officiels. Dépôt public mais projet strictement personnel (ni usage commercial ni distribution prévus) : logos et schémas de souris sont conservés (Adrien, 2026-12-25).

## Pièges et conventions
Pièges propres à une techno : `.claude/rules/` (`rust`, `manager`, `modules`, `hardware`, `ui`, `ci-packaging`), chargés selon les fichiers touchés.
- `ui/src/lib/generated/` n'est jamais édité à la main ; retoucher un type du contrat ou sa rustdoc impose `make gen-types`.
- Le gestionnaire ne bloque jamais sa boucle d'appareil ; `Renderer` et `ConfigStore` sont synchrones (`spawn_blocking`).
- Un nouveau message du contrat qui agit est refusé ordinateur verrouillé par défaut (`acts`, `server/session.rs`).
- Session cloud : installer `libudev-dev` et Node 24 ; Playwright attend `chromium-1259` et `chromium_headless_shell-1259` (liens vers `/opt/pw-browsers`).
- Requêtes vers des API publiques : User-Agent générique, jamais d'information personnelle.

## État du projet
Versions publiées : `CHANGELOG.md` et les releases GitHub. Socle, Stream Deck, souris, casque, rubriques du poste, mises à jour et interface refondue sont livrés. Reste :
- Migrer Docker (hôte multi-instances à concevoir) et Notifications (centre de notifications) vers l'application.
- À valider sur le vrai matériel : Stream Deck+ (latence des molettes, appui long contextuel, lisibilité du cadre, extinction au verrouillage, lanceur), casque (égaliseur et module), menu et vibrations de Teams, formes d'onde haptiques, persistance de la sensibilité, extension Teams dans Brave (sonnerie, sélecteurs), mises à jour automatiques sur un poste installé.
- Idées en attente : tableau filtrable des hôtes SSH, gestion des clés SSH, interrupteur « tout le module » des vibrations, sonnerie et noms des non lus Teams par D-Bus.
- Reportés : déduplication des images du `liveState`, écritures d'une frame en lot, hotplug udev, registre des modules vers le gestionnaire, Semgrep, `hubergamof open` arrêtant l'attente quand l'unité est `failed`.
- Ouvert : option `--bind` pour le conteneur ? Non par défaut ; à rouvrir avec un jeton de session si un usage réel l'exige.

## Licence
GPL-3.0-or-later ; `crates/module-api` sous MPL-2.0. Tout nouveau fichier et toute dépendance restent compatibles (`cargo deny`).

## Code et Git
- Clean code : nommage explicite, fonctions courtes à responsabilité unique, pas de code mort ni commenté, commentaires pour le « pourquoi » ; les bonnes pratiques officielles de la techno l'emportent (Rust : `Result` + `thiserror`/`anyhow`, pas d'`unwrap` hors tests ; Svelte 5 : runes).
- Tout nouveau code est testé.
- Conventional Commits en anglais ; branches `feat/…`, `fix/…`, `chore/…` depuis `main`, sujet d'au moins deux mots en kebab-case anglais ; préfixe imposé par l'outil (`claude/`) conservé.
- **Renommage obligatoire** : la branche au nom généré par l'outil (`claude/<adjectif>-<nom>-<hasard>`) est renommée avant le premier commit puis poussée sous son nouveau nom (autorisation explicite d'Adrien, qui prime sur « pousser sur la branche désignée ») ; contrôlé par `make check-branch` et la CI.
- PR : modèle `.github/pull_request_template.md`, « Note de version » toujours remplie (en français, pour l'utilisateur, ou « Aucune ») ; `Closes #N` pour une issue.
- SemVer, `CHANGELOG.md` (Keep a Changelog) ; lint et tests au vert avant chaque commit.

## Maintenance de ce fichier
- Le lire avant d'explorer le code ; avant chaque commit, le mettre à jour si la tâche a changé stack, commandes, CI, MCP, équipe, architecture, domaine, décisions, pièges ou état. Même commit.
- Rester sous ~150 lignes, sans lignes à rallonge : détail dans `docs/` ou `.claude/rules/`, obsolète supprimé.
