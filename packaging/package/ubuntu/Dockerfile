# Image propre pour installer le .deb : Ubuntu 24.04, la plus ancienne version
# prise en charge (pactl 16). Le digest est rafraîchi par Dependabot.
# L'utilisateur par défaut est non-root (règle Trivy DS-0002) ; le test
# d'installation relance l'image en root (--user root), apt l'exigeant.
FROM ubuntu:24.04@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391
RUN useradd --create-home --shell /bin/bash tester
USER tester
