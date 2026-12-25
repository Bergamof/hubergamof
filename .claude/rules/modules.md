---
paths:
  - "crates/modules/**"
  - "crates/module-api/**"
  - "ui/teams-extension/**"
---

# Modules

Détail de chaque module : `docs/modules.md` (à tenir à jour avec eux) ; bureau : `docs/integrations-desktop.md` (à lire avant de toucher KWin, D-Bus ou le lancement).

- Les gestionnaires d'un module sont attendus un par un : toute E/S longue (Docker, IntelliJ, Claude, audio) passe par `TaskSpawner` + `EventSender` ou `RedrawHandle` ; une boucle de fond s'arrête quand `send` renvoie `false`.
- Structs publiques de `module-api` (`PageContent`, `KeyContent`, `ContextDial`) : `#[non_exhaustive]`, construites par constructeurs.
- Attentes des streams du bureau (`WindowChanges`/`NotificationStream::next`) : sûres à l'annulation (lues dans un `select!`) ; tout travail lent va dans une tâche dédiée.
- Proxies zbus vers KDE : membres en lowerCamelCase → `#[zbus(name = "…")]`.
- Wayland : mise au premier plan par script KWin sous KDE ; sous GNOME la fenêtre peut seulement clignoter (accepté). Relancer une application ouverte ne l'active pas.
- Version de l'extension Teams = celle du workspace : `set-version.sh` fixe `ui/teams-extension/manifest.json` à la release (il échoue sans ligne `"version"` indentée d'une tabulation) ; en local les deux valent `0.1.0`, à monter ensemble.
