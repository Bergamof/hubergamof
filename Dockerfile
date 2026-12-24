# syntax=docker/dockerfile:1
#
# HuBergamof — build reproductible et mode démonstration (`--demo`, appareil virtuel).
# L'exécution réelle passe par le service systemd utilisateur (USB, D-Bus et audio
# de la session), pas par ce conteneur.
#
# Versions alignées sur rust-toolchain.toml et .nvmrc (contrôlé par `make check-versions`) ;
# images épinglées par digest, rafraîchi par Dependabot.
#
# Le gestionnaire n'écoute que sur 127.0.0.1 (pas d'option d'écoute externe, par
# choix : contrôle strict Host/Origin) ; un `-p` ne le rendrait pas joignable.
# L'image s'utilise donc avec le réseau de l'hôte :
#   docker run --rm --network host hubergamof:dev
#   docker run --rm --network host hubergamof:dev --demo --no-tray --port 7979
# L'interface est alors sur http://127.0.0.1:7878/ (ou le port choisi).

# --------------------------------------------------------------------------- UI
FROM node:24-trixie-slim@sha256:83079001d4ca6bf276035aa1c7b819b9542fc87a858a4fdc52ccc014bbf92143 AS ui

ENV COREPACK_ENABLE_DOWNLOAD_PROMPT=0 \
    CI=true
WORKDIR /src/ui
RUN corepack enable

# Dépendances d'abord, pour profiter du cache tant que le lockfile ne change pas.
COPY ui/package.json ui/pnpm-lock.yaml ui/pnpm-workspace.yaml ./
RUN --mount=type=cache,id=hubergamof-pnpm-store,target=/pnpm/store \
    pnpm install --frozen-lockfile --store-dir /pnpm/store

COPY ui/ ./
RUN pnpm run build

# ------------------------------------------------------------------------ Build
FROM rust:1.99.1-slim-trixie@sha256:f6c4a35d21dbb3c89d7a8d056c193e94fc09037f2b58dd858b09c39a47dd02d7 AS build

RUN apt-get update \
    && apt-get install --yes --no-install-recommends pkg-config libudev-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /src
# rust-toolchain.toml n'est pas copié : l'image fournit déjà la même version, et
# rustup tenterait sinon de télécharger les composants de dev (rustfmt, clippy).
COPY Cargo.toml Cargo.lock ./
COPY .cargo/ .cargo/
COPY crates/ crates/
# L'extension Teams est embarquée dans le binaire, comme l'UI : elles doivent
# exister avant la compilation.
COPY ui/teams-extension/ ui/teams-extension/
COPY --from=ui /src/ui/build/ ui/build/

RUN --mount=type=cache,id=hubergamof-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=hubergamof-target,target=/src/target \
    cargo build --release --locked -p hubergamof \
    && install -D -m 0755 target/release/hubergamof /out/hubergamof

# ---------------------------------------------------------------------- Runtime
FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979

LABEL org.opencontainers.image.title="hubergamof" \
      org.opencontainers.image.description="Stream Deck manager for Linux (demo mode)" \
      org.opencontainers.image.licenses="GPL-3.0-or-later"

# Paquets de la base listés pour être mis à jour : le digest épinglé de la base retarde parfois
# sur les correctifs de sécurité de Debian (Trivy, `docker`, CVE corrigeables HIGH et CRITICAL).
# `passwd`/`login.defs` : CVE-2026-150246 (1:4.17.5-0+deb13u1) ;
# `libzstd1` : CVE-2026-124851 (1.5.7+dfsg-1+deb13u1) ; `libc6`/`libc-bin` : CVE-2026-136270
# (2.41-12+deb13u6) ; `libssl3t64`/`openssl-provider-legacy` : CVE-2026-107494 et
# CVE-2026-124709 (3.5.10-1~deb13u1), mis à jour ensemble (versions liées).
RUN apt-get update \
    && apt-get install --yes --no-install-recommends libudev1 zlib1g libzstd1 \
       libc6 libc-bin libssl3t64 openssl-provider-legacy passwd login.defs \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /home/hubergamof --uid 10001 \
       --user-group --shell /usr/sbin/nologin hubergamof

COPY --from=build /out/hubergamof /usr/local/bin/hubergamof

USER hubergamof
WORKDIR /home/hubergamof

ENTRYPOINT ["hubergamof"]
# Pas de session D-Bus dans le conteneur : pas de tray.
CMD ["--demo", "--no-tray"]
