---
paths:
  - "crates/**"
  - "Cargo.toml"
  - "Cargo.lock"
  - "rust-toolchain.toml"
  - "rustfmt.toml"
  - "clippy.toml"
  - "deny.toml"
  - ".cargo/**"
  - "config/example/**"
---

# Rust (gestionnaire, modules, contrat)

## Règles
- Dépendances partagées dans `[workspace.dependencies]` ; toute nouvelle dépendance doit passer `cargo deny check` (licence compatible GPL, MPL pour `module-api`).
- Avant de rendre la main : `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --workspace`, `cargo deny check` (ou `make lint-rust test-rust deny`).
- Pas d'`unwrap`/`expect` hors tests, sauf invariant documenté ; `thiserror` dans les bibliothèques, `anyhow` au niveau du binaire.
- Le matériel reste derrière `DeckBackend` ; tout comportement se teste sur le backend virtuel.
- Commandes externes : `std::process::Command` / `tokio::process::Command` avec arguments séparés, jamais de chaîne passée à un shell.
- Serveur : `127.0.0.1` uniquement + contrôle `Host`/`Origin` (pas de jeton de session, `docs/security.md`).
- Fichiers privés du répertoire d'exécution (scripts KWin, état de Pomodoro) : `crates/modules/src/runtime_files.rs` (`PrivateFolder` : ouverture par fd, sans lien suivi, propriétaire et mode vérifiés, écriture atomique) ; jamais d'accès direct à `$XDG_RUNTIME_DIR` ailleurs.

## Pièges
- Tests d'intégration marqués `#![cfg(test)]` pour que `allow-unwrap-in-tests` de clippy s'applique ; condition en plus (feature) dans un second `#![cfg(…)]`, pas dans `cfg(all(test, …))` que clippy ne reconnaît pas.
- Tests manuels du binaire : `--config-dir` vers un dossier temporaire, jamais `config/` du dépôt.
- Toute modification d'un type du contrat (y compris sa rustdoc) impose `make gen-types` dans le même commit. `.cargo/config.toml` fixe `TS_RS_EXPORT_DIR` et `TS_RS_LARGE_INT=number` (u64/i64 → `number`).
- `DeviceModel` reprend un pour un `elgato_streamdeck::info::Kind` (+ `virtual`) ; les champs optionnels sont sérialisés à `null`.
- Tests asynchrones des modules en temps simulé (`#[tokio::test(start_paused = true)]`), jamais en temps réel (instable sous charge) : `spawn_blocking` est compatible, tokio suspend l'avance automatique du temps tant qu'une tâche bloquante tourne. Attendre une condition (événement, état) plutôt qu'une durée. Effet d'une tâche `spawn_blocking` (compteur, appel) : son thread démarre en temps réel, l'attendre via un signal `tokio::sync::mpsc` envoyé par la tâche, sous `timeout`, jamais par un `recv` bloquant de `std` (gèle le runtime) ; son résultat publié : `timeout(…, watch.changed())`, jamais une boucle bornée d'avances du temps simulé (elles s'enchaînent avant que le thread ait fini).
- Un module qui émet un événement par seconde (durée d'appel de Teams) empêche un harnais de test d'être « calme » en temps simulé : le temps avance seul, les attentes qui bouclent sur chaque événement tournent à vide (test qui tourne sans fin à 100 % de CPU). Écarter cet événement du harnais, et ne pas attendre un événement que rien n'émettra.
- zbus 6.1 : types à la racine (`zbus::{ObjectPath, OwnedObjectPath, Variant, OwnedVariant, OwnedFd, Fd}`, ceux de `zbus::zvariant` sont dépréciés) ; `proxy::Builder::destination/path` ne renvoient plus de `Result` ; macro `#[interface]` + clippy : `used_underscore_binding`/`unused_self` s'autorisent dans un sous-module dédié (`bluez.rs::profile`), pas sur l'`impl`. `clippy.toml` `doc-valid-idents` : y ajouter les noms propres (BlueZ…).
