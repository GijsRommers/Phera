# syntax=docker/dockerfile:1
#
# Phera base images. See docs/docker.md.
#
#   docker build -t phera .                    # runtime image, built from source
#   docker build -t phera:sdk --target sdk .   # runtime plus git, for build stages
#
# The release workflow packs the archives it already built instead of
# compiling again:
#
#   docker buildx build --build-arg PHERA_BINARY=release \
#       --build-arg PHERA_VERSION=0.2.0 --platform linux/amd64,linux/arm64 .
#
# with dist/phera-0.2.0-linux-{x86_64,arm64}.tar.gz in the build context.

ARG DEBIAN_RELEASE=bookworm
ARG RUST_VERSION=1.99.1
# `source` compiles Phera here; `release` unpacks a release archive from dist/.
ARG PHERA_BINARY=source

# --- Phera from source -------------------------------------------------------
# Keep RUST_VERSION in step with rust-toolchain.toml. The release profile uses
# fat LTO: give Docker several GB of memory and expect a long first build.
FROM rust:${RUST_VERSION}-${DEBIAN_RELEASE} AS phera-source
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target,sharing=locked \
    cargo build --locked --release -p phera-cli \
    && install -D -m 0755 target/release/phera /out/phera \
    && cp LICENSE-MIT LICENSE-APACHE /out/

# --- Phera from a release archive --------------------------------------------
# Unpacking is the same on every platform, so it runs on the build machine's.
FROM --platform=$BUILDPLATFORM debian:${DEBIAN_RELEASE}-slim AS phera-release
ARG TARGETARCH
ARG PHERA_VERSION
RUN --mount=type=bind,source=dist,target=/dist \
    set -eu; \
    case "$TARGETARCH" in \
        amd64) arch=x86_64 ;; \
        arm64) arch=arm64 ;; \
        *) echo "No Phera release for linux/$TARGETARCH." >&2; exit 1 ;; \
    esac; \
    : "${PHERA_VERSION:?Set PHERA_VERSION with PHERA_BINARY=release.}"; \
    mkdir /out; \
    tar -xzf "/dist/phera-$PHERA_VERSION-linux-$arch.tar.gz" -C /out \
        phera LICENSE-MIT LICENSE-APACHE

FROM phera-${PHERA_BINARY} AS phera-binary

# --- Runtime -----------------------------------------------------------------
FROM debian:${DEBIAN_RELEASE}-slim AS runtime
# Phera links only glibc and carries its own TLS stack, PCRE2, SQLite, ICU data
# and time zone database. It needs the system's CA certificates to verify TLS
# peers. tini reaps the processes PHP code starts and gives `phera run` the
# default SIGTERM behaviour PID 1 would not have; `phera serve` shuts down
# gracefully on SIGTERM and SIGINT either way.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tini \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 1000 phera \
    && useradd --uid 1000 --gid phera --create-home --shell /bin/sh phera \
    && install -d -o phera -g phera /app
COPY --from=phera-binary /out/phera /usr/local/bin/phera
COPY --from=phera-binary /out/LICENSE-MIT /out/LICENSE-APACHE /usr/share/doc/phera/
WORKDIR /app
# With PORT set, `phera serve` listens on every interface at that port.
ENV PORT=8080
EXPOSE 8080
USER phera
ENTRYPOINT ["/usr/bin/tini", "--", "phera"]
CMD ["serve", "public"]

# --- SDK: for build stages ---------------------------------------------------
# `phera install` fetches Composer packages itself; git and ssh are for
# packages installed from VCS sources. Runs as root, like other build images;
# copy the result into the runtime image with --chown=phera:phera.
FROM runtime AS sdk
USER root
RUN apt-get update \
    && apt-get install -y --no-install-recommends git openssh-client \
    && rm -rf /var/lib/apt/lists/*
CMD ["--help"]

# The default target.
FROM runtime
