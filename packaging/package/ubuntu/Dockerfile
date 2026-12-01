# Image propre pour installer le .deb : Ubuntu 24.04, la plus ancienne version
# prise en charge (pactl 16). Le digest est rafraîchi par Dependabot.
# L'utilisateur par défaut est non-root (règle Trivy DS-0002) ; le test
# d'installation relance l'image en root (--user root), apt l'exigeant.
FROM ubuntu:24.04@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b
RUN useradd --create-home --shell /bin/bash tester
USER tester
