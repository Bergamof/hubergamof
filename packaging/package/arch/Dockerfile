# Image de construction et de test du paquet Arch/Manjaro (makepkg, pacman).
# L'utilisateur « builder » existe parce que makepkg refuse de tourner en root ;
# le test d'installation relance l'image en root (--user root).
FROM archlinux:base-devel@sha256:25f10772416c8021a1a6bbdc2598c76b71645cc405335b52c02d13bdf37059a3
RUN useradd --create-home --shell /bin/bash builder
USER builder
WORKDIR /home/builder
