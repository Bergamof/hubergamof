# Image de construction et de test du paquet Arch/Manjaro (makepkg, pacman).
# L'utilisateur « builder » existe parce que makepkg refuse de tourner en root ;
# le test d'installation relance l'image en root (--user root).
FROM archlinux:base-devel@sha256:949ecb1661609ab7e8f6854ba03efd62792e7a796313738e94b040c095c20d91
RUN useradd --create-home --shell /bin/bash builder
USER builder
WORKDIR /home/builder
