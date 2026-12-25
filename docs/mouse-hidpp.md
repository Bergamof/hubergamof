# Souris Logitech : relevés HID++

Relevés de la sonde en lecture seule (retirée depuis, `mouse-test` la remplace) du 2026-11-19, Logi Bolt (`046d:c548`, interface HID++ n° 2, collection `ff00/0001`). Les deux souris répondent en HID++ 4.5 aux emplacements 1 et 2 du récepteur ; les emplacements 3 à 6 sont vides (erreur HID++ 1.0 `0x09`).

## Récepteur
- Interfaces du Bolt : 0 clavier, 1 souris et commandes multimédia, **2 HID++ seul**, 3 numériseur. Pas de collection DJ.
- L'emplacement `0xFF` (le récepteur lui-même) ne répond qu'en HID++ 1.0 (erreur `0x01`).
- Un appareil endormi ne répond pas à la première demande : la sonde réessaie chaque emplacement muet pendant quelques secondes.

## Boutons réaffectables (`ReprogControlsV4`)
| Contrôle (cid) | MX Anywhere 3S (emplacement 1) | MX Master 4 (emplacement 2) |
|---|---|---|
| `0x0050` clic gauche | oui, non réaffectable | oui, non réaffectable |
| `0x0051` clic droit | oui, non réaffectable | oui, non réaffectable |
| `0x0052` clic molette | oui | oui |
| `0x0053` précédent | oui | oui |
| `0x0056` suivant | oui | oui |
| `0x00C3` bouton de geste | non | oui |
| `0x00C4` mode de molette (SmartShift) | oui (bouton du dessus) | oui |
| `0x01A0` inconnu | non | oui (réaffectable, détournable) : probablement le panneau haptique, à confirmer |
| `0x00D7` virtuel | oui (détournable) | oui (détournable) |

Drapeaux : `0x31` = souris + réaffectable + détournable ; `0x01` = souris seulement (clics gauche et droit, jamais détournables). Le second octet de drapeaux et le groupe ne sont pas encore interprétés.

## Fonctions utiles (`FeatureSet`)
Présentes sur les deux : `UnifiedBattery` (0x1004), `ReprogControlsV4` (0x1B04, v5 sur la 3S, v6 sur la MX4), `ChangeHost` (0x1814), `HostsInfo` (0x1815), `AdjustableDpi` (0x2201), `SmartShiftEnhanced` (0x2111), `HiResWheel` (0x2121), `WirelessDeviceStatus` (0x1D4B), `DeviceFirmwareInformation` (0x0003), `DeviceNameAndType` (0x0005).

Propres à la MX Master 4 :
- `ThumbWheel` (0x2150) : la molette du pouce, réglage (sens, vitesse), pas un bouton.
- `0x19B0` et `0x19C0` : inconnues du projet, présentes seulement sur la MX Master 4 ; candidates pour l'haptique (aucune source ne le confirme). `0x1701` aussi est inconnue. Aucune commande n'est envoyée à ces fonctions tant que leur description n'est pas établie.

Fonctions inconnues communes aux deux (`0x2250`, `0x2251`, `0x0020`, `0x0021`, `0x0007`, `0x0011`) : non explorées.

