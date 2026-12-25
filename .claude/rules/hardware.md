---
paths:
  - "crates/mouse/**"
  - "crates/headset/**"
  - "crates/manager/src/device/**"
  - "crates/manager/src/mouse_*.rs"
  - "crates/manager/src/headset_*.rs"
  - "packaging/udev/**"
---

# Matériel

- Une seule application peut tenir un Stream Deck : StreamController entre en conflit (son plantage a déjà détaché le pilote HID : débrancher puis rebrancher).
- Ne pas activer de feature de backend `hidapi` : `elgato-streamdeck` impose `linux-static-hidraw` et deux backends font paniquer le build.
- Souris : un bouton détourné reste mort tant qu'on ne le rend pas (`MouseLink::release_buttons` au démarrage, à l'arrêt, à la reconnexion) ; Solaar, logiops et Options+ se disputent les mêmes détournements (`--no-mice` pour garder Solaar) ; la force haptique est persistante (elle survit à l'extinction). Voir `docs/mouse-hidpp.md`.
- Casque : un seul client de réglages à la fois (se connecter coupe l'appli Android, pas l'audio) ; la liaison ne s'ouvre qu'à l'accès à la page ou sur action, sans reprise automatique. Voir `docs/headset-sony.md`.
