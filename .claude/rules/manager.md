---
paths:
  - "crates/manager/**"
---

# Gestionnaire (moteur, rendu, serveur, menu circulaire)

## Règles
- Toute requête vers le gestionnaire porte un `Host`/`Origin` autorisé (curl : `-H 'Host: 127.0.0.1:<port>'`) ; `make dev` passe `--dev-origin http://localhost:5173 --dev-origin http://127.0.0.1:5173`.
- `Renderer` et `ConfigStore` sont synchrones/CPU : les appeler par `spawn_blocking`. Le « défile-t-il ? » d'une notification est mesuré par le rendu (`NotificationImage::scrolls`, rapporté par `Painter::take_scrolls`), jamais par un appel direct depuis la tâche de l'appareil.
- Images du `ConfigStore` adressées par contenu : ne jamais réécrire un fichier en place (le mémo des condensats s'appuie sur `(chemin, mtime, taille)`).
- `ImageSource::Bytes` : réservé aux octets à longue durée de vie (le mémo garde un `Weak` qui retient l'allocation) ; contenu ponctuel (upload, import) → `Renderer::check_image`. Exception assumée : avatars des conversations Teams (≤ 16 Kio, comparés par contenu).
- Détection SVG stricte (`ImageKind::sniff`) : l'élément racine est `<svg` ; un texte qui contient `<svg` n'en est pas un.
- Les appareils n'acceptent que JPEG (BMP pour Original v1/Mini) : toute image passe par le pipeline de rendu.
- Applications lancées par le gestionnaire : toujours par `desktop::Launch` (scope systemd), sinon elles meurent avec le service.
- UI embarquée : en debug `rust-embed` lit `ui/build/` à l'exécution ; en release elle est embarquée (`make ui-build` avant `cargo build --release`).

## Moteur et bande
- Molettes : action à l'appui (`DialDown`) ; touches : **au relâchement** (`KeyUp`, tenue < 400 ms ; maintien = libellé sur la bande, sans action) ; un tap de bande lit la notification affichée, sinon bascule `strip.show_history` sur le panneau des mesures. Sous une notification, seul le clic d'une molette Navigation agit. Appuis simulés (UI, `--demo`) : immédiats.
- `Painter` : la base d'une touche est réutilisée tant que `Face::same_base` dit « identique » ; il déstructure `KeyFace` sans `..`, donc tout champ ajouté doit y être décidé pour compiler.
- Transparence : `KeyRequest::themed(theme)` pose la touche sur le fond de la bande (`strip::surface`) ; `render_image` et les icônes de notification sont rendus sur `TRANSPARENT` ; `contain` redimensionne en alpha prémultiplié. `Frame::theme` : toutes les touches sont redessinées au changement de thème.
- Notification animée (≈ 15 images/s) : tout ce qui coûte (SVG des rappels, texte) est dessiné une fois puis composité ; la bande couverte puis découverte est réécrite depuis l'image gardée (`PaintedStrip`). Jamais de SVG rasterisé à chaque pas.
- Police de la bande : Noto Sans SemiBold seule (pas de gras 700 ni de Light). Le rappel d'une molette montre ✓/⚠ pendant 1 s.

## Tests
- Bande : régler l'heure (`SettableClock`) et compter les mesures (`CountingProbe`) ; `Fixture::with` prend les molettes en `Option<&str>` (`NAVIGATION_DIAL`, sinon la fonction `turn` du module fragile).
- Gestes tenus : laisser le moteur prendre l'appui (`sleep` court en temps simulé) avant l'événement suivant d'une autre source (l'ordre entre sources est aléatoire dans le `select!`).
- Serveur : `ServerContext.machine`, `.git` et `.ssh` sont à fournir ; sans `.headsets` il répond `Unavailable`.
- SSH : le vrai `ssh -G` est juge ; OpenSSH résout `~` par l'annuaire système, pas `$HOME` : l'inclusion est lue sur une copie dont `~/` est le dossier du test.
- Les tests de panique des modules écrivent le message du panic hook (`fragile …`) sur stderr : attendu.
- Menu circulaire sans écran : X11 avec `Xvfb :99 -screen 0 1280x720x24 +extension Composite -fbdir <dir>` + `openbox` + `picom --backend xrender` (xcompmgr ne compose pas ici) + `xdotool`, rendu lu dans `<dir>/Xvfb_screen0` (`import -window root` ne voit pas la composition), transparence prouvée avec une fenêtre rouge dessous ; Wayland avec `sway` headless (`WLR_BACKENDS=headless`) + `grim`, pointeur par un client `zwlr_virtual_pointer` qui reste vivant (`wlrctl` est trop éphémère). Wayland ne donne la position du pointeur qu'au-dessus d'une fenêtre : la surface couvre la sortie, le menu s'ouvre à la première position reçue, sans recentrage au bord.