## À relever sur le poste
- `udevadm info -q path /dev/hidraw<N>` pour le nœud du Bolt (son chemin ne doit contenir qu'un niveau `0003:046D:C548.xxxx`) et `ls /sys/bus/usb/devices/*:1.2/0003:046D:C548.*/` : le Bolt n'a pas de nœud enfant aujourd'hui, la règle `DEVPATH` le garde si un pilote en créait.

## Fonctions écrites par `crates/mouse` (`link.rs`)
D'après le code de Solaar (`lib/logitech_receiver`, lu le 2026-11-19) ; boutons, menu, raccourcis, vibrations et reconnexion validés par Adrien sur les souris (2026-11-21) ; voir « Reste à valider ». Numéros de fonction comme le protocole les compte (Solaar écrit `0x10` pour la fonction 1).

| Fonction | Lecture | Écriture |
|---|---|---|
| `DeviceFirmwareInformation` 0x0003 | f0 : octets 1 à 4 = identifiant de l'unité | |
| `UnifiedBattery` 0x1004 | f1 : % (0 = inconnu), niveau (8 plein, 4 bon, 2 bas, 1 critique), état (1, 2, 4 : en charge) | lue au démarrage puis toutes les 5 min par le gestionnaire (lecture seule) |
| `ReprogControlsV4` 0x1B04 | f2 (cid) : octet 2, bit 0 = détourné | f3 : cid (2 octets), drapeaux, remappage (2 octets) ; drapeaux : bit 0 détourner, bit 1 « bit 0 voulu » ; appuis reçus en notification, événement 0, quatre cid de 2 octets (0 = vide) |
| `AdjustableDpi` 0x2201 | f2 : capteur 0, DPI courant (2 octets) puis défaut | f3 : capteur 0, DPI (2 octets) |
| `SmartShiftEnhanced` 0x2111 | f1 : mode (1 libre, 2 cran), seuil (1 à 50, 255 jamais libre), couple | f2 : mode, seuil, couple (0 = inchangé pour les deux premiers) |
| `HiResWheel` 0x2121 | f1 : bit 0 détourné, bit 1 haute résolution, bit 2 inversé | f2 : cet octet |
| `ThumbWheel` 0x2150 | f1 : octet 0 bit 0 détourné, octet 1 bit 0 inversé | f2 : ces deux octets |
| `Haptic` 0x19B0 | f0 : masque des ondes (octets 4 à 7) ; f1 : actif, niveau 0 à 100 | f2 : actif + niveau, ou `0x00 0x32` pour couper ; f4 : jouer l'onde (1 octet) |

Identifiants d'ondes : `0x00` net, `0x01` amorti, `0x02` choc net, `0x03` choc amorti, `0x04` choc léger, `0x05` joyeuse, `0x06` sèche, `0x07` terminé, `0x08` carré, `0x09` vague, `0x0A` feu d'artifice, `0x0B` colère, `0x0C` toc-toc, `0x0D` grelot, `0x0E` sonnerie, `0x1B` murmure. Niveaux d'intensité retenus : subtil 25, faible 50, moyen 75, fort 100 (Solaar nomme 25, 50, 75, 100 « faible, moyen, fort, maximum »). Le contrôle `0x01A0` est nommé « Haptic » par Solaar. La vitesse de la molette du pouce n'existe pas côté souris (réglage du gestionnaire plus tard).

Garde-fous (revue sécurité du 2026-11-19) :
- Un `MouseLink` ne pilote que les modèles connus : à la connexion il lit le nom de l'appareil et refuse tout autre (un clavier Logitech a aussi `ReprogControlsV4`).
- Les boutons se désignent par contrôle du modèle (`MouseControlId`), jamais par identifiant brut ; un contrôle absent du modèle est refusé. Clics gauche et droit : jamais détournés (mais rendables, au cas où un autre programme les aurait pris). Le bit de persistance n'est jamais posé : le détournement est **temporaire**, la souris l'oublie à sa reconnexion (à réappliquer) et un bouton détourné reste mort tant qu'on ne le rend pas (`release_buttons` : au démarrage, à l'arrêt, à la reconnexion).
- Sensibilité (plage du contrat, pas celle annoncée par la souris), seuil de molette et intensité haptique vérifiés avant tout envoi.
- Écritures qui partagent un octet : lecture-modification-écriture qui garde les bits qu'elles ne possèdent pas (résolution et inversion de la molette ; inversion de la molette du pouce) ; une lecture vide ou courte arrête l'écriture.
- Les appuis détournés sont attribués à la souris qui les a envoyés (un récepteur en porte plusieurs, aux mêmes index de fonction) ; les trames de notification mises de côté pendant une requête sont bornées (256) et comptées quand on en jette : alors recommencer le suivi des boutons.
- Limites connues : version des fonctions non vérifiée, identifiant logiciel fixe (`0x0B`) : ne pas lancer Solaar, logiops ou Options+ en même temps (ils se disputeraient aussi les détournements).

## Essayer une souris : `hubergamof mouse-test`
Chaque commande cherche la souris sur le récepteur Logi Bolt (bougez-la pour la réveiller ; `--model master4|anywhere3s` quand les deux répondent), ne fait que ce qu'on lui demande et le dit. Même accès que le gestionnaire (règle udev). Dans l'ordre le plus prudent :

```bash
hubergamof mouse-test --model master4 info
hubergamof mouse-test --model master4 haptic knock --level medium
hubergamof mouse-test --model master4 dpi 1600
hubergamof mouse-test --model anywhere3s wheel auto --threshold 20
hubergamof mouse-test --model master4 buttons --seconds 20
hubergamof mouse-test --model master4 release
```

- `info` ne change rien : batterie, sensibilité, molette, haptique, ondes disponibles, boutons détournés.
- `haptic <onde>` joue une onde (`knock`, `ringing`, `sharp-state-change`… ; noms insensibles à la casse) après avoir réglé la force si `--level` (`off`, `subtle`, `low`, `medium`, `high`).
- `dpi N` (200 à 8000, pas de 50) et `wheel ratchet|free|auto [--threshold 1..50]` règlent puis relisent.
- `buttons` détourne tous les boutons sauf les clics gauche et droit, affiche chaque appui et chaque relâchement pendant la durée donnée, puis les rend. Ctrl+C, SIGTERM ou la fermeture du terminal arrêtent la surveillance en rendant les boutons ; si le processus est tué net (`kill -9`) ou plante, `release` les rend, et la souris les oublie de toute façon à sa prochaine reconnexion. Arrêtez avant le service, Solaar et logiops, qui détournent les mêmes boutons. Les bornes (`dpi` 200 à 8000 par 50, `--threshold` 1 à 50, `--seconds` 1 à 300) sont refusées avant même de chercher la souris.

