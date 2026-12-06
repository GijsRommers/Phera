# Docker images pack the release archives

- Date: 2026-12-06
- Area: Tools
- Decided by: Design

## Decision

Each release publishes `ghcr.io/<owner>/phera` for `linux/amd64` and
`linux/arm64`, built from the Linux release archives the workflow already
made. One root `Dockerfile` serves both paths: `PHERA_BINARY=release` unpacks
an archive from `dist/`, the default compiles from source.

The runtime image is `debian:bookworm-slim` with `ca-certificates` and `tini`,
runs as the `phera` user (uid 1000) in `/app`, sets `PORT=8080`, and runs
`tini -- phera` with `serve public` as the default command. An `-sdk` variant
adds `git` and `ssh` and runs as root for build stages. Stable releases tag
the version, `major.minor` and `latest` (and `major` from 1.0.0 on);
prereleases tag the version and their channel (`alpha`, `beta`, `rc`).

## Why

Packing the archives means the image runs the same binary the release
verified, with no second Rust build. Phera links only glibc and carries its own
TLS, PCRE2, SQLite, ICU and time zone data, so the image needs no `tzdata` or
other libraries. `phera serve` already drains on SIGTERM as PID 1, but
`phera run` and queue workers would ignore SIGTERM as PID 1 and processes PHP
starts would never be reaped; the small `tini` package fixes both.

## Turned down

- Alpine or distroless: the release binary needs glibc, and distroless has no
  shell for the SDK's Composer scripts.
- Compiling again inside `docker buildx` under QEMU: slow, and a second binary
  that the release did not test.
- `tzdata` in the image: Phera never reads the host's zoneinfo.
- A `HEALTHCHECK`: it would need `curl` in the image; `--health` with an HTTP
  probe does the job.
