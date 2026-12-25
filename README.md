# HuBergamof

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/wordmark-dark.svg">
  <img src="docs/assets/wordmark-light.svg" alt="HuBergamof" height="48">
</picture>

Gestionnaire de Stream Deck et de périphériques pour Linux, à base de modules, avec une interface de configuration web locale synchronisée en temps réel.

- **Gestionnaire** (Rust) : pilote les appareils (touches, molettes, bande tactile), exécute les modules, sert l'interface et un WebSocket sur `127.0.0.1:7878`, icône dans la barre système.
- **Interface** (SvelteKit) : détecte les appareils, configure l'accueil, les modules et les molettes ; les changements s'appliquent immédiatement sur l'appareil.
- **Bande tactile** : affichage global (heure, date, charge CPU/RAM/swap, page, volume, pomodoro), indépendant des molettes ; chaque molette reçoit une fonction (navigation, volume, pomodoro…) dont un rappel s'affiche sous la bande.
- **Modules intégrés** : Audio, Pomodoro, Docker, IntelliJ, Claude, Notifications, Teams, Périphériques (voir [Modules](#modules)).
- **Souris Logitech** (MX Master 4, MX Anywhere 3S) : boutons, pointeur, molettes, retour haptique et menu circulaire à l'écran.
- **Casque Sony WH-1000XM4** : son ambiant, batterie, égaliseur.
- **Poste** : alias du shell, configuration Git et hôtes SSH.

Cible actuelle : Stream Deck+ sous KDE Plasma et GNOME (Wayland) ; toute la gamme Stream Deck est prise en charge par conception. Projet personnel en développement actif : voir [`CHANGELOG.md`](CHANGELOG.md).

## Table des matières

- [Installation](#installation) : [par paquet](#par-paquet), [depuis les sources](#depuis-les-sources)
- [Utilisation](#utilisation)
- [Modules](#modules) : [Teams](#module-teams-extension-de-navigateur)
- [Vie privée](#vie-privée)
- [Développement](#développement) : [prérequis](#prérequis), [environnement](#activation-automatique-de-lenvironnement), [commandes](#commandes), [CI](#ci)
- [Licence](#licence)

## Installation

### Par paquet

Les [releases GitHub](https://github.com/Bergamof/hubergamof/releases) fournissent un paquet par distribution :

```sh
# Ubuntu 24.04+, Debian 12+
sudo apt install ./hubergamof_X.Y.Z_amd64.deb
# Manjaro, Arch Linux
sudo pacman -U hubergamof-X.Y.Z-1-x86_64.pkg.tar.zst
```

Le paquet installe les dépendances nécessaires (dont `pactl` et un serveur de son pour le module Audio), la règle udev et le service utilisateur, qu'il démarre dans les sessions graphiques ouvertes. Docker est facultatif (module Docker : l'utilisateur doit être dans le groupe `docker`). La configuration est dans `~/.config/hubergamof`. Détails, numérotation et fabrication des releases : [`docs/release.md`](docs/release.md).

**Mises à jour** : installé par paquet, le gestionnaire cherche une nouvelle release une fois par jour (API GitHub du dépôt, sans jeton) et l'installe seul — téléchargement, puis un service système (activé par socket systemd, sans mot de passe) vérifie la signature Ed25519 de la release et l'installe par `apt`/`pacman`. La page « Mises à jour » de l'interface montre la version, les réglages de vérification et d'installation automatiques et un bouton de recherche ; le menu du tray propose « Mettre à jour vers X.Y.Z ». `hubergamof --no-update-check` supprime toute connexion sortante. Installé depuis les sources, il annonce la nouvelle version, avec un lien vers le paquet, sans l'installer.

### Depuis les sources

Prérequis : voir [Développement](#prérequis).

```sh
make build
make install
```

`make install` copie le binaire, installe le service utilisateur `hubergamof.service` (démarré avec la session) et, après confirmation, la règle udev `packaging/udev/70-hubergamof.rules` (avec `sudo`) qui donne accès aux Stream Deck et au récepteur Logi Bolt sans être root. Débrancher puis rebrancher l'appareil ensuite. Options : `packaging/install.sh --no-udev`, `--yes`.

## Utilisation

Interface : <http://127.0.0.1:7878> (ou via l'icône de la barre système).

Le lanceur de bureau **HuBergamof** (menu des applications, posé par le paquet ou par `make install`) ouvre l'interface et, si le gestionnaire ne tourne plus (quitté depuis la barre système, service arrêté ou abandonné par systemd après des échecs répétés), relance d'abord le service. En ligne de commande : `hubergamof open` (`hubergamof open --port <port>` si le port a été changé).

La configuration des appareils est stockée dans `~/.config/hubergamof` avec le paquet, et, avec `make install`, dans le dépôt : `config/devices/<numéro de série>/` (ignoré par git ; un exemple versionné est dans `config/example/`). La page « Sauvegarde » de l'interface exporte et importe toute la configuration en `.zip`.

## Modules

| Module | Rôle |
|---|---|
| Audio | volume et sourdine (`pactl`), molette de volume, widget de la bande |
| Pomodoro | minuteur de travail/pause, menu flottant sur la bande, notifications |
| Docker | conteneurs et projets compose : démarrer, arrêter, sélection de services à la molette contextuelle |
| IntelliJ | projets récents, lancement, passage à la fenêtre, attention après les tests |
| Claude | Claude Desktop : lancement et attention (via claude.ai dans Brave) |
| Notifications | notifications plein bandeau, non lues, actions à la molette |
| Teams | non lus, appel (micro, caméra, raccrocher), rappels de réunions, via une extension de navigateur |
| Périphériques | souris et casque connectés : batterie, son ambiant |

Détail de chaque module, de l'API et de l'architecture : [`docs/modules.md`](docs/modules.md), [`docs/architecture.md`](docs/architecture.md).

### Module Teams (extension de navigateur)

Le module Teams lit Teams (version web, `teams.cloud.microsoft`) dans Brave par une petite extension, livrée dans le binaire mais **jamais installée automatiquement** (ni par le paquet, ni par `make install`) : elle se pose une fois par utilisateur.

1. `hubergamof install-extension` (option `--browser brave|chromium|chrome|edge|vivaldi`, Brave par défaut) dépose l'extension dans `~/.local/share/hubergamof/extension` et déclare l'hôte natif au navigateur, avec le chemin du binaire qui l'a lancée : à relancer après être passé du dépôt au paquet (ou l'inverse), ou après une mise à jour. L'extension porte la version du gestionnaire : si elle diffère (extension chargée avant la mise à jour), le journal du service le signale (`journalctl --user -u hubergamof`) ; la commande affiche la version posée.
2. Dans `brave://extensions`, activer le **mode développeur**, choisir **Charger l'extension non empaquetée** et sélectionner ce dossier (Brave refuse d'installer autrement une extension qui ne vient pas d'un magasin) ; la recharger à chaque mise à jour, puis recharger l'onglet Teams.

Le module a besoin de la fenêtre de Teams en application Brave (PWA) pour la mettre au premier plan ; sous GNOME, la fenêtre n'est pas amenée devant (le bureau l'interdit) mais signalée par une notification. Détail : `docs/modules.md` (module teams).

## Vie privée

Le gestionnaire ne fait qu'une connexion sortante : une requête par jour à l'API des releases de GitHub (`api.github.com`, sans identifiant ni donnée vous concernant, User-Agent générique) pour savoir si une nouvelle version existe, et, si vous gardez l'installation automatique, le téléchargement du paquet depuis GitHub. `--no-update-check` la supprime.

L'extension de Teams ne lit que le nombre de conversations non lues, leur nom et leur avatar, l'état de l'appel (micro, caméra) et le calendrier quand vous l'ouvrez : jamais le contenu des messages ; ces données restent sur votre machine (socket Unix privé) et ne sont ni écrites sur le disque ni journalisées.

Pour signaler qu'une application suivie (Claude Desktop, IntelliJ) demande votre attention, le gestionnaire observe les notifications de bureau de la session (`org.freedesktop.Notifications`). Seules celles envoyées par ces applications, reconnues par l'exécutable de l'expéditeur (et, pour claude.ai ouvert dans Brave, par le site que le navigateur indique : les notifications des autres sites sont écartées), sont retenues, pour mettre leur touche en attention : leur texte n'est ni affiché ni conservé ; les autres sont ignorées sans être conservées ni journalisées. Les fenêtres sont suivies par un script KWin qui ne transmet que celles des applications suivies. Un journal de débogage de zbus (`RUST_LOG=zbus=trace`) afficherait en revanche les messages du bus : à éviter hors diagnostic.

## Développement

### Prérequis

| Outil | Rôle | Installation |
|---|---|---|
| [rustup](https://rustup.rs/) | installe automatiquement Rust 1.99.1 (épinglé dans `rust-toolchain.toml`) | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` ou paquet `rustup` |
| [nvm](https://github.com/nvm-sh/nvm) | Node 24 LTS, **24.12 minimum** (`.nvmrc`, `engines` de `ui/package.json`) | voir le lien |
| Corepack (fourni avec Node ≥ 24.12) | pnpm à la version épinglée dans `ui/package.json` | `corepack enable pnpm` |
| Bibliothèques système | accès USB/HID | Arch : `sudo pacman -S base-devel systemd-libs pkgconf` ; Ubuntu : `sudo apt install build-essential pkg-config libudev-dev` |
| `pactl` ≥ 16 (serveur PipeWire ou PulseAudio) | module Audio | Arch : `libpulse` (présent avec Plasma) ; Ubuntu 24.04 ou plus : `sudo apt install pulseaudio-utils` (non installé par défaut ; Ubuntu 22.04 fournit `pactl` 15, trop ancien) |
| BlueZ (`bluetoothd`) | casque Sony | Arch : `sudo pacman -S bluez` ; Ubuntu : `sudo apt install bluez` (présent avec Bluetooth) |
| `git` | rubrique « Poste » > Git (lecture de la configuration existante ; absent, la page le dit) et tests Rust | Arch : `sudo pacman -S git` ; Ubuntu : `sudo apt install git` |
| `ssh` (client OpenSSH) | tests Rust de la rubrique « Poste » > SSH | Arch : `sudo pacman -S openssh` ; Ubuntu : `sudo apt install openssh-client` |
| Docker (utilisateur dans le groupe `docker`) | module Docker, `make docker` | [docs.docker.com](https://docs.docker.com/engine/install/) |
| [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) 0.20 | `make deny` / `make check` | `cargo install --locked cargo-deny` |
| [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) 0.9 | `make coverage` (composant `llvm-tools-preview` installé par rustup) | `cargo install --locked cargo-llvm-cov` |
| [zizmor](https://docs.zizmor.sh/) 1.31 (facultatif) | `make lint-workflows` (audit des workflows, bloquant en CI) | `cargo install --locked zizmor` |
| GNOME uniquement : extension AppIndicator | icône de barre système | activée par défaut sur Ubuntu |

### Activation automatique de l'environnement

#### Rust (rustup)
1. Rien à installer à la main : à la première commande `cargo` dans le dossier, rustup lit `rust-toolchain.toml` et installe la 1.99.1 avec `rustfmt`, `clippy` et `llvm-tools-preview` (couverture).
2. Le basculement est automatique dans ce dossier (et ses sous-dossiers).
3. Vérification : `rustc --version` → `rustc 1.99.1 …`.

#### Node (nvm)
1. Installation de la version épinglée : `nvm install` (lit `.nvmrc`).
2. Activation ponctuelle : `nvm use`.
3. Basculement automatique : ajouter dans `~/.bashrc` (ou `~/.zshrc`), après le chargement de nvm, le hook « deeper shell integration » de la [documentation nvm](https://github.com/nvm-sh/nvm#deeper-shell-integration) (fonction `cdnvm` pour bash, `load-nvmrc` + `add-zsh-hook chpwd` pour zsh).
4. Vérification : `node -v` → `v24.12` ou plus ; `corepack pnpm -v` (depuis `ui/`) → `12.x`.

#### Dépannage pnpm
- `Cannot find module …/corepack/v1/pnpm/12.…/bin/pnpm.cjs` : Node trop ancien (< 24.12, Corepack < 0.34.5, qui ne sait pas lancer pnpm 12). `make` le détecte (`make check-node`). Remède : `nvm install && nvm use`, puis `rm -rf ~/.cache/node/corepack/v1/pnpm` (le téléchargement raté laisse un cache incomplet que même un Corepack récent réutilise) et `corepack enable pnpm` (le raccourci est propre à chaque version de Node).
- `getaddrinfo ENOTFOUND registry.npmjs.org` : pas de réseau (DNS, VPN, proxy) ; Corepack télécharge pnpm une fois depuis le registre npm. Derrière un proxy : `HTTPS_PROXY` ; registre interne : `COREPACK_NPM_REGISTRY`.

### Commandes

Toutes passent par le `Makefile` (`make help` liste tout) :

| Commande | Effet |
|---|---|
| `make dev` | gestionnaire en mode `--demo` (appareil virtuel) + serveur de dev de l'UI avec rechargement à chaud ; Ctrl-C arrête les deux |
| `make run` | gestionnaire sur le matériel réel |
| `make check` | toutes les vérifications locales (nom de branche, lint, tests avec planchers de couverture, contrat TS, versions, cargo-deny) |
| `make lint` / `make fmt` | lint en vérification / formatage |
| `make check-branch` | nom de branche parlant, obligatoire (`[claude/]<type>/<mots-en-kebab>`, ex. `fix/node-minimum-version`) : renommer avec `git branch -m` |
| `make test` / `make test-e2e` | tests Rust + Vitest (composants Svelte dans Chromium, mode navigateur) / tests Playwright : chaque test lance son propre `hubergamof --demo` (binaire debug compilé au démarrage, port libre, config neuve) ; le reste tourne sur `vite preview` (`corepack pnpm -C ui exec playwright install chromium` au préalable ; aucun gestionnaire ne doit tourner sur le port 7878) |
| `make coverage` | tests Rust et Vitest instrumentés, en échec sous le plancher de couverture (mesure − 2 points, jamais baissé) |
| `make test-docker` | module Docker contre le vrai Docker de la machine (conteneurs `hubergamof-it-*` créés puis supprimés) |
| `make gen-types` | régénère les types TypeScript du contrat (`ui/src/lib/generated/`) |
| `make build` | UI puis binaire release `target/release/hubergamof` qui l'embarque |
| `make deny` | licences, avis de sécurité et sources des dépendances Rust |
| `make docker` | image de build reproductible (mode `--demo`, pas l'usage normal) |
| `make lighthouse` | audit Lighthouse de l'UI servie par `hubergamof --demo` (port 7881) : Accessibilité, Bonnes pratiques et Performance ≥ 90 |
| `make package` / `make package-lint` / `make package-smoke` | paquets `.deb` et pacman dans `dist/` (après `make build` ; Docker requis), `lintian`, test d'installation en conteneurs |
| `make install` / `make uninstall` | installe/retire le binaire (`~/.local/bin`), le service systemd utilisateur et la règle udev |

### CI

`.github/workflows/ci.yml` vérifie chaque pull request (et chaque push sur `main`, plus une fois par semaine) : lint (dont zizmor), tests avec couverture, contrat TypeScript à jour, tests e2e, build, image Docker, intégration avec un vrai Docker (si la PR touche le module), sécurité (cargo-deny, `pnpm audit`, gitleaks, Trivy), analyse statique CodeQL et Lighthouse. Un job `package` construit et installe les paquets en conteneur. Un job final commente la PR avec un compte rendu.

`.github/workflows/release.yml` (lancé à la main, sur `main`) publie une release : voir [`docs/release.md`](docs/release.md).

Recommandé : protéger `main` en rendant obligatoires les jobs `lint`, `test`, `contract`, `e2e`, `build`, `package`, `docker`, `docker-it`, `security`, `codeql` et `lighthouse`.

## Licence

[GPL-3.0-or-later](LICENSE). La crate `crates/module-api` (contrat des modules) est sous [MPL-2.0](crates/module-api/LICENSE) afin que les auteurs de modules restent libres de leur licence.

Le binaire embarque la police Noto Sans (graisses SemiBold et Light), sous [SIL Open Font License 1.1](crates/manager/assets/fonts/OFL.txt) ; provenance et empreintes dans [`crates/manager/assets/fonts/README.md`](crates/manager/assets/fonts/README.md).