## Veille et réveil
Relevé du 2026-11-20 : à l'arrêt, après une dizaine de secondes sans toucher aux souris, chacune a manqué `no answer within 500ms` (la souris se réveille) : le gestionnaire la réveille donc (jusqu'à trois pings, `MouseLink::wake`) avant de réappliquer ou de rendre les boutons. Elle ne s'est pas endormie en 3 minutes d'inactivité ; la perte des détournements à l'endormissement n'est pas vérifiée.

## Écriture de la force haptique : persistante
Relevé du 2026-11-21 (Adrien, MX Master 4) : `set_haptic` (0x19B0, fonction 2) est **persistant**. Force baissée à 50 par `mouse-test haptic --level`, souris éteinte puis rallumée : `mouse-test info` affiche toujours 50. Conséquences : le gestionnaire ne doit écrire la force que lorsqu'elle change (c'est le cas : la session compare avec la dernière configuration appliquée) ; il remet la force d'origine à l'arrêt, donc une session cycle fait deux écritures (appliquer, restituer) si la configuration diffère de l'origine, ce qui est négligeable pour la mémoire de la souris ; après un plantage brutal du gestionnaire, la souris garde la dernière force appliquée (et non l'origine) jusqu'au prochain arrêt normal.

Depuis la revue du 2026-11-21 : le gestionnaire n'écrit la force que si elle diffère (de la dernière configuration appliquée ; au démarrage ou au retour de la souris, de la valeur lue), car une écriture est persistante. Un curseur de sensibilité glissé n'écrit donc que la sensibilité.

## Un seul interlocuteur par souris
Toutes nos requêtes portent le même identifiant logiciel (`0x0B`) : un autre programme qui parle HID++ à la même souris en même temps (`mouse-test` pendant que le service tourne, Solaar, logiops, Options+) peut voir ses réponses confondues avec les nôtres, et `mouse-test buttons|release` défait les détournements du service. Le gestionnaire ne sonde jamais un (nœud, index) qu'il tient déjà (`find_mice`) ; les autres programmes sont à arrêter à la main. Une souris atteinte par deux nœuds n'est prise en charge qu'une fois (identifiant d'unité).

## Reste à valider sur le matériel
- Sensibilité (`0x2201`) : la valeur survit-elle à un redémarrage de la souris ?
- Haptique : les formes d'onde de l'onglet Haptique sont indicatives (non mesurées) ; force de chaque niveau sur la MX Master 4 ; une onde jouée n'écrit rien de persistant (à confirmer).
- Menu et vibrations du module Teams.

Pour chaque relevé : date, souris, version du micrologiciel, trame observée (`--trace`), résultat.

## Extinction, allumage et reconnexion

`hubergamof mouse-test events [--seconds 120]` écoute le récepteur et affiche chaque trame reçue (hexadécimal, avec l'heure), sans rien envoyer ni détourner : laisser la souris tranquille jusqu'à ce qu'elle s'endorme, puis la bouger, et recopier la sortie. 

Relevé du 2026-11-21 (`mouse-test events`, MX Master 4 éteinte puis rallumée derrière le Bolt, souris d'index 2) : `10 02 41 10 42 42 B0` à l'extinction, `10 02 41 10 02 42 B0` à l'allumage, puis des notifications longues de la souris (`11 02 04 00 01 01 …`, `11 02 09 00 19 02 …`, non exploitées). Lecture : rapport court `0x10`, index, sous-id `0x41`, adresse, **octet de drapeaux** : bit `0x40` levé = lien perdu, baissé = lien établi (même convention que Solaar). Au démarrage, le récepteur envoie aussi `10 0N 8F 00 1B 09 00` pour les index vides (erreur HID++ 1.0 « appareil inconnu », ignorée). La souris ne s'est pas endormie en 3 minutes d'inactivité : le « réveil » observé à l'arrêt est un temps de réponse, pas une déconnexion.

Traitement (`MouseSession::link_changed`) : un lien perdu rend les boutons tenus (la souris éteinte ne dira plus rien) ; un lien rétabli remet la configuration en attente d'application complète (les détournements ne survivent pas à une extinction, hypothèse à confirmer en essayant un bouton détourné après avoir rallumé la souris). Vérifié sur le matériel (2026-11-21) : une souris rallumée retrouve ses boutons détournés.


Relevé du 2026-11-21 (`mouse-test events`, interrupteur des deux souris derrière le Bolt) : **aucune trame à l'extinction** ; à l'allumage, deux notifications longues de la souris (`11 0N 04 00 01 01 01 …` puis `11 0N 09 00 19 02 …` sur la MX Master 4, `… 1E 02 …` sur la 3S ; non exploitées). L'extinction se découvre donc par un ping resté sans réponse (la session en envoie un toutes les 3 s).
